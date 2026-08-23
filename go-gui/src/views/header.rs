use go_board_widget::StoneColor;
use iced::widget::{button, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::config::AppConfig;
use crate::engine::{EngineManager, EngineSlot, EngineStatus};
use crate::game::{ActiveGame, PlayerController};
use crate::messages::{AppMode, Message};
use crate::styles::{
    danger_button, primary_button, secondary_button, surface_container, ACCENT_BLUE,
    ACCENT_GOLD, ACCENT_GREEN, TEXT_MUTED, TEXT_PRIMARY,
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

    // 3. Player Information & Captures
    let (b_caps, w_caps) = game.captures();
    let turn = game.current_turn();
    let turn_text = if is_scoring_phase && is_play {
        "🟡 Scoring Phase"
    } else {
        match turn {
            StoneColor::Black => "Turn: ●",
            StoneColor::White => "Turn: ○",
        }
    };

    let b_ctrl_tag = match game.player_black.controller {
        PlayerController::Human => "Human",
        PlayerController::Engine(idx) => config.engines.get(idx).map(|e| e.name.as_str()).unwrap_or("Bot"),
    };

    let w_ctrl_tag = match game.player_white.controller {
        PlayerController::Human => "Human",
        PlayerController::Engine(idx) => config.engines.get(idx).map(|e| e.name.as_str()).unwrap_or("Bot"),
    };

    let player_info = row![
        text(format!("● {} [{}]: {}", game.player_black.name, b_ctrl_tag, b_caps))
            .size(12)
            .style(|_| text::Style {
                color: Some(TEXT_PRIMARY)
            }),
        text("|").size(12).style(|_| text::Style {
            color: Some(TEXT_MUTED)
        }),
        text(format!("○ {} [{}]: {}", game.player_white.name, w_ctrl_tag, w_caps))
            .size(12)
            .style(|_| text::Style {
                color: Some(TEXT_PRIMARY)
            }),
        text(format!("(K: {:.1})", game.komi()))
            .size(11)
            .style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
        container(text(turn_text).size(12).style(|_| text::Style {
            color: Some(ACCENT_GOLD)
        }))
        .padding([2, 4]),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    // 4. Engine Controls & Status
    let is_both_bots = matches!(game.player_black.controller, PlayerController::Engine(_))
        && matches!(game.player_white.controller, PlayerController::Engine(_));

    let engine_btn = if is_both_bots {
        if is_bot_match_running {
            button(text("Pause Match").size(11))
                .padding([5, 8])
                .style(danger_button)
                .on_press(Message::ToggleBotMatch)
        } else {
            button(text("Start Match").size(11))
                .padding([5, 8])
                .style(primary_button)
                .on_press(Message::ToggleBotMatch)
        }
    } else {
        let is_running = engine_mgr.status(EngineSlot::General) != EngineStatus::Disconnected
            || engine_mgr.status(EngineSlot::Black) != EngineStatus::Disconnected
            || engine_mgr.status(EngineSlot::White) != EngineStatus::Disconnected;

        let btn_label = if is_running { "Stop Engine" } else { "Start Engine" };
        let style = if is_running { danger_button } else { primary_button };

        button(text(btn_label).size(11))
            .padding([5, 8])
            .style(style)
            .on_press(Message::ToggleEngine)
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

        if b_status == EngineStatus::Thinking || w_status == EngineStatus::Thinking || gen_status == EngineStatus::Thinking {
            text("Thinking...").size(11).style(|_| text::Style { color: Some(ACCENT_BLUE) })
        } else if is_bot_match_running {
            text("Match Running").size(11).style(|_| text::Style { color: Some(ACCENT_GREEN) })
        } else if b_status == EngineStatus::Idle || w_status == EngineStatus::Idle || gen_status == EngineStatus::Idle {
            text("Engine Ready").size(11).style(|_| text::Style { color: Some(ACCENT_GREEN) })
        } else {
            text("Engine Stopped").size(11).style(|_| text::Style { color: Some(TEXT_MUTED) })
        }
    };

    let engine_row = row![
        status_indicator,
        engine_btn,
        analysis_toggle_btn
    ]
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
        .direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::default()))
        .width(Length::Fill);

    container(scrollable_header)
        .padding([6, 12])
        .width(Length::Fill)
        .style(surface_container)
        .into()
}
