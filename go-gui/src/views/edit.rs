use go_board_widget::{
    BoardCache, BoardData, BoardTheme, BoardWidget, StoneColor, StoneRenderStyle,
};
use go_chart_widget::{ChartCache, ChartData, ChartMode, ChartTheme, ChartWidget};
use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Element, Length};
use libgo_core::tree::{GameTree, PropertyKey};

use crate::config::AppConfig;
use crate::engine::{EngineManager, EngineSlot};
use crate::game::{ActiveGame, PlayerController, ScoreSummary};
use crate::messages::{EditRightTab, EditTool, Message};
use crate::styles::{
    ACCENT_BLUE, ACCENT_GOLD, ACCENT_GREEN, TEXT_MUTED, TEXT_PRIMARY, card_container,
    primary_button, secondary_button, surface_container, tool_button,
};
use crate::views::play::{ScoringSource, format_black_lead};
use crate::views::tree_widget::{TreeWidgetState, view_tree_widget};

/// State specific to the Edit mode view.
#[derive(Debug)]
pub struct EditState {
    pub active_tab: EditRightTab,
    pub active_tool: EditTool,
    pub next_letter: char,
    pub next_number: u32,
    pub comment_input: String,
    pub tree_state: TreeWidgetState,
    pub board_size: u8,
    pub komi: f32,
    pub handicap: u32,
    pub ruleset: String,
    pub player_black_name: String,
    pub player_black_rank: String,
    pub player_black_controller: PlayerController,
    pub player_white_name: String,
    pub player_white_rank: String,
    pub player_white_controller: PlayerController,
    pub score_estimation: Option<ScoreSummary>,
    pub show_territory: bool,
    pub scoring_source: ScoringSource,
    // Time Control fields (TM / OT)
    pub time_control_mode: String,
    pub main_time_minutes: u32,
    pub fischer_increment_seconds: u32,
    pub byoyomi_periods: u32,
    pub byoyomi_period_seconds: u32,
    pub canadian_stones: u32,
    pub canadian_period_seconds: u32,
    // Evaluation Chart in footer
    pub chart_data: ChartData,
    pub chart_cache: ChartCache,
    pub chart_mode: ChartMode,
    pub chart_hovered_move: Option<usize>,
    pub show_chart: bool,
    // Engine Console & Analysis Overlays
    pub console_target_slot: Option<EngineSlot>,
    pub gtp_input: String,
    pub show_candidate_moves: bool,
    pub show_pv_preview: bool,
    pub show_ownership_heatmap: bool,
}

impl Default for EditState {
    fn default() -> Self {
        Self {
            active_tab: EditRightTab::GameTree,
            active_tool: EditTool::PlayStone,
            next_letter: 'A',
            next_number: 1,
            comment_input: String::new(),
            tree_state: TreeWidgetState::default(),
            board_size: 19,
            komi: 6.5,
            handicap: 0,
            ruleset: "Japanese".to_string(),
            player_black_name: "Black".to_string(),
            player_black_rank: String::new(),
            player_black_controller: PlayerController::Human,
            player_white_name: "White".to_string(),
            player_white_rank: String::new(),
            player_white_controller: PlayerController::Human,
            score_estimation: None,
            show_territory: true,
            scoring_source: ScoringSource::InternalEngine,
            time_control_mode: "none".to_string(),
            main_time_minutes: 20,
            fischer_increment_seconds: 5,
            byoyomi_periods: 3,
            byoyomi_period_seconds: 30,
            canadian_stones: 25,
            canadian_period_seconds: 600,
            chart_data: ChartData::empty(),
            chart_cache: ChartCache::new(),
            chart_mode: ChartMode::Winrate,
            chart_hovered_move: None,
            show_chart: true,
            console_target_slot: None,
            gtp_input: String::new(),
            show_candidate_moves: true,
            show_pv_preview: true,
            show_ownership_heatmap: false,
        }
    }
}

impl EditState {
    /// Synchronize form fields with active game metadata when entering EDIT mode.
    pub fn sync_with_game(&mut self, game: &ActiveGame) {
        self.board_size = game.board_size() as u8;
        self.komi = game.komi();
        self.handicap = game.handicap();
        self.ruleset = game.ruleset_name();

        self.player_black_name = game.player_black.name.clone();
        self.player_black_rank = game.player_black.rank.clone();
        self.player_black_controller = game.player_black.controller.clone();

        self.player_white_name = game.player_white.name.clone();
        self.player_white_rank = game.player_white.rank.clone();
        self.player_white_controller = game.player_white.controller.clone();
        self.comment_input = game.current_comment();

        match game.time_control() {
            libgo_core::TimeControl::None => {
                self.time_control_mode = "none".to_string();
            }
            libgo_core::TimeControl::SuddenDeath { main_time } => {
                self.time_control_mode = "sudden_death".to_string();
                self.main_time_minutes = (main_time / 60).max(1);
            }
            libgo_core::TimeControl::Fischer {
                main_time,
                increment,
            } => {
                self.time_control_mode = "fischer".to_string();
                self.main_time_minutes = (main_time / 60).max(1);
                self.fischer_increment_seconds = increment;
            }
            libgo_core::TimeControl::Japanese {
                main_time,
                periods,
                period_time,
            } => {
                self.time_control_mode = "japanese".to_string();
                self.main_time_minutes = (main_time / 60).max(1);
                self.byoyomi_periods = periods;
                self.byoyomi_period_seconds = period_time;
            }
            libgo_core::TimeControl::Canadian {
                main_time,
                stones,
                period_time,
            } => {
                self.time_control_mode = "canadian".to_string();
                self.main_time_minutes = (main_time / 60).max(1);
                self.canadian_stones = stones;
                self.canadian_period_seconds = period_time;
            }
        }

        self.chart_data = ChartData::from_game_tree(game.tree());
        self.chart_cache.clear();
    }

    /// Converts current EditState time fields into a libgo_core TimeControl instance.
    pub fn to_time_control(&self) -> libgo_core::TimeControl {
        let main_secs = self.main_time_minutes.max(1) * 60;
        match self.time_control_mode.as_str() {
            "sudden_death" => libgo_core::TimeControl::SuddenDeath {
                main_time: main_secs,
            },
            "fischer" => libgo_core::TimeControl::Fischer {
                main_time: main_secs,
                increment: self.fischer_increment_seconds.max(1),
            },
            "japanese" => libgo_core::TimeControl::Japanese {
                main_time: main_secs,
                periods: self.byoyomi_periods.max(1),
                period_time: self.byoyomi_period_seconds.max(1),
            },
            "canadian" => libgo_core::TimeControl::Canadian {
                main_time: main_secs,
                stones: self.canadian_stones.max(1),
                period_time: self.canadian_period_seconds.max(1),
            },
            _ => libgo_core::TimeControl::None,
        }
    }
}

/// Helper function to detect if the game tree contains evaluation data.
#[allow(dead_code)]
pub fn has_tree_evaluation_data(tree: &GameTree) -> bool {
    tree.nodes.iter().any(|n| {
        n.get_property(&PropertyKey::Winrate).is_some()
            || n.get_property(&PropertyKey::ScoreLead).is_some()
    })
}

/// Renders the complete EDIT mode screen layout.
pub fn view_edit<'a>(
    game: &'a ActiveGame,
    board_data: &'a BoardData,
    board_cache: &'a BoardCache,
    board_theme: BoardTheme,
    stone_style: StoneRenderStyle,
    _engine_mgr: &'a EngineManager,
    config: &'a AppConfig,
    state: &'a EditState,
) -> Element<'a, Message> {
    // 1. Left Toolbar (Edit tools, markers, eraser, Score button, AI gauge)
    let left_toolbar = view_left_toolbar(game, state);

    // 2. Board Widget Canvas
    let board_element = BoardWidget::new(board_data)
        .cache(board_cache)
        .theme(board_theme)
        .stone_style(stone_style)
        .on_event(Message::Board)
        .view();

    let board_container = container(board_element)
        .width(Length::Fill)
        .height(Length::FillPortion(1));

    // 3. Bottom Panel (Evaluation Chart + Node Info / SGF Comment editor)
    let bottom_bar = view_bottom_panel(game, state, _engine_mgr);

    let board_and_bottom = column![board_container, space().height(4.0), bottom_bar,]
        .spacing(4)
        .width(Length::Fill)
        .height(Length::Fill);

    // 4. Right Sidebar: Tabs for [Game Tree], [Game Info & Rules], and [Engine Console]
    let tree_tab_btn = button(text("Game Tree").size(12))
        .padding([5, 6])
        .style(secondary_button(state.active_tab == EditRightTab::GameTree))
        .on_press(Message::SetEditRightTab(EditRightTab::GameTree));

    let info_tab_btn = button(text("Info & Rules").size(12))
        .padding([5, 6])
        .style(secondary_button(state.active_tab == EditRightTab::GameInfo))
        .on_press(Message::SetEditRightTab(EditRightTab::GameInfo));

    let console_tab_btn = button(text("Engine Console").size(12))
        .padding([5, 6])
        .style(secondary_button(
            state.active_tab == EditRightTab::EngineConsole,
        ))
        .on_press(Message::SetEditRightTab(EditRightTab::EngineConsole));

    let tab_header = row![tree_tab_btn, info_tab_btn, console_tab_btn].spacing(4);

    let tab_content: Element<'a, Message> = match state.active_tab {
        EditRightTab::GameTree => view_tree_widget(game.tree(), &state.tree_state),
        EditRightTab::GameInfo => view_game_info_tab(config, state, _engine_mgr),
        EditRightTab::EngineConsole => crate::views::console::view_engine_console(
            _engine_mgr,
            state.console_target_slot,
            &state.gtp_input,
            game,
            config,
        ),
    };

    let right_panel = container(
        column![tab_header, space().height(6.0), tab_content,]
            .spacing(4)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding(10)
    .width(Length::Fixed(320.0))
    .height(Length::Fill)
    .style(card_container);

    // Main Edit Layout
    let top_row = row![left_toolbar, board_and_bottom, right_panel,]
        .spacing(4)
        .width(Length::Fill)
        .height(Length::Fill);

    column![top_row,]
        .spacing(4)
        .padding(4)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_left_toolbar<'a>(game: &'a ActiveGame, state: &'a EditState) -> Element<'a, Message> {
    let make_btn = |tool: EditTool, label: &'static str| {
        let is_selected = state.active_tool == tool;
        button(text(label).size(11))
            .padding([5, 8])
            .width(Length::Fill)
            .style(tool_button(is_selected))
            .on_press(Message::SetEditTool(tool))
    };

    let tools_col = column![
        text("Edit Tools").size(11).style(|_| text::Style {
            color: Some(TEXT_MUTED)
        }),
        make_btn(EditTool::PlayStone, "Play"),
        make_btn(EditTool::SetupBlack, "● Black"),
        make_btn(EditTool::SetupWhite, "○ White"),
        space().height(2.0),
        text("Markers").size(11).style(|_| text::Style {
            color: Some(TEXT_MUTED)
        }),
        make_btn(EditTool::Triangle, "▲ Tri"),
        make_btn(EditTool::Circle, "● Circ"),
        make_btn(EditTool::Square, "■ Sqr"),
        make_btn(EditTool::Cross, "✖ Cross"),
        make_btn(EditTool::LetterLabel, "🔤 Letter"),
        make_btn(EditTool::NumberLabel, "🔢 Num"),
        space().height(2.0),
        make_btn(EditTool::Eraser, "🧹 Clear"),
        space().height(4.0),
        button(text("📊 Score").size(11))
            .padding([5, 6])
            .width(Length::Fill)
            .style(primary_button)
            .on_press(Message::EstimateScore),
        button(
            text(if state.show_territory {
                "👁 Terr: ON"
            } else {
                "👁 Terr: OFF"
            })
            .size(10)
        )
        .padding([4, 6])
        .width(Length::Fill)
        .style(secondary_button(state.show_territory))
        .on_press(Message::ToggleTerritoryDisplay),
        button(
            text(if state.show_chart {
                "📈 Graph: ON"
            } else {
                "📈 Graph: OFF"
            })
            .size(10)
        )
        .padding([4, 6])
        .width(Length::Fill)
        .style(secondary_button(state.show_chart))
        .on_press(Message::ToggleShowChart),
    ]
    .spacing(3)
    .width(Length::Fixed(76.0));

    // Winrate Gauge for current node
    let cur_node = game.tree().current();
    let winrate_str = cur_node
        .get_property_str(&PropertyKey::Winrate)
        .map(|w| format!("{w}%"))
        .unwrap_or_else(|| "--%".to_string());
    let score_str = cur_node
        .get_property_str(&PropertyKey::ScoreLead)
        .and_then(|s| s.parse::<f32>().ok())
        .map(format_black_lead)
        .unwrap_or_else(|| "--".to_string());

    let engine_source = cur_node
        .get_property_str(&PropertyKey::Custom("AI_ENGINE".to_string()))
        .unwrap_or("AI / Evaluator");

    let ai_gauge = container(
        column![
            text("● Black wins").size(10).style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
            text(winrate_str).size(13).style(|_| text::Style {
                color: Some(ACCENT_GREEN)
            }),
            text(format!("Lead: {score_str}"))
                .size(10)
                .style(|_| text::Style {
                    color: Some(ACCENT_BLUE)
                }),
            text(engine_source).size(9).style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
        ]
        .spacing(2)
        .align_x(Alignment::Center),
    )
    .padding(4)
    .width(Length::Fill)
    .style(surface_container);

    let content = column![tools_col, space().height(Length::Fill), ai_gauge,]
        .spacing(4)
        .padding(4)
        .width(Length::Fixed(84.0))
        .height(Length::Fill);

    container(content).style(card_container).into()
}

fn view_game_info_tab<'a>(
    config: &'a AppConfig,
    state: &'a EditState,
    engine_mgr: &'a EngineManager,
) -> Element<'a, Message> {
    let analysis_card = crate::views::console::view_analysis_capabilities_card(
        engine_mgr,
        state.show_candidate_moves,
        state.show_pv_preview,
        state.show_ownership_heatmap,
        state.show_chart,
    );
    // 1. SGF Game Rules Card
    let sz_9_btn = button(text("9x9").size(11))
        .padding([4, 8])
        .style(secondary_button(state.board_size == 9))
        .on_press(Message::EditBoardSize(9));
    let sz_13_btn = button(text("13x13").size(11))
        .padding([4, 8])
        .style(secondary_button(state.board_size == 13))
        .on_press(Message::EditBoardSize(13));
    let sz_19_btn = button(text("19x19").size(11))
        .padding([4, 8])
        .style(secondary_button(state.board_size == 19))
        .on_press(Message::EditBoardSize(19));

    let board_size_row = row![sz_9_btn, sz_13_btn, sz_19_btn].spacing(4);

    let is_jp = state.ruleset.eq_ignore_ascii_case("japanese")
        || state.ruleset.eq_ignore_ascii_case("jp")
        || state.ruleset.is_empty();
    let is_cn = state.ruleset.eq_ignore_ascii_case("chinese")
        || state.ruleset.eq_ignore_ascii_case("cn")
        || state.ruleset.eq_ignore_ascii_case("zh");
    let is_aga = state.ruleset.eq_ignore_ascii_case("aga");
    let is_tt = state.ruleset.eq_ignore_ascii_case("tromp-taylor")
        || state.ruleset.eq_ignore_ascii_case("tromptaylor")
        || state.ruleset.eq_ignore_ascii_case("tom");

    let rule_jp_btn = button(text("Japanese").size(11))
        .padding([4, 6])
        .style(secondary_button(is_jp))
        .on_press(Message::EditRuleset("Japanese".to_string()));

    let rule_cn_btn = button(text("Chinese").size(11))
        .padding([4, 6])
        .style(secondary_button(is_cn))
        .on_press(Message::EditRuleset("Chinese".to_string()));

    let rule_aga_btn = button(text("AGA").size(11))
        .padding([4, 6])
        .style(secondary_button(is_aga))
        .on_press(Message::EditRuleset("AGA".to_string()));

    let rule_tt_btn = button(text("Tromp-T.").size(11))
        .padding([4, 6])
        .style(secondary_button(is_tt))
        .on_press(Message::EditRuleset("Tromp-Taylor".to_string()));

    let ruleset_row = row![rule_jp_btn, rule_cn_btn, rule_aga_btn, rule_tt_btn].spacing(4);

    let rules_card = container(
        column![
            text("Game Rules & Board Size")
                .size(12)
                .style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),
            text("Board Size:").size(10).style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
            board_size_row,
            space().height(2.0),
            text("Ruleset (Scoring & Ko):")
                .size(10)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
            ruleset_row,
            space().height(2.0),
            row![
                text("Komi:").size(11).style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
                text_input("Komi...", &format!("{:.1}", state.komi))
                    .on_input(|s| {
                        if let Ok(v) = s.parse::<f32>() {
                            Message::EditKomi(v)
                        } else {
                            Message::EditKomi(state.komi)
                        }
                    })
                    .size(11)
                    .padding([2, 6])
                    .width(Length::Fixed(60.0)),
                space().width(8.0),
                text("Handicap:").size(11).style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
                text_input("Handicap...", &format!("{}", state.handicap))
                    .on_input(|s| {
                        if let Ok(v) = s.parse::<u32>() {
                            Message::EditHandicap(v)
                        } else {
                            Message::EditHandicap(state.handicap)
                        }
                    })
                    .size(11)
                    .padding([2, 6])
                    .width(Length::Fixed(50.0)),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        ]
        .spacing(4)
        .padding(8),
    )
    .style(surface_container);

    // 2. Territory / Score Estimation Summary Card
    let score_card = if let Some(ref score) = state.score_estimation {
        let winner_str = match score.winner {
            Some(StoneColor::Black) => format!("● Black +{:.1}", score.margin),
            Some(StoneColor::White) => format!("○ White +{:.1}", score.margin),
            None => "Draw / Jigo".to_string(),
        };

        let save_score_btn = button(text("✓ Record Score in Game").size(11))
            .padding([4, 8])
            .width(Length::Fill)
            .style(primary_button)
            .on_press(Message::AcceptGameScore);

        container(
            column![
                row![
                    text("Territory Estimation")
                        .size(12)
                        .style(|_| text::Style {
                            color: Some(TEXT_PRIMARY)
                        }),
                    space().width(Length::Fill),
                    container(text(state.scoring_source.label()).size(10).style(|_| {
                        text::Style {
                            color: Some(ACCENT_BLUE),
                        }
                    }),)
                    .padding([1, 4])
                    .style(surface_container),
                ]
                .align_y(Alignment::Center),
                text(winner_str).size(13).style(|_| text::Style {
                    color: Some(ACCENT_GOLD)
                }),
                text(format!(
                    "● Black: {:.1} pts (Terr: {}, Caps: {})",
                    score.black_total, score.black_territory, score.black_prisoners
                ))
                .size(11)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
                text(format!(
                    "○ White: {:.1} pts (Terr: {}, Caps: {}, Komi: {:.1})",
                    score.white_total, score.white_territory, score.white_prisoners, score.komi
                ))
                .size(11)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
                space().height(4.0),
                save_score_btn,
            ]
            .spacing(2)
            .padding(8),
        )
        .style(surface_container)
    } else {
        container(
            column![
                text("Score Estimation").size(12).style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),
                text("Click [📊 Score] on the toolbar to evaluate territory.")
                    .size(11)
                    .style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
            ]
            .spacing(2)
            .padding(8),
        )
        .style(surface_container)
    };

    // 3. Black Player Card
    let b_human_btn = button(text("Human").size(11))
        .padding([3, 6])
        .style(secondary_button(matches!(
            state.player_black_controller,
            PlayerController::Human
        )))
        .on_press(Message::EditPlayerController(
            StoneColor::Black,
            PlayerController::Human,
        ));

    let mut b_controllers = row![b_human_btn].spacing(4);
    for (idx, profile) in config.engines.iter().enumerate() {
        let is_sel = match state.player_black_controller {
            PlayerController::Engine(i) => i == idx,
            _ => false,
        };
        let btn = button(text(&profile.name).size(11))
            .padding([3, 6])
            .style(secondary_button(is_sel))
            .on_press(Message::EditPlayerController(
                StoneColor::Black,
                PlayerController::Engine(idx),
            ));
        b_controllers = b_controllers.push(btn);
    }

    let black_card = container(
        column![
            text("● Black Player Info (PB / BR)")
                .size(12)
                .style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),
            row![
                text_input("Player Name...", &state.player_black_name)
                    .on_input(|s| Message::EditPlayerName(StoneColor::Black, s))
                    .size(11)
                    .padding([4, 6])
                    .width(Length::FillPortion(2)),
                text_input("Rank (e.g. 5d)...", &state.player_black_rank)
                    .on_input(|s| Message::EditPlayerRank(StoneColor::Black, s))
                    .size(11)
                    .padding([4, 6])
                    .width(Length::FillPortion(1)),
            ]
            .spacing(4),
            text("Controller:").size(10).style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
            b_controllers,
        ]
        .spacing(4)
        .padding(8),
    )
    .style(surface_container);

    // 4. White Player Card
    let w_human_btn = button(text("Human").size(11))
        .padding([3, 6])
        .style(secondary_button(matches!(
            state.player_white_controller,
            PlayerController::Human
        )))
        .on_press(Message::EditPlayerController(
            StoneColor::White,
            PlayerController::Human,
        ));

    let mut w_controllers = row![w_human_btn].spacing(4);
    for (idx, profile) in config.engines.iter().enumerate() {
        let is_sel = match state.player_white_controller {
            PlayerController::Engine(i) => i == idx,
            _ => false,
        };
        let btn = button(text(&profile.name).size(11))
            .padding([3, 6])
            .style(secondary_button(is_sel))
            .on_press(Message::EditPlayerController(
                StoneColor::White,
                PlayerController::Engine(idx),
            ));
        w_controllers = w_controllers.push(btn);
    }

    let white_card = container(
        column![
            text("○ White Player Info (PW / WR)")
                .size(12)
                .style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),
            row![
                text_input("Player Name...", &state.player_white_name)
                    .on_input(|s| Message::EditPlayerName(StoneColor::White, s))
                    .size(11)
                    .padding([4, 6])
                    .width(Length::FillPortion(2)),
                text_input("Rank (e.g. 9d)...", &state.player_white_rank)
                    .on_input(|s| Message::EditPlayerRank(StoneColor::White, s))
                    .size(11)
                    .padding([4, 6])
                    .width(Length::FillPortion(1)),
            ]
            .spacing(4),
            text("Controller:").size(10).style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
            w_controllers,
        ]
        .spacing(4)
        .padding(8),
    )
    .style(surface_container);

    // 2. Time Control Card (TM / OT)
    let tc_mode = state.time_control_mode.as_str();
    let make_tc_btn = |m: &'static str, label: &'static str| {
        let is_sel = tc_mode == m;
        button(text(label).size(10))
            .padding([3, 6])
            .style(secondary_button(is_sel))
            .on_press(Message::EditTimeControlMode(m.to_string()))
    };

    let tc_modes_row = row![
        make_tc_btn("none", "None"),
        make_tc_btn("sudden_death", "Sudden"),
        make_tc_btn("fischer", "Fischer"),
        make_tc_btn("japanese", "Byo-Yomi"),
        make_tc_btn("canadian", "Canadian"),
    ]
    .spacing(4);

    let mut tc_details = column![].spacing(4);

    if tc_mode != "none" {
        let main_mins = state.main_time_minutes;
        tc_details = tc_details.push(
            row![
                text("Main Time (m):").size(11).style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
                text_input("Mins", &main_mins.to_string())
                    .on_input(move |s| {
                        if let Ok(v) = s.parse::<u32>() {
                            Message::EditMainTimeMinutes(v)
                        } else {
                            Message::EditMainTimeMinutes(main_mins)
                        }
                    })
                    .size(11)
                    .padding([2, 6])
                    .width(Length::Fixed(60.0)),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
    }

    match tc_mode {
        "fischer" => {
            let inc = state.fischer_increment_seconds;
            tc_details = tc_details.push(
                row![
                    text("Increment (s):").size(11).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    text_input("Sec", &inc.to_string())
                        .on_input(move |s| {
                            if let Ok(v) = s.parse::<u32>() {
                                Message::EditFischerIncrement(v)
                            } else {
                                Message::EditFischerIncrement(inc)
                            }
                        })
                        .size(11)
                        .padding([2, 6])
                        .width(Length::Fixed(60.0)),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
        }
        "japanese" => {
            let p = state.byoyomi_periods;
            let s = state.byoyomi_period_seconds;
            tc_details = tc_details.push(
                row![
                    text("Periods:").size(11).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    text_input("Periods", &p.to_string())
                        .on_input(move |v_str| {
                            if let Ok(v) = v_str.parse::<u32>() {
                                Message::EditByoyomiPeriods(v)
                            } else {
                                Message::EditByoyomiPeriods(p)
                            }
                        })
                        .size(11)
                        .padding([2, 6])
                        .width(Length::Fixed(45.0)),
                    text("Sec / Period:").size(11).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    text_input("Sec", &s.to_string())
                        .on_input(move |v_str| {
                            if let Ok(v) = v_str.parse::<u32>() {
                                Message::EditByoyomiPeriodSeconds(v)
                            } else {
                                Message::EditByoyomiPeriodSeconds(s)
                            }
                        })
                        .size(11)
                        .padding([2, 6])
                        .width(Length::Fixed(45.0)),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
        }
        "canadian" => {
            let st = state.canadian_stones;
            let s = state.canadian_period_seconds;
            tc_details = tc_details.push(
                row![
                    text("Stones:").size(11).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    text_input("Stones", &st.to_string())
                        .on_input(move |v_str| {
                            if let Ok(v) = v_str.parse::<u32>() {
                                Message::EditCanadianStones(v)
                            } else {
                                Message::EditCanadianStones(st)
                            }
                        })
                        .size(11)
                        .padding([2, 6])
                        .width(Length::Fixed(45.0)),
                    text("Period (s):").size(11).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    text_input("Sec", &s.to_string())
                        .on_input(move |v_str| {
                            if let Ok(v) = v_str.parse::<u32>() {
                                Message::EditCanadianPeriodSeconds(v)
                            } else {
                                Message::EditCanadianPeriodSeconds(s)
                            }
                        })
                        .size(11)
                        .padding([2, 6])
                        .width(Length::Fixed(55.0)),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
        }
        _ => {}
    }

    let time_control_card = container(
        column![
            row![
                text("⏱ Time Control (TM / OT)")
                    .size(12)
                    .style(|_| text::Style {
                        color: Some(TEXT_PRIMARY)
                    }),
                space().width(Length::Fill),
                text(state.to_time_control().label())
                    .size(10)
                    .style(|_| text::Style {
                        color: Some(ACCENT_GOLD)
                    }),
            ]
            .align_y(Alignment::Center),
            tc_modes_row,
            tc_details,
        ]
        .spacing(4)
        .padding(8),
    )
    .style(surface_container);

    // Apply button
    let apply_btn = button(text("Apply to Game & SGF").size(12))
        .padding([6, 12])
        .width(Length::Fill)
        .style(primary_button)
        .on_press(Message::ApplyGameInfo);

    let panel_content = column![
        rules_card,
        space().height(4.0),
        time_control_card,
        space().height(4.0),
        analysis_card,
        space().height(4.0),
        score_card,
        space().height(4.0),
        black_card,
        space().height(4.0),
        white_card,
        space().height(6.0),
        apply_btn,
    ]
    .spacing(4)
    .width(Length::Fill);

    scrollable(panel_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_evaluation_chart<'a>(
    game: &'a ActiveGame,
    state: &'a EditState,
    engine_mgr: &'a EngineManager,
) -> Element<'a, Message> {
    // Find move number corresponding to the current active node
    let current_id = game.tree().current;
    let current_move = state
        .chart_data
        .points
        .iter()
        .find(|p| p.node_id == Some(current_id.0))
        .map(|p| p.move_number)
        .unwrap_or_else(|| {
            let mut move_num = 0;
            let mut curr = Some(game.tree().root);
            while let Some(nid) = curr {
                if nid == current_id {
                    break;
                }
                let node = game.tree().get_node(nid);
                if let Some(n) = node {
                    if n.get_property(&PropertyKey::B).is_some()
                        || n.get_property(&PropertyKey::W).is_some()
                    {
                        move_num += 1;
                    }
                    curr = n.first_child;
                } else {
                    break;
                }
            }
            move_num
        });

    // Detect engine source from active running AI engine or current node properties
    let cur_node = game.tree().current();
    let engine_source = if engine_mgr.is_continuous_analyzing() {
        engine_mgr
            .active_profile_name()
            .unwrap_or_else(|| "KataGo (Default)".to_string())
    } else {
        cur_node
            .get_property_str(&PropertyKey::Custom("AI_ENGINE".to_string()))
            .or_else(|| {
                game.tree()
                    .nodes
                    .iter()
                    .find_map(|n| n.get_property_str(&PropertyKey::Custom("AI_ENGINE".to_string())))
            })
            .unwrap_or("Internal Engine")
            .to_string()
    };

    let source_badge =
        container(
            text(format!("⚡ {engine_source}"))
                .size(10)
                .style(|_| text::Style {
                    color: Some(ACCENT_BLUE),
                }),
        )
        .padding([2, 6])
        .style(surface_container);

    let winrate_btn = button(text("Winrate %").size(11))
        .padding([2, 8])
        .style(secondary_button(state.chart_mode == ChartMode::Winrate))
        .on_press(Message::SetChartMode(ChartMode::Winrate));

    let score_btn = button(text("Score Lead").size(11))
        .padding([2, 8])
        .style(secondary_button(state.chart_mode == ChartMode::ScoreLead))
        .on_press(Message::SetChartMode(ChartMode::ScoreLead));

    let toggle_chart_btn = button(
        text(if state.show_chart {
            "▲ Hide"
        } else {
            "▼ Show"
        })
        .size(11),
    )
    .padding([2, 6])
    .style(secondary_button(false))
    .on_press(Message::ToggleShowChart);

    let hover_text = if let Some(m_num) = state.chart_hovered_move {
        if let Some(pt) = state.chart_data.find_by_move(m_num) {
            format!(
                "Move {}: Black wins {:.1}% · Lead {}",
                m_num,
                pt.winrate_percentage(),
                format_black_lead(pt.score_lead)
            )
        } else {
            format!("Move {m_num}")
        }
    } else {
        "".to_string()
    };

    let analyze_game_btn = button(text("⚡ Analyze Game").size(11))
        .padding([2, 8])
        .style(secondary_button(false))
        .on_press(Message::StartBatchAnalysis(100));

    let header_row = row![
        text("📊 Evaluation Graph").size(12).style(|_| text::Style {
            color: Some(ACCENT_GOLD)
        }),
        source_badge,
        winrate_btn,
        score_btn,
        analyze_game_btn,
        space().width(Length::Fill),
        text(hover_text).size(11).style(|_| text::Style {
            color: Some(TEXT_PRIMARY)
        }),
        space().width(8.0),
        toggle_chart_btn,
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if state.show_chart {
        let chart_element = ChartWidget::new(&state.chart_data)
            .current_move(current_move)
            .mode(state.chart_mode)
            .theme(ChartTheme::dark())
            .cache(&state.chart_cache)
            .on_event(Message::ChartEvent)
            .height(Length::Fixed(105.0))
            .view();

        column![header_row, chart_element,]
            .spacing(4)
            .width(Length::Fill)
            .into()
    } else {
        column![header_row,].spacing(2).width(Length::Fill).into()
    }
}

fn view_bottom_panel<'a>(
    game: &'a ActiveGame,
    state: &'a EditState,
    engine_mgr: &'a EngineManager,
) -> Element<'a, Message> {
    let cur_node = game.tree().current();
    let cur_id = cur_node.id;

    // Node Info Summary
    let move_desc = if let Some(b) = cur_node.get_property_str(&PropertyKey::B) {
        format!("Move: Black [{b}]")
    } else if let Some(w) = cur_node.get_property_str(&PropertyKey::W) {
        format!("Move: White [{w}]")
    } else {
        "Initial / Setup".to_string()
    };

    let node_info_col = column![
        text(format!("Node: {}", cur_id))
            .size(12)
            .style(|_| text::Style {
                color: Some(ACCENT_GOLD)
            }),
        text(move_desc).size(11).style(|_| text::Style {
            color: Some(TEXT_PRIMARY)
        }),
    ]
    .spacing(2)
    .width(Length::Fixed(150.0));

    // Comment editor field
    let comment_input_field =
        text_input("Write node comment (SGF comment)...", &state.comment_input)
            .on_input(Message::CommentChanged)
            .on_submit(Message::ApplyComment)
            .padding([5, 8])
            .size(12);

    let save_comment_btn = button(text("Save").size(12))
        .padding([4, 10])
        .style(primary_button)
        .on_press(Message::ApplyComment);

    let comment_row = row![
        node_info_col,
        space().width(6.0),
        comment_input_field,
        save_comment_btn,
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if state.show_chart {
        let chart_section = view_evaluation_chart(game, state, engine_mgr);
        let content = column![chart_section, space().height(2.0), comment_row,]
            .spacing(4)
            .padding([6, 8]);

        container(content)
            .width(Length::Fill)
            .style(card_container)
            .into()
    } else {
        let show_chart_btn = button(text("📊 Show Evaluation Graph").size(11))
            .padding([3, 8])
            .style(secondary_button(false))
            .on_press(Message::ToggleShowChart);

        let content = column![
            row![space().width(Length::Fill), show_chart_btn,].align_y(Alignment::Center),
            comment_row,
        ]
        .spacing(2)
        .padding([4, 8]);

        container(content)
            .width(Length::Fill)
            .style(card_container)
            .into()
    }
}
