use go_board_widget::{
    BoardCache, BoardData, BoardEvent, BoardSize, BoardTheme, BoardWidget, FreehandShape,
    HeatmapPoint, Marker, MouseButton, Point, StoneColor, StoneRenderStyle,
};
use iced::widget::{button, column, container, row, text, space};
use iced::{Element, Length};

pub fn main() -> iced::Result {
    iced::application(DemoApp::default, DemoApp::update, DemoApp::view)
        .window_size((850.0, 950.0))
        .title("Go Board Widget Demo")
        .run()
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    PlayStone,
    AddTriangle,
    AddSquare,
    AddCircle,
    AddText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThemeChoice {
    Kaya,
    ShinKaya,
    DarkSlate,
    FlatLight,
}

struct DemoApp {
    board_data: BoardData,
    board_cache: BoardCache,
    current_turn: StoneColor,
    tool_mode: ToolMode,
    theme_choice: ThemeChoice,
    stone_style: StoneRenderStyle,
    show_heatmap: bool,
    status_message: String,
}

#[derive(Debug, Clone)]
enum Message {
    Board(BoardEvent),
    SetBoardSize(u8),
    SetToolMode(ToolMode),
    SetTheme(ThemeChoice),
    ToggleStoneStyle,
    ToggleCoordinates,
    ToggleHeatmap,
    ClearBoard,
}

impl Default for DemoApp {
    fn default() -> Self {
        let mut app = Self {
            board_data: BoardData::new(BoardSize::Nineteen),
            board_cache: BoardCache::new(),
            current_turn: StoneColor::Black,
            tool_mode: ToolMode::PlayStone,
            theme_choice: ThemeChoice::Kaya,
            stone_style: StoneRenderStyle::Realistic3D,
            show_heatmap: false,
            status_message: "Ready. Left-click to place stone / marker, Shift+drag to draw arrows."
                .to_string(),
        };

        // Add some initial stones for demonstration
        app.board_data.stones = vec![
            (Point::new(3, 3), StoneColor::Black),
            (Point::new(15, 3), StoneColor::White),
            (Point::new(3, 15), StoneColor::White),
            (Point::new(15, 15), StoneColor::Black),
            (Point::new(16, 13), StoneColor::Black),
            (Point::new(14, 14), StoneColor::White),
        ];
        app.board_data.last_move = Some(Point::new(14, 14));
        app.board_data.markers = vec![
            (Point::new(3, 3), Marker::Triangle),
            (Point::new(15, 3), Marker::Square),
            (Point::new(9, 9), Marker::Text("K".to_string())),
        ];
        app
    }
}

impl DemoApp {
    fn update(&mut self, message: Message) {
        match message {
            Message::Board(event) => match event {
                BoardEvent::Hovered(point_opt) => {
                    if let Some(p) = point_opt {
                        if self.tool_mode == ToolMode::PlayStone && self.board_data.stone_at(p).is_none() {
                            self.board_data.ghost_stone = Some((p, self.current_turn));
                        } else {
                            self.board_data.ghost_stone = None;
                        }
                    } else {
                        self.board_data.ghost_stone = None;
                    }
                }
                BoardEvent::Clicked {
                    point,
                    button,
                    modifiers: _,
                } => {

                    match button {
                        MouseButton::Left => {
                            match self.tool_mode {
                                ToolMode::PlayStone => {
                                    if self.board_data.stone_at(point).is_none() {
                                        self.board_data.stones.push((point, self.current_turn));
                                        self.board_data.last_move = Some(point);
                                        self.current_turn = self.current_turn.opponent();
                                        self.board_cache.invalidate_stones();
                                        self.status_message = format!(
                                            "Placed {} stone at {}",
                                            !self.current_turn,
                                            point.to_gtp(self.board_data.size.size())
                                        );
                                    }
                                }
                                ToolMode::AddTriangle => {
                                    self.board_data.markers.retain(|(p, _)| *p != point);
                                    self.board_data.markers.push((point, Marker::Triangle));
                                }
                                ToolMode::AddSquare => {
                                    self.board_data.markers.retain(|(p, _)| *p != point);
                                    self.board_data.markers.push((point, Marker::Square));
                                }
                                ToolMode::AddCircle => {
                                    self.board_data.markers.retain(|(p, _)| *p != point);
                                    self.board_data.markers.push((point, Marker::Circle));
                                }
                                ToolMode::AddText => {
                                    self.board_data.markers.retain(|(p, _)| *p != point);
                                    self.board_data
                                        .markers
                                        .push((point, Marker::Text("A".to_string())));
                                }
                            }
                        }
                        MouseButton::Right => {
                            // Remove stone or marker at intersection
                            self.board_data.stones.retain(|(p, _)| *p != point);
                            self.board_data.markers.retain(|(p, _)| *p != point);
                            if self.board_data.last_move == Some(point) {
                                self.board_data.last_move = None;
                            }
                            self.board_cache.invalidate_stones();
                            self.status_message = format!(
                                "Cleared {}",
                                point.to_gtp(self.board_data.size.size())
                            );
                        }
                        _ => {}
                    }
                }
                BoardEvent::DragStarted { point, .. } => {
                    self.status_message = format!(
                        "Drawing arrow from {}",
                        point.to_gtp(self.board_data.size.size())
                    );
                }
                BoardEvent::DragEnded { from, to, .. } => {
                    if from != to {
                        self.board_data.shapes.push(FreehandShape::Arrow {
                            from,
                            to,
                            color: None,
                            width: Some(3.0),
                        });
                        self.status_message = format!(
                            "Added arrow: {} -> {}",
                            from.to_gtp(self.board_data.size.size()),
                            to.to_gtp(self.board_data.size.size())
                        );
                    }
                }
                BoardEvent::DragCanceled => {
                    self.status_message = "Drag canceled".to_string();
                }
                BoardEvent::Dragged { .. } => {}
            },
            Message::SetBoardSize(size) => {
                self.board_data.size = BoardSize::from(size);
                self.board_data.stones.clear();
                self.board_data.markers.clear();
                self.board_data.shapes.clear();
                self.board_data.heatmap.clear();
                self.board_data.last_move = None;
                self.board_cache.clear();
                self.status_message = format!("Switched to {size}x{size} board.");
            }
            Message::SetToolMode(mode) => {
                self.tool_mode = mode;
                self.board_data.ghost_stone = None;
            }
            Message::SetTheme(theme) => {
                self.theme_choice = theme;
                self.board_cache.clear();
            }
            Message::ToggleStoneStyle => {
                self.stone_style = match self.stone_style {
                    StoneRenderStyle::Realistic3D => StoneRenderStyle::FlatModern,
                    StoneRenderStyle::FlatModern => StoneRenderStyle::Realistic3D,
                };
                self.board_cache.invalidate_stones();
            }
            Message::ToggleCoordinates => {
                self.board_data.show_coordinates = !self.board_data.show_coordinates;
                self.board_cache.clear();
            }
            Message::ToggleHeatmap => {
                self.show_heatmap = !self.show_heatmap;
                if self.show_heatmap {
                    // Populate mock AI analysis
                    self.board_data.heatmap = vec![
                        (
                            Point::new(16, 2),
                            HeatmapPoint::new(0.68, 4500, 1.0).with_score_lead(4.2),
                        ),
                        (
                            Point::new(14, 2),
                            HeatmapPoint::new(0.58, 2200, 0.65).with_score_lead(1.8),
                        ),
                        (
                            Point::new(2, 5),
                            HeatmapPoint::new(0.48, 1100, 0.35).with_score_lead(-0.5),
                        ),
                        (
                            Point::new(16, 16),
                            HeatmapPoint::new(0.32, 450, 0.15).with_score_lead(-3.2),
                        ),
                    ];
                } else {
                    self.board_data.heatmap.clear();
                }
            }
            Message::ClearBoard => {
                self.board_data.stones.clear();
                self.board_data.markers.clear();
                self.board_data.shapes.clear();
                self.board_data.heatmap.clear();
                self.board_data.last_move = None;
                self.board_cache.clear();
                self.status_message = "Board cleared.".to_string();
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let current_theme = match self.theme_choice {
            ThemeChoice::Kaya => BoardTheme::kaya(),
            ThemeChoice::ShinKaya => BoardTheme::shin_kaya(),
            ThemeChoice::DarkSlate => BoardTheme::dark_slate(),
            ThemeChoice::FlatLight => BoardTheme::flat_light(),
        };

        let board_element = BoardWidget::new(&self.board_data)
            .cache(&self.board_cache)
            .theme(current_theme)
            .stone_style(self.stone_style)
            .on_event(Message::Board)
            .view();

        // Control sidebar
        let size_buttons = row![
            button(text("19x19")).on_press(Message::SetBoardSize(19)),
            button(text("13x13")).on_press(Message::SetBoardSize(13)),
            button(text("9x9")).on_press(Message::SetBoardSize(9)),
        ]
        .spacing(6);

        let tool_buttons = row![
            button(text("Play Stone")).on_press(Message::SetToolMode(ToolMode::PlayStone)),
            button(text("Triangle ▲")).on_press(Message::SetToolMode(ToolMode::AddTriangle)),
            button(text("Square ■")).on_press(Message::SetToolMode(ToolMode::AddSquare)),
            button(text("Circle ●")).on_press(Message::SetToolMode(ToolMode::AddCircle)),
            button(text("Text 'A'")).on_press(Message::SetToolMode(ToolMode::AddText)),
        ]
        .spacing(6);

        let theme_buttons = row![
            button(text("Kaya Wood")).on_press(Message::SetTheme(ThemeChoice::Kaya)),
            button(text("Shin-Kaya")).on_press(Message::SetTheme(ThemeChoice::ShinKaya)),
            button(text("Dark Slate")).on_press(Message::SetTheme(ThemeChoice::DarkSlate)),
            button(text("Flat Light")).on_press(Message::SetTheme(ThemeChoice::FlatLight)),
        ]
        .spacing(6);

        let options_buttons = row![
            button(text(if self.stone_style == StoneRenderStyle::Realistic3D {
                "Style: 3D Realistic"
            } else {
                "Style: Flat Modern"
            }))
            .on_press(Message::ToggleStoneStyle),
            button(text(if self.board_data.show_coordinates {
                "Coords: ON"
            } else {
                "Coords: OFF"
            }))
            .on_press(Message::ToggleCoordinates),
            button(text(if self.show_heatmap {
                "Heatmap: ON"
            } else {
                "Heatmap: OFF"
            }))
            .on_press(Message::ToggleHeatmap),
            button(text("Clear Board")).on_press(Message::ClearBoard),
        ]
        .spacing(6);

        let controls = column![
            text("Board Size:").size(14),
            size_buttons,
            text("Tool / Marker:").size(14),
            tool_buttons,
            text("Theme:").size(14),
            theme_buttons,
            text("Options:").size(14),
            options_buttons,
            space().height(10),
            text(format!("Status: {}", self.status_message)).size(13),
            text(format!("Next Move Turn: {}", self.current_turn)).size(13),
        ]
        .spacing(8);

        let content = column![
            container(board_element)
                .width(Length::Fill)
                .height(Length::FillPortion(5)),
            container(controls)
                .width(Length::Fill)
                .height(Length::FillPortion(2))
                .padding(12),
        ];

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
