//! # `go-board-widget`
//!
//! A fast, stateless, interactive Go (Baduk / Weiqi) board widget for the [Iced](https://iced.rs) GUI library.
//!
//! ## Key Features
//! - **Stateless & Rule-Agnostic:** Purely a presentation and interaction canvas. Does not validate Go rules or enforce move logic.
//! - **High Performance Caching:** Employs two-tier `iced::widget::canvas::Cache` rendering. Static elements (wood, grid, star points, placed stones) are cached in memory; interactive elements (hover ghost stone, live arrows, AI heatmaps) update at 60+ FPS.
//! - **Proportional & Responsive:** Automatic geometry calculations adapt to window resizing, maintain strict 1:1 aspect ratios, and handle coordinate margins and hit testing.
//! - **Visual Layers & Annotations:**
//!   1. Base wood background, grid lines, star points, and GTP coordinates (A-T, 1-19).
//!   2. Placed stones (with realistic 3D radial highlights/shadows or flat modern styling).
//!   3. Hover preview / ghost stone.
//!   4. Geometric markers and SGF annotations (Circles, Triangles, Squares, Crosses, Text, Territory, contrasting Last-Move ring).
//!   5. Freehand lines, directed arrows, and region selections.
//!   6. AI policy & heatmap visualizations with color gradients and visit counts.
//! - **Rich Mouse & Keyboard Interaction:** Emits `BoardEvent` (`Hovered`, `Clicked`, `DragStarted`, `Dragged`, `DragEnded`, `DragCanceled`) along with active keyboard modifiers (Shift, Ctrl, Alt).
//!
//! ## Quick Example
//! ```rust,no_run
//! use iced::widget::container;
//! use iced::{Element, Length};
//! use go_board_widget::{BoardCache, BoardData, BoardEvent, BoardTheme, BoardWidget, Point, StoneColor};
//!
//! enum Message {
//!     Board(BoardEvent),
//! }
//!
//! struct AppState {
//!     board_data: BoardData,
//!     board_cache: BoardCache,
//! }
//!
//! fn view(state: &AppState) -> Element<'_, Message> {
//!     BoardWidget::new(&state.board_data)
//!         .cache(&state.board_cache)
//!         .theme(BoardTheme::kaya())
//!         .on_event(Message::Board)
//!         .view()
//! }
//! ```

pub mod canvas;
pub mod events;
pub mod geom;
pub mod markers;
pub mod state;
pub mod theme;
pub mod types;
pub mod widget;

pub use canvas::{BoardProgram, ProgramState};
pub use events::{BoardEvent, DragState};
pub use geom::{BoardGeometry, STAR_POINTS_13, STAR_POINTS_19, STAR_POINTS_9};
pub use markers::{FreehandShape, HeatmapPoint, Marker};
pub use state::{BoardCache, BoardData};
pub use theme::{BoardTheme, StoneRenderStyle};
pub use types::{BoardSize, Modifiers, MouseButton, Point, StoneColor};
pub use widget::BoardWidget;
