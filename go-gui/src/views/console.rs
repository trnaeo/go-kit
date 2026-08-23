use iced::widget::{button, checkbox, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Element, Length};

use crate::config::AppConfig;
use crate::engine::{EngineManager, EngineSlot, EngineStatus};
use crate::game::{ActiveGame, PlayerController};
use crate::messages::Message;
use crate::styles::{
    console_container, primary_button, secondary_button, surface_container,
    ACCENT_BLUE, ACCENT_GOLD, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY,
};

/// Renders the Engine Status and Roles Summary Card.
pub fn view_engine_roles_summary<'a>(
    engine_mgr: &'a EngineManager,
    game: &'a ActiveGame,
    config: &'a AppConfig,
) -> Element<'a, Message> {
    // 1. Analysis / General Slot
    let gen_status = engine_mgr.status(EngineSlot::General);
    let (gen_name, gen_status_text, gen_status_color) = match &gen_status {
        EngineStatus::Idle | EngineStatus::Thinking => {
            let name = engine_mgr
                .profile_name(EngineSlot::General)
                .unwrap_or("KataGo");
            let status_str = if engine_mgr.is_continuous_analyzing() {
                "Analyzing"
            } else if gen_status == EngineStatus::Thinking {
                "Thinking"
            } else {
                "Idle"
            };
            let color = if engine_mgr.is_continuous_analyzing() {
                ACCENT_GOLD
            } else {
                ACCENT_GREEN
            };
            (format!("{name} [GEN]"), status_str, color)
        }
        EngineStatus::Error(_) => {
            let name = engine_mgr
                .profile_name(EngineSlot::General)
                .unwrap_or("KataGo");
            (format!("{name} [GEN]"), "Stopped / Exited", ACCENT_RED)
        }
        EngineStatus::Connecting => {
            let name = engine_mgr
                .profile_name(EngineSlot::General)
                .unwrap_or("KataGo");
            (format!("{name} [GEN]"), "Connecting...", ACCENT_GOLD)
        }
        EngineStatus::Disconnected => {
            // Not running: display configured default engine
            if let Some(profile) = config.active_engine_index.and_then(|idx| config.engines.get(idx)) {
                (format!("{} (Configured)", profile.name), "Offline / Ready", TEXT_MUTED)
            } else if let Some(first) = config.engines.first() {
                (format!("{} (Configured)", first.name), "Offline / Ready", TEXT_MUTED)
            } else {
                ("No Engine Configured (CONFIG mode)".to_string(), "Disconnected", TEXT_MUTED)
            }
        }
    };

    // 2. Black Player Slot
    let b_player = game.player_black();
    let b_desc = match &b_player.controller {
        PlayerController::Human => "Human".to_string(),
        PlayerController::Engine(idx) => {
            let profile_name = config.engines.get(*idx).map(|p| p.name.as_str());
            let name = engine_mgr
                .profile_name(EngineSlot::Black)
                .or(profile_name)
                .unwrap_or("Bot");
            format!("{name} (Bot)")
        }
    };
    let b_status = engine_mgr.status(EngineSlot::Black);
    let (b_status_str, b_status_color) = match b_player.controller {
        PlayerController::Human => ("-", TEXT_MUTED),
        PlayerController::Engine(_) => match b_status {
            EngineStatus::Thinking => ("Thinking...", ACCENT_GOLD),
            EngineStatus::Idle => ("Idle", ACCENT_GREEN),
            EngineStatus::Error(_) => ("Stopped / Exited", ACCENT_RED),
            EngineStatus::Connecting => ("Connecting...", ACCENT_GOLD),
            EngineStatus::Disconnected => ("Ready", TEXT_MUTED),
        },
    };

    // 3. White Player Slot
    let w_player = game.player_white();
    let w_desc = match &w_player.controller {
        PlayerController::Human => "Human".to_string(),
        PlayerController::Engine(idx) => {
            let profile_name = config.engines.get(*idx).map(|p| p.name.as_str());
            let name = engine_mgr
                .profile_name(EngineSlot::White)
                .or(profile_name)
                .unwrap_or("Bot");
            format!("{name} (Bot)")
        }
    };
    let w_status = engine_mgr.status(EngineSlot::White);
    let (w_status_str, w_status_color) = match w_player.controller {
        PlayerController::Human => ("-", TEXT_MUTED),
        PlayerController::Engine(_) => match w_status {
            EngineStatus::Thinking => ("Thinking...", ACCENT_GOLD),
            EngineStatus::Idle => ("Idle", ACCENT_GREEN),
            EngineStatus::Error(_) => ("Stopped / Exited", ACCENT_RED),
            EngineStatus::Connecting => ("Connecting...", ACCENT_GOLD),
            EngineStatus::Disconnected => ("Ready", TEXT_MUTED),
        },
    };

    let gen_slot_block = column![
        row![
            text("⚡ Analysis Engine [GEN]").size(11).style(|_| text::Style { color: Some(TEXT_MUTED) }),
            space().width(Length::Fill),
            text(format!("[{gen_status_text}]")).size(10).style(move |_| text::Style { color: Some(gen_status_color) }),
        ]
        .align_y(Alignment::Center),
        text(gen_name).size(11).style(|_| text::Style { color: Some(ACCENT_BLUE) }),
    ]
    .spacing(1);

    let blk_slot_block = column![
        row![
            text("● Black Player [BLK]").size(11).style(|_| text::Style { color: Some(TEXT_MUTED) }),
            space().width(Length::Fill),
            text(format!("[{b_status_str}]")).size(10).style(move |_| text::Style { color: Some(b_status_color) }),
        ]
        .align_y(Alignment::Center),
        text(b_desc).size(11).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
    ]
    .spacing(1);

    let wht_slot_block = column![
        row![
            text("○ White Player [WHT]").size(11).style(|_| text::Style { color: Some(TEXT_MUTED) }),
            space().width(Length::Fill),
            text(format!("[{w_status_str}]")).size(10).style(move |_| text::Style { color: Some(w_status_color) }),
        ]
        .align_y(Alignment::Center),
        text(w_desc).size(11).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
    ]
    .spacing(1);

    let card = column![
        row![
            text("Active Engines & Roles").size(12).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
            space().width(Length::Fill),
            text(if engine_mgr.is_continuous_analyzing() { "⚡ Analysis ON" } else { "⚡ Analysis OFF" })
                .size(10)
                .style(move |_| text::Style { color: Some(gen_status_color) }),
        ]
        .align_y(Alignment::Center),
        space().height(3.0),
        gen_slot_block,
        space().height(2.0),
        blk_slot_block,
        space().height(2.0),
        wht_slot_block,
    ]
    .spacing(2)
    .padding(8);

    container(card).style(surface_container).into()
}

/// Renders the Analysis Capabilities and Overlay Toggles Card.
pub fn view_analysis_capabilities_card<'a>(
    engine_mgr: &'a EngineManager,
    show_candidate_moves: bool,
    show_pv_preview: bool,
    show_ownership_heatmap: bool,
    show_chart: bool,
) -> Element<'a, Message> {
    let is_katago = engine_mgr.is_katago_slot(EngineSlot::General)
        || engine_mgr.is_katago_slot(EngineSlot::Black)
        || engine_mgr.is_katago_slot(EngineSlot::White);

    let engine_type_text = if is_katago {
        "⚡ KataGo / Neural Net Engine"
    } else if engine_mgr.is_any_active() {
        "⚙ Classical Engine (GNU Go)"
    } else {
        "⚙ Internal Fallback Engine"
    };

    let capabilities_badges = if is_katago {
        column![
            row![
                container(text("✓ Live Evaluation").size(9).style(|_| text::Style { color: Some(ACCENT_GREEN) }))
                    .padding([1, 4])
                    .style(surface_container),
                container(text("✓ Candidate Moves").size(9).style(|_| text::Style { color: Some(ACCENT_GREEN) }))
                    .padding([1, 4])
                    .style(surface_container),
            ]
            .spacing(4),
            row![
                container(text("✓ PV Variations").size(9).style(|_| text::Style { color: Some(ACCENT_GREEN) }))
                    .padding([1, 4])
                    .style(surface_container),
                container(text("✓ Territory Map").size(9).style(|_| text::Style { color: Some(ACCENT_GREEN) }))
                    .padding([1, 4])
                    .style(surface_container),
            ]
            .spacing(4),
        ]
        .spacing(2)
    } else {
        column![
            row![
                container(text("✓ Score Estimation").size(9).style(|_| text::Style { color: Some(ACCENT_BLUE) }))
                    .padding([1, 4])
                    .style(surface_container),
                container(text("✓ Territory Math").size(9).style(|_| text::Style { color: Some(ACCENT_BLUE) }))
                    .padding([1, 4])
                    .style(surface_container),
            ]
            .spacing(4),
            row![
                container(text("✓ Score Lead").size(9).style(|_| text::Style { color: Some(ACCENT_BLUE) }))
                    .padding([1, 4])
                    .style(surface_container),
            ]
            .spacing(4),
        ]
        .spacing(2)
    };

    let toggles = column![
        row![
            checkbox(show_candidate_moves).size(14).on_toggle(|_| Message::ToggleCandidateMoves),
            text("Candidate Moves (Badges on Board)").size(11).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            checkbox(show_pv_preview).size(14).on_toggle(|_| Message::TogglePvPreview),
            text("PV Sequence Preview (Variations on hover)").size(11).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            checkbox(show_ownership_heatmap).size(14).on_toggle(|_| Message::ToggleOwnershipHeatmap),
            text("Territory Ownership Heatmap").size(11).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            checkbox(show_chart).size(14).on_toggle(|_| Message::ToggleShowChart),
            text("Evaluation Graph in Footer").size(11).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(6);

    let content = column![
        row![
            text("Analysis Features & Overlays").size(12).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
            space().width(Length::Fill),
            text(engine_type_text).size(10).style(|_| text::Style { color: Some(ACCENT_GOLD) }),
        ]
        .align_y(Alignment::Center),
        capabilities_badges,
        space().height(4.0),
        toggles,
    ]
    .spacing(4)
    .padding(8);

    container(content).style(surface_container).into()
}

/// Renders the complete Engine Console with Target Slot Selection, Logs, and Command Input.
pub fn view_engine_console<'a>(
    engine_mgr: &'a EngineManager,
    console_target_slot: Option<EngineSlot>,
    gtp_input: &'a str,
    game: &'a ActiveGame,
    config: &'a AppConfig,
) -> Element<'a, Message> {
    // 1. Roles Summary
    let roles_summary = view_engine_roles_summary(engine_mgr, game, config);

    // 2. Target Slot / Filter Buttons (Option B)
    let is_all = console_target_slot.is_none();
    let is_gen = console_target_slot == Some(EngineSlot::General);
    let is_blk = console_target_slot == Some(EngineSlot::Black);
    let is_wht = console_target_slot == Some(EngineSlot::White);

    let filter_all_btn = button(text("All").size(11))
        .padding([3, 6])
        .style(secondary_button(is_all))
        .on_press(Message::SelectConsoleTargetSlot(None));

    let filter_gen_btn = button(text("⚡ GEN").size(11))
        .padding([3, 6])
        .style(secondary_button(is_gen))
        .on_press(Message::SelectConsoleTargetSlot(Some(EngineSlot::General)));

    let filter_blk_btn = button(text("● BLK").size(11))
        .padding([3, 6])
        .style(secondary_button(is_blk))
        .on_press(Message::SelectConsoleTargetSlot(Some(EngineSlot::Black)));

    let filter_wht_btn = button(text("○ WHT").size(11))
        .padding([3, 6])
        .style(secondary_button(is_wht))
        .on_press(Message::SelectConsoleTargetSlot(Some(EngineSlot::White)));

    let target_row = row![
        text("Filter:").size(11).style(|_| text::Style { color: Some(TEXT_MUTED) }),
        filter_all_btn,
        filter_gen_btn,
        filter_blk_btn,
        filter_wht_btn,
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    // 3. GTP Logs List
    let logs = engine_mgr.logs_filtered(console_target_slot);
    let mut logs_col = column![].spacing(2);

    for log in logs {
        let (prefix, text_color) = if log.is_outgoing {
            (">> ", ACCENT_BLUE)
        } else if log.line.starts_with('?') {
            ("= ", ACCENT_RED)
        } else {
            ("= ", ACCENT_GREEN)
        };

        let slot_tag = match log.slot {
            Some(EngineSlot::General) => "[GEN] ",
            Some(EngineSlot::Black) => "[BLK] ",
            Some(EngineSlot::White) => "[WHT] ",
            None => "",
        };

        let line_text = format!("{}{}{}", prefix, slot_tag, log.line);
        logs_col = logs_col.push(
            text(line_text).size(12).style(move |_| text::Style {
                color: Some(text_color),
            }),
        );
    }

    let logs_scroll = container(
        scrollable(logs_col)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding(8)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(console_container);

    // 4. Command Input Row
    let target_tag = match console_target_slot {
        Some(EngineSlot::General) => "⚡ GEN",
        Some(EngineSlot::Black) => "● BLK",
        Some(EngineSlot::White) => "○ WHT",
        None => "ALL",
    };

    let target_badge = container(
        text(target_tag).size(10).style(|_| text::Style { color: Some(ACCENT_GOLD) }),
    )
    .padding([4, 6])
    .style(surface_container);

    let input_field = text_input("GTP command (e.g. name, genmove B, kata-analyze 50)...", gtp_input)
        .on_input(Message::GtpInputChanged)
        .on_submit(Message::SendGtpInput)
        .padding([6, 8])
        .size(12);

    let send_btn = button(text("Send").size(12))
        .padding([6, 12])
        .style(primary_button)
        .on_press(Message::SendGtpInput);

    let clear_btn = button(text("Clear").size(12))
        .padding([6, 8])
        .style(secondary_button(false))
        .on_press(Message::ClearGtpLogs);

    let input_row = row![target_badge, input_field, send_btn, clear_btn]
        .spacing(6)
        .align_y(Alignment::Center);

    column![
        roles_summary,
        target_row,
        logs_scroll,
        space().height(4.0),
        input_row,
    ]
    .spacing(4)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
