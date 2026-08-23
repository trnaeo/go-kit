use iced::Point as PixelPoint;
use crate::types::{Modifiers, MouseButton, Point};

/// User interaction events emitted by the Go board widget to the main application.
#[derive(Debug, Clone, PartialEq)]
pub enum BoardEvent {
    /// The mouse cursor hovered over a valid intersection on the board (or moved off the board).
    Hovered(Option<Point>),
    /// Mouse click on an intersection.
    Clicked {
        point: Point,
        button: MouseButton,
        modifiers: Modifiers,
    },
    /// A drag gesture started from an intersection.
    DragStarted {
        point: Point,
        button: MouseButton,
        modifiers: Modifiers,
    },
    /// Mouse is being dragged across the board.
    Dragged {
        from: Point,
        to: Option<Point>,
        current_pixel: PixelPoint,
        modifiers: Modifiers,
    },
    /// Drag gesture successfully finished on a target intersection.
    DragEnded {
        from: Point,
        to: Point,
        button: MouseButton,
        modifiers: Modifiers,
    },
    /// Drag gesture was canceled (e.g. mouse left canvas, or Esc pressed).
    DragCanceled,
}

/// Internal state tracking active drag & drop operations (e.g. drawing arrows or line selections).
#[derive(Debug, Clone, PartialEq)]
pub struct DragState {
    pub start_point: Point,
    pub button: MouseButton,
    pub modifiers: Modifiers,
    pub start_pixel: PixelPoint,
    pub current_pixel: PixelPoint,
    pub target_point: Option<Point>,
}

impl DragState {
    pub fn new(
        start_point: Point,
        button: MouseButton,
        modifiers: Modifiers,
        start_pixel: PixelPoint,
    ) -> Self {
        Self {
            start_point,
            button,
            modifiers,
            start_pixel,
            current_pixel: start_pixel,
            target_point: Some(start_point),
        }
    }
}
