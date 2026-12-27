use go_board_widget::StoneColor;
use iced::widget::{button, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::config::AppConfig;
use crate::engine::{EngineManager, EngineSlot, EngineStatus};
use crate::game::{ActiveGame, PlayerController};
use crate::messages::{AppMode, Message};
use crate::styles::{
    ACCENT_BLUE, ACCENT_GOLD, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, danger_button,
    primary_button, secondary_button, surface_container,
};

/// Renders the top navigation header bar with responsive layout and compact styling.
pub fn view_header<'a>(
    active_mode: AppMode,
    game: &'a ActiveGame,
    engine_mgr: &'a EngineManager,
    config: &'a AppConfig,
    is_bot_match_running: bool,
    is_scoring_phase: bool,
) -> Element<'a, Message> {
    // 1. Mode Selector Buttons
    let is_play = active_mode == AppMode::Play;
    let play_btn = button(text("PLAY").size(13).style(move |_| text::Style {
        color: Some(if is_play { TEXT_PRIMARY } else { TEXT_MUTED }),
    }))
    .padding([6, 12])
    .style(secondary_button(is_play))
    .on_press(Message::SelectMode(AppMode::Play));

    let is_edit = active_mode == AppMode::Edit;
    let edit_btn = button(text("EDIT").size(13).style(move |_| text::Style {
        color: Some(if is_edit { TEXT_PRIMARY } else { TEXT_MUTED }),
    }))
    .padding([6, 12])
    .style(secondary_button(is_edit))
    .on_press(Message::SelectMode(AppMode::Edit));

    let is_config = active_mode == AppMode::Config;
    let config_btn = button(text("CONFIG").size(13).style(move |_| text::Style {
        color: Some(if is_config { TEXT_PRIMARY } else { TEXT_MUTED }),
    }))
    .padding([6, 12])
    .style(secondary_button(is_config))
    .on_press(Message::SelectMode(AppMode::Config));

    let mode_row = row![play_btn, edit_btn, config_btn].spacing(4);

    // 2. Quick Game Actions (New, Open, Save)
    let new_btn = button(text("New").size(12))
        .padding([5, 8])
        .style(secondary_button(false))
        .on_press(Message::NewGame);

    let open_btn = button(text("Open").size(12))
        .padding([5, 8])
        .style(secondary_button(false))
        .on_press(Message::OpenSgfPrompt);

    let save_btn = button(text("Save").size(12))
        .padding([5, 8])
        .style(secondary_button(false))
        .on_press(Message::SaveSgfPrompt);

    let file_actions_row = row![new_btn, open_btn, save_btn].spacing(4);

    // 3. Player Information, Captures & Clocks
    let (b_caps, w_caps) = game.captures();
    let turn = game.current_turn();
    let is_timed = game.time_control() != libgo_core::TimeControl::None;

    let b_clock = game.clock_black();
    let w_clock = game.clock_white();

    let b_clock_text = b_clock.formatted_time();
    let w_clock_text = w_clock.formatted_time();

    let b_is_active = is_timed && turn == StoneColor::Black && b_clock.is_running;
    let w_is_active = is_timed && turn == StoneColor::White && w_clock.is_running;

    let b_is_urgent =
        b_clock.is_in_overtime() || (b_clock.main_time_left < 30.0 && b_clock.main_time_left > 0.0);
    let w_is_urgent =
        w_clock.is_in_overtime() || (w_clock.main_time_left < 30.0 && w_clock.main_time_left > 0.0);

    let b_clock_style = if b_is_urgent {
        crate::styles::clock_urgent_container
    } else if b_is_active {
        crate::styles::clock_active_container
    } else {
        surface_container
    };

    let w_clock_style = if w_is_urgent {
        crate::styles::clock_urgent_container
    } else if w_is_active {
        crate::styles::clock_active_container
    } else {
        surface_container
    };

    let b_ctrl_tag = match game.player_black.controller {
        PlayerController::Human => "Human",
        PlayerController::Engine(idx) => config
            .engines
            .get(idx)
            .map(|e| e.name.as_str())
            .unwrap_or("Bot"),
    };

    let w_ctrl_tag = match game.player_white.controller {
        PlayerController::Human => "Human",
        PlayerController::Engine(idx) => config
            .engines
            .get(idx)
            .map(|e| e.name.as_str())
            .unwrap_or("Bot"),
    };

    let turn_text = if is_scoring_phase && is_play {
        "🟡 Scoring Phase"
    } else {
        match turn {
            StoneColor::Black => "Turn: ●",
            StoneColor::White => "Turn: ○",
        }
    };

    let mut player_info_items = vec![
        text(format!(
            "● {} [{}]: {}",
            game.player_black.name, b_ctrl_tag, b_caps
        ))
        .size(12)
        .style(|_| text::Style {
            color: Some(TEXT_PRIMARY),
        })
        .into(),
    ];

    if is_timed {
        let b_badge =
            container(
                text(format!("⏱ {b_clock_text}"))
                    .size(12)
                    .style(move |_| text::Style {
                        color: Some(if b_is_urgent {
                            ACCENT_RED
                        } else if b_is_active {
                            ACCENT_GOLD
                        } else {
                            TEXT_PRIMARY
                        }),
                    }),
            )
            .padding([2, 6])
            .style(b_clock_style);
        player_info_items.push(b_badge.into());
    }

    player_info_items.push(
        text("|")
            .size(12)
            .style(|_| text::Style {
                color: Some(TEXT_MUTED),
            })
            .into(),
    );

    player_info_items.push(
        text(format!(
            "○ {} [{}]: {}",
            game.player_white.name, w_ctrl_tag, w_caps
        ))
        .size(12)
        .style(|_| text::Style {
            color: Some(TEXT_PRIMARY),
        })
        .into(),
    );

    if is_timed {
        let w_badge =
            container(
                text(format!("⏱ {w_clock_text}"))
                    .size(12)
                    .style(move |_| text::Style {
                        color: Some(if w_is_urgent {
                            ACCENT_RED
                        } else if w_is_active {
                            ACCENT_GOLD
                        } else {
                            TEXT_PRIMARY
                        }),
                    }),
            )
            .padding([2, 6])
            .style(w_clock_style);
        player_info_items.push(w_badge.into());
    }

    player_info_items.push(
        text(format!("(K: {:.1})", game.komi()))
            .size(11)
            .style(|_| text::Style {
                color: Some(TEXT_MUTED),
            })
            .into(),
    );

    player_info_items.push(
        container(text(turn_text).size(12).style(|_| text::Style {
            color: Some(ACCENT_GOLD),
        }))
        .padding([2, 4])
        .into(),
    );

    if is_timed && is_play {
        let is_running = game.is_clock_running();
        let pause_label = if is_running { "⏸" } else { "▶" };
        let pause_btn = button(text(pause_label).size(11))
            .padding([3, 6])
            .style(secondary_button(is_running))
            .on_press(Message::ToggleClockPause);
        player_info_items.push(pause_btn.into());
    }

    let player_info = row(player_info_items).spacing(6).align_y(Alignment::Center);

    // 4. Engine Controls & Status
    let is_both_bots = matches!(game.player_black.controller, PlayerController::Engine(_))
        && matches!(game.player_white.controller, PlayerController::Engine(_));

    // A bot vs bot game is paused once it has moves but is not running
    let is_match_paused = is_both_bots && !is_bot_match_running && game.tree().len() > 1;

    let match_btn = is_both_bots.then(|| {
        let (label, style): (_, fn(&iced::Theme, button::Status) -> button::Style) =
            if is_bot_match_running {
                ("Pause Match", danger_button)
            } else if is_match_paused {
                ("Resume Match", primary_button)
            } else {
                ("Start Match", primary_button)
            };
        button(text(label).size(11))
            .padding([5, 8])
            .style(style)
            .on_press(Message::ToggleBotMatch)
    });

    let engine_btn = {
        let is_running = engine_mgr.status(EngineSlot::General) != EngineStatus::Disconnected
            || engine_mgr.status(EngineSlot::Black) != EngineStatus::Disconnected
            || engine_mgr.status(EngineSlot::White) != EngineStatus::Disconnected;

        let btn_label = if is_running {
            "Stop Engine"
        } else {
            "Start Engine"
        };
        let btn = button(text(btn_label).size(11))
            .padding([5, 8])
            .on_press(Message::ToggleEngine);

        // Next to the match button the engine toggle is the secondary action
        if is_both_bots {
            btn.style(secondary_button(false))
        } else if is_running {
            btn.style(danger_button)
        } else {
            btn.style(primary_button)
        }
    };

    let analysis_active = engine_mgr.is_continuous_analyzing();
    let analysis_btn_label = if analysis_active {
        "Pause AI"
    } else {
        "Analyze"
    };

    let analysis_toggle_btn = button(text(analysis_btn_label).size(11))
        .padding([5, 8])
        .style(secondary_button(analysis_active))
        .on_press(Message::ToggleContinuousAnalysis);

    let status_indicator = {
        let b_status = engine_mgr.status(EngineSlot::Black);
        let w_status = engine_mgr.status(EngineSlot::White);
        let gen_status = engine_mgr.status(EngineSlot::General);

        if b_status == EngineStatus::Thinking
            || w_status == EngineStatus::Thinking
            || gen_status == EngineStatus::Thinking
        {
            text("Thinking...").size(11).style(|_| text::Style {
                color: Some(ACCENT_BLUE),
            })
        } else if is_bot_match_running {
            text("Match Running").size(11).style(|_| text::Style {
                color: Some(ACCENT_GREEN),
            })
        } else if is_match_paused {
            text("Match Paused").size(11).style(|_| text::Style {
                color: Some(ACCENT_GOLD),
            })
        } else if b_status == EngineStatus::Idle
            || w_status == EngineStatus::Idle
            || gen_status == EngineStatus::Idle
        {
            text("Engine Ready").size(11).style(|_| text::Style {
                color: Some(ACCENT_GREEN),
            })
        } else {
            text("Engine Stopped").size(11).style(|_| text::Style {
                color: Some(TEXT_MUTED),
            })
        }
    };

    let engine_row = row![status_indicator]
        .push(match_btn)
        .push(engine_btn)
        .push(analysis_toggle_btn)
        .spacing(6)
        .align_y(Alignment::Center);

    // Combined Header Row with responsive scrollable container
    let header_row = row![
        mode_row,
        space().width(10.0),
        file_actions_row,
        space().width(Length::Fill),
        player_info,
        space().width(10.0),
        engine_row,
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let scrollable_header = scrollable(header_row)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::default(),
        ))
        .width(Length::Fill);

    container(scrollable_header)
        .padding([6, 12])
        .width(Length::Fill)
        .style(surface_container)
        .into()
}
