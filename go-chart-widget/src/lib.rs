//! # `go-chart-widget`
//!
//! A fast, stateless, interactive Go (Baduk / Weiqi) winrate and score lead evaluation chart widget for the [Iced](https://iced.rs) GUI library.
//!
//! ## Key Features
//! - **Stateless & Rule-Agnostic:** Purely a presentation and interaction canvas. Does not validate Go rules or enforce move logic.
//! - **High Performance Caching:** Employs `iced::widget::canvas::Cache` rendering. Static grid lines and evaluation curves are cached; interactive playheads and hover indicators update smoothly at 60+ FPS.
//! - **Dual Evaluation Modes:**
//!   - `Winrate`: 0.0% to 100.0% normalized scale from Black's perspective with 50.0% central baseline and contrasting Black/White shaded territory fills.
//!   - `ScoreLead`: Dynamic symmetric point scale ($[-M, +M]$) with prominent 0.0 balance baseline.
//! - **Mistake & Blunder Detection:** Automatically identifies and highlights Inaccuracies (5-10%), Mistakes (10-20%), and Blunders (>20%) with prominent markers on the curve.
//! - **Rich Mouse Interaction:** Emits `ChartEvent::Hovered(Option<usize>)` and `ChartEvent::Clicked(usize)` for instant game navigation and tooltip display.
//! - **Direct GameTree Integration:** Easily construct evaluation datasets from `libgo-core` `GameTree` instances via `ChartData::from_game_tree`.
//!
//! ## Quick Example
//! ```rust,no_run
//! use iced::widget::container;
//! use iced::{Element, Length};
//! use go_chart_widget::{ChartCache, ChartData, ChartDataPoint, ChartEvent, ChartMode, ChartTheme, ChartWidget};
//!
//! enum Message {
//!     Chart(ChartEvent),
//! }
//!
//! struct AppState {
//!     chart_data: ChartData,
//!     chart_cache: ChartCache,
//!     current_move: usize,
//! }
//!
//! fn view(state: &AppState) -> Element<'_, Message> {
//!     ChartWidget::new(&state.chart_data)
//!         .current_move(state.current_move)
//!         .mode(ChartMode::Winrate)
//!         .theme(ChartTheme::dark())
//!         .cache(&state.chart_cache)
//!         .on_event(Message::Chart)
//!         .height(Length::Fixed(120.0))
//!         .view()
//! }
//! ```

pub mod canvas;
pub mod events;
pub mod geom;
pub mod theme;
pub mod types;
pub mod widget;

pub use canvas::{ChartCache, ChartProgram, ChartProgramState};
pub use events::ChartEvent;
pub use geom::{ChartGeometry, ChartMargins};
pub use theme::ChartTheme;
pub use types::{
    ChartData, ChartDataPoint, ChartMode, DetectedMistake, MistakeSeverity,
};
pub use widget::ChartWidget;
