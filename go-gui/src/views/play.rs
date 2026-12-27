use go_board_widget::{
    BoardCache, BoardData, BoardTheme, BoardWidget, Point, StoneColor, StoneRenderStyle,
};
use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};
use libgo_core::tree::NodeId;

use crate::config::{AppConfig, AppearanceConfig};
use crate::engine::{EngineManager, EngineSlot};
use crate::game::{ActiveGame, ScoreSummary, build_move_history};
use crate::messages::{Message, PlayTab};
use crate::styles::{
    ACCENT_BLUE, ACCENT_GOLD, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, card_container,
    danger_button, primary_button, secondary_button, surface_container,
};

/// Identifies the calculation engine used for territory scoring / estimation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ScoringSource {
    #[default]
    InternalEngine,
    AiEngine(String),
}

/// Formats a score difference given from Black's point of view, naming the leader:
/// `B+0.4`, `W+9.5` or `0.0`.
pub fn format_black_lead(lead: f32) -> String {
    if lead > 0.01 {
        format!("B+{lead:.1}")
    } else if lead < -0.01 {
        format!("W+{:.1}", lead.abs())
    } else {
        "0.0".to_string()
    }
}

impl ScoringSource {
    pub fn label(&self) -> String {
        match self {
            Self::InternalEngine => "⚙ Internal Engine".to_string(),
            Self::AiEngine(name) => format!("⚡ AI ({name})"),
        }
    }
}

/// Where the dead stones marked in the scoring phase come from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DeadStoneSuggestion {
    /// No engine was asked; stones are marked by hand.
    #[default]
    None,
    /// An engine was asked for the dead stones of the position at `node`.
    Pending {
        slot: EngineSlot,
        query_id: u32,
        node: NodeId,
    },
    /// The engine's answer was used to pre-mark `count` stones.
    Applied { engine: String, count: usize },
}

#[derive(Debug)]
pub struct PlayState {
    pub active_tab: PlayTab,
    pub gtp_input: String,
    pub console_target_slot: Option<EngineSlot>,
    pub show_candidate_moves: bool,
    pub show_pv_preview: bool,
    pub show_ownership_heatmap: bool,
    pub scoring_phase: bool,
    pub dead_stones: Vec<Point>,
    pub dead_stone_suggestion: DeadStoneSuggestion,
    pub score_result: Option<ScoreSummary>,
    pub show_territory: bool,
    pub scoring_source: ScoringSource,
    // Live evaluation metrics for Left Panel
    pub live_winrate_black: Option<f32>, // 0.0 to 1.0
    pub live_raw_diff: f32,              // Black board points - White board points
    pub live_net_lead: f32,              // Raw diff - Komi
    pub live_komi: f32,
    pub live_score_source: ScoringSource,
    pub is_winrate_estimated: bool,
}

impl Default for PlayState {
    fn default() -> Self {
        Self {
            active_tab: PlayTab::default(),
            gtp_input: String::new(),
            console_target_slot: None,
            show_candidate_moves: true,
            show_pv_preview: true,
            show_ownership_heatmap: false,
            scoring_phase: false,
            dead_stones: Vec::new(),
            dead_stone_suggestion: DeadStoneSuggestion::None,
            score_result: None,
            show_territory: false,
            scoring_source: ScoringSource::InternalEngine,
            live_winrate_black: Some(0.5),
            live_raw_diff: 0.0,
            live_net_lead: -6.5,
            live_komi: 6.5,
            live_score_source: ScoringSource::InternalEngine,
            is_winrate_estimated: true,
        }
    }
}

/// Renders the complete PLAY mode screen layout.
pub fn view_play<'a>(
    game: &'a ActiveGame,
    board_data: &'a BoardData,
    board_cache: &'a BoardCache,
    board_theme: BoardTheme,
    stone_style: StoneRenderStyle,
    engine_mgr: &'a EngineManager,
    config: &'a AppConfig,
    state: &'a PlayState,
) -> Element<'a, Message> {
    // 1. Left Sidebar Panel (Live Score Estimation + Vertical Winrate Gauge if enabled)
    let left_panel_opt =
        if config.appearance.show_score_estimation || config.appearance.show_winrate_gauge {
            Some(view_play_left_panel(state, &config.appearance))
        } else {
            None
        };

    // 2. Board Widget Canvas
    let board_element = BoardWidget::new(board_data)
        .cache(board_cache)
        .theme(board_theme)
        .stone_style(stone_style)
        .on_event(Message::Board)
        .view();

    // 3. Play Navigation & Move Action Controls
    let pass_btn = button(text("Pass").size(13))
        .padding([5, 12])
        .style(secondary_button(false))
        .on_press(Message::Pass);

    let resign_btn = button(text("Resign").size(13))
        .padding([5, 12])
        .style(danger_button)
        .on_press(Message::Resign);

    let score_btn = button(text("Score").size(13))
        .padding([5, 10])
        .style(secondary_button(state.scoring_phase))
        .on_press(Message::TriggerManualScoring);

    let start_btn = button(text("|<").size(13))
        .padding([5, 10])
        .style(secondary_button(false))
        .on_press(Message::JumpToStart);

    let prev_btn = button(text("<").size(13))
        .padding([5, 10])
        .style(secondary_button(false))
        .on_press(Message::StepBackward);

    let next_btn = button(text(">").size(13))
        .padding([5, 10])
        .style(secondary_button(false))
        .on_press(Message::StepForward);

    let end_btn = button(text(">|").size(13))
        .padding([5, 10])
        .style(secondary_button(false))
        .on_press(Message::JumpToEnd);

    let controls_row = row![
        pass_btn,
        resign_btn,
        score_btn,
        space().width(12.0),
        start_btn,
        prev_btn,
        next_btn,
        end_btn,
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut board_container_col = column![board_element];

    // Infobar / Scoring Phase Header if active
    if state.scoring_phase {
        let scoring_bar = view_scoring_infobar(state);
        board_container_col = board_container_col.push(scoring_bar);
    }

    board_container_col = board_container_col.push(
        container(controls_row)
            .padding([4, 8])
            .align_x(Alignment::Center),
    );

    let board_container = board_container_col
        .spacing(4)
        .width(Length::Fill)
        .height(Length::Fill);

    // 4. Right Sidebar: Tab Selector or Scoring Phase Panel
    let right_sidebar = if state.scoring_phase {
        view_scoring_panel(state)
    } else {
        view_play_sidebar(game, engine_mgr, state, config)
    };

    // 5. Main Play Layout Row (Optional Left: Gauge/Score, Center: Board, Right: History/Console)
    let mut main_row = row![];
    if let Some(left_panel) = left_panel_opt {
        main_row = main_row.push(left_panel);
    }
    main_row = main_row.push(board_container).push(right_sidebar);

    main_row
        .spacing(8)
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_play_left_panel<'a>(
    state: &'a PlayState,
    appearance: &'a AppearanceConfig,
) -> Element<'a, Message> {
    let mut left_col = column![]
        .spacing(2)
        .padding(4)
        .width(Length::Fixed(88.0))
        .height(Length::Fill);

    // 1. Live Score Estimation Card (Felső rész)
    if appearance.show_score_estimation {
        let raw_diff_str = format_black_lead(state.live_raw_diff);
        let net_lead_str = format_black_lead(state.live_net_lead);

        let source_tag = match &state.live_score_source {
            ScoringSource::AiEngine(name) => format!("⚡ {name}"),
            ScoringSource::InternalEngine => "⚙ Int (Est)".to_string(),
        };

        let score_card = container(
            column![
                text("Score Est.").size(10).style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
                container(text(source_tag).size(9).style(|_| text::Style {
                    color: Some(ACCENT_BLUE)
                }),)
                .padding([1, 4])
                .style(surface_container),
                space().height(2.0),
                row![
                    text("Raw:").size(10).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    space().width(Length::Fill),
                    text(raw_diff_str).size(10).style(|_| text::Style {
                        color: Some(TEXT_PRIMARY)
                    }),
                ],
                row![
                    text("Komi:").size(10).style(|_| text::Style {
                        color: Some(TEXT_MUTED)
                    }),
                    space().width(Length::Fill),
                    text(format!("{:.1}", state.live_komi))
                        .size(10)
                        .style(|_| text::Style {
                            color: Some(TEXT_MUTED)
                        }),
                ],
                row![
                    text("Net:").size(11).style(|_| text::Style {
                        color: Some(ACCENT_GOLD)
                    }),
                    space().width(Length::Fill),
                    text(net_lead_str).size(11).style(|_| text::Style {
                        color: Some(ACCENT_GOLD)
                    }),
                ],
            ]
            .spacing(2)
            .align_x(Alignment::Center),
        )
        .padding(4)
        .width(Length::Fill)
        .style(surface_container);

        left_col = left_col.push(score_card);
    }

    if appearance.show_score_estimation && appearance.show_winrate_gauge {
        left_col = left_col.push(space().height(4.0));
    }

    // 2. Vertical Winrate Gauge (Alsó rész)
    if appearance.show_winrate_gauge {
        let b_wr = state.live_winrate_black.unwrap_or(0.5).clamp(0.0, 1.0);
        let w_wr = (1.0 - b_wr).clamp(0.0, 1.0);

        let w_pct_str = format!("○ {:.1}%", w_wr * 100.0);
        let b_pct_str = format!("● {:.1}%", b_wr * 100.0);

        let b_pct_portion = (b_wr * 100.0).round() as u16;
        let w_pct_portion = 100u16.saturating_sub(b_pct_portion);

        // Build the vertical bar: White portion at top, Black portion at bottom
        let bar_visual = container(
            column![
                container(space().width(Length::Fill).height(Length::Fill))
                    .width(Length::Fill)
                    .height(Length::FillPortion(w_pct_portion.max(1)))
                    .style(|_| container::Style {
                        background: Some(iced::Color::from_rgb(0.92, 0.92, 0.94).into()),
                        ..Default::default()
                    }),
                // 50% Midpoint Notch Line
                container(space().width(Length::Fill).height(1.0))
                    .width(Length::Fill)
                    .height(Length::Fixed(2.0))
                    .style(|_| container::Style {
                        background: Some(iced::Color::from_rgb(0.95, 0.77, 0.05).into()),
                        ..Default::default()
                    }),
                container(space().width(Length::Fill).height(Length::Fill))
                    .width(Length::Fill)
                    .height(Length::FillPortion(b_pct_portion.max(1)))
                    .style(|_| container::Style {
                        background: Some(iced::Color::from_rgb(0.12, 0.12, 0.14).into()),
                        ..Default::default()
                    }),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fixed(24.0))
        .height(Length::Fill)
        .style(|_| container::Style {
            border: iced::border::rounded(3)
                .width(1.0)
                .color(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.4)),
            ..Default::default()
        });

        let est_badge = if state.is_winrate_estimated {
            text("[Est.]").size(9).style(|_| text::Style {
                color: Some(TEXT_MUTED),
            })
        } else {
            text("[AI]").size(9).style(|_| text::Style {
                color: Some(ACCENT_GREEN),
            })
        };

        let gauge_col = column![
            text("Winrate").size(10).style(|_| text::Style {
                color: Some(TEXT_MUTED)
            }),
            est_badge,
            space().height(2.0),
            text(w_pct_str).size(10).style(|_| text::Style {
                color: Some(TEXT_PRIMARY)
            }),
            space().height(2.0),
            container(bar_visual)
                .height(Length::Fill)
                .align_x(Alignment::Center),
            space().height(2.0),
            text(b_pct_str).size(10).style(|_| text::Style {
                color: Some(TEXT_PRIMARY)
            }),
        ]
        .spacing(1)
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill);

        left_col = left_col.push(gauge_col);
    }

    container(left_col).style(card_container).into()
}

fn view_scoring_infobar<'a>(state: &'a PlayState) -> Element<'a, Message> {
    let source_text = state.scoring_source.label();
    let dead_count = state.dead_stones.len();

    let content = row![
        container(text("🟡 SCORING PHASE").size(12).style(|_| text::Style {
            color: Some(ACCENT_GOLD)
        }),)
        .padding([2, 6])
        .style(surface_container),
        text("Click stones to toggle Dead/Alive.")
            .size(12)
            .style(|_| text::Style {
                color: Some(TEXT_PRIMARY)
            }),
        if dead_count > 0 {
            text(format!("(Dead stones marked: {dead_count})"))
                .size(12)
                .style(|_| text::Style {
                    color: Some(ACCENT_RED),
                })
        } else {
            text("")
        },
        space().width(Length::Fill),
        container(text(source_text).size(11).style(|_| text::Style {
            color: Some(ACCENT_BLUE)
        }),)
        .padding([2, 6])
        .style(surface_container),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(content)
        .padding([4, 12])
        .width(Length::Fill)
        .style(surface_container)
        .into()
}

fn view_scoring_panel<'a>(state: &'a PlayState) -> Element<'a, Message> {
    let title = row![
        text("Game Scoring").size(15).style(|_| text::Style {
            color: Some(TEXT_PRIMARY)
        }),
        space().width(Length::Fill),
        container(
            text(state.scoring_source.label())
                .size(11)
                .style(|_| text::Style {
                    color: Some(ACCENT_BLUE)
                }),
        )
        .padding([2, 6])
        .style(surface_container),
    ]
    .align_y(Alignment::Center);

    let score_card = if let Some(ref score) = state.score_result {
        let winner_str = match score.winner {
            Some(StoneColor::Black) => format!("● Black Wins by {:.1}", score.margin),
            Some(StoneColor::White) => format!("○ White Wins by {:.1}", score.margin),
            None => "Draw / Jigo (0.0)".to_string(),
        };

        column![
            container(text(winner_str).size(15).style(|_| text::Style {
                color: Some(ACCENT_GOLD)
            }))
            .padding([6, 10])
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .style(surface_container),
            space().height(4.0),
            // Black breakdown
            row![
                text("● Black:").size(13).style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),
                space().width(Length::Fill),
                text(format!("{:.1} pts", score.black_total))
                    .size(13)
                    .style(|_| text::Style {
                        color: Some(TEXT_PRIMARY)
                    }),
            ],
            row![
                text(format!(
                    "  (Terr: {}, Caps: {})",
                    score.black_territory, score.black_prisoners
                ))
                .size(11)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
            ],
            space().height(2.0),
            // White breakdown
            row![
                text("○ White:").size(13).style(|_| text::Style {
                    color: Some(TEXT_PRIMARY)
                }),
                space().width(Length::Fill),
                text(format!("{:.1} pts", score.white_total))
                    .size(13)
                    .style(|_| text::Style {
                        color: Some(TEXT_PRIMARY)
                    }),
            ],
            row![
                text(format!(
                    "  (Terr: {}, Caps: {}, Komi: {:.1})",
                    score.white_territory, score.white_prisoners, score.komi
                ))
                .size(11)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
            ],
        ]
        .spacing(3)
    } else {
        column![
            text("Calculating score...")
                .size(13)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED)
                }),
        ]
    };

    let (suggestion_text, suggestion_color) = match &state.dead_stone_suggestion {
        DeadStoneSuggestion::None => (String::new(), TEXT_MUTED),
        DeadStoneSuggestion::Pending { .. } => (
            "Asking the engine which stones are dead...".to_string(),
            ACCENT_GOLD,
        ),
        DeadStoneSuggestion::Applied { engine, count: 0 } => {
            (format!("{engine} found no dead stones."), ACCENT_GREEN)
        }
        DeadStoneSuggestion::Applied { engine, count } => (
            format!("{engine} pre-marked {count} dead stone(s)."),
            ACCENT_GREEN,
        ),
    };
    let suggestion_line = (!suggestion_text.is_empty()).then(|| {
        text(suggestion_text).size(11).style(move |_| text::Style {
            color: Some(suggestion_color),
        })
    });

    let accept_btn = button(text("✓ Accept Score").size(13))
        .padding([8, 14])
        .width(Length::Fill)
        .style(primary_button)
        .on_press(Message::AcceptGameScore);

    let terr_toggle_label = if state.show_territory {
        "Hide Territories"
    } else {
        "Show Territories"
    };
    let terr_toggle_btn = button(text(terr_toggle_label).size(12))
        .padding([6, 12])
        .width(Length::Fill)
        .style(secondary_button(state.show_territory))
        .on_press(Message::ToggleTerritoryDisplay);

    let resume_btn = button(text("↩ Resume Match").size(12))
        .padding([6, 12])
        .width(Length::Fill)
        .style(secondary_button(false))
        .on_press(Message::ResumeGameFromScore);

    let panel_content = column![
        title,
        space().height(6.0),
        score_card,
        space().height(10.0),
        text("Mark Dead Stones:").size(12).style(|_| text::Style {
            color: Some(TEXT_MUTED)
        }),
    ]
    .push(suggestion_line)
    .push(
        text("Click a group on the board to toggle it between dead and alive.")
            .size(11)
            .style(|_| text::Style {
                color: Some(TEXT_MUTED),
            }),
    )
    .push(space().height(Length::Fill))
    .push(accept_btn)
    .push(terr_toggle_btn)
    .push(resume_btn)
    .spacing(6)
    .width(Length::Fill)
    .height(Length::Fill);

    container(panel_content)
        .padding(10)
        .width(Length::Fixed(280.0))
        .height(Length::Fill)
        .style(card_container)
        .into()
}

fn view_play_sidebar<'a>(
    game: &'a ActiveGame,
    engine_mgr: &'a EngineManager,
    state: &'a PlayState,
    config: &'a AppConfig,
) -> Element<'a, Message> {
    let history_tab_btn = button(text("Move History").size(13))
        .padding([5, 10])
        .style(secondary_button(state.active_tab == PlayTab::MoveHistory))
        .on_press(Message::SetPlayTab(PlayTab::MoveHistory));

    let console_tab_btn = button(text("Engine Console").size(13))
        .padding([5, 10])
        .style(secondary_button(state.active_tab == PlayTab::EngineConsole))
        .on_press(Message::SetPlayTab(PlayTab::EngineConsole));

    let tab_header = row![history_tab_btn, console_tab_btn].spacing(6);

    let tab_content: Element<'a, Message> = match state.active_tab {
        PlayTab::MoveHistory => view_move_history(game),
        PlayTab::EngineConsole => crate::views::console::view_engine_console(
            engine_mgr,
            state.console_target_slot,
            &state.gtp_input,
            game,
            config,
        ),
    };

    let panel_width = match state.active_tab {
        PlayTab::MoveHistory => Length::Fixed(280.0),
        PlayTab::EngineConsole => Length::Fixed(320.0),
    };

    container(
        column![tab_header, space().height(6.0), tab_content,]
            .spacing(4)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding(10)
    .width(panel_width)
    .height(Length::Fill)
    .style(card_container)
    .into()
}

fn view_move_history<'a>(game: &'a ActiveGame) -> Element<'a, Message> {
    let history_entries = build_move_history(game.tree(), game.board_size());

    if history_entries.is_empty() {
        return container(
            text("No moves played yet. Click on the board to play a move!")
                .size(13)
                .style(|_| text::Style {
                    color: Some(TEXT_MUTED),
                }),
        )
        .padding(16)
        .into();
    }

    let mut list_col = column![].spacing(4);

    for entry in history_entries {
        let is_active = entry.is_active;
        let color_icon = match entry.color {
            StoneColor::Black => "●",
            StoneColor::White => "○",
        };

        let move_label = format!("{}. {} {}", entry.move_number, color_icon, entry.move_text);

        let item_btn = button(text(move_label).size(13).style(move |_| text::Style {
            color: Some(if is_active { TEXT_PRIMARY } else { TEXT_MUTED }),
        }))
        .padding([4, 8])
        .width(Length::Fill)
        .style(secondary_button(is_active))
        .on_press(Message::NavigateTo(entry.node_id));

        list_col = list_col.push(item_btn);
    }

    scrollable(list_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
