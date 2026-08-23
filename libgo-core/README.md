# libgo-core

A high-performance, zero-allocation Go (Baduk / Weiqi) engine core library written in Rust.

Designed for AI engines, GUI clients, SGF analysis tools, and game servers. It has **zero external runtime dependencies** and strictly separates the fast physical board layer from tree ASTs and rule systems.

---

## Key Features

- **⚡ Const-Generic Bitboard Representation (`Board<N, WORDS>`):**
  - Zero dynamic heap allocations in the physical layer.
  - Sized at compile-time for standard and custom board sizes: `Board9` (2 words), `Board13` (3 words), `Board19` (6 words).
  - Precomputed boundary masks preventing bit-wrapping across board edges.
  - Hardware-friendly bitwise operations, fast chain flood-fills, and liberty dilation.
- **🔒 Zobrist Hashing:**
  - Fast $O(1)$ XOR incremental hashing for stones, side-to-move, and Ko points.
- **⚖️ Go Rules & Scoring Engine:**
  - Group captures, suicide prohibition, simple Ko, Positional & Situational Superko.
  - Territory (Japanese) and Area (Chinese / AGA / Tromp-Taylor) scoring calculations.
- **🌳 Flat-Memory Arena Game Tree (`GameTree`):**
  - Contiguous `Vec<Node>` arena storage.
  - $O(1)$ branch and variation additions, variation promotion (`promote_variation`), and public tree iterators (`MainLineIter`, `ChildrenIter`, `PathIter`).
- **📜 SGF FF[4] Parser & Serializer:**
  - Robust import and export of SGF trees with variation branches, annotations, comments, and AI metadata (Winrate, ScoreLead, Visits).
- **🎮 High-Level Game Coordinator (`Game<N, WORDS>`):**
  - Ties together the physical board, game tree, rule validation, undo/redo history navigation, and end-game detection (consecutive passes / resignation).

---

## Quick Start & Examples

Add `libgo-core` to your `Cargo.toml`:

```toml
[dependencies]
libgo-core = { path = "path/to/libgo-core" }
```

### 1. Working with the Physical `Board`

The [`Board`](src/board/board.rs) represents the immediate physical state of the grid with zero allocations.

```rust
use libgo_core::{Board19, Color, Move, Point};

fn main() {
    let mut board = Board19::default();

    // Play a stone for Black at tengen (center point: 9, 9)
    let center = Point::new(9, 9);
    let result = board.play_move(Move::Place(center)).expect("Legal move");

    println!("Turn is now: {:?}", board.turn); // White
    println!("Black stones count: {}", board.black.count_ones()); // 1

    // Check if an intersection is occupied or legal
    assert_eq!(board.color_at(center), Some(Color::Black));
    assert!(!board.is_legal(Move::Place(center))); // Occupied point is illegal

    // Inspect captures and Ko points
    println!("Prisoners captured: {}", result.captured_count);
    if let Some(ko) = board.ko_point {
        println!("Active Ko at: {ko}");
    }
}
```

---

### 2. Working with the `GameTree` (SGF AST)

[`GameTree`](src/tree/arena.rs) manages tree branches and variations in a contiguous memory arena.

```rust
use libgo_core::{Color, GameTree, Move, Point, PropertyKey, PropertyValue};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse an SGF string directly into a GameTree
    let sgf = "(;SZ[19]KM[6.5]C[Root node];B[pd](;W[dp];B[pp])(;W[dd];B[cp]))";
    let mut tree = GameTree::from_sgf(sgf)?;

    println!("Total nodes in arena: {}", tree.len());

    // Iterate over the main line
    for node in tree.mainline() {
        if let Some(comment) = node.comment() {
            println!("Comment: {comment}");
        }
    }

    // Add a new move variation to the current node
    let new_node = tree.play_move(Color::Black, Move::Place(Point::new(3, 3)), 19);

    // Attach analysis properties (e.g. AI winrate or comment)
    tree.get_node_mut(new_node).unwrap().set_property(
        PropertyKey::Winrate,
        PropertyValue::Single("54.2%".to_string()),
    );

    // Promote a variation to become the primary mainline branch
    tree.promote_variation(new_node);

    // Export the updated tree back to standard SGF format
    let sgf_output: String = tree.to_sgf();
    println!("Exported SGF:\n{sgf_output}");

    Ok(())
}
```

---

### 3. Full Game Flow with `Game` (Board + Tree + Rules)

[`Game`](src/game/game.rs) manages full game lifecycle: move legality, Superko history, scoring, and tree synchronization.

```rust
use libgo_core::{Color, Game19, Move, Point, RuleSet};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a 19x19 game with Chinese rules (7.5 komi, Area scoring, Positional Superko)
    let mut game = Game19::with_rules(RuleSet::Chinese, 7.5);

    // Play opening moves
    game.play_move(Move::Place(Point::new(3, 3)))?;  // Black star point (D4)
    game.play_move(Move::Place(Point::new(15, 15)))?; // White star point (Q16)
    game.play_move(Move::Place(Point::new(15, 3)))?;  // Black star point (Q4)

    // Navigate backward (Undo)
    game.step_backward();
    assert_eq!(game.board.black.count_ones(), 1);

    // Navigate forward (Redo)
    game.step_forward();
    assert_eq!(game.board.black.count_ones(), 2);

    // Two consecutive passes end the game
    game.pass()?;
    game.pass()?;
    assert!(game.is_game_over);

    // Calculate score
    let score = game.score();
    println!("Final score: {score}");
    println!("SGF Result: {}", score.to_sgf_result()); // e.g. "B+1.5"

    // Convert game to SGF or extract the GameTree
    let sgf_string = game.to_sgf();
    let game_tree = game.into_tree();

    Ok(())
}
```

---

### 4. Coordinates Conversion (SGF & GTP)

Convert seamlessly between 0-indexed [`Point`](src/coord.rs), SGF strings (`"pd"`), and GTP strings (`"Q16"`):

```rust
use libgo_core::Point;

fn main() {
    let pt = Point::new(15, 3); // column 15, row 3

    // SGF coordinate ("pd")
    assert_eq!(pt.to_sgf(), "pd");
    assert_eq!(Point::from_sgf("pd").unwrap(), pt);

    // GTP coordinate ("Q16" on 19x19, skipping 'I')
    assert_eq!(pt.to_gtp(19), "Q16");
    assert_eq!(Point::from_gtp("Q16", 19).unwrap(), pt);
}
```

---

## Predefined Board & Game Aliases

| Board Size | Words (`u64`) | Board Type Alias | Game Type Alias |
| :--- | :--- | :--- | :--- |
| **9 × 9** | 2 words (128 bits) | `Board9` | `Game9` |
| **13 × 13** | 3 words (192 bits) | `Board13` | `Game13` |
| **19 × 19** | 6 words (384 bits) | `Board19` | `Game19` |
| **Custom $N$** | $\lceil (N \times N) / 64 \rceil$ | `Board<N, WORDS>` | `Game<N, WORDS>` |

---

## Verification & Testing

Run all unit tests and integration tests:

```bash
cargo test --workspace
```

Run Clippy lint verification:

```bash
cargo clippy --all-targets -- -D warnings
```

---

## License

MIT OR Apache-2.0

---

*Authored and implemented with Gemini 3.7 Flash.*

