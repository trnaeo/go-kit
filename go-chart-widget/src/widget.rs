use iced::widget::canvas;
use iced::{Element, Length, Renderer, Theme};

use crate::canvas::{ChartCache, ChartProgram};
use crate::events::ChartEvent;
use crate::theme::ChartTheme;
use crate::types::{ChartData, ChartMode};

/// High-level builder widget for rendering an interactive Go evaluation chart in an Iced UI.
pub struct ChartWidget<'a, Message> {
    data: &'a ChartData,
    current_move: Option<usize>,
    mode: ChartMode,
    theme: ChartTheme,
    show_labels: bool,
    inaccuracy_threshold: f32,
    mistake_threshold: f32,
    blunder_threshold: f32,
    cache: Option<&'a ChartCache>,
    on_event: Option<Box<dyn Fn(ChartEvent) -> Message + 'a>>,
    width: Length,
    height: Length,
}

impl<'a, Message: 'a> ChartWidget<'a, Message> {
    /// Creates a new Go evaluation chart widget with the given dataset.
    pub fn new(data: &'a ChartData) -> Self {
        Self {
            data,
            current_move: None,
            mode: ChartMode::Winrate,
            theme: ChartTheme::default(),
            show_labels: true,
            inaccuracy_threshold: 0.05,
            mistake_threshold: 0.10,
            blunder_threshold: 0.20,
            cache: None,
            on_event: None,
            width: Length::Fill,
            height: Length::Fixed(120.0),
        }
    }

    /// Sets the current move indicator (Playhead) along the timeline.
    pub fn current_move(mut self, current_move: impl Into<Option<usize>>) -> Self {
        self.current_move = current_move.into();
        self
    }

    /// Sets the visualization mode (Winrate or ScoreLead).
    pub fn mode(mut self, mode: ChartMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the visual styling theme.
    pub fn theme(mut self, theme: ChartTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Configures whether axis labels and tick numbers are displayed.
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Sets the winrate drop threshold for Inaccuracies (default: 0.05 / 5%).
    pub fn inaccuracy_threshold(mut self, threshold: f32) -> Self {
        self.inaccuracy_threshold = threshold;
        self
    }

    /// Sets the winrate drop threshold for Mistakes (default: 0.10 / 10%).
    pub fn mistake_threshold(mut self, threshold: f32) -> Self {
        self.mistake_threshold = threshold;
        self
    }

    /// Sets the winrate drop threshold for Blunders (default: 0.20 / 20%).
    pub fn blunder_threshold(mut self, threshold: f32) -> Self {
        self.blunder_threshold = threshold;
        self
    }

    /// Attaches a canvas cache to optimize static grid and curve rendering.
    pub fn cache(mut self, cache: &'a ChartCache) -> Self {
        self.cache = Some(cache);
        self
    }

    /// Sets the event callback function for chart hover and click interactions.
    pub fn on_event(mut self, f: impl Fn(ChartEvent) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(f));
        self
    }

    /// Sets widget width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets widget height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Builds the widget into an `iced::Element`.
    pub fn view(self) -> Element<'a, Message, Theme, Renderer> {
        let mut program = ChartProgram::new(self.data);
        program.current_move = self.current_move;
        program.mode = self.mode;
        program.theme = self.theme;
        program.show_labels = self.show_labels;
        program.inaccuracy_threshold = self.inaccuracy_threshold;
        program.mistake_threshold = self.mistake_threshold;
        program.blunder_threshold = self.blunder_threshold;
        program.cache = self.cache;
        program.on_event = self.on_event;

        canvas(program)
            .width(self.width)
            .height(self.height)
            .into()
    }
}

impl<'a, Message: 'a> From<ChartWidget<'a, Message>> for Element<'a, Message, Theme, Renderer> {
    fn from(widget: ChartWidget<'a, Message>) -> Self {
        widget.view()
    }
}
