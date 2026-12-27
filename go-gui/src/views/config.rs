use iced::widget::{
    button, checkbox, column, container, row, scrollable, slider, space, text, text_input,
};
use iced::{Alignment, Element, Length};

use crate::config::{
    AppConfig, AppearanceConfig, StoneStyleChoice, ThemeChoice,
};
use crate::messages::{ConfigCategory, Message};
use crate::styles::{
    card_container, danger_button, primary_button, secondary_button, surface_container,
    ACCENT_GOLD, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY,
};

/// State specific to the Config mode view.
#[derive(Debug, Default)]
pub struct ConfigState {
    pub active_category: ConfigCategory,
    pub engine_test_results: Vec<Option<Result<String, String>>>,
    pub testing_engine_index: Option<usize>,
}

/// Renders the complete CONFIG mode split-view screen layout.
pub fn view_config<'a>(
    config: &'a AppConfig,
    state: &'a ConfigState,
) -> Element<'a, Message> {
    // 1. Left Sidebar: Categories Navigation
    let left_nav = view_category_nav(state.active_category);

    // 2. Right Main Area: Selected Category Form
    let form_content: Element<'a, Message> = match state.active_category {
        ConfigCategory::Engines => view_engines_form(config, state),
        ConfigCategory::Appearance => view_appearance_form(&config.appearance),
        ConfigCategory::RulesTime => view_rules_time_form(config),
        ConfigCategory::System => view_system_form(config),
    };

    let right_area = container(
        column![
            scrollable(form_content)
                .width(Length::Fill)
                .height(Length::Fill),
            space().height(8.0),
            button(text("Save Settings").size(13))
                .padding([8, 16])
                .style(primary_button)
                .on_press(Message::SaveSettings),
        ]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .padding(16)
    .width(Length::FillPortion(4))
    .height(Length::Fill)
    .style(card_container);

    row![left_nav, right_area]
        .spacing(12)
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_category_nav<'a>(active_category: ConfigCategory) -> Element<'a, Message> {
    let make_cat_btn = |category: ConfigCategory, label: &'static str| {
        let is_active = active_category == category;
        button(text(label).size(13))
            .padding([8, 12])
            .width(Length::Fill)
            .style(secondary_button(is_active))
            .on_press(Message::SelectConfigCategory(category))
    };

    let categories_col = column![
        text("Categories").size(14).style(|_| text::Style {
            color: Some(ACCENT_GOLD)
        }),
        space().height(8.0),
        make_cat_btn(ConfigCategory::Engines, "🤖 Go Engines"),
        make_cat_btn(ConfigCategory::Appearance, "🎨 Appearance & UI"),
        make_cat_btn(ConfigCategory::RulesTime, "⏱ Rules & Time Control"),
        make_cat_btn(ConfigCategory::System, "⚙ System Preferences"),
    ]
    .spacing(6);

    container(categories_col)
        .padding(12)
        .width(Length::FillPortion(1))
        .height(Length::Fill)
        .style(card_container)
        .into()
}

fn view_engines_form<'a>(config: &'a AppConfig, state: &'a ConfigState) -> Element<'a, Message> {
    let record_analysis_checkbox = row![
        checkbox(config.system.record_analysis_in_play)
            .on_toggle(|_| Message::ToggleRecordAnalysisInPlay),
        text("Record AI Analysis to SGF in Play Mode").size(13),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let record_fallback_checkbox = row![
        checkbox(config.system.record_internal_score_if_no_ai)
            .on_toggle(|_| Message::ToggleRecordInternalScore),
        text("Record Internal Score Estimation when no AI engine is active").size(13),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let recording_card = container(
        column![
            text("Game Analysis & SGF Recording").size(14).style(|_| text::Style { color: Some(ACCENT_GOLD) }),
            space().height(4.0),
            record_analysis_checkbox,
            space().height(4.0),
            record_fallback_checkbox,
        ]
        .spacing(4)
        .padding(10),
    )
    .width(Length::Fill)
    .style(surface_container);

    let mut col = column![
        text("Installed Go Engines (KataGo, GNU Go, Leela Zero)")
            .size(16)
            .style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        text("The default engine is automatically assigned to the [GEN] Analysis slot for live winrate evaluation, candidate moves, and territory analysis.")
            .size(11)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
        recording_card,
        space().height(8.0),
    ]
    .spacing(6);

    for (idx, engine) in config.engines.iter().enumerate() {
        let is_active = config.active_engine_index == Some(idx);
        let test_result = state.engine_test_results.get(idx).and_then(|r| r.as_ref());
        let is_testing = state.testing_engine_index == Some(idx);

        let active_badge = if is_active {
            container(
                text("⚡ DEFAULT ANALYSIS ENGINE")
                    .size(9)
                    .style(|_| text::Style { color: Some(ACCENT_GREEN) }),
            )
            .padding([2, 6])
            .style(surface_container)
        } else {
            container(text("").size(9)).padding([0, 0])
        };

        let card_header = row![
            text(format!("{}. {}", idx + 1, engine.name))
                .size(14)
                .style(|_| text::Style { color: Some(ACCENT_GOLD) }),
            active_badge,
            space().width(Length::Fill),
            if !is_active {
                button(text("⚡ Set as Analysis Engine").size(11))
                    .padding([4, 8])
                    .style(secondary_button(false))
                    .on_press(Message::SetActiveEngine(idx))
            } else {
                button(text("✓ Analysis Engine").size(11))
                    .padding([4, 8])
                    .style(secondary_button(true))
            },
            button(text("Delete").size(11))
                .padding([4, 8])
                .style(danger_button)
                .on_press(Message::DeleteEngineProfile(idx)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let name_input = row![
            text("Name:").size(12).width(Length::Fixed(80.0)),
            text_input("Engine Name", &engine.name)
                .on_input(move |val| Message::EditEngineName(idx, val))
                .padding([4, 8])
                .size(12),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let exe_input = row![
            text("Executable:").size(12).width(Length::Fixed(80.0)),
            text_input("/path/to/katago or binary name", &engine.executable)
                .on_input(move |val| Message::EditEngineExecutable(idx, val))
                .padding([4, 8])
                .size(12),
            button(text("Browse...").size(12))
                .padding([4, 8])
                .style(secondary_button(false))
                .on_press(Message::BrowseEnginePath(idx)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let args_input = row![
            text("Arguments:").size(12).width(Length::Fixed(80.0)),
            text_input("gtp -model /path/to/model.bin.gz", &engine.args)
                .on_input(move |val| Message::EditEngineArgs(idx, val))
                .padding([4, 8])
                .size(12),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let timeout_str = engine.timeout_ms.to_string();
        let timeout_input = row![
            text("Timeout (ms):").size(12).width(Length::Fixed(80.0)),
            text_input("15000", &timeout_str)
                .on_input(move |val| {
                    let parsed = val.parse::<u64>().unwrap_or(15000);
                    Message::EditEngineTimeout(idx, parsed)
                })
                .padding([4, 8])
                .size(12),
            text("(Startup / Test timeout limit)").size(11).style(|_| text::Style { color: Some(TEXT_MUTED) }),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let test_status = if is_testing {
            text("Testing connection...").size(12).style(|_| text::Style { color: Some(ACCENT_GOLD) })
        } else if let Some(res) = test_result {
            match res {
                Ok(info) => text(format!("✓ OK: {info}")).size(12).style(|_| text::Style { color: Some(ACCENT_GREEN) }),
                Err(err) => text(format!("✗ Failed: {err}")).size(12).style(|_| text::Style { color: Some(ACCENT_RED) }),
            }
        } else {
            text("Not tested").size(12).style(|_| text::Style { color: Some(TEXT_MUTED) })
        };

        let test_row = row![
            button(text("Test GTP Connection").size(12))
                .padding([4, 10])
                .style(secondary_button(false))
                .on_press(Message::TestEngine(idx)),
            test_status,
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let engine_card = container(
            column![card_header, name_input, exe_input, args_input, timeout_input, test_row]
                .spacing(6),
        )
        .padding(10)
        .width(Length::Fill)
        .style(surface_container);

        col = col.push(engine_card);
    }

    let add_btn = button(text("+ Add Engine Profile").size(13))
        .padding([8, 16])
        .style(secondary_button(false))
        .on_press(Message::AddEngineProfile);

    col = col.push(add_btn);
    col.into()
}

fn view_appearance_form<'a>(appearance: &'a AppearanceConfig) -> Element<'a, Message> {
    let mut theme_buttons = row![].spacing(8);
    for &choice in ThemeChoice::all() {
        let is_selected = appearance.theme == choice;
        let btn = button(text(choice.display_name()).size(12))
            .padding([6, 12])
            .style(secondary_button(is_selected))
            .on_press(Message::UpdateTheme(choice));
        theme_buttons = theme_buttons.push(btn);
    }

    let mut style_buttons = row![].spacing(8);
    for &choice in StoneStyleChoice::all() {
        let is_selected = appearance.stone_style == choice;
        let btn = button(text(choice.display_name()).size(12))
            .padding([6, 12])
            .style(secondary_button(is_selected))
            .on_press(Message::UpdateStoneStyle(choice));
        style_buttons = style_buttons.push(btn);
    }

    let opacity_slider = slider(
        0.1..=1.0,
        appearance.heatmap_opacity,
        Message::UpdateHeatmapOpacity,
    )
    .step(0.05_f32)
    .width(Length::Fixed(240.0));

    let coords_checkbox = row![
        checkbox(appearance.show_coordinates).on_toggle(|_| Message::ToggleCoordinates),
        text("Show coordinates on board edges (A-T, 1-19)").size(13),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let score_est_checkbox = row![
        checkbox(appearance.show_score_estimation).on_toggle(|_| Message::ToggleShowScoreEstimation),
        text("Show Score Estimation in Play mode").size(13),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let winrate_gauge_checkbox = row![
        checkbox(appearance.show_winrate_gauge).on_toggle(|_| Message::ToggleShowWinrateGauge),
        text("Show Winrate Gauge in Play mode").size(13),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    column![
        text("Appearance & UI Preferences").size(16).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        space().height(8.0),
        text("Board Theme:").size(13).style(|_| text::Style { color: Some(TEXT_MUTED) }),
        theme_buttons,
        space().height(6.0),
        text("Stone Style:").size(13).style(|_| text::Style { color: Some(TEXT_MUTED) }),
        style_buttons,
        space().height(6.0),
        text(format!("AI Heatmap Opacity: {:.0}%", appearance.heatmap_opacity * 100.0))
            .size(13)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
        opacity_slider,
        space().height(6.0),
        coords_checkbox,
        space().height(4.0),
        score_est_checkbox,
        space().height(4.0),
        winrate_gauge_checkbox,
    ]
    .spacing(6)
    .into()
}

fn view_system_form<'a>(config: &'a AppConfig) -> Element<'a, Message> {
    let delay_100_btn = button(text("100 ms").size(12))
        .padding([4, 10])
        .style(secondary_button(config.system.bot_move_delay_ms == 100))
        .on_press(Message::UpdateBotMoveDelay(100));

    let delay_300_btn = button(text("300 ms").size(12))
        .padding([4, 10])
        .style(secondary_button(config.system.bot_move_delay_ms == 300))
        .on_press(Message::UpdateBotMoveDelay(300));

    let delay_500_btn = button(text("500 ms (Default)").size(12))
        .padding([4, 10])
        .style(secondary_button(config.system.bot_move_delay_ms == 500))
        .on_press(Message::UpdateBotMoveDelay(500));

    let delay_1000_btn = button(text("1.0 s").size(12))
        .padding([4, 10])
        .style(secondary_button(config.system.bot_move_delay_ms == 1000))
        .on_press(Message::UpdateBotMoveDelay(1000));

    let delay_2000_btn = button(text("2.0 s").size(12))
        .padding([4, 10])
        .style(secondary_button(config.system.bot_move_delay_ms == 2000))
        .on_press(Message::UpdateBotMoveDelay(2000));

    let delay_row = row![delay_100_btn, delay_300_btn, delay_500_btn, delay_1000_btn, delay_2000_btn].spacing(6);

    let debug_logging_checkbox = row![
        checkbox(config.system.debug_gtp_logging)
            .size(16)
            .on_toggle(|_| Message::ToggleDebugGtpLogging),
        text("Enable Verbose GTP Debug Logging (print raw I/O and parser diagnostics to stderr)").size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    column![
        text("System Preferences").size(16).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        space().height(8.0),
        text(format!("Default Black Player Name: {}", config.system.default_player_black))
            .size(13)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
        text(format!("Default White Player Name: {}", config.system.default_player_white))
            .size(13)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
        space().height(6.0),
        text(format!("Bot Move Pacing Delay: {} ms", config.system.bot_move_delay_ms))
            .size(13)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
        delay_row,
        space().height(8.0),
        debug_logging_checkbox,
        space().height(8.0),
        text("Config file location: ~/.config/go-gui/config.json")
            .size(12)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
    ]
    .spacing(6)
    .into()
}

fn view_rules_time_form<'a>(config: &'a AppConfig) -> Element<'a, Message> {
    let tc = &config.rules.time_control;
    let mode = tc.mode.as_str();

    let make_mode_btn = |m: &'static str, label: &'static str| {
        let is_active = mode == m;
        button(text(label).size(12))
            .padding([6, 12])
            .style(secondary_button(is_active))
            .on_press(Message::EditTimeControlMode(m.to_string()))
    };

    let mode_row = row![
        make_mode_btn("none", "No Time Limit"),
        make_mode_btn("sudden_death", "Sudden Death"),
        make_mode_btn("fischer", "Fischer"),
        make_mode_btn("japanese", "Japanese Byo-Yomi"),
        make_mode_btn("canadian", "Canadian"),
    ]
    .spacing(6);

    let mut details_col = column![].spacing(10);

    if mode != "none" {
        // Main time slider
        let mins = tc.main_time_minutes;
        let main_time_slider = slider(1..=120, mins, Message::EditMainTimeMinutes);
        details_col = details_col.push(
            column![
                text(format!("Main Time: {mins} minutes")).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
                main_time_slider,
            ]
            .spacing(4),
        );
    }

    match mode {
        "fischer" => {
            let inc = tc.fischer_increment_seconds;
            let inc_slider = slider(1..=60, inc, Message::EditFischerIncrement);
            details_col = details_col.push(
                column![
                    text(format!("Increment per Move: {inc} seconds")).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
                    inc_slider,
                ]
                .spacing(4),
            );
        }
        "japanese" => {
            let p = tc.byoyomi_periods;
            let p_slider = slider(1..=10, p, Message::EditByoyomiPeriods);

            let s = tc.byoyomi_period_seconds;
            let s_slider = slider(5..=120, s, Message::EditByoyomiPeriodSeconds);

            details_col = details_col.push(
                column![
                    text(format!("Byo-Yomi Periods: {p}")).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
                    p_slider,
                    space().height(4.0),
                    text(format!("Time per Period: {s} seconds")).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
                    s_slider,
                ]
                .spacing(4),
            );
        }
        "canadian" => {
            let st = tc.canadian_stones;
            let st_slider = slider(5..=50, st, Message::EditCanadianStones);

            let s = tc.canadian_period_seconds;
            let s_slider = slider(30..=1800, s, Message::EditCanadianPeriodSeconds);

            details_col = details_col.push(
                column![
                    text(format!("Stones Required per Period: {st}")).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
                    st_slider,
                    space().height(4.0),
                    text(format!("Period Duration: {} ({s}s)", format_seconds(s))).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
                    s_slider,
                ]
                .spacing(4),
            );
        }
        _ => {}
    }

    let summary_box = container(
        column![
            text("Active Time Settings Summary").size(13).style(|_| text::Style { color: Some(ACCENT_GOLD) }),
            text(tc.to_time_control().label()).size(13).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        ]
        .spacing(4),
    )
    .padding(10)
    .style(surface_container);

    column![
        text("Game Rules & Time Management").size(16).style(|_| text::Style { color: Some(TEXT_PRIMARY) }),
        space().height(6.0),
        text("Select default time control rules for newly started matches:")
            .size(13)
            .style(|_| text::Style { color: Some(TEXT_MUTED) }),
        space().height(4.0),
        mode_row,
        space().height(10.0),
        details_col,
        space().height(12.0),
        summary_box,
    ]
    .spacing(6)
    .into()
}

fn format_seconds(s: u32) -> String {
    if s >= 60 && s.is_multiple_of(60) {
        format!("{} min", s / 60)
    } else if s >= 60 {
        format!("{}m {}s", s / 60, s % 60)
    } else {
        format!("{s}s")
    }
}
