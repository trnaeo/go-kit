use crate::board::board::{Board, IllegalMoveError};
use crate::color::Move;
use crate::rules::ruleset::{KoRule, RuleSet};

/// Validates a move against board legality and extended rules (such as Superko rules).
pub fn validate_move<const N: usize, const WORDS: usize>(
    board: &Board<N, WORDS>,
    mv: Move,
    ruleset: RuleSet,
    hash_history: &[u64],
) -> Result<(), IllegalMoveError> {
    // 1. Basic physical validation (bounds, occupied, simple ko, suicide)
    board.check_move_legality(mv)?;

    // 2. Check Superko rules if applicable
    if ruleset.ko_rule() != KoRule::Simple && !mv.is_pass() && !mv.is_resign() {
        let mut sim_board = board.clone();
        if sim_board.play_move(mv).is_ok() {
            let new_hash = match ruleset.ko_rule() {
                KoRule::PositionalSuperko => {
                    // For positional superko, we check stone positions hash without turn
                    let mut h = 0u64;
                    for idx in sim_board.black.iter_indices() {
                        h ^= crate::board::zobrist::ZOBRIST.stone_hash(crate::color::Color::Black, idx);
                    }
                    for idx in sim_board.white.iter_indices() {
                        h ^= crate::board::zobrist::ZOBRIST.stone_hash(crate::color::Color::White, idx);
                    }
                    h
                }
                KoRule::SituationalSuperko | KoRule::Simple => sim_board.zobrist_hash,
            };

            if let Some(pt) = mv.point().filter(|_| hash_history.contains(&new_hash)) {
                return Err(IllegalMoveError::KoViolation(pt));
            }
        }
    }

    Ok(())
}
