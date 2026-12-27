# 🪨 `go-kit`: Modern Go (Baduk / Weiqi) Toolkit & Desktop Client

> **A modern, high-performance, modular Go (Baduk / Weiqi) ecosystem and desktop GUI application written entirely in pure Rust.**

<!-- ================================================================= -->
<!-- SCREENSHOT 1: HERO VIEW                                           -->
<!-- Suggested image: Full application window showing an active game   -->
<!-- in EDIT or PLAY mode with Kaya wood board, stones, live           -->
<!-- evaluation chart at the bottom, and Game Tree on the right panel. -->
<!-- File: assets/screenshot_hero.png                                  -->
<!-- ================================================================= -->
<p align="center">
  <img src="assets/screenshot_hero.png" alt="go-kit Desktop Interface" width="900">
</p>

---

## 🤖 Built with Google Antigravity & Gemini 3.7 Flash

This entire project was **vibe coded** from scratch using **[Google Antigravity](https://deepmind.google/technologies/antigravity/)** powered by the **Gemini 3.7 Flash** model.

### *Why you should give this "vibe-coded" project a serious look:*
Many AI-generated repositories are simple, fragile prototypes. `go-kit` is deliberately engineered to be the exact opposite — **production-grade, robust, and mathematically sound**:

- 🛡️ **Zero `unsafe` Code & 100% Memory Safe:** Clean, idiomatic Rust with **0 compiler warnings** (`cargo check --workspace` is completely clean).
- 🧪 **Test-Driven from Day One:** Backed by **14 test suites and over 100 unit & integration tests** verifying the most complex corner cases of Go:
  - Positional superko and suicide rule handling.
  - Multi-stone chain captures and incremental Zobrist hash invariants.
  - Benson's algorithm and Tromp-Taylor territory scoring.
  - Full recursive SGF variation tree roundtripping.
  - Nom-based Go Text Protocol (GTP v2) streaming parser tokenization.
- ⚡ **Battle-Tested with Real AI Engines:** Seamlessly drives state-of-the-art Go engines like **[KataGo](https://github.com/lightvector/KataGo)** (continuous streaming analysis, candidate badges, territory ownership heatmaps, hoverable PV sequences) and **GNU Go**.
- 🚀 **Native 60+ FPS Performance:** Sub-millisecond bitboard rule evaluations combined with hardware-accelerated 2D canvas rendering via [Iced](https://iced.rs).

---

## 📦 Workspace Architecture & Crates

`go-kit` is structured as a clean, decoupled Cargo workspace of specialized crates. You can use the GUI out of the box, or embed the individual libraries into your own Go-related Rust projects:

| Crate | Purpose & Highlights |
| :--- | :--- |
| [**`go-gui`**](./go-gui) | The flagship desktop application built with [Iced](https://iced.rs) (Elm Architecture). Features Play Mode, Edit/Review Mode, GameTree explorer, SGF editor, reactive player clocks, and live KataGo AI analysis. |
| [**`go-board-widget`**](./go-board-widget) | High-performance, 2-tier cached 2D Iced Canvas Go board widget with 6 visual layers (Realistic 3D / Flat stones, wood themes, candidate move badges, ghost stones, freehand annotations). |
| [**`go-chart-widget`**](./go-chart-widget) | Interactive live winrate & score lead evaluation graph widget with hover tooltips and direct game tree branch navigation. |
| [**`libgo-core`**](./libgo-core) | Core game domain logic: Bitboard representation, Zobrist hashing, Japanese/Chinese/Tromp-Taylor rules, Fischer/Byo-Yomi/Canadian TimeControl state machines, Arena GameTree AST, and SGF parser/serializer. |
| [**`libgo-gtp`**](./libgo-gtp) | Strongly-typed, RFC-compliant Go Text Protocol (GTP v2) parser and serializer written with [Nom](https://github.com/rust-bakery/nom), featuring real-time KataGo/Leela Zero live analysis streaming extensions. |
| [**`libgo-engine`**](./libgo-engine) | Safe, cross-platform subprocess lifecycle manager for GTP engines, async multi-threaded non-blocking I/O pipes, real-time diagnostics logging, and graceful shutdown. |

---

## 🌟 Key Application Features

### 1. 🎮 Play Mode (Human vs. Human, Human vs. AI, Bot vs. Bot)
- Play against external Go engines (KataGo, GNU Go) or local human opponents.
- Configurable bot move pacing delay (100ms – 2.0s) for natural gameplay rhythm.
- Automatic pass, resign, handicap, komi, and territory scoring support.

---

### 2. 🧠 Live AI Continuous Analysis (KataGo Integration)
- **Candidate Move Badges:** Real-time visual badges on board intersections displaying winrate percentage, score lead, and simulation playout density.
- **PV Sequence Preview:** Hovering over any candidate move dynamically previews the Principal Variation (best continuation sequence) with numbered sequence markers on the board.
- **Territory Ownership Heatmap:** Real-time display of KataGo's board-wide territory ownership predictions with translucent black and white territory markers.
- **Evaluation Graph:** Real-time synchronized winrate curve and score lead chart tracking the progress of the game branch.

<!-- ================================================================= -->
<!-- SCREENSHOT 2: AI CONTINUOUS ANALYSIS & HEATMAPS                   -->
<!-- Suggested image: Close-up of the Go board showing KataGo live     -->
<!-- analysis with Candidate Move badges (% winrate & playouts),       -->
<!-- Territory Ownership Heatmap (small black/white squares on empty   -->
<!-- intersections), and numbered PV sequence markers on stone hover.  -->
<!-- File: assets/screenshot_analysis.png                              -->
<!-- ================================================================= -->
<p align="center">
  <img src="assets/screenshot_analysis.png" alt="KataGo Live Analysis, Territory Heatmaps & PV Variations" width="850">
</p>

---

### 3. 🌲 SGF Game Tree & Review Mode
- Full 2D visual GameTree rendering showing mainline and branching variations.
- SGF metadata and comment editor with instant tree synchronization.
- Rich board annotations: Letters (A–Z), Numbers (1–99), Triangles, Squares, Circles, Crosses, and territory markers.
- Fast navigation: Jump to start, step forward/backward, jump to end, or click any node on the tree or chart.

<!-- ================================================================= -->
<!-- SCREENSHOT 3: GAME TREE & SGF REVIEW                              -->
<!-- Suggested image: Right sidebar showing the 2D GameTree widget     -->
<!-- with multiple branching lines, current node highlighted, and the  -->
<!-- bottom evaluation chart + comment editing panel.                  -->
<!-- File: assets/screenshot_tree_sgf.png                              -->
<!-- ================================================================= -->
<p align="center">
  <img src="assets/screenshot_tree_sgf.png" alt="Interactive Game Tree & SGF Editor" width="850">
</p>

---

### 4. ⏱️ Time Controls & Player Clocks
- **Supported Timing Systems:**
  - **Sudden Death:** Fixed main time countdown.
  - **Fischer (Bonus):** Main time plus bonus increment seconds added after each move.
  - **Japanese Byo-Yomi:** Main time followed by overtime periods (countdown resets on move).
  - **Canadian Overtime:** Main time followed by a stone quota within fixed period durations.
- **SGF & GTP Interoperability:** Full SGF persistence with root `TM` and `OT` properties, move-by-move `BL`/`WL` and `OB`/`OW` timestamps, and GTP `time_settings` / `time_left` engine synchronization.
- **Header HUD Clocks:** Reactive 100ms timer with active turn indicators, urgent/byo-yomi warning badges, and quick pause/resume controls.
- **Match-Level Editing:** Edit time controls per game in Edit Mode (Game Info) or configure default templates in Settings.

---

### 5. 🎨 Themes & Custom Visual Styles
- **Board Wood Themes:** Classic Kaya, Light Shin-Kaya, Dark Slate, and Minimalist Flat Light.
- **Stone Styling:** Realistic 3D radial lighting with soft drop shadows or Modern Flat vector styling.
- **Coordinates & HUD:** Optional GTP coordinate labels (A–T, 1–N), live winrate gauge, and territory overlay toggles.

<!-- ================================================================= -->
<!-- SCREENSHOT 4: BOARD THEMES & STONE STYLES                         -->
<!-- Suggested image: Showcase/grid showing different board themes     -->
<!-- (Kaya Wood, Shin-Kaya, Dark Slate, Flat Light) and 3D vs Flat     -->
<!-- stone render styles.                                              -->
<!-- File: assets/screenshot_themes.png                                -->
<!-- ================================================================= -->
<p align="center">
  <img src="assets/screenshot_themes.png" alt="Board Themes and Stone Render Styles" width="850">
</p>

---

### 6. 🛠️ Engine Management & Diagnostics
- Profile manager for external Go engines (executable path, CLI arguments, working directory, timeout limits).
- Built-in GTP connection tester with instant status reporting.
- Interactive Engine Console with raw GTP communication logging and slot routing (`GEN`, `BLK`, `WHT`).
- Verbose GTP debug logging toggle for real-time stderr communication inspection.

<!-- ================================================================= -->
<!-- SCREENSHOT 5: ENGINE MANAGEMENT & GTP CONSOLE                     -->
<!-- Suggested image: Engine Console tab showing GTP communication     -->
<!-- logs with slot filters, engine connection test status, and the    -->
<!-- manual command input line.                                        -->
<!-- File: assets/screenshot_console.png                               -->
<!-- ================================================================= -->
<p align="center">
  <img src="assets/screenshot_console.png" alt="Engine Console & GTP Diagnostics" width="850">
</p>

---

## 🚀 Quickstart

### Prerequisites
- **Rust Toolchain:** Stable Rust 1.80+ (with Cargo).
- **Go Engines (Optional for AI features):**
  - [KataGo](https://github.com/lightvector/KataGo) (for live neural network analysis).
  - [GNU Go](https://www.gnu.org/software/gnugo/) (for classic bot play).

### Build & Run the GUI

```bash
# Clone the repository
git clone https://github.com/grxb/go-kit.git
cd go-kit

# Run the desktop application in release mode
cargo run --release -p go-gui
```

### Running Tests

To verify that all game rules, GTP parsers, and SGF roundtrips pass on your machine:

```bash
# Run all workspace unit and integration tests
cargo test --workspace

# Verify clean compilation
cargo check --workspace
```

---

## ⚙️ Configuration

Application settings, engine profiles, and theme preferences are automatically persisted to:

- **Linux / macOS:** `~/.config/go-gui/config.json`
- **Windows:** `%APPDATA%\go-gui\config.json`

Example default configuration:

```json
{
  "rules": {
    "board_size": 19,
    "komi": 6.5,
    "handicap": 0,
    "ruleset": "japanese"
  },
  "appearance": {
    "theme": "Kaya",
    "stone_style": "Realistic3D",
    "show_coordinates": true,
    "show_score_estimation": true,
    "show_winrate_gauge": true,
    "heatmap_opacity": 0.85
  },
  "engines": [
    {
      "name": "KataGo (Default)",
      "executable": "katago",
      "args": "gtp",
      "working_dir": null,
      "timeout_ms": 15000
    },
    {
      "name": "GNU Go",
      "executable": "gnugo",
      "args": "--mode gtp",
      "working_dir": null,
      "timeout_ms": 5000
    }
  ],
  "active_engine_index": 0,
  "players": {
    "black_engine_index": null,
    "white_engine_index": null
  },
  "system": {
    "default_player_black": "Black",
    "default_player_white": "White",
    "auto_save_seconds": 0,
    "bot_move_delay_ms": 500,
    "record_analysis_in_play": true,
    "record_internal_score_if_no_ai": true,
    "debug_gtp_logging": false
  }
}
```

---

## 📊 Codebase Statistics (Lines of Code)

For curious developers and AI research enthusiasts, here is the exact breakdown of Lines of Code (LoC) across all workspace crates:

| Crate | Primary Role | Source (`src/`)* | Integration Tests (`tests/`)* | **Total (Net SLOC)** | Total (Gross LOC)** |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **`libgo-core`** | Go Rules, Bitboards, Zobrist, SGF & GameTree | 2,597 lines | 81 lines | **2,678 lines** | 3,303 lines |
| **`libgo-gtp`** | Nom GTP v2 & KataGo analysis parser/serializer | 1,426 lines | 389 lines | **1,815 lines** | 2,154 lines |
| **`libgo-engine`** | Thread-safe engine supervisor & I/O buffers | 688 lines | 195 lines | **883 lines** | 1,172 lines |
| **`go-board-widget`** | 2D hardware-accelerated Iced board widget & layers | 1,417 lines | 161 lines | **1,578 lines** | 1,992 lines |
| **`go-chart-widget`** | Evaluation chart widget (Winrate / Score Lead) | 1,053 lines | 130 lines | **1,183 lines** | 1,592 lines |
| **`go-gui`** | Flagship desktop client (Play, Edit, AI, Tree) | 6,021 lines | — | **6,021 lines** | 7,063 lines |
| **TOTAL** | | **13,202 lines** | **956 lines** | **14,158 lines** | **17,276 lines** |

> **Notes:**
> - `*` **Net Source Lines of Code (SLOC):** Executable Rust code lines excluding blank lines and pure comment lines.
> - `**` **Gross Lines of Code (LOC):** Total file length including in-depth rustdoc documentation comments and structural spacing.
> - Embedded unit tests (`#[cfg(test)]` modules) are contained directly within the `src/` source files, while the `tests/` column tracks external integration and end-to-end test suites.

---

## 📄 License

This project is licensed under the **MIT License** (or Apache-2.0 at your option). See [LICENSE](LICENSE) for details.
