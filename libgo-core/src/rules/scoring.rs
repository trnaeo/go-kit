use std::fmt;
use crate::bitboard::bitboard::BitBoard;
use crate::board::board::Board;
use crate::color::Color;
use crate::rules::ruleset::{RuleSet, ScoringMethod};

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreResult<const WORDS: usize> {
    pub black_stones: u32,
    pub white_stones: u32,
    pub black_territory: u32,
    pub white_territory: u32,
    pub black_prisoners: u32,
    pub white_prisoners: u32,
    pub komi: f32,
    pub black_total: f32,
    pub white_total: f32,
    pub winner: Option<Color>,
    pub margin: f32,
    pub black_territory_bb: BitBoard<WORDS>,
    pub white_territory_bb: BitBoard<WORDS>,
    pub dame_bb: BitBoard<WORDS>,
}

impl<const WORDS: usize> ScoreResult<WORDS> {
    pub fn to_sgf_result(&self) -> String {
        match self.winner {
            Some(Color::Black) => format!("B+{:.1}", self.margin),
            Some(Color::White) => format!("W+{:.1}", self.margin),
            None => "0".to_string(), // Jigo / Draw
        }
    }

    pub fn black_territory_points(&self, board_size: usize) -> Vec<crate::coord::Point> {
        self.black_territory_bb
            .iter_indices()
            .map(|idx| crate::coord::Point {
                x: (idx % board_size) as u8,
                y: (idx / board_size) as u8,
            })
            .collect()
    }

    pub fn white_territory_points(&self, board_size: usize) -> Vec<crate::coord::Point> {
        self.white_territory_bb
            .iter_indices()
            .map(|idx| crate::coord::Point {
                x: (idx % board_size) as u8,
                y: (idx / board_size) as u8,
            })
            .collect()
    }
}

impl<const WORDS: usize> fmt::Display for ScoreResult<WORDS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.winner {
            Some(winner) => write!(
                f,
                "{winner} wins by {:.1} (B: {:.1}, W: {:.1} incl. komi {:.1})",
                self.margin, self.black_total, self.white_total, self.komi
            ),
            None => write!(f, "Draw / Jigo ({:.1} - {:.1})", self.black_total, self.white_total),
        }
    }
}

/// Evaluates territory and computes the score for the given board and ruleset.
/// `dead_stones`: optional bitboard specifying dead stones to remove before scoring.
pub fn score_board<const N: usize, const WORDS: usize>(
    board: &Board<N, WORDS>,
    ruleset: RuleSet,
    komi: f32,
    dead_stones: Option<BitBoard<WORDS>>,
) -> ScoreResult<WORDS> {
    let mut black = board.black;
    let mut white = board.white;
    let mut black_prisoners = board.prisoners_black;
    let mut white_prisoners = board.prisoners_white;

    if let Some(dead) = dead_stones {
        let dead_black = dead & black;
        let dead_white = dead & white;
        black -= dead_black;
        white -= dead_white;
        white_prisoners += dead_black.count_ones();
        black_prisoners += dead_white.count_ones();
    }

    let mut unvisited_empty = !(black | white) & board.masks.full_board;
    let mut black_territory_bb = BitBoard::EMPTY;
    let mut white_territory_bb = BitBoard::EMPTY;
    let mut dame_bb = BitBoard::EMPTY;

    while unvisited_empty.is_not_empty() {
        let start_idx = unvisited_empty.iter_indices().next().unwrap();
        // Flood-fill empty connected component
        let mut region = BitBoard::from_index(start_idx);
        loop {
            let expanded = region | (board.masks.dilate_4way(region) & unvisited_empty);
            if expanded == region {
                break;
            }
            region = expanded;
        }

        // Remove visited empty points
        unvisited_empty -= region;

        // Check bordering stones
        let borders = board.masks.dilate_4way(region);
        let touches_black = (borders & black).is_not_empty();
        let touches_white = (borders & white).is_not_empty();

        if touches_black && !touches_white {
            black_territory_bb |= region;
        } else if touches_white && !touches_black {
            white_territory_bb |= region;
        } else {
            dame_bb |= region;
        }
    }

    let black_stones = black.count_ones();
    let white_stones = white.count_ones();
    let black_territory = black_territory_bb.count_ones();
    let white_territory = white_territory_bb.count_ones();

    let (black_total, white_total) = match ruleset.scoring_method() {
        ScoringMethod::Territory => {
            // Japanese: territory + prisoners
            let b = (black_territory + black_prisoners) as f32;
            let w = (white_territory + white_prisoners) as f32 + komi;
            (b, w)
        }
        ScoringMethod::Area => {
            // Chinese: living stones + territory
            let b = (black_stones + black_territory) as f32;
            let w = (white_stones + white_territory) as f32 + komi;
            (b, w)
        }
    };

    let (winner, margin) = if (black_total - white_total).abs() < 1e-4 {
        (None, 0.0)
    } else if black_total > white_total {
        (Some(Color::Black), black_total - white_total)
    } else {
        (Some(Color::White), white_total - black_total)
    };

    ScoreResult {
        black_stones,
        white_stones,
        black_territory,
        white_territory,
        black_prisoners,
        white_prisoners,
        komi,
        black_total,
        white_total,
        winner,
        margin,
        black_territory_bb,
        white_territory_bb,
        dame_bb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coord::Point;

    #[test]
    fn test_scoring_empty_board() {
        let board = Board::<9, 2>::default();
        let score = score_board(&board, RuleSet::Japanese, 6.5, None);
        assert_eq!(score.winner, Some(Color::White));
        assert_eq!(score.margin, 6.5);
    }

    #[test]
    fn test_scoring_divided_territory() {
        let mut board = Board::<9, 2>::default();
        // Black wall at row 3 (9 stones)
        // White wall at row 5 (9 stones)
        // Upper region (rows 0..2): 3 * 9 = 27 points for Black
        // Middle region (row 4): 1 * 9 = 9 neutral/dame points
        // Lower region (rows 6..8): 3 * 9 = 27 points for White
        for x in 0..9 {
            board.add_stone(Point::new(x, 3), Color::Black).unwrap();
            board.add_stone(Point::new(x, 5), Color::White).unwrap();
        }

        // Japanese scoring: territory + prisoners + komi
        let score_jp = score_board(&board, RuleSet::Japanese, 6.5, None);
        assert_eq!(score_jp.black_territory, 27);
        assert_eq!(score_jp.white_territory, 27);
        assert_eq!(score_jp.dame_bb.count_ones(), 9);
        assert_eq!(score_jp.winner, Some(Color::White));
        assert_eq!(score_jp.margin, 6.5);

        // Chinese scoring: living stones + territory + komi
        let score_cn = score_board(&board, RuleSet::Chinese, 7.5, None);
        assert_eq!(score_cn.black_stones, 9);
        assert_eq!(score_cn.white_stones, 9);
        assert_eq!(score_cn.black_total, 36.0);
        assert_eq!(score_cn.white_total, 43.5);
        assert_eq!(score_cn.winner, Some(Color::White));
        assert_eq!(score_cn.margin, 7.5);
    }
}
