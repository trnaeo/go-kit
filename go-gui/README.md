# 🖥️ `go-gui`: Professional Go (Baduk / Weiqi) Desktop Client

The flagship desktop application of the `go-kit` ecosystem, built with pure Rust using the [Iced](https://iced.rs) GUI toolkit (The Elm Architecture).

---

## 🌟 Key Features

### 1. 🎮 Play Mode
- **Flexible Match Configurations:** Human vs. Human, Human vs. AI (e.g. GNU Go, KataGo), and autonomous Bot vs. Bot.
- **Natural Match Pacing:** Configurable bot move delay (100ms – 2.0s) simulating human deliberation.
- **Match Control:** Bot vs. Bot games begin with *Start Match* and can be paused and resumed at any time; engines can be stopped and restarted independently.
- **Endgame & Scoring Phase:** Automated dead stone detection and territory scoring with visual status overlays.

### 2. 🔍 Edit & Review Mode
- **2D Visual Game Tree:** Interactive canvas widget displaying the full branch structure of SGF files with one-click jump to any variation.
- **SGF Metadata & Comment Editor:** Live editing and synchronization of game info, player ranks, and node commentary.
- **Board Markup Tools:** Triangles, Squares, Circles, Crosses, Letter labels (A–Z), Number labels (1–99), and manual Stone Setup.

### 3. 🧠 Live KataGo AI Analysis
- **Candidate Move Badges:** Dynamic on-board badges showing predicted winrate (%), MCTS visit density, and point score lead.
- **PV Sequence Hover Preview:** Hovering over candidate moves reveals numbered ghost stones outlining the engine's principal variation sequence.
- **Territory Ownership Heatmap:** Real-time board overlay illustrating KataGo's territory ownership predictions.
- **Synchronized Evaluation Graph:** Dual-mode (Winrate / Score Lead) chart tracking game momentum across the active branch.

### 4. ⚙️ Engine Console & Diagnostics
- **Profile Management:** Register multiple Go engines (KataGo, Leela Zero, GNU Go) with custom executable paths, arguments, and timeout limits.
- **Connection Diagnostics:** One-click GTP connection tester with instant verification.
- **Real-Time Engine Console:** Live, bidirectional raw GTP communication log with slot filtering (`GEN`, `BLK`, `WHT`) and manual command line input.
- **Verbose Debug Logging:** Optional real-time stderr diagnostics for low-level protocol inspection.

---

## 🚀 Building & Running

```bash
# Run in release mode for optimal performance
cargo run --release -p go-gui

# Run in debug mode with verbose logging
cargo run -p go-gui
```

---

## ⚙️ Configuration

Application settings and engine profiles are stored in:
- **Linux / macOS:** `~/.config/go-gui/config.json`
- **Windows:** `%APPDATA%\go-gui\config.json`

Settings can be modified directly within the **CONFIG** tab in the application or by editing the JSON file.

---

## 🧪 Testing

```bash
# Run unit and integration tests
cargo test -p go-gui
```

---

## 📄 License

Dual-licensed under **MIT** or **Apache-2.0**.
