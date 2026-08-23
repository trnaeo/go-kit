# `go-board-widget`

A fast, stateless, interactive Go (Baduk / Weiqi) board widget built for the [Iced](https://iced.rs) GUI library.

---

## 🌟 Features

- **⚡ High Performance 2-Tier Caching:**
  - Employs `iced::widget::canvas::Cache` to cache static components (wood background, $N \times N$ grid, hoshi star points, GTP coordinate labels, and placed stones).
  - Only dynamic/interactive elements (hover ghost stones, drag gestures, arrows, AI policy heatmaps) are redrawn each frame, guaranteeing smooth 60+ FPS interaction.
- **📐 Geometrically Adaptive & Responsive:**
  - Preserves strict 1:1 square aspect ratio centered within rectangular layouts.
  - Automatically calculates cell spacing, star points, stone radius, and click hitbox tolerances.
- **🎨 6 Visual Z-Index Layers:**
  1. **Base Layer:** Wood board background (Kaya, Shin-Kaya, Dark Slate, Flat Light), grid lines, star points (hoshi), coordinate labels (A–T omitting 'I', 1–N).
  2. **Placed Stones Layer:** Black and White stones with Realistic 3D radial highlights/shadows or Flat Modern styling.
  3. **Ghost Stone Layer:** Semi-transparent preview under cursor showing the active player's next move.
  4. **Markers & Annotations:** Geometric markers (Circle, Triangle, Square, Cross, Text labels, Territory indicators) with automatic high-contrast coloring and inner Last-Move ring indicator.
  5. **Freehand Shapes:** Directed arrows, lines, and selection bounding boxes with live drag previews.
  6. **AI Heatmap Layer:** Win rate color gradients (Red -> Yellow -> Blue) with playout-scaled circular badges and score lead labels.
- **🖱️ Rich Interaction Model:**
  - Emits `BoardEvent` (`Hovered`, `Clicked`, `DragStarted`, `Dragged`, `DragEnded`, `DragCanceled`) along with keyboard modifier keys (Shift, Ctrl, Alt).
- **🧩 Zero Game Logic & Modularity:**
  - Completely decoupled from Go rules, engines, and GTP.
  - Optional `libgo-core` feature for zero-cost `From` / `Into` conversions with `libgo_core::coord::Point` and `libgo_core::color::Color`.

---

## 📦 Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
go-board-widget = { path = "../go-board-widget" }
iced = { version = "0.14", features = ["canvas", "svg", "advanced"] }

# Optional: enable direct conversion with libgo-core
# go-board-widget = { path = "../go-board-widget", features = ["libgo-core"] }
```

---

## 🚀 Quick Start

```rust,no_run
use go_board_widget::{
    BoardCache, BoardData, BoardEvent, BoardSize, BoardTheme, BoardWidget, Point, StoneColor,
};
use iced::widget::container;
use iced::{Element, Length};

#[derive(Debug, Clone)]
enum Message {
    Board(BoardEvent),
}

struct MyApp {
    board_data: BoardData,
    board_cache: BoardCache,
}

impl Default for MyApp {
    fn default() -> Self {
        let mut board_data = BoardData::new(BoardSize::Nineteen);
        board_data.stones.push((Point::new(3, 3), StoneColor::Black));
        board_data.stones.push((Point::new(15, 3), StoneColor::White));
        board_data.last_move = Some(Point::new(15, 3));

        Self {
            board_data,
            board_cache: BoardCache::new(),
        }
    }
}

impl MyApp {
    fn update(&mut self, message: Message) {
        match message {
            Message::Board(event) => match event {
                BoardEvent::Clicked { point, button, .. } => {
                    println!("Clicked on {point:?} with {button:?}");
                }
                BoardEvent::Hovered(point_opt) => {
                    // Update hover preview
                    self.board_data.ghost_stone = point_opt.map(|p| (p, StoneColor::Black));
                }
                _ => {}
            },
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let board = BoardWidget::new(&self.board_data)
            .cache(&self.board_cache)
            .theme(BoardTheme::kaya())
            .on_event(Message::Board)
            .view();

        container(board)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
```

---

## 🎮 Running the Interactive Demo

To test all widget capabilities (sizing, stone placement, markers, arrows, AI heatmap, themes):

```bash
cargo run --example interactive_board -p go-board-widget
```

---

## 🧪 Testing

```bash
# Run all unit and geometry tests
cargo test -p go-board-widget --all-targets

# Run tests with libgo-core feature enabled
cargo test -p go-board-widget --features libgo-core
```
