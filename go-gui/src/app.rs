use std::fs;
use std::time::Duration;

use go_board_widget::{
    BoardCache, BoardData, BoardEvent, FreehandShape, Marker, Point, StoneColor,
};
use iced::widget::{column, container, row, text};
use iced::{Element, Length, Subscription, Task};
use libgo_core::coord::Point as CorePoint;
use libgo_core::rules::RuleSet;
use libgo_core::tree::{NodeId, PropertyKey, PropertyValue};
use libgo_engine::{GtpCommand, GtpResponse};

use crate::config::{AppConfig, EngineProfile, load_config, save_config};
use crate::engine::{
    AnalysisTracker, EngineManager, EngineSlot, EngineStatus, engine_subscription,
    test_engine_connection,
};
use crate::game::{ActiveGame, PlayerController, PlayerInfo};
use crate::messages::{AppMode, ConfigCategory, EditTool, Message};
use crate::styles::{TEXT_PRIMARY, card_container, dark_window_container};
use crate::util::coord::{core_to_widget, gtp_to_widget, gtp_vertex_list_to_widget, widget_to_gtp};
use crate::util::file_dialog::{pick_engine_executable, pick_sgf_open, pick_sgf_save};
use crate::views::play::DeadStoneSuggestion;
use crate::views::{
    ConfigState, EditState, PlayState, view_config, view_edit, view_header, view_play,
};

/// Central state of the `go-gui` application following the Elm Architecture.
pub struct GoGuiApp {
    mode: AppMode,
    game: ActiveGame,
    board_data: BoardData,
    board_cache: BoardCache,
    config: AppConfig,
    engine_mgr: EngineManager,
    play_state: PlayState,
    edit_state: EditState,
    config_state: ConfigState,
    hover_point: Option<Point>,
    toast_message: Option<String>,
    is_bot_match_running: bool,
    /// Bumped whenever queued bot moves must not be requested anymore (pause, new game).
    bot_move_epoch: u64,
    analysis_tracker: AnalysisTracker,
    last_clock_tick: Option<std::time::Instant>,
}

impl Default for GoGuiApp {
    fn default() -> Self {
        let config = load_config();
        let ruleset = if config.rules.ruleset == "chinese" {
            RuleSet::Chinese
        } else {
            RuleSet::Japanese
        };
        let time_control = config.rules.time_control.to_time_control();
        let mut game = ActiveGame::with_time_control(
            config.rules.board_size,
            ruleset,
            config.rules.komi,
            time_control,
        );
        game.player_black.controller =
            controller_from_config(config.players.black_engine_index, &config);
        game.player_white.controller =
            controller_from_config(config.players.white_engine_index, &config);
        let mut board_data = game.to_board_data();
        board_data.show_coordinates = config.appearance.show_coordinates;

        let num_engines = config.engines.len();

        let mut app = Self {
            mode: AppMode::Play,
            game,
            board_data,
            board_cache: BoardCache::new(),
            config,
            engine_mgr: EngineManager::new(),
            play_state: PlayState::default(),
            edit_state: EditState::default(),
            config_state: ConfigState {
                active_category: ConfigCategory::Engines,
                engine_test_results: vec![None; num_engines],
                testing_engine_index: None,
            },
            hover_point: None,
            toast_message: None,
            is_bot_match_running: false,
            bot_move_epoch: 0,
            analysis_tracker: AnalysisTracker::default(),
            last_clock_tick: None,
        };
        app.engine_mgr
            .set_debug_logging(app.config.system.debug_gtp_logging);
        app.update_live_evaluation();
        app.edit_state.chart_data = go_chart_widget::ChartData::from_game_tree(app.game.tree());
        app
    }
}

impl GoGuiApp {
    /// Elm Architecture: Subscriptions for reactive background events (GTP streams, timers).
    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = Vec::new();
        for slot in self.engine_mgr.active_slots() {
            if let Some(rx) = self.engine_mgr.response_receiver(slot) {
                subs.push(engine_subscription(slot, rx));
            }
        }

        if self.mode == AppMode::Play && !self.game.is_game_over() && self.game.is_clock_running() {
            subs.push(iced::time::every(Duration::from_millis(100)).map(Message::ClockTick));
        }

        // --- NEU: Hotkey im Play-Modus (Leertaste oder Enter) ---
        if self.mode == AppMode::Play {
            subs.push(iced::keyboard::listen().filter_map(|event| {
                if let iced::keyboard::Event::KeyPressed { key, .. } = event {
                    match key {
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Space)
                        | iced::keyboard::Key::Named(iced::keyboard::key::Named::Enter) => {
                            Some(Message::TriggerBotMove(StoneColor::Black)) // Platzhalter-Farbe, wird in update() ignoriert bzw. überschrieben
                        }
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowRight) => {
                            Some(Message::StepForward)
                        }
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowLeft) => {
                            Some(Message::StepBackward)
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }));
        }

        if subs.is_empty() {
            Subscription::none()
        } else {
            Subscription::batch(subs)
        }
    }

    /// Elm Architecture: State update logic.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // --- Mode Navigation ---
            Message::SelectMode(new_mode) => {
                self.mode = new_mode;
                if new_mode == AppMode::Edit {
                    self.edit_state.sync_with_game(&self.game);
                }
                self.sync_board_presentation();
                Task::none()
            }

            // --- Board Widget Events ---
            Message::Board(event) => match event {
                BoardEvent::Hovered(point_opt) => {
                    self.hover_point = point_opt;
                    self.update_hover_preview();
                    Task::none()
                }
                BoardEvent::Clicked { point, .. } => self.handle_board_click(point),
                BoardEvent::DragEnded { from, to, .. } => {
                    if from != to {
                        self.board_data.shapes.push(FreehandShape::Arrow {
                            from,
                            to,
                            color: None,
                            width: None,
                        });
                    }
                    Task::none()
                }
                _ => Task::none(),
            },

            // --- Game Actions ---
            Message::PlayAt(point) => self.handle_board_click(point),

            Message::Pass => {
                let current_turn = self.game.current_turn();
                let departing_node = self.game.tree().current;
                let engine_name = self
                    .engine_mgr
                    .active_profile_name()
                    .unwrap_or_else(|| "KataGo (Default)".to_string());
                self.analysis_tracker.commit_current_evaluation(
                    self.game.tree_mut(),
                    departing_node,
                    current_turn,
                    &engine_name,
                );

                match self.game.pass() {
                    Ok(_) => {
                        if !self.game.is_clock_running()
                            && !self.game.is_game_over()
                            && self.game.time_control() != libgo_core::TimeControl::None
                        {
                            self.game.start_clock();
                            self.last_clock_tick = Some(std::time::Instant::now());
                        }
                        self.board_cache.invalidate_stones();
                        self.sync_board_presentation();
                        self.set_toast(format!("Pass: {:?}", current_turn));
                        self.forward_move_to_engines(None, current_turn, libgo_gtp::Vertex::Pass);
                        self.trigger_ai_analysis_if_active();
                        if self.game.is_game_over() || self.game.consecutive_passes() >= 2 {
                            return self.enter_scoring_phase();
                        }
                        self.trigger_next_bot_move_if_needed()
                    }
                    Err(err) => {
                        self.set_toast(format!("Invalid move: {err}"));
                        Task::none()
                    }
                }
            }

            Message::Resign => {
                let turn = self.game.current_turn();
                self.game.resign(turn);
                self.is_bot_match_running = false;
                self.set_toast(format!("Resignation: {:?} resigned the game.", turn));
                self.sync_board_presentation();
                Task::none()
            }

            Message::NewGame => {
                let ruleset = if self.config.rules.ruleset == "chinese" {
                    RuleSet::Chinese
                } else {
                    RuleSet::Japanese
                };
                let time_control = self.config.rules.time_control.to_time_control();
                // Namen der bisherigen Partie beibehalten, Mensch / Bot kommt aus der Config
                let mut player_black = self.game.player_black().clone();
                let mut player_white = self.game.player_white().clone();
                player_black.controller =
                    controller_from_config(self.config.players.black_engine_index, &self.config);
                player_white.controller =
                    controller_from_config(self.config.players.white_engine_index, &self.config);
                self.game = ActiveGame::with_time_control(
                    self.config.rules.board_size,
                    ruleset,
                    self.config.rules.komi,
                    time_control,
                );
                self.game.set_player_black(player_black);
                self.game.set_player_white(player_white);
                self.apply_handicap(self.config.rules.handicap);

                if self.is_bot_vs_bot() {
                    // Bot gegen Bot läuft erst mit "Start Match" los
                    self.set_toast("New game ready. Press \"Start Match\" to begin.".to_string());
                } else {
                    self.set_toast("New game started.".to_string());
                    // Ein Bot-Gegner braucht eine laufende Engine; bereits laufende werden nur neu synchronisiert
                    let has_bot_player = [StoneColor::Black, StoneColor::White].iter().any(|&c| {
                        matches!(
                            self.game.player_info(c).controller,
                            PlayerController::Engine(_)
                        )
                    });
                    if has_bot_player && !self.engine_mgr.is_any_running() {
                        self.start_required_engines_for_players();
                    }
                }
                self.start_game()
            }

            Message::OpenSgfPrompt => Task::perform(pick_sgf_open(), Message::SgfFileOpened),

            Message::SgfFileOpened(path_opt) => {
                if let Some(path) = path_opt {
                    match fs::read_to_string(&path) {
                        Ok(content) => match ActiveGame::from_sgf(&content) {
                            Ok(loaded_game) => {
                                self.game = loaded_game;
                                self.board_cache.clear();
                                self.sync_board_presentation();
                                self.is_bot_match_running = false;
                                self.set_toast(format!(
                                    "SGF loaded successfully: {:?}",
                                    path.file_name().unwrap_or_default()
                                ));
                                for slot in self.engine_mgr.active_slots() {
                                    self.sync_engine_slot_with_game(slot);
                                }
                                self.trigger_ai_analysis_if_active();
                            }
                            Err(e) => self.set_toast(format!("SGF parse error: {e}")),
                        },
                        Err(e) => self.set_toast(format!("Failed to read file: {e}")),
                    }
                }
                Task::none()
            }

            Message::SaveSgfPrompt => {
                Task::perform(pick_sgf_save(Some("game.sgf")), Message::SgfSavePathChosen)
            }

            Message::SgfSavePathChosen(path_opt) => {
                if let Some(path) = path_opt {
                    let sgf_content = self.game.to_sgf();
                    match fs::write(&path, sgf_content) {
                        Ok(_) => self.set_toast(format!(
                            "SGF saved: {:?}",
                            path.file_name().unwrap_or_default()
                        )),
                        Err(e) => self.set_toast(format!("Save error: {e}")),
                    }
                }
                Task::none()
            }

            Message::NavigateTo(node_id) => {
                if self.game.navigate_to(node_id) {
                    // Die Bots würden sonst an der angesprungenen Stellung sofort weiterspielen
                    if self.is_bot_match_running {
                        self.pause_bot_match();
                        self.set_toast("Bot match paused.".to_string());
                    }
                    self.board_cache.invalidate_stones();
                    self.sync_board_presentation();
                    if self.mode == AppMode::Edit {
                        self.edit_state.comment_input = self.game.current_comment();
                    }
                    for slot in self.engine_mgr.active_slots() {
                        self.sync_engine_slot_with_game(slot);
                    }
                    self.trigger_ai_analysis_if_active();
                }
                Task::none()
            }

            Message::JumpToStart => {
                let root_id = self.game.tree().root;
                self.update(Message::NavigateTo(root_id))
            }

            Message::JumpToEnd => {
                let last_id = self
                    .game
                    .tree()
                    .mainline()
                    .last()
                    .map(|n| n.id)
                    .unwrap_or(self.game.tree().root);
                self.update(Message::NavigateTo(last_id))
            }

            Message::StepForward => {
                if let Some(first_child) =
                    self.game.tree().nodes[self.game.tree().current.0].first_child
                {
                    self.update(Message::NavigateTo(first_child))
                } else {
                    Task::none()
                }
            }

            Message::StepBackward => {
                if let Some(parent_id) = self.game.tree().nodes[self.game.tree().current.0].parent {
                    self.update(Message::NavigateTo(parent_id))
                } else {
                    Task::none()
                }
            }

            // --- Engine & Bot Match Actions ---
            Message::ToggleBotMatch => {
                if self.is_bot_match_running {
                    let bot_is_thinking = [EngineSlot::Black, EngineSlot::White]
                        .iter()
                        .any(|&slot| self.engine_mgr.awaits_move(slot));
                    self.pause_bot_match();
                    self.set_toast(if bot_is_thinking {
                        "Bot match paused. The move in progress will still be played.".to_string()
                    } else {
                        "Bot match paused.".to_string()
                    });
                    return Task::none();
                }

                if self.game.is_game_over() || self.play_state.scoring_phase {
                    self.set_toast("The game is over. Start a new game first.".to_string());
                    return Task::none();
                }

                let is_resume = self.game.tree().len() > 1;
                self.is_bot_match_running = true;
                self.ensure_engines_for_bot_players();
                if self.game.time_control() != libgo_core::TimeControl::None {
                    self.game.start_clock();
                    self.last_clock_tick = Some(std::time::Instant::now());
                }
                self.set_toast(if is_resume {
                    "Bot match resumed.".to_string()
                } else {
                    "Bot vs Bot match started.".to_string()
                });
                self.trigger_next_bot_move_if_needed()
            }

            Message::ToggleEngine => {
                if self.engine_mgr.is_any_running() {
                    self.engine_mgr.stop_all();
                    self.engine_mgr.set_continuous_analyzing(false);
                    self.stop_bot_match_with_engines();
                    self.board_data.heatmap.clear();
                    self.analysis_tracker.clear();
                    self.set_toast("Go engine stopped.".to_string());
                    Task::none()
                } else {
                    self.start_required_engines_for_players();
                    self.set_toast("Go engine started.".to_string());
                    self.trigger_next_bot_move_if_needed()
                }
            }

            Message::StartEngine(idx) => {
                if let Some(profile) = self.config.engines.get(idx).cloned() {
                    let _ = self
                        .engine_mgr
                        .start_slot(EngineSlot::General, idx, &profile);
                    self.sync_engine_slot_with_game(EngineSlot::General);
                    self.engine_mgr.set_continuous_analyzing(true);
                    self.trigger_ai_analysis_if_active();
                    self.set_toast(format!(
                        "Engine '{}' started (Analysis Active).",
                        profile.name
                    ));
                }
                Task::none()
            }

            Message::StopEngine => {
                self.engine_mgr.stop_all();
                self.engine_mgr.set_continuous_analyzing(false);
                self.stop_bot_match_with_engines();
                self.board_data.heatmap.clear();
                self.analysis_tracker.clear();
                Task::none()
            }

            Message::ToggleContinuousAnalysis => {
                let active = !self.engine_mgr.is_continuous_analyzing();
                self.engine_mgr.set_continuous_analyzing(active);
                if active {
                    if !self.engine_mgr.is_slot_running(EngineSlot::General) {
                        let idx = self.config.active_engine_index.unwrap_or(0);
                        if let Some(profile) = self.config.engines.get(idx).cloned() {
                            let _ = self
                                .engine_mgr
                                .start_slot(EngineSlot::General, idx, &profile);
                        }
                    }
                    if self.engine_mgr.is_slot_running(EngineSlot::General) {
                        self.sync_engine_slot_with_game(EngineSlot::General);
                        self.trigger_ai_analysis_if_active();
                    }
                    self.set_toast("AI Continuous Analysis started.".to_string());
                } else {
                    if self.engine_mgr.is_slot_running(EngineSlot::General) {
                        let _ = self.engine_mgr.send_slot_raw(EngineSlot::General, "\n");
                    }
                    self.board_data.heatmap.clear();
                    self.analysis_tracker.clear();
                    self.set_toast("AI Continuous Analysis paused.".to_string());
                }
                Task::none()
            }

            Message::TriggerBotMove(_) => {
                if self.game.is_game_over() || self.play_state.scoring_phase {
                    return Task::none();
                }

                // Wenn bereits ein Kind-Knoten im SGF existiert, gehe einen Zug vorwärts.
                // Ein laufendes Bot-Match spielt dagegen von der aktuellen Stellung aus weiter.
                if !self.is_bot_match_running
                    && self.game.tree().nodes[self.game.tree().current.0]
                        .first_child
                        .is_some()
                {
                    return self.update(Message::StepForward);
                }

                // Ansonsten: Lasse die Engine den nächsten Zug für die aktuelle Farbe spielen
                if !self.engine_mgr.is_any_running() {
                    self.start_required_engines_for_players();
                }

                let color = self.game.current_turn();
                let epoch = self.bot_move_epoch;
                let delay = self.config.system.bot_move_delay_ms;
                Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(delay));
                            let _ = tx.send(());
                        });
                        let _ = rx.await;
                    },
                    move |_| Message::BotMoveDelayPassed(color, epoch),
                )
            }

            Message::BotMoveDelayPassed(color, epoch) => {
                // Inzwischen pausiert oder neues Spiel: dieser Zug wird nicht mehr angefordert
                if epoch != self.bot_move_epoch || self.game.current_turn() != color {
                    return Task::none();
                }

                let slot = match color {
                    StoneColor::Black => {
                        if self.engine_mgr.is_slot_running(EngineSlot::Black) {
                            EngineSlot::Black
                        } else {
                            EngineSlot::General
                        }
                    }
                    StoneColor::White => {
                        if self.engine_mgr.is_slot_running(EngineSlot::White) {
                            EngineSlot::White
                        } else {
                            EngineSlot::General
                        }
                    }
                };

                // Rechnet die Engine bereits an einem Zug für diese Stellung, kein zweites genmove
                if self.engine_mgr.is_slot_running(slot) && !self.engine_mgr.awaits_move(slot) {
                    let gtp_color = stone_color_to_gtp(color);
                    let _ = self
                        .engine_mgr
                        .send_slot_command(slot, GtpCommand::GenMove(gtp_color));
                }
                Task::none()
            }

            Message::EngineResponse(slot, resp) => {
                match resp {
                    GtpResponse::Success { id, text } => {
                        // Antworten mit Id gehören zu einer gezielten Abfrage und sind nie ein Zug
                        if let Some(id) = id {
                            self.engine_mgr.add_log(Some(slot), false, text.clone());
                            self.handle_query_reply(slot, id, Some(&text));
                            return Task::none();
                        }

                        // Während ein genmove aussteht, treffen noch Antworten auf zuvor gesendete
                        // Befehle (boardsize, play, time_left ...) ein. Erst die Zug-Antwort
                        // beendet den Status "Thinking".
                        let is_move_reply = libgo_gtp::parse_vertex(text.trim()).is_ok();
                        let is_stale_move =
                            is_move_reply && !self.engine_mgr.accept_move_reply(slot);
                        if !is_move_reply && self.engine_mgr.status(slot) != EngineStatus::Thinking
                        {
                            self.engine_mgr.set_status(slot, EngineStatus::Idle);
                        }
                        self.engine_mgr.add_log(Some(slot), false, text.clone());

                        // Der Zug wurde für eine Stellung berechnet, die es nicht mehr gibt
                        // (neues Spiel, Navigation): nicht aufs Brett setzen
                        if is_stale_move {
                            self.engine_mgr.add_log(
                                Some(slot),
                                false,
                                "--- move ignored: the position changed since it was requested ---"
                                    .to_string(),
                            );
                            return Task::none();
                        }

                        // If response is a move result from genmove
                        let trimmed = text.trim();
                        if let Ok((_, vertex)) = libgo_gtp::parse_vertex(trimmed) {
                            match vertex {
                                libgo_gtp::Vertex::Pass => {
                                    let current_turn = self.game.current_turn();
                                    let departing_node = self.game.tree().current;
                                    let engine_name = self
                                        .engine_mgr
                                        .active_profile_name()
                                        .unwrap_or_else(|| "KataGo (Default)".to_string());
                                    self.analysis_tracker.commit_current_evaluation(
                                        self.game.tree_mut(),
                                        departing_node,
                                        current_turn,
                                        &engine_name,
                                    );

                                    let _ = self.game.pass();
                                    self.board_cache.invalidate_stones();
                                    self.sync_board_presentation();
                                    self.set_toast(format!("Bot ({slot:?}) played Pass."));
                                    // Forward pass ONLY to other engines, NOT to slot that generated it!
                                    self.forward_move_to_engines(
                                        Some(slot),
                                        current_turn,
                                        libgo_gtp::Vertex::Pass,
                                    );
                                    self.trigger_ai_analysis_if_active();
                                    if self.game.is_game_over()
                                        || self.game.consecutive_passes() >= 2
                                    {
                                        return self.enter_scoring_phase();
                                    }
                                    return self.trigger_next_bot_move_if_needed();
                                }
                                libgo_gtp::Vertex::Resign => {
                                    let turn = self.game.current_turn();
                                    self.game.resign(turn);
                                    self.is_bot_match_running = false;
                                    self.set_toast(format!("Bot ({slot:?}) resigned."));
                                    self.sync_board_presentation();
                                    return Task::none();
                                }
                                libgo_gtp::Vertex::Point(..) => {
                                    if let Some(widget_pt) =
                                        gtp_to_widget(&vertex, self.game.board_size())
                                    {
                                        let current_turn = self.game.current_turn();
                                        let departing_node = self.game.tree().current;
                                        let engine_name = self
                                            .engine_mgr
                                            .active_profile_name()
                                            .unwrap_or_else(|| "KataGo (Default)".to_string());
                                        self.analysis_tracker.commit_current_evaluation(
                                            self.game.tree_mut(),
                                            departing_node,
                                            current_turn,
                                            &engine_name,
                                        );

                                        if self.game.play_at(widget_pt).is_ok() {
                                            self.board_cache.invalidate_stones();
                                            self.sync_board_presentation();
                                            // Forward move ONLY to other engines, NOT to slot that generated it!
                                            self.forward_move_to_engines(
                                                Some(slot),
                                                current_turn,
                                                vertex,
                                            );
                                            self.trigger_ai_analysis_if_active();
                                            return self.trigger_next_bot_move_if_needed();
                                        }
                                    }
                                }
                            }
                        }
                    }
                    GtpResponse::Error { id, message } => {
                        if let Some(id) = id {
                            self.engine_mgr
                                .add_log(Some(slot), false, format!("Error: {message}"));
                            self.handle_query_reply(slot, id, None);
                            return Task::none();
                        }
                        self.engine_mgr.set_status(slot, EngineStatus::Idle);
                        self.engine_mgr.reset_move_replies(slot);
                        self.engine_mgr
                            .add_log(Some(slot), false, format!("Error: {message}"));
                    }
                    GtpResponse::Analyze(info) => {
                        self.handle_ai_analysis(info);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::GtpInputChanged(text) => {
                match self.mode {
                    AppMode::Play => self.play_state.gtp_input = text,
                    AppMode::Edit => self.edit_state.gtp_input = text,
                    AppMode::Config => {}
                }
                Task::none()
            }

            Message::SendGtpInput => {
                let (cmd, target_slot) = match self.mode {
                    AppMode::Play => {
                        let cmd = self.play_state.gtp_input.trim().to_string();
                        self.play_state.gtp_input.clear();
                        (cmd, self.play_state.console_target_slot)
                    }
                    AppMode::Edit => {
                        let cmd = self.edit_state.gtp_input.trim().to_string();
                        self.edit_state.gtp_input.clear();
                        (cmd, self.edit_state.console_target_slot)
                    }
                    AppMode::Config => (String::new(), None),
                };

                if !cmd.is_empty() {
                    let res = if let Some(slot) = target_slot {
                        self.engine_mgr.send_slot_raw(slot, &cmd)
                    } else {
                        self.engine_mgr.send_raw_str(&cmd)
                    };
                    if let Err(e) = res {
                        self.set_toast(format!("Failed to send GTP command: {e}"));
                    }
                }
                Task::none()
            }

            Message::ClearGtpLogs => {
                self.engine_mgr.clear_logs();
                Task::none()
            }

            Message::SelectConsoleTargetSlot(slot) => {
                self.play_state.console_target_slot = slot;
                self.edit_state.console_target_slot = slot;
                Task::none()
            }

            Message::ToggleCandidateMoves => {
                self.play_state.show_candidate_moves = !self.play_state.show_candidate_moves;
                self.edit_state.show_candidate_moves = !self.edit_state.show_candidate_moves;
                if !self.play_state.show_candidate_moves {
                    self.board_data.heatmap.clear();
                }
                self.board_cache.invalidate_stones();
                Task::none()
            }

            Message::TogglePvPreview => {
                self.play_state.show_pv_preview = !self.play_state.show_pv_preview;
                self.edit_state.show_pv_preview = !self.edit_state.show_pv_preview;
                Task::none()
            }

            Message::ToggleOwnershipHeatmap => {
                self.play_state.show_ownership_heatmap = !self.play_state.show_ownership_heatmap;
                self.edit_state.show_ownership_heatmap = !self.edit_state.show_ownership_heatmap;
                self.sync_board_presentation();
                Task::none()
            }

            Message::TestEngine(idx) => {
                if let Some(profile) = self.config.engines.get(idx).cloned() {
                    self.config_state.testing_engine_index = Some(idx);
                    let exe = profile.executable;
                    let args = profile.args;
                    let dir = profile.working_dir;
                    let timeout = Duration::from_millis(profile.timeout_ms);
                    return Task::perform(
                        test_engine_connection(exe, args, dir, timeout),
                        move |res| Message::EngineTestFinished(idx, res),
                    );
                }
                Task::none()
            }

            Message::EngineTestFinished(idx, res) => {
                self.config_state.testing_engine_index = None;
                if idx < self.config_state.engine_test_results.len() {
                    self.config_state.engine_test_results[idx] = Some(res);
                }
                Task::none()
            }

            Message::StartBatchAnalysis(visits) => {
                if !self.engine_mgr.is_slot_running(EngineSlot::General) {
                    let idx = self.config.active_engine_index.unwrap_or(0);
                    if let Some(profile) = self.config.engines.get(idx).cloned() {
                        let _ = self
                            .engine_mgr
                            .start_slot(EngineSlot::General, idx, &profile);
                    }
                }
                self.engine_mgr.set_continuous_analyzing(true);
                if let Some(first_task) = self
                    .analysis_tracker
                    .start_batch_analysis(self.game.tree(), visits)
                {
                    let total = self.analysis_tracker.batch_progress().total_steps;
                    self.set_toast(format!("Batch Analysis started (0/{total} nodes)..."));
                    self.sync_engine_slot_to_node(EngineSlot::General, first_task.node_id);
                    self.send_analysis_request(
                        EngineSlot::General,
                        first_task.node_id,
                        first_task.color_to_analyze,
                    );
                } else {
                    self.set_toast("All nodes already analyzed.".to_string());
                }
                Task::none()
            }

            Message::CancelBatchAnalysis => {
                self.analysis_tracker.cancel_batch_analysis();
                if self.engine_mgr.is_slot_running(EngineSlot::General) {
                    let _ = self.engine_mgr.send_slot_raw(EngineSlot::General, "\n");
                }
                self.set_toast("Batch Analysis cancelled.".to_string());
                Task::none()
            }

            Message::EngineDisconnected(slot) => {
                // Meldung eines absichtlich gestoppten oder bereits neu gestarteten Prozesses
                if !self.engine_mgr.active_slots().contains(&slot)
                    || self.engine_mgr.is_slot_running(slot)
                {
                    return Task::none();
                }
                self.engine_mgr.notify_disconnected(slot);
                self.stop_bot_match_with_engines();
                self.set_toast(format!(
                    "Go engine [{}] process disconnected or exited.",
                    slot.label()
                ));
                Task::none()
            }

            // --- Play Mode UI ---
            Message::SetPlayTab(tab) => {
                self.play_state.active_tab = tab;
                Task::none()
            }

            // --- Edit Mode UI ---
            Message::SetEditRightTab(tab) => {
                self.edit_state.active_tab = tab;
                Task::none()
            }

            Message::SetEditTool(tool) => {
                self.edit_state.active_tool = tool;
                Task::none()
            }

            Message::CommentChanged(text) => {
                self.edit_state.comment_input = text;
                Task::none()
            }

            Message::ApplyComment => {
                let text = self.edit_state.comment_input.clone();
                self.game.set_current_comment(text);
                self.set_toast("Comment saved to node.".to_string());
                Task::none()
            }

            Message::SelectTreeNode(node_id) => self.update(Message::NavigateTo(node_id)),

            Message::PvMoveHovered(point_opt) => {
                if let Some(pt) = point_opt {
                    self.board_data.ghost_stone = Some((pt, self.game.current_turn()));
                } else {
                    self.board_data.ghost_stone = None;
                }
                Task::none()
            }

            Message::EditBoardSize(size) => {
                self.edit_state.board_size = size;
                Task::none()
            }

            Message::EditKomi(komi) => {
                self.edit_state.komi = komi;
                Task::none()
            }

            Message::EditHandicap(handicap) => {
                self.edit_state.handicap = handicap;
                Task::none()
            }

            Message::EditRuleset(ruleset) => {
                self.edit_state.ruleset = ruleset;
                Task::none()
            }

            Message::EditPlayerName(color, name) => {
                match color {
                    StoneColor::Black => self.edit_state.player_black_name = name,
                    StoneColor::White => self.edit_state.player_white_name = name,
                }
                Task::none()
            }

            Message::EditPlayerRank(color, rank) => {
                match color {
                    StoneColor::Black => self.edit_state.player_black_rank = rank,
                    StoneColor::White => self.edit_state.player_white_rank = rank,
                }
                Task::none()
            }

            Message::EditPlayerController(color, ctrl) => {
                match color {
                    StoneColor::Black => self.edit_state.player_black_controller = ctrl,
                    StoneColor::White => self.edit_state.player_white_controller = ctrl,
                }
                Task::none()
            }

            Message::ApplyGameInfo => {
                // 1. Regeln & Handicap auch in der globalen Config merken
                self.config.rules.board_size = self.edit_state.board_size;
                self.config.rules.komi = self.edit_state.komi;
                self.config.rules.handicap = self.edit_state.handicap;
                self.config.rules.ruleset = self.edit_state.ruleset.clone();
                let tc = &mut self.config.rules.time_control;
                tc.mode = self.edit_state.time_control_mode.clone();
                tc.main_time_minutes = self.edit_state.main_time_minutes.max(1);
                tc.fischer_increment_seconds = self.edit_state.fischer_increment_seconds.max(1);
                tc.byoyomi_periods = self.edit_state.byoyomi_periods.max(1);
                tc.byoyomi_period_seconds = self.edit_state.byoyomi_period_seconds.max(1);
                tc.canadian_stones = self.edit_state.canadian_stones.max(1);
                tc.canadian_period_seconds = self.edit_state.canadian_period_seconds.max(1);
                self.config.players.black_engine_index =
                    controller_to_config(&self.edit_state.player_black_controller);
                self.config.players.white_engine_index =
                    controller_to_config(&self.edit_state.player_white_controller);
                let _ = save_config(&self.config);

                // 2. Spielwerte anwenden
                self.game.resize_board(self.edit_state.board_size);
                self.game.set_komi(self.edit_state.komi);
                self.game.set_ruleset(&self.edit_state.ruleset);
                self.game
                    .set_time_control(self.edit_state.to_time_control());
                self.game.set_player_black(PlayerInfo::new(
                    &self.edit_state.player_black_name,
                    &self.edit_state.player_black_rank,
                    self.edit_state.player_black_controller.clone(),
                ));
                self.game.set_player_white(PlayerInfo::new(
                    &self.edit_state.player_white_name,
                    &self.edit_state.player_white_rank,
                    self.edit_state.player_white_controller.clone(),
                ));

                // 3. Handicap-Steine setzen
                self.apply_handicap(self.edit_state.handicap);

                // 4. Board-Cache & Engines komplett neu synchronisieren
                self.board_cache.clear();
                self.sync_board_presentation();
                self.start_required_engines_for_players();

                // Noch kein Zug gespielt: Das ist ein Spielstart, also in den PLAY-Modus wechseln
                if self.game.tree().len() == 1 {
                    self.set_toast(if self.is_bot_vs_bot() {
                        "Game info applied. Press \"Start Match\" to begin.".to_string()
                    } else {
                        "Game rules, handicap & player info applied. Game started.".to_string()
                    });
                    return self.start_game();
                }

                for slot in self.engine_mgr.active_slots() {
                    self.sync_engine_slot_with_game(slot);
                }
                self.trigger_ai_analysis_if_active();

                self.set_toast("Game rules, handicap & player info applied.".to_string());

                // 5. Falls Weiss (z. B. KataGo) nach Handicap am Zug ist, direkt ziehen lassen
                self.trigger_next_bot_move_if_needed()
            }

            // --- Config Mode UI ---
            Message::SelectConfigCategory(cat) => {
                self.config_state.active_category = cat;
                Task::none()
            }

            Message::AddEngineProfile => {
                self.config
                    .engines
                    .push(EngineProfile::new("New Engine", "katago", "gtp"));
                self.config_state.engine_test_results.push(None);
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::EditEngineName(idx, name) => {
                if let Some(engine) = self.config.engines.get_mut(idx) {
                    engine.name = name;
                }
                Task::none()
            }

            Message::EditEngineExecutable(idx, exe) => {
                if let Some(engine) = self.config.engines.get_mut(idx) {
                    engine.executable = exe;
                }
                Task::none()
            }

            Message::EditEngineArgs(idx, args) => {
                if let Some(engine) = self.config.engines.get_mut(idx) {
                    engine.args = args;
                }
                Task::none()
            }

            Message::EditEngineTimeout(idx, timeout_ms) => {
                if let Some(engine) = self.config.engines.get_mut(idx) {
                    engine.timeout_ms = timeout_ms;
                    let _ = save_config(&self.config);
                }
                Task::none()
            }

            Message::BrowseEnginePath(idx) => {
                Task::perform(pick_engine_executable(), move |path| {
                    Message::EnginePathChosen(idx, path)
                })
            }

            Message::EnginePathChosen(idx, path_opt) => {
                if let Some(path) = path_opt
                    && let Some(engine) = self.config.engines.get_mut(idx)
                {
                    engine.executable = path.to_string_lossy().to_string();
                }
                Task::none()
            }

            Message::DeleteEngineProfile(idx) => {
                if idx < self.config.engines.len() {
                    self.config.engines.remove(idx);
                    self.config.players.engine_removed(idx);
                    if idx < self.config_state.engine_test_results.len() {
                        self.config_state.engine_test_results.remove(idx);
                    }
                    if self.config.active_engine_index == Some(idx) {
                        self.config.active_engine_index = if self.config.engines.is_empty() {
                            None
                        } else {
                            Some(0)
                        };
                    }
                    let _ = save_config(&self.config);
                }
                Task::none()
            }

            Message::SetActiveEngine(idx) => {
                self.config.active_engine_index = Some(idx);
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::UpdateTheme(theme_choice) => {
                self.config.appearance.theme = theme_choice;
                self.board_cache.invalidate_grid();
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::UpdateStoneStyle(style_choice) => {
                self.config.appearance.stone_style = style_choice;
                self.board_cache.invalidate_stones();
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::UpdateHeatmapOpacity(opacity) => {
                self.config.appearance.heatmap_opacity = opacity;
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::UpdateBotMoveDelay(delay) => {
                self.config.system.bot_move_delay_ms = delay;
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::ToggleCoordinates => {
                self.config.appearance.show_coordinates = !self.config.appearance.show_coordinates;
                self.board_data.show_coordinates = self.config.appearance.show_coordinates;
                self.board_cache.invalidate_grid();
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::ToggleShowScoreEstimation => {
                self.config.appearance.show_score_estimation =
                    !self.config.appearance.show_score_estimation;
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::ToggleShowWinrateGauge => {
                self.config.appearance.show_winrate_gauge =
                    !self.config.appearance.show_winrate_gauge;
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::ToggleRecordAnalysisInPlay => {
                self.config.system.record_analysis_in_play =
                    !self.config.system.record_analysis_in_play;
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::ToggleRecordInternalScore => {
                self.config.system.record_internal_score_if_no_ai =
                    !self.config.system.record_internal_score_if_no_ai;
                let _ = save_config(&self.config);
                Task::none()
            }

            Message::ToggleDebugGtpLogging => {
                self.config.system.debug_gtp_logging = !self.config.system.debug_gtp_logging;
                self.engine_mgr
                    .set_debug_logging(self.config.system.debug_gtp_logging);
                let _ = save_config(&self.config);
                let status = if self.config.system.debug_gtp_logging {
                    "enabled"
                } else {
                    "disabled"
                };
                self.set_toast(format!("Verbose GTP Debug Logging {status}."));
                Task::none()
            }

            Message::ChartEvent(event) => {
                match event {
                    go_chart_widget::ChartEvent::Clicked(move_num) => {
                        let chart_data =
                            go_chart_widget::ChartData::from_game_tree(self.game.tree());
                        if let Some(pt) = chart_data.find_by_move(move_num)
                            && let Some(node_idx) = pt.node_id
                        {
                            return self.update(Message::NavigateTo(NodeId(node_idx)));
                        }
                    }
                    go_chart_widget::ChartEvent::Hovered(move_opt) => {
                        self.edit_state.chart_hovered_move = move_opt;
                    }
                }
                Task::none()
            }

            Message::SetChartMode(mode) => {
                self.edit_state.chart_mode = mode;
                self.edit_state.chart_cache.clear();
                Task::none()
            }

            Message::ToggleShowChart => {
                self.edit_state.show_chart = !self.edit_state.show_chart;
                Task::none()
            }

            Message::SaveSettings => {
                match save_config(&self.config) {
                    Ok(_) => self.set_toast("Settings saved successfully!".to_string()),
                    Err(e) => self.set_toast(format!("Error saving settings: {e}")),
                }
                Task::none()
            }

            Message::ToggleTerritoryDisplay => {
                match self.mode {
                    AppMode::Play => {
                        self.play_state.show_territory = !self.play_state.show_territory;
                    }
                    AppMode::Edit => {
                        self.edit_state.show_territory = !self.edit_state.show_territory;
                    }
                    AppMode::Config => {}
                }
                self.sync_board_presentation();
                Task::none()
            }

            Message::EstimateScore => {
                let engine_active_opt = self
                    .config
                    .active_engine_index
                    .and_then(|idx| self.config.engines.get(idx));
                if self.engine_mgr.is_any_running() {
                    if let Some(profile) = engine_active_opt {
                        self.edit_state.scoring_source =
                            crate::views::play::ScoringSource::AiEngine(profile.name.clone());
                    } else {
                        self.edit_state.scoring_source =
                            crate::views::play::ScoringSource::InternalEngine;
                    }
                } else {
                    self.edit_state.scoring_source =
                        crate::views::play::ScoringSource::InternalEngine;
                }

                let score = self.game.score_position(&[]);
                self.edit_state.score_estimation = Some(score);
                self.edit_state.show_territory = true;
                self.sync_board_presentation();
                self.set_toast("Score estimation updated.".to_string());
                Task::none()
            }

            Message::ToggleDeadStone(point) => self.toggle_dead_stone(point),

            Message::AcceptGameScore => {
                match self.mode {
                    AppMode::Play => {
                        if let Some(ref score) = self.play_state.score_result.clone() {
                            self.game.apply_score_to_sgf(score);
                            self.set_toast(format!(
                                "Score accepted: {}. Use \"Save\" to write the SGF file.",
                                score.result_str
                            ));
                        }
                    }
                    AppMode::Edit => {
                        if let Some(ref score) = self.edit_state.score_estimation.clone() {
                            self.game.apply_score_to_sgf(score);
                            self.set_toast(format!(
                                "Estimated score recorded: {}. Use \"Save\" to write the SGF file.",
                                score.result_str
                            ));
                        }
                    }
                    AppMode::Config => {}
                }
                self.sync_board_presentation();
                Task::none()
            }

            Message::ResumeGameFromScore => {
                self.play_state.scoring_phase = false;
                self.play_state.dead_stones.clear();
                self.play_state.dead_stone_suggestion = DeadStoneSuggestion::None;
                self.sync_board_presentation();
                self.set_toast("Resumed match.".to_string());
                Task::none()
            }

            Message::TriggerManualScoring => self.enter_scoring_phase(),

            Message::DismissToast => {
                self.toast_message = None;
                Task::none()
            }

            // --- Clock & Time Management ---
            Message::ClockTick(now) => {
                let delta = if let Some(last) = self.last_clock_tick {
                    let d = now.duration_since(last).as_secs_f32();
                    if d > 0.0 && d < 2.0 { d } else { 0.1 }
                } else {
                    0.1
                };
                self.last_clock_tick = Some(now);

                if let Some((color, event)) = self.game.tick_clock(delta) {
                    match event {
                        libgo_core::ClockEvent::Timeout => {
                            self.set_toast(format!(
                                "Time Out! {:?} lost the match on time.",
                                color
                            ));
                            self.sync_board_presentation();
                        }
                        libgo_core::ClockEvent::EnteredOvertime => {
                            self.set_toast(format!("{:?} entered Overtime / Byo-yomi!", color));
                        }
                        libgo_core::ClockEvent::ByoYomiPeriodUsed { periods_left } => {
                            self.set_toast(format!(
                                "{:?} byo-yomi period used ({} remaining)",
                                color, periods_left
                            ));
                        }
                    }
                }
                Task::none()
            }

            Message::ToggleClockPause => {
                if self.game.is_clock_running() {
                    self.game.pause_clock();
                    self.set_toast("Clock paused.".to_string());
                } else {
                    self.game.start_clock();
                    self.last_clock_tick = Some(std::time::Instant::now());
                    self.set_toast("Clock running.".to_string());
                }
                Task::none()
            }

            Message::ResetClocks => {
                let tc = self.game.time_control();
                self.game.set_time_control(tc);
                self.last_clock_tick = None;
                self.set_toast("Clocks reset to initial time.".to_string());
                Task::none()
            }

            Message::EditTimeControlMode(mode) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.time_control_mode = mode;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.mode = mode;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::EditMainTimeMinutes(mins) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.main_time_minutes = mins;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.main_time_minutes = mins;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::EditFischerIncrement(inc) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.fischer_increment_seconds = inc;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.fischer_increment_seconds = inc;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::EditByoyomiPeriods(periods) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.byoyomi_periods = periods;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.byoyomi_periods = periods;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::EditByoyomiPeriodSeconds(secs) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.byoyomi_period_seconds = secs;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.byoyomi_period_seconds = secs;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::EditCanadianStones(stones) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.canadian_stones = stones;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.canadian_stones = stones;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::EditCanadianPeriodSeconds(secs) => {
                match self.mode {
                    AppMode::Edit => {
                        self.edit_state.canadian_period_seconds = secs;
                    }
                    AppMode::Config => {
                        self.config.rules.time_control.canadian_period_seconds = secs;
                        let _ = save_config(&self.config);
                    }
                    _ => {}
                }
                Task::none()
            }
        }
    }

    /// Elm Architecture: View rendering.
    pub fn view(&self) -> Element<'_, Message> {
        let header = view_header(
            self.mode,
            &self.game,
            &self.engine_mgr,
            &self.config,
            self.is_bot_match_running,
            self.play_state.scoring_phase,
        );

        let board_theme = self.config.appearance.theme.to_board_theme();
        let stone_style = self.config.appearance.stone_style.to_render_style();

        let main_view: Element<Message> = match self.mode {
            AppMode::Play => view_play(
                &self.game,
                &self.board_data,
                &self.board_cache,
                board_theme,
                stone_style,
                &self.engine_mgr,
                &self.config,
                &self.play_state,
            ),
            AppMode::Edit => view_edit(
                &self.game,
                &self.board_data,
                &self.board_cache,
                board_theme,
                stone_style,
                &self.engine_mgr,
                &self.config,
                &self.edit_state,
            ),
            AppMode::Config => view_config(&self.config, &self.config_state),
        };

        let mut app_col = column![header, main_view].spacing(0);

        // Toast message banner at bottom if present
        if let Some(ref toast) = self.toast_message {
            let toast_bar = container(
                row![text(toast).size(13).style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),]
                .padding([6, 16]),
            )
            .style(card_container);
            app_col = app_col.push(toast_bar);
        }

        container(app_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(dark_window_container)
            .into()
    }

    fn handle_board_click(&mut self, point: Point) -> Task<Message> {
        match self.mode {
            AppMode::Play => {
                if self.play_state.scoring_phase {
                    return self.toggle_dead_stone(point);
                }

                let current_turn = self.game.current_turn();
                let player_info = self.game.player_info(current_turn);

                // If currently controlled by Engine, ignore human board click
                if matches!(player_info.controller, PlayerController::Engine(_))
                    && self.is_bot_match_running
                {
                    return Task::none();
                }

                let departing_node = self.game.tree().current;
                let engine_name = self
                    .engine_mgr
                    .active_profile_name()
                    .unwrap_or_else(|| "KataGo (Default)".to_string());
                self.analysis_tracker.commit_current_evaluation(
                    self.game.tree_mut(),
                    departing_node,
                    current_turn,
                    &engine_name,
                );

                match self.game.play_at(point) {
                    Ok(_) => {
                        if !self.game.is_clock_running()
                            && !self.game.is_game_over()
                            && self.game.time_control() != libgo_core::TimeControl::None
                        {
                            self.game.start_clock();
                            self.last_clock_tick = Some(std::time::Instant::now());
                        }
                        self.board_cache.invalidate_stones();
                        self.sync_board_presentation();
                        if let Some(gtp_vertex) = widget_to_gtp(point, self.game.board_size()) {
                            self.forward_move_to_engines(None, current_turn, gtp_vertex);
                        }
                        self.trigger_ai_analysis_if_active();
                        self.trigger_next_bot_move_if_needed()
                    }
                    Err(err) => {
                        self.set_toast(format!("Invalid move: {err}"));
                        Task::none()
                    }
                }
            }
            AppMode::Edit => {
                match self.edit_state.active_tool {
                    EditTool::PlayStone => {
                        let _ = self.game.play_at(point);
                    }
                    EditTool::SetupBlack => {
                        self.game.apply_setup_stone(point, StoneColor::Black);
                    }
                    EditTool::SetupWhite => {
                        self.game.apply_setup_stone(point, StoneColor::White);
                    }
                    EditTool::Triangle => {
                        self.game.apply_marker(point, Marker::Triangle);
                    }
                    EditTool::Circle => {
                        self.game.apply_marker(point, Marker::Circle);
                    }
                    EditTool::Square => {
                        self.game.apply_marker(point, Marker::Square);
                    }
                    EditTool::Cross => {
                        self.game.apply_marker(point, Marker::Cross);
                    }
                    EditTool::LetterLabel => {
                        let label = self.edit_state.next_letter.to_string();
                        self.game.apply_marker(point, Marker::Text(label));
                        if self.edit_state.next_letter < 'Z' {
                            self.edit_state.next_letter =
                                (self.edit_state.next_letter as u8 + 1) as char;
                        } else {
                            self.edit_state.next_letter = 'A';
                        }
                    }
                    EditTool::NumberLabel => {
                        let label = self.edit_state.next_number.to_string();
                        self.game.apply_marker(point, Marker::Text(label));
                        self.edit_state.next_number += 1;
                    }
                    EditTool::Eraser => {
                        self.game.erase_at(point);
                    }
                }
                self.board_cache.invalidate_stones();
                self.sync_board_presentation();
                for slot in self.engine_mgr.active_slots() {
                    self.sync_engine_slot_with_game(slot);
                }
                self.trigger_ai_analysis_if_active();
                Task::none()
            }
            AppMode::Config => Task::none(),
        }
    }

    /// Records the handicap and, on an empty starting position, places the handicap stones
    /// so that White moves first.
    fn apply_handicap(&mut self, handicap: u32) {
        self.game.set_handicap(handicap);
        if handicap >= 2 && self.game.to_board_data().stones.is_empty() {
            let size = self.game.board_size() as u8;
            for pt in handicap_star_points(size, handicap as u8) {
                self.game.apply_setup_stone(pt, StoneColor::Black);
            }
        }
        // In der Ausgangsstellung das Zugrecht neu aus dem Spielbaum ableiten:
        // mit Handicap-Steinen beginnt Weiss, ohne Handicap Schwarz.
        let root = self.game.tree().root;
        if self.game.tree().current == root {
            self.game.navigate_to(root);
        }
    }

    fn is_bot_vs_bot(&self) -> bool {
        matches!(
            self.game.player_black.controller,
            PlayerController::Engine(_)
        ) && matches!(
            self.game.player_white.controller,
            PlayerController::Engine(_)
        )
    }

    /// Stops asking the bots for further moves and halts the clock. A move an engine is
    /// already computing still arrives and is played.
    fn pause_bot_match(&mut self) {
        self.is_bot_match_running = false;
        self.bot_move_epoch += 1;
        self.game.pause_clock();
    }

    /// The engines are gone: a bot vs bot game cannot continue until they are started again,
    /// and a dead-stone query to a stopped engine will not be answered.
    fn stop_bot_match_with_engines(&mut self) {
        if let DeadStoneSuggestion::Pending { slot, .. } = self.play_state.dead_stone_suggestion
            && !self.engine_mgr.is_slot_running(slot)
        {
            self.play_state.dead_stone_suggestion = DeadStoneSuggestion::None;
        }
        if self.is_bot_vs_bot() {
            self.pause_bot_match();
        } else {
            self.is_bot_match_running = false;
        }
    }

    /// Starts the engine of every bot player whose slot is not running, leaving running
    /// engines untouched.
    fn ensure_engines_for_bot_players(&mut self) {
        for (color, slot) in [
            (StoneColor::Black, EngineSlot::Black),
            (StoneColor::White, EngineSlot::White),
        ] {
            let controller = self.game.player_info(color).controller.clone();
            if let PlayerController::Engine(idx) = controller
                && !self.engine_mgr.is_slot_running(slot)
                && let Some(profile) = self.config.engines.get(idx).cloned()
            {
                let _ = self.engine_mgr.start_slot(slot, idx, &profile);
                self.sync_engine_slot_with_game(slot);
            }
        }
    }

    /// Switches to Play mode and gets the current game going: engines synced to the position,
    /// clock running for the player to move, and the bot asked to move if it is its turn.
    /// A bot vs bot game is only set up; it begins with "Start Match".
    fn start_game(&mut self) -> Task<Message> {
        self.mode = AppMode::Play;
        self.is_bot_match_running = false;
        self.bot_move_epoch += 1;
        self.play_state.scoring_phase = false;
        self.play_state.dead_stones.clear();
        self.play_state.dead_stone_suggestion = DeadStoneSuggestion::None;
        self.play_state.score_result = None;
        self.board_cache.clear();
        self.sync_board_presentation();

        for slot in self.engine_mgr.active_slots() {
            self.sync_engine_slot_with_game(slot);
        }
        self.trigger_ai_analysis_if_active();

        self.last_clock_tick = None;
        if self.is_bot_vs_bot() {
            return Task::none();
        }
        if self.game.time_control() != libgo_core::TimeControl::None {
            self.game.start_clock();
            self.last_clock_tick = Some(std::time::Instant::now());
        }
        self.trigger_next_bot_move_if_needed()
    }

    fn start_required_engines_for_players(&mut self) {
        let b_ctrl = self.game.player_black.controller.clone();
        let w_ctrl = self.game.player_white.controller.clone();

        match (b_ctrl, w_ctrl) {
            (PlayerController::Engine(b_idx), PlayerController::Engine(w_idx)) => {
                if let Some(b_profile) = self.config.engines.get(b_idx).cloned() {
                    let _ = self
                        .engine_mgr
                        .start_slot(EngineSlot::Black, b_idx, &b_profile);
                    self.sync_engine_slot_with_game(EngineSlot::Black);
                }
                if let Some(w_profile) = self.config.engines.get(w_idx).cloned() {
                    let _ = self
                        .engine_mgr
                        .start_slot(EngineSlot::White, w_idx, &w_profile);
                    self.sync_engine_slot_with_game(EngineSlot::White);
                }
            }
            (PlayerController::Engine(idx), PlayerController::Human) => {
                if let Some(profile) = self.config.engines.get(idx).cloned() {
                    let _ = self.engine_mgr.start_slot(EngineSlot::Black, idx, &profile);
                    self.sync_engine_slot_with_game(EngineSlot::Black);
                }
            }
            (PlayerController::Human, PlayerController::Engine(idx)) => {
                if let Some(profile) = self.config.engines.get(idx).cloned() {
                    let _ = self.engine_mgr.start_slot(EngineSlot::White, idx, &profile);
                    self.sync_engine_slot_with_game(EngineSlot::White);
                }
            }
            (PlayerController::Human, PlayerController::Human) => {
                let idx = self.config.active_engine_index.unwrap_or(0);
                if let Some(profile) = self.config.engines.get(idx).cloned() {
                    let _ = self.engine_mgr.start(idx, &profile);
                    self.sync_engine_slot_with_game(EngineSlot::General);
                    self.engine_mgr.set_continuous_analyzing(true);
                    self.trigger_ai_analysis_if_active();
                }
            }
        }
    }

    fn sync_engine_slot_with_game(&mut self, slot: EngineSlot) {
        let current_node = self.game.tree().current;
        self.sync_engine_slot_to_node(slot, current_node);
    }

    fn sync_engine_slot_to_node(&mut self, slot: EngineSlot, target_node: NodeId) {
        // Ein noch laufendes genmove galt der bisherigen Stellung der Engine
        self.engine_mgr.invalidate_pending_moves(slot);

        let board_size = self.game.board_size();
        let _ = self
            .engine_mgr
            .send_slot_command(slot, GtpCommand::BoardSize(board_size as u8));
        let _ = self
            .engine_mgr
            .send_slot_command(slot, GtpCommand::ClearBoard);
        let _ = self
            .engine_mgr
            .send_slot_command(slot, GtpCommand::Komi(self.game.komi()));

        // Collect path from root to target_node in GameTree
        let mut path = Vec::new();
        let mut curr = Some(target_node);
        while let Some(node_id) = curr {
            path.push(node_id);
            curr = self.game.tree().nodes[node_id.0].parent;
        }
        path.reverse();

        for node_id in path {
            let node = &self.game.tree().nodes[node_id.0];

            // 1. Black Setup stones (AB)
            if let Some(prop) = node.get_property(&PropertyKey::AB) {
                for sgf_pt in prop.as_list() {
                    if let Ok(core_pt) = CorePoint::from_sgf(sgf_pt) {
                        let widget_pt = core_to_widget(core_pt);
                        if let Some(vertex) = widget_to_gtp(widget_pt, board_size) {
                            let _ = self.engine_mgr.send_slot_command(
                                slot,
                                GtpCommand::Play(libgo_gtp::Color::Black, vertex),
                            );
                        }
                    }
                }
            }

            // 2. White Setup stones (AW)
            if let Some(prop) = node.get_property(&PropertyKey::AW) {
                for sgf_pt in prop.as_list() {
                    if let Ok(core_pt) = CorePoint::from_sgf(sgf_pt) {
                        let widget_pt = core_to_widget(core_pt);
                        if let Some(vertex) = widget_to_gtp(widget_pt, board_size) {
                            let _ = self.engine_mgr.send_slot_command(
                                slot,
                                GtpCommand::Play(libgo_gtp::Color::White, vertex),
                            );
                        }
                    }
                }
            }

            // 3. Black move (B)
            if let Some(mv_str) = node.get_property_str(&PropertyKey::B) {
                if mv_str.is_empty() || mv_str == "tt" && board_size <= 19 {
                    let _ = self.engine_mgr.send_slot_command(
                        slot,
                        GtpCommand::Play(libgo_gtp::Color::Black, libgo_gtp::Vertex::Pass),
                    );
                } else if let Ok(core_pt) = CorePoint::from_sgf(mv_str) {
                    let widget_pt = core_to_widget(core_pt);
                    if let Some(vertex) = widget_to_gtp(widget_pt, board_size) {
                        let _ = self.engine_mgr.send_slot_command(
                            slot,
                            GtpCommand::Play(libgo_gtp::Color::Black, vertex),
                        );
                    }
                }
            }

            // 4. White move (W)
            if let Some(mv_str) = node.get_property_str(&PropertyKey::W) {
                if mv_str.is_empty() || mv_str == "tt" && board_size <= 19 {
                    let _ = self.engine_mgr.send_slot_command(
                        slot,
                        GtpCommand::Play(libgo_gtp::Color::White, libgo_gtp::Vertex::Pass),
                    );
                } else if let Ok(core_pt) = CorePoint::from_sgf(mv_str) {
                    let widget_pt = core_to_widget(core_pt);
                    if let Some(vertex) = widget_to_gtp(widget_pt, board_size) {
                        let _ = self.engine_mgr.send_slot_command(
                            slot,
                            GtpCommand::Play(libgo_gtp::Color::White, vertex),
                        );
                    }
                }
            }
        }

        // Send time settings to engine if time control is active
        match self.game.time_control() {
            libgo_core::TimeControl::SuddenDeath { main_time } => {
                let _ = self.engine_mgr.send_slot_command(
                    slot,
                    GtpCommand::TimeSettings {
                        main_time,
                        byo_yomi_time: 0,
                        byo_yomi_stones: 0,
                    },
                );
            }
            libgo_core::TimeControl::Fischer { main_time, .. } => {
                let _ = self.engine_mgr.send_slot_command(
                    slot,
                    GtpCommand::TimeSettings {
                        main_time,
                        byo_yomi_time: 0,
                        byo_yomi_stones: 0,
                    },
                );
            }
            libgo_core::TimeControl::Japanese {
                main_time,
                period_time,
                periods,
            } => {
                let _ = self.engine_mgr.send_slot_command(
                    slot,
                    GtpCommand::TimeSettings {
                        main_time,
                        byo_yomi_time: period_time,
                        byo_yomi_stones: periods,
                    },
                );
            }
            libgo_core::TimeControl::Canadian {
                main_time,
                stones,
                period_time,
            } => {
                let _ = self.engine_mgr.send_slot_command(
                    slot,
                    GtpCommand::TimeSettings {
                        main_time,
                        byo_yomi_time: period_time,
                        byo_yomi_stones: stones,
                    },
                );
            }
            libgo_core::TimeControl::None => {}
        }
    }

    fn forward_node_move_to_engine(&mut self, slot: EngineSlot, node_id: NodeId) {
        let board_size = self.game.board_size();
        if let Some(node) = self.game.tree().get_node(node_id) {
            if let Some(mv_str) = node.get_property_str(&PropertyKey::B) {
                if mv_str.is_empty() || (mv_str == "tt" && board_size <= 19) {
                    let _ = self.engine_mgr.send_slot_command(
                        slot,
                        GtpCommand::Play(libgo_gtp::Color::Black, libgo_gtp::Vertex::Pass),
                    );
                } else if let Ok(core_pt) = CorePoint::from_sgf(mv_str) {
                    let widget_pt = core_to_widget(core_pt);
                    if let Some(vertex) = widget_to_gtp(widget_pt, board_size) {
                        let _ = self.engine_mgr.send_slot_command(
                            slot,
                            GtpCommand::Play(libgo_gtp::Color::Black, vertex),
                        );
                    }
                }
            } else if let Some(mv_str) = node.get_property_str(&PropertyKey::W) {
                if mv_str.is_empty() || (mv_str == "tt" && board_size <= 19) {
                    let _ = self.engine_mgr.send_slot_command(
                        slot,
                        GtpCommand::Play(libgo_gtp::Color::White, libgo_gtp::Vertex::Pass),
                    );
                } else if let Ok(core_pt) = CorePoint::from_sgf(mv_str) {
                    let widget_pt = core_to_widget(core_pt);
                    if let Some(vertex) = widget_to_gtp(widget_pt, board_size) {
                        let _ = self.engine_mgr.send_slot_command(
                            slot,
                            GtpCommand::Play(libgo_gtp::Color::White, vertex),
                        );
                    }
                }
            }
        }
    }

    /// Forwards a move to all running engine slots except the source engine that generated it.
    fn forward_move_to_engines(
        &mut self,
        source_slot: Option<EngineSlot>,
        color: StoneColor,
        vertex: libgo_gtp::Vertex,
    ) {
        let gtp_color = stone_color_to_gtp(color);
        let active_slots = self.engine_mgr.active_slots();
        for slot in active_slots {
            if Some(slot) != source_slot {
                let _ = self
                    .engine_mgr
                    .send_slot_command(slot, GtpCommand::Play(gtp_color, vertex));
            }
        }
    }

    fn trigger_next_bot_move_if_needed(&mut self) -> Task<Message> {
        let turn = self.game.current_turn();
        let player_info = self.game.player_info(turn);

        // Bot gegen Bot spielt nur, solange das Match läuft; gegen einen Menschen antwortet
        // der Bot, sobald seine Engine läuft.
        let bots_may_move = if self.is_bot_vs_bot() {
            self.is_bot_match_running
        } else {
            self.is_bot_match_running || self.engine_mgr.is_any_running()
        };

        if let PlayerController::Engine(_) = player_info.controller
            && bots_may_move
        {
            // Synchronize time_left with GTP bots
            let (b_time, b_ot) = self.game.clock_black().to_sgf_time_left();
            let (w_time, w_ot) = self.game.clock_white().to_sgf_time_left();
            self.engine_mgr.broadcast_command(GtpCommand::TimeLeft {
                color: libgo_gtp::Color::Black,
                time: b_time.max(0.0) as u32,
                stones: b_ot.unwrap_or(0),
            });
            self.engine_mgr.broadcast_command(GtpCommand::TimeLeft {
                color: libgo_gtp::Color::White,
                time: w_time.max(0.0) as u32,
                stones: w_ot.unwrap_or(0),
            });
            return Task::done(Message::TriggerBotMove(turn));
        }
        Task::none()
    }

    fn enter_scoring_phase(&mut self) -> Task<Message> {
        self.play_state.scoring_phase = true;
        self.play_state.dead_stones.clear();
        self.play_state.show_territory = true;
        self.is_bot_match_running = false;
        self.recalculate_score();
        self.request_dead_stone_suggestion();
        self.set_toast("Match finished by consecutive passes: Entering Scoring Phase.".to_string());
        Task::none()
    }

    /// Asks a running engine which stones are dead in the current position, to pre-mark them
    /// for scoring. The engine judges this from its own reading, so stones that live in seki
    /// are not reported.
    fn request_dead_stone_suggestion(&mut self) {
        self.play_state.dead_stone_suggestion = DeadStoneSuggestion::None;

        // Only KataGo-type engines are asked: they list all dead stones on one line. GNU Go
        // answers with one group per line, of which only the first would arrive here.
        // Player engines are idle once the game is over; the analysis engine is the fallback
        // unless a batch analysis has moved it to another position.
        let batch_active = self.analysis_tracker.is_batch_active();
        let slot = [EngineSlot::Black, EngineSlot::White, EngineSlot::General]
            .into_iter()
            .find(|&slot| {
                self.engine_mgr.is_slot_running(slot)
                    && self.engine_mgr.is_katago_slot(slot)
                    && !self.engine_mgr.awaits_move(slot)
                    && !(slot == EngineSlot::General && batch_active)
            });

        if let Some(slot) = slot
            && let Ok(query_id) = self
                .engine_mgr
                .send_slot_query(slot, GtpCommand::FinalStatusList("dead".to_string()))
        {
            self.play_state.dead_stone_suggestion = DeadStoneSuggestion::Pending {
                slot,
                query_id,
                node: self.game.tree().current,
            };
        }
    }

    /// Handles the reply to a command sent with `EngineManager::send_slot_query`;
    /// `reply` is `None` if the engine answered with an error.
    fn handle_query_reply(&mut self, slot: EngineSlot, id: u32, reply: Option<&str>) {
        // An analysis request was acknowledged: its stream starts now
        if reply.is_some() && self.analysis_tracker.stream_started(id) {
            return;
        }

        let DeadStoneSuggestion::Pending {
            slot: asked_slot,
            query_id,
            node,
        } = self.play_state.dead_stone_suggestion
        else {
            return;
        };
        if asked_slot != slot || query_id != id {
            return;
        }
        self.play_state.dead_stone_suggestion = DeadStoneSuggestion::None;

        // The answer only fits the position it was asked for, and marks set by hand in the
        // meantime take precedence.
        let still_wanted = self.play_state.scoring_phase
            && self.game.tree().current == node
            && self.play_state.dead_stones.is_empty();
        if let Some(reply) = reply
            && still_wanted
        {
            let dead: Vec<Point> = gtp_vertex_list_to_widget(reply, self.game.board_size())
                .into_iter()
                .filter(|&pt| self.board_data.stone_at(pt).is_some())
                .collect();
            let engine = self
                .engine_mgr
                .profile_name(slot)
                .unwrap_or("Engine")
                .to_string();
            self.set_toast(if dead.is_empty() {
                format!("{engine} found no dead stones.")
            } else {
                format!(
                    "{engine} pre-marked {} dead stone(s). Click a group to change it.",
                    dead.len()
                )
            });
            self.play_state.dead_stone_suggestion = DeadStoneSuggestion::Applied {
                engine,
                count: dead.len(),
            };
            self.play_state.dead_stones = dead;
            self.recalculate_score();
        }

        // Any command ends a running kata-analyze stream: resume it
        self.trigger_ai_analysis_if_active();
    }

    fn recalculate_score(&mut self) {
        let engine_active_opt = self
            .config
            .active_engine_index
            .and_then(|idx| self.config.engines.get(idx));
        if self.engine_mgr.is_any_running() {
            if let Some(profile) = engine_active_opt {
                self.play_state.scoring_source =
                    crate::views::play::ScoringSource::AiEngine(profile.name.clone());
            } else {
                self.play_state.scoring_source = crate::views::play::ScoringSource::InternalEngine;
            }
        } else {
            self.play_state.scoring_source = crate::views::play::ScoringSource::InternalEngine;
        }

        let score = self.game.score_position(&self.play_state.dead_stones);
        self.play_state.score_result = Some(score);
        self.board_cache.invalidate_stones();
        self.sync_board_presentation();
    }

    fn toggle_dead_stone(&mut self, point: Point) -> Task<Message> {
        if self.board_data.stone_at(point).is_some() {
            let group = self.game.get_connected_group(point);
            let already_dead = self.play_state.dead_stones.contains(&point);
            if already_dead {
                self.play_state.dead_stones.retain(|p| !group.contains(p));
            } else {
                for gp in group {
                    if !self.play_state.dead_stones.contains(&gp) {
                        self.play_state.dead_stones.push(gp);
                    }
                }
            }
            self.recalculate_score();
        }
        Task::none()
    }

    fn sync_board_presentation(&mut self) {
        let mut new_data = self.game.to_board_data();
        new_data.show_coordinates = self.config.appearance.show_coordinates;
        new_data.shapes = self.board_data.shapes.clone();

        if !self.engine_mgr.is_continuous_analyzing() {
            self.board_data.heatmap.clear();
            self.analysis_tracker.clear();
            new_data.heatmap.clear();
        } else {
            new_data.heatmap = self.board_data.heatmap.clone();
        }

        match self.mode {
            AppMode::Play => {
                if self.play_state.scoring_phase {
                    // Mark dead stones with Cross marker
                    for &dead_pt in &self.play_state.dead_stones {
                        new_data.markers.push((dead_pt, Marker::Cross));
                    }
                    if self.play_state.show_territory
                        && let Some(ref score) = self.play_state.score_result
                    {
                        for pt in &score.black_territory_points {
                            new_data
                                .markers
                                .push((*pt, Marker::Territory(StoneColor::Black)));
                        }
                        for pt in &score.white_territory_points {
                            new_data
                                .markers
                                .push((*pt, Marker::Territory(StoneColor::White)));
                        }
                    }
                } else {
                    // Hide scoring territory markers during active gameplay unless ownership heatmap is on
                    new_data
                        .markers
                        .retain(|(_, m)| !matches!(m, Marker::Territory(_)));
                    if self.play_state.show_ownership_heatmap
                        && self.engine_mgr.is_continuous_analyzing()
                        && let Some((analysis, analyzed_color)) =
                            self.analysis_tracker.latest_analysis_with_color()
                    {
                        let territory_markers = AnalysisTracker::extract_ownership_markers(
                            analysis,
                            self.game.board_size(),
                            analyzed_color,
                            |pt| new_data.stone_at(pt).is_some(),
                        );
                        new_data.markers.extend(territory_markers);
                    }
                }
            }
            AppMode::Edit => {
                if self.edit_state.show_territory {
                    if let Some(ref score) = self.edit_state.score_estimation {
                        for pt in &score.black_territory_points {
                            new_data
                                .markers
                                .push((*pt, Marker::Territory(StoneColor::Black)));
                        }
                        for pt in &score.white_territory_points {
                            new_data
                                .markers
                                .push((*pt, Marker::Territory(StoneColor::White)));
                        }
                    }
                } else {
                    new_data
                        .markers
                        .retain(|(_, m)| !matches!(m, Marker::Territory(_)));
                    if self.edit_state.show_ownership_heatmap
                        && self.engine_mgr.is_continuous_analyzing()
                        && let Some((analysis, analyzed_color)) =
                            self.analysis_tracker.latest_analysis_with_color()
                    {
                        let territory_markers = AnalysisTracker::extract_ownership_markers(
                            analysis,
                            self.game.board_size(),
                            analyzed_color,
                            |pt| new_data.stone_at(pt).is_some(),
                        );
                        new_data.markers.extend(territory_markers);
                    }
                }
            }
            AppMode::Config => {}
        }

        self.board_data = new_data;
        self.update_hover_preview();
        self.record_move_evaluation_if_needed();
        self.update_live_evaluation();
        self.edit_state.chart_data = go_chart_widget::ChartData::from_game_tree(self.game.tree());
        self.edit_state.chart_cache.clear();
    }

    fn record_move_evaluation_if_needed(&mut self) {
        if !self.config.system.record_analysis_in_play {
            return;
        }

        let cur_node = self.game.tree().current();
        if cur_node.id == self.game.tree().root {
            return;
        }

        // If continuous AI analysis is active, do not stamp "Internal Engine" fallback;
        // let the external AI engine stamp its own high-precision evaluation asynchronously.
        if self.engine_mgr.is_continuous_analyzing() {
            return;
        }

        // Only evaluate internal score fallback if no evaluation has already been written
        if cur_node.get_property(&PropertyKey::Winrate).is_none()
            && self.config.system.record_internal_score_if_no_ai
        {
            let score = self.game.score_position(&[]);
            let net_lead = score.black_total - score.white_total;
            let est_winrate = (1.0 / (1.0 + (-0.15 * net_lead).exp()) * 100.0).clamp(1.0, 99.0);

            let cur_node_mut = self.game.tree_mut().current_mut();
            cur_node_mut.set_property(
                PropertyKey::Winrate,
                PropertyValue::Single(format!("{est_winrate:.1}")),
            );
            cur_node_mut.set_property(
                PropertyKey::ScoreLead,
                PropertyValue::Single(format!("{net_lead:+.1}")),
            );
            cur_node_mut.set_property(
                PropertyKey::Custom("AI_ENGINE".to_string()),
                PropertyValue::Single("Internal Engine".to_string()),
            );
            self.edit_state.chart_cache.clear();
        }
    }

    fn update_live_evaluation(&mut self) {
        let cur_node = self.game.tree().current();
        let komi = self.game.komi();
        self.play_state.live_komi = komi;

        // 1. Check if evaluation analysis exists on current node
        let ai_winrate = cur_node
            .get_property_str(&PropertyKey::Winrate)
            .and_then(|w| w.parse::<f32>().ok());
        let ai_score_lead = cur_node
            .get_property_str(&PropertyKey::ScoreLead)
            .and_then(|s| s.parse::<f32>().ok());

        if let Some(wr) = ai_winrate {
            let wr_ratio = wr / 100.0;
            self.play_state.live_winrate_black = Some(wr_ratio.clamp(0.0, 1.0));

            if let Some(lead) = ai_score_lead {
                self.play_state.live_net_lead = lead;
                self.play_state.live_raw_diff = lead + komi;
            } else {
                let score = self.game.score_position(&[]);
                self.play_state.live_raw_diff = (score.black_territory + score.black_prisoners)
                    as f32
                    - (score.white_territory + score.white_prisoners) as f32;
                self.play_state.live_net_lead = self.play_state.live_raw_diff - komi;
            }

            let engine_name = cur_node
                .get_property_str(&PropertyKey::Custom("AI_ENGINE".to_string()))
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    self.engine_mgr
                        .active_profile_name()
                        .or_else(|| {
                            self.config
                                .active_engine_index
                                .and_then(|idx| self.config.engines.get(idx))
                                .map(|p| p.name.clone())
                        })
                        .unwrap_or_else(|| "KataGo (Default)".to_string())
                });

            if engine_name == "Internal Engine" {
                self.play_state.is_winrate_estimated = true;
                self.play_state.live_score_source =
                    crate::views::play::ScoringSource::InternalEngine;
            } else {
                self.play_state.is_winrate_estimated = false;
                self.play_state.live_score_source =
                    crate::views::play::ScoringSource::AiEngine(engine_name);
            }
        } else {
            // 2. Fallback to live board position estimation
            let score = self.game.score_position(&[]);
            let raw_diff = (score.black_territory + score.black_prisoners) as f32
                - (score.white_territory + score.white_prisoners) as f32;
            let net_lead = score.black_total - score.white_total;

            self.play_state.live_raw_diff = raw_diff;
            self.play_state.live_net_lead = net_lead;
            // Logistic winrate estimation: W = 1 / (1 + e^(-0.15 * net_lead))
            let est_winrate = 1.0 / (1.0 + (-0.15 * net_lead).exp());
            self.play_state.live_winrate_black = Some(est_winrate.clamp(0.01, 0.99));
            self.play_state.is_winrate_estimated = true;

            if self.engine_mgr.is_continuous_analyzing() {
                let engine_name = self
                    .engine_mgr
                    .active_profile_name()
                    .or_else(|| {
                        self.config
                            .active_engine_index
                            .and_then(|idx| self.config.engines.get(idx))
                            .map(|p| p.name.clone())
                    })
                    .unwrap_or_else(|| "KataGo (Default)".to_string());
                self.play_state.live_score_source =
                    crate::views::play::ScoringSource::AiEngine(engine_name);
            } else {
                self.play_state.live_score_source =
                    crate::views::play::ScoringSource::InternalEngine;
            }
        }
    }

    fn update_hover_preview(&mut self) {
        let show_pv = match self.mode {
            AppMode::Play => self.play_state.show_pv_preview,
            AppMode::Edit => self.edit_state.show_pv_preview,
            AppMode::Config => false,
        };

        // Reset temporary PV markers from previous hover
        self.board_data
            .markers
            .retain(|(_, m)| !matches!(m, Marker::Text(_) | Marker::CustomDot { .. }));

        if let Some(point) = self.hover_point {
            // Check if hovered point is a candidate move with PV sequence
            if show_pv && let Some(analysis) = self.analysis_tracker.latest_analysis() {
                let board_size = self.game.board_size();
                for m in &analysis.moves {
                    if let Some(cand_pt) = gtp_to_widget(&m.move_vertex, board_size)
                        && cand_pt == point
                        && !m.pv.is_empty()
                    {
                        self.board_data.ghost_stone = Some((point, self.game.current_turn()));
                        for (step_idx, pv_vertex) in m.pv.iter().skip(1).take(8).enumerate() {
                            if let Some(pv_pt) = gtp_to_widget(pv_vertex, board_size) {
                                let step_num = (step_idx + 2).to_string();
                                self.board_data
                                    .markers
                                    .push((pv_pt, Marker::Text(step_num)));
                            }
                        }
                        return;
                    }
                }
            }

            match self.mode {
                AppMode::Play => {
                    if self.board_data.stone_at(point).is_none() {
                        self.board_data.ghost_stone = Some((point, self.game.current_turn()));
                    } else {
                        self.board_data.ghost_stone = None;
                    }
                }
                AppMode::Edit => match self.edit_state.active_tool {
                    EditTool::PlayStone => {
                        if self.board_data.stone_at(point).is_none() {
                            self.board_data.ghost_stone = Some((point, self.game.current_turn()));
                        } else {
                            self.board_data.ghost_stone = None;
                        }
                    }
                    EditTool::SetupBlack => {
                        self.board_data.ghost_stone = Some((point, StoneColor::Black));
                    }
                    EditTool::SetupWhite => {
                        self.board_data.ghost_stone = Some((point, StoneColor::White));
                    }
                    _ => {
                        self.board_data.ghost_stone = None;
                    }
                },
                AppMode::Config => {
                    self.board_data.ghost_stone = None;
                }
            }
        } else {
            self.board_data.ghost_stone = None;
        }
    }

    fn trigger_ai_analysis_if_active(&mut self) {
        if self.engine_mgr.is_continuous_analyzing() {
            let slot = if self.engine_mgr.is_slot_running(EngineSlot::General) {
                Some(EngineSlot::General)
            } else if self.engine_mgr.is_slot_running(EngineSlot::White)
                && self.game.current_turn() == StoneColor::Black
            {
                Some(EngineSlot::White)
            } else if self.engine_mgr.is_slot_running(EngineSlot::Black)
                && self.game.current_turn() == StoneColor::White
            {
                Some(EngineSlot::Black)
            } else {
                None
            };

            if let Some(slot) = slot {
                let color = self.game.current_turn();
                let current_node = self.game.tree().current;
                self.send_analysis_request(slot, current_node, color);
            }
        }
    }

    /// Starts a streaming analysis of the position at `node` for `color` on `slot`.
    ///
    /// The packets of the stream name neither the position nor the color. The request is
    /// therefore sent with an id: the engine's acknowledgement of that id tells the tracker
    /// which request the following packets answer.
    fn send_analysis_request(&mut self, slot: EngineSlot, node: NodeId, color: StoneColor) {
        let command = GtpCommand::KataAnalyze {
            color: Some(stone_color_to_gtp(color)),
            interval_centis: Some(20),
            ownership: true,
        };
        if let Ok(query_id) = self.engine_mgr.send_slot_query(slot, command) {
            self.analysis_tracker
                .register_request(query_id, node, color);
        }
    }

    fn handle_ai_analysis(&mut self, info: libgo_gtp::AnalysisInfo) {
        if !self.engine_mgr.is_continuous_analyzing() {
            self.board_data.heatmap.clear();
            self.analysis_tracker.clear();
            return;
        }

        let context = self.analysis_tracker.correlate_response(
            &info,
            self.game.tree().current,
            self.game.current_turn(),
        );

        let board_size = self.game.board_size();

        let show_candidates = match self.mode {
            AppMode::Play => self.play_state.show_candidate_moves,
            AppMode::Edit => self.edit_state.show_candidate_moves,
            AppMode::Config => false,
        };

        self.board_data.heatmap = if show_candidates {
            AnalysisTracker::extract_candidate_heatmap(&info, board_size)
        } else {
            Vec::new()
        };

        let show_ownership = match self.mode {
            AppMode::Play => self.play_state.show_ownership_heatmap,
            AppMode::Edit => self.edit_state.show_ownership_heatmap,
            AppMode::Config => false,
        };

        if show_ownership {
            self.board_data
                .markers
                .retain(|(_, m)| !matches!(m, Marker::Territory(_)));
            let territory_markers = AnalysisTracker::extract_ownership_markers(
                &info,
                board_size,
                context.analyzed_color,
                |pt| self.board_data.stone_at(pt).is_some(),
            );
            self.board_data.markers.extend(territory_markers);
        }

        let engine_name = self
            .engine_mgr
            .active_profile_name()
            .or_else(|| {
                self.config
                    .active_engine_index
                    .and_then(|idx| self.config.engines.get(idx))
                    .map(|p| p.name.clone())
            })
            .unwrap_or_else(|| "KataGo (Default)".to_string());

        if self.analysis_tracker.is_batch_active() {
            let prev_node_id = self
                .analysis_tracker
                .current_batch_task()
                .map(|t| t.node_id);
            let (is_finished, progress) = self.analysis_tracker.process_batch_response(
                self.game.tree_mut(),
                &info,
                &engine_name,
            );
            self.edit_state.chart_data =
                go_chart_widget::ChartData::from_active_branch(self.game.tree());
            self.edit_state.chart_cache.clear();
            self.update_live_evaluation();

            if is_finished {
                if let Some(next_task) = self.analysis_tracker.next_batch_task() {
                    let is_direct_child = prev_node_id.is_some_and(|prev_id| {
                        self.game
                            .tree()
                            .get_node(next_task.node_id)
                            .and_then(|n| n.parent)
                            == Some(prev_id)
                    });

                    if is_direct_child {
                        self.forward_node_move_to_engine(EngineSlot::General, next_task.node_id);
                    } else {
                        self.sync_engine_slot_to_node(EngineSlot::General, next_task.node_id);
                    }

                    self.send_analysis_request(
                        EngineSlot::General,
                        next_task.node_id,
                        next_task.color_to_analyze,
                    );
                } else {
                    self.set_toast(format!(
                        "Batch Analysis complete! ({} nodes evaluated)",
                        progress.total_steps
                    ));
                }
            }
            return;
        }

        if self.analysis_tracker.apply_to_node(
            self.game.tree_mut(),
            context.node_id,
            &info,
            context.analyzed_color,
            &engine_name,
        ) {
            self.edit_state.chart_data =
                go_chart_widget::ChartData::from_active_branch(self.game.tree());
            self.edit_state.chart_cache.clear();
            self.update_live_evaluation();
        }
    }

    fn set_toast(&mut self, msg: String) {
        self.toast_message = Some(msg);
    }
}

fn stone_color_to_gtp(color: StoneColor) -> libgo_gtp::Color {
    match color {
        StoneColor::Black => libgo_gtp::Color::Black,
        StoneColor::White => libgo_gtp::Color::White,
    }
}

/// Resolves a persisted player assignment; an index without a matching engine profile
/// falls back to a human player.
fn controller_from_config(engine_index: Option<usize>, config: &AppConfig) -> PlayerController {
    match engine_index {
        Some(idx) if idx < config.engines.len() => PlayerController::Engine(idx),
        _ => PlayerController::Human,
    }
}

fn controller_to_config(controller: &PlayerController) -> Option<usize> {
    match controller {
        PlayerController::Human => None,
        PlayerController::Engine(idx) => Some(*idx),
    }
}

fn handicap_star_points(board_size: u8, handicap: u8) -> Vec<Point> {
    if board_size < 9 || handicap < 2 {
        return Vec::new();
    }
    let edge = if board_size >= 13 { 3 } else { 2 };
    let max = board_size - 1 - edge;
    let mid = board_size / 2;

    // Standard-Reihenfolge der Hoshi-Punkte (0-basiert)
    let tr = Point { x: max, y: edge }; // oben rechts
    let bl = Point { x: edge, y: max }; // unten links
    let br = Point { x: max, y: max }; // unten rechts
    let tl = Point { x: edge, y: edge }; // oben links
    let center = Point { x: mid, y: mid };
    let ml = Point { x: edge, y: mid };
    let mr = Point { x: max, y: mid };
    let tm = Point { x: mid, y: edge };
    let bm = Point { x: mid, y: max };

    match handicap {
        2 => vec![tr, bl],
        3 => vec![tr, bl, br],
        4 => vec![tr, bl, br, tl],
        5 => vec![tr, bl, br, tl, center],
        6 => vec![tr, bl, br, tl, ml, mr],
        7 => vec![tr, bl, br, tl, ml, mr, center],
        8 => vec![tr, bl, br, tl, ml, mr, tm, bm],
        9 => vec![tr, bl, br, tl, ml, mr, tm, bm, center],
        _ => Vec::new(),
    }
}
