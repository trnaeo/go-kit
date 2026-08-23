//! # libgo-engine
//!
//! Safe process lifecycle controller, multi-threaded I/O buffer manager, and typed
//! GTP (Go Text Protocol) engine bridge for Go AI engines (KataGo, Leela Zero, GNU Go).
//!
//! ## Key Design Highlights
//! - **Decoupled Architecture:** Minimal dependencies. Zero dependency on `libgo-core`.
//! - **Standard Concurrency:** Uses native Rust threads (`std::thread`) and multi-producer,
//!   single-consumer channels (`std::sync::mpsc`) without heavy asynchronous runtimes like Tokio.
//! - **Safe Process Lifecycle & Zombie Prevention:** Guarantees proper child termination on `Drop`
//!   via graceful `quit`, timeout fallback to force `kill`, and mandatory OS `wait()` calls.
//! - **Buffered Shock Absorber:** Dedicated reader and writer threads prevent blocking GUI event loops
//!   (e.g., in `iced`) when AI engines output rapid evaluation bursts.
//! - **Parallel Multi-Engine Execution:** Spawn multiple concurrent engine instances on dedicated threads.
//!
//! ## Quick Start (Typed GTP Engine)
//!
//! ```no_run
//! # #[cfg(feature = "gtp")]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use libgo_engine::{Engine, GtpCommand, GtpResponse};
//! use std::time::Duration;
//!
//! // 1. Launch engine subprocess
//! let engine = Engine::start("katago")?;
//!
//! // 2. Send typed GTP command
//! engine.send(GtpCommand::ProtocolVersion)?;
//!
//! // 3. Receive typed GTP response
//! match engine.recv_timeout(Duration::from_secs(2))? {
//!     GtpResponse::Success { text, .. } => println!("Engine version: {text}"),
//!     GtpResponse::Error { message, .. } => eprintln!("Engine error: {message}"),
//!     _ => {}
//! }
//!
//! // Engine automatically shuts down when dropped
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "gtp"))]
//! # fn main() {}
//! ```
//!
//! ## Quick Start (Raw String Engine)
//!
//! ```no_run
//! use libgo_engine::{RawEngine, EngineConfig, StderrMode};
//! use std::time::Duration;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let config = EngineConfig::new("gnugo").arg("--mode").arg("gtp");
//!     let engine = RawEngine::start(config)?;
//!
//!     engine.send_line("name")?;
//!     let response = engine.recv_line_timeout(Duration::from_secs(1))?;
//!     println!("Response: {response}");
//!
//!     Ok(())
//! }
//! ```

pub mod config;
pub mod error;
pub mod raw;

#[cfg(feature = "gtp")]
pub mod gtp;

// Public re-exports
pub use config::{EngineConfig, StderrMode};
pub use error::EngineError;
pub use raw::{RawEngine, RawEngineController};

#[cfg(feature = "gtp")]
pub use gtp::{Engine, EngineHandle};

#[cfg(feature = "gtp")]
pub use libgo_gtp::{AnalysisInfo, Color, GtpCommand, GtpCommandLine, GtpResponse, MoveAnalysis, Vertex};
