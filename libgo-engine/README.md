# libgo-engine

A lightweight, robust, thread-safe process controller, multi-threaded I/O buffer manager, and typed Go Text Protocol (GTP v2 & KataGo analysis) bridge for external Go AI engines (KataGo, Leela Zero, GNU Go).

---

## Key Features

- **🚀 Decoupled, Minimal-Dependency Architecture:**
  - **Zero dependency on `libgo-core`:** Keeps physical board models strictly separate from process and I/O management.
  - **Optional `libgo-gtp` integration (`gtp` feature):** The raw string process engine (`RawEngine`) works purely with Rust standard library primitives (`std::process`, `std::thread`, `std::sync::mpsc`).
- **🛡️ Safe Process Lifecycle & Zombie Prevention:**
  - Guaranteed child termination on `Drop` via graceful `Quit` command dispatch, timeout fallback to `kill()`, and mandatory OS `wait()` reaping to prevent zombie processes.
- **⚡ Native Rust Threading (Tokio-Free):**
  - Uses native `std::thread` and `std::sync::mpsc` channels to provide asynchronous non-blocking illusion without the overhead or complexity of heavy async runtimes.
- **🌊 Buffered Shock Absorber (GUI & Iced Ready):**
  - Dedicated writer and reader threads absorb high-frequency AI evaluation bursts (e.g. KataGo live search analysis), queuing typed responses safely until the GUI renders them.
  - Automated stderr draining prevents OS pipe buffer saturation and child process deadlocks.
- **🔀 Multi-Engine Parallelism:**
  - Fully isolated instances allow spawning multiple engine subprocesses simultaneously (e.g., background analysis and active opponent engines).

---

## Quick Start & Examples

Add `libgo-engine` to your `Cargo.toml`:

```toml
[dependencies]
libgo-engine = { path = "path/to/libgo-engine" }
```

### 1. High-Level Typed GTP Engine

```rust
use libgo_engine::{Engine, EngineConfig, GtpCommand, GtpResponse, Color, Vertex};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Launch engine subprocess
    let engine = Engine::start("katago")?;

    // 2. Query engine information
    engine.send(GtpCommand::ProtocolVersion)?;
    if let Ok(GtpResponse::Success { text, .. }) = engine.recv_timeout(Duration::from_secs(2)) {
        println!("GTP Protocol Version: {text}");
    }

    // 3. Play a move
    let vertex = Vertex::point('D', 4).unwrap();
    engine.send(GtpCommand::Play(Color::Black, vertex))?;

    // 4. Request KataGo real-time analysis stream
    engine.send(GtpCommand::KataAnalyze {
        interval_centis: Some(10),
        ownership: false,
    })?;

    while let Ok(response) = engine.recv_timeout(Duration::from_millis(500)) {
        match response {
            GtpResponse::Analyze(info) => {
                if let Some(best) = info.best_move() {
                    println!(
                        "Best move: {} (winrate: {:.1}%, visits: {})",
                        best.move_vertex,
                        best.winrate * 100.0,
                        best.visits
                    );
                }
            }
            GtpResponse::Success { text, .. } => {
                println!("Response: {text}");
                break;
            }
            _ => {}
        }
    }

    // Engine automatically shuts down cleanly on drop
    Ok(())
}
```

---

### 2. Splitting Channels for GUI Event Loops (e.g. `iced`)

```rust
use libgo_engine::{Engine, EngineConfig, GtpCommand, GtpResponse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = EngineConfig::new("gnugo").arg("--mode").arg("gtp");
    let engine = Engine::with_config(config)?;

    // Split into controller handle and raw MPSC channels
    let (mut handle, tx, rx) = engine.split();

    // Pass `tx` and `rx` to your GUI / background subscription
    tx.send(GtpCommand::Name)?;
    let name_resp = rx.recv()?;
    println!("Engine: {:?}", name_resp);

    // Shutdown when closing application
    handle.shutdown()?;
    Ok(())
}
```

---

### 3. Raw String Process Engine (`RawEngine`)

For custom protocols, testing, or environments without `libgo-gtp`:

```rust
use libgo_engine::{EngineConfig, RawEngine, StderrMode};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = EngineConfig::new("cat")
        .stderr_mode(StderrMode::Piped)
        .graceful_timeout(Duration::from_millis(500));

    let engine = RawEngine::start(config)?;

    engine.send_line("version")?;
    let reply = engine.recv_line_timeout(Duration::from_secs(1))?;
    println!("Received: {reply}");

    Ok(())
}
```

---

## Testing & Verification

Run all unit and integration tests:

```bash
cargo test -p libgo-engine
```

Run tests without default features (pure `RawEngine` mode):

```bash
cargo test -p libgo-engine --no-default-features
```

Run workspace verification and Clippy lints:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

---

## License

Dual-licensed under MIT OR Apache-2.0.
