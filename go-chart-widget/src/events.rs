/// Interaction events produced by the `ChartWidget` canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartEvent {
    /// Mouse hovered over a move on the chart timeline, or `None` if the cursor left the plot area.
    Hovered(Option<usize>),
    /// User clicked on a specific move number on the timeline.
    Clicked(usize),
}
