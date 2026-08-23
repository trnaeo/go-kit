use iced::widget::canvas;
use iced::{Element, Length, Renderer, Theme};

use crate::canvas::BoardProgram;
use crate::events::BoardEvent;
use crate::state::{BoardCache, BoardData};
use crate::theme::{BoardTheme, StoneRenderStyle};

/// High-level builder widget for rendering an interactive Go board in an Iced UI.
pub struct BoardWidget<'a, Message> {
    data: &'a BoardData,
    cache: Option<&'a BoardCache>,
    theme: BoardTheme,
    stone_style: StoneRenderStyle,
    on_event: Option<Box<dyn Fn(BoardEvent) -> Message + 'a>>,
    width: Length,
    height: Length,
}

impl<'a, Message: 'a> BoardWidget<'a, Message> {
    /// Creates a new Go board widget with the given presentation data.
    pub fn new(data: &'a BoardData) -> Self {
        Self {
            data,
            cache: None,
            theme: BoardTheme::kaya(),
            stone_style: StoneRenderStyle::Realistic3D,
            on_event: None,
            width: Length::Fill,
            height: Length::Fill,
        }
    }

    /// Attaches canvas caches for high performance static layer rendering.
    pub fn cache(mut self, cache: &'a BoardCache) -> Self {
        self.cache = Some(cache);
        self
    }

    /// Sets the board visual theme (wood background, lines, stone palette).
    pub fn theme(mut self, theme: BoardTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Sets the stone rendering style (3D realistic or flat modern).
    pub fn stone_style(mut self, style: StoneRenderStyle) -> Self {
        self.stone_style = style;
        self
    }

    /// Sets the event callback function for board user interactions.
    pub fn on_event(mut self, f: impl Fn(BoardEvent) -> Message + 'a) -> Self {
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
        let mut program = BoardProgram::new(self.data)
            .with_theme(self.theme)
            .with_stone_style(self.stone_style);

        if let Some(cache) = self.cache {
            program = program.with_cache(cache);
        }

        if let Some(on_event) = self.on_event {
            program.on_event = Some(on_event);
        }

        canvas(program)
            .width(self.width)
            .height(self.height)
            .into()
    }
}

impl<'a, Message: 'a> From<BoardWidget<'a, Message>> for Element<'a, Message, Theme, Renderer> {
    fn from(widget: BoardWidget<'a, Message>) -> Self {
        widget.view()
    }
}
