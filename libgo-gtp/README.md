# libgo-gtp

A pure, zero-I/O, standalone, type-safe Go Text Protocol (GTP v2 and KataGo / Leela Zero analysis) parser and serializer in Rust.

## Features

- **Pure Data Transformation:** Transforms strings to strongly-typed Rust AST enums and back. Zero I/O, no threading, no side-effects.
- **Type-Safe AST:** [`Color`], [`Vertex`], [`GtpCommand`], [`GtpCommandLine`], [`GtpResponse`], and [`AnalysisInfo`].
- **J-Rule Hardware Enforcement:** Coordinate conversions strictly enforce skipping the letter `'I'` in columns (`A-H` -> `0-7`, `J-Z` -> `8-24`).
- **nom Combinators:** Fast, robust, composable parser for commands, standard engine responses (`=`, `?`), comments (`#`), and streaming AI evaluations (`info move ...`).
- **KataGo / Leela Zero Real-Time Analysis:** Full parsing of real-time engine evaluation streams including winrates, visit counts, score lead, score mean, standard deviation, prior probabilities, rank order, and Principal Variations (`pv`).
- **Full Roundtrip Serialization:** Standard [`fmt::Display`](std::fmt::Display) formatting for all commands and responses adhering to GTP v2 specifications.
- **Optional Core Interoperability:** Optional `interop` feature for seamless conversion between `libgo-gtp` types and `libgo-core` coordinates/moves.

## Usage Example

```rust
use libgo_gtp::{GtpCommand, GtpResponse, Color, Vertex, parse_line, parse_command_str};

// 1. Generating a standard GTP command
let cmd = GtpCommand::Play(Color::Black, Vertex::point('D', 4).unwrap());
assert_eq!(cmd.to_string(), "play B D4");

// 2. Parsing a response from a Go engine
let response = parse_line("=42 D4\n\n").unwrap();
assert_eq!(
    response,
    GtpResponse::Success {
        id: Some(42),
        text: "D4".to_string()
    }
);

// 3. Parsing real-time KataGo analysis stream
let analysis_line = "info move D16 visits 1500 winrate 5420 scoreLead 2.3 pv D16 Q4";
if let GtpResponse::Analyze(info) = parse_line(analysis_line).unwrap() {
    let best = info.best_move().unwrap();
    assert_eq!(best.move_vertex, Vertex::Point('D', 16));
    assert_eq!(best.visits, 1500);
    assert!((best.winrate - 0.542).abs() < 1e-3);
    assert_eq!(best.score_lead, Some(2.3));
}
```

## Running Tests

```bash
# Run standalone tests
cargo test -p libgo-gtp

# Run with all optional features (including libgo-core interop)
cargo test -p libgo-gtp --all-features
```

## License

Dual-licensed under MIT OR Apache-2.0.
