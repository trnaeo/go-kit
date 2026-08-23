//! # libgo-gtp
//!
//! A pure, zero-I/O, standalone, type-safe Go Text Protocol (GTP v2 and KataGo / Leela Zero analysis)
//! parsing and serialization crate in Rust.
//!
//! ## Key Features
//! - **Pure Data Transformation:** Transforms strings to typed Rust enums and vice versa. Zero side-effects, no threads, no subprocesses.
//! - **Type-Safe AST:** [`Color`], [`Vertex`], [`GtpCommand`], [`GtpCommandLine`], [`GtpResponse`], and [`AnalysisInfo`].
//! - **J-Rule Hardware Enforcement:** Coordinate conversions and parsers strictly enforce skipping the letter `'I'`.
//! - **nom Combinators:** Fast, robust, composable parser for commands, standard responses (`=`, `?`), and streaming AI evaluations (`info move ...`).
//! - **Full Roundtrip Serialization:** [`fmt::Display`](std::fmt::Display) implementations formatting standard GTP v2 text.
//!
//! ## Quick Start
//!
//! ```rust
//! use libgo_gtp::{GtpCommand, GtpResponse, Color, Vertex, parse_line, parse_command_str};
//!
//! // 1. Generating a GTP command
//! let cmd = GtpCommand::Play(Color::Black, Vertex::point('D', 4).unwrap());
//! assert_eq!(cmd.to_string(), "play B D4");
//!
//! // 2. Parsing a response line from a Go engine
//! let response = parse_line("=42 D4\n\n").unwrap();
//! assert_eq!(
//!     response,
//!     GtpResponse::Success {
//!         id: Some(42),
//!         text: "D4".to_string()
//!     }
//! );
//!
//! // 3. Parsing real-time KataGo analysis stream
//! let analysis_line = "info move D16 visits 1500 winrate 5420 scoreLead 2.3 pv D16 Q4";
//! if let GtpResponse::Analyze(info) = parse_line(analysis_line).unwrap() {
//!     let best = info.best_move().unwrap();
//!     assert_eq!(best.move_vertex, Vertex::Point('D', 16));
//!     assert_eq!(best.visits, 1500);
//!     assert!((best.winrate - 0.542).abs() < 1e-3);
//!     assert_eq!(best.score_lead, Some(2.3));
//! }
//! ```

pub mod ast;
pub mod error;
pub mod interop;
pub mod parser;
pub mod serializer;

// Public re-exports
pub use ast::{
    AnalysisInfo, Color, GtpCommand, GtpCommandLine, GtpResponse, MoveAnalysis, RootAnalysisInfo,
    Vertex,
};
pub use error::ParseError;
pub use parser::{
    parse_analysis_line, parse_analysis_str, parse_color, parse_command, parse_command_line,
    parse_command_str, parse_coord, parse_header, parse_line, parse_move_analysis, parse_response,
    parse_vertex,
};
