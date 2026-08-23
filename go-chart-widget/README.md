# 📈 `go-chart-widget`

A fast, stateless, interactive Go (Baduk / Weiqi) winrate and score lead evaluation chart widget built for the [Iced](https://iced.rs) GUI library.

---

## 🌟 Key Features

- **⚡ High-Performance 2-Tier Caching:**
  - Uses `iced::widget::canvas::Cache` to cache evaluation curve paths, horizontal grid baselines, and territory background fills.
  - Interactive elements (live cursor tracking, move playhead bar, hover tooltips) render at a smooth 60+ FPS.
- **📊 Dual Evaluation Modes (`ChartMode`):**
  - `Winrate`: 0.0% to 100.0% normalized winrate curve from Black's perspective with 50% central equilibrium baseline and contrasting Black/White area fills.
  - `ScoreLead`: Dynamic point differential curve ($[-M, +M]$) with prominent $0.0$ balance baseline.
- **🚨 Inaccuracy, Mistake & Blunder Highlights:**
  - Automatically identifies and flags sharp winrate swings:
    - 🟡 **Inaccuracy:** 5% – 10% swing.
    - 🟠 **Mistake:** 10% – 20% swing.
    - 🔴 **Blunder:** > 20% swing.
- **🖱️ Rich Mouse Interaction:**
  - Emits `ChartEvent::Hovered(Option<usize>)` for real-time move number & evaluation tooltips.
  - Emits `ChartEvent::Clicked(usize)` enabling instant, 1-click jump to any move or tree branch.
- **🌲 Direct SGF / GameTree Data Integration:**
  - Build chart curves directly from `libgo-core` `GameTree` instances with `ChartData::from_game_tree(tree)` or `ChartData::from_active_branch(tree)`.

---

## 📦 Installation

Add `go-chart-widget` to your `Cargo.toml`:

```toml
[dependencies]
go-chart-widget = { path = "../go-chart-widget" }
iced = { version = "0.14", features = ["canvas", "svg"] }

# Optional: enable direct conversion from libgo-core GameTree
libgo-core = { path = "../libgo-core" }
```

---

## 💡 Usage Example

```rust
use iced::widget::container;
use iced::{Element, Length};
use go_chart_widget::{
    ChartCache, ChartData, ChartEvent, ChartMode, ChartTheme, ChartWidget,
};

#[derive(Debug, Clone)]
enum Message {
    Chart(ChartEvent),
}

struct EvaluationViewer {
    chart_data: ChartData,
    chart_cache: ChartCache,
    current_move: usize,
}

impl EvaluationViewer {
    fn view(&self) -> Element<'_, Message> {
        let chart = ChartWidget::new(&self.chart_data)
            .current_move(self.current_move)
            .mode(ChartMode::Winrate)
            .theme(ChartTheme::dark())
            .cache(&self.chart_cache)
            .on_event(Message::Chart)
            .height(Length::Fixed(120.0))
            .view();

        container(chart)
            .width(Length::Fill)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Chart(ChartEvent::Clicked(move_num)) => {
                self.current_move = move_num;
                // Navigate to node in GameTree...
            }
            Message::Chart(ChartEvent::Hovered(move_opt)) => {
                // Show tooltip for hovered move...
            }
        }
    }
}
```

---

## 🧪 Running Tests

```bash
# Run unit tests
cargo test -p go-chart-widget
```

---

## 📄 License

Dual-licensed under **MIT** or **Apache-2.0**.
