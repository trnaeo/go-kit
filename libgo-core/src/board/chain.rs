use crate::bitboard::bitboard::BitBoard;
use crate::bitboard::masks::BoardMasks;

/// Finds the entire connected chain of stones of the same color containing `start_idx`.
pub fn find_chain<const N: usize, const WORDS: usize>(
    start_idx: usize,
    color_stones: BitBoard<WORDS>,
    masks: &BoardMasks<N, WORDS>,
) -> BitBoard<WORDS> {
    if !color_stones.get_bit(start_idx) {
        return BitBoard::EMPTY;
    }

    let mut chain = BitBoard::from_index(start_idx);
    loop {
        let expanded = chain | (masks.dilate_4way(chain) & color_stones);
        if expanded == chain {
            break;
        }
        chain = expanded;
    }
    chain
}

/// Finds the liberties of a stone chain (empty points adjacent to the chain).
#[inline]
pub fn chain_liberties<const N: usize, const WORDS: usize>(
    chain: BitBoard<WORDS>,
    empty_intersections: BitBoard<WORDS>,
    masks: &BoardMasks<N, WORDS>,
) -> BitBoard<WORDS> {
    masks.dilate_4way(chain) & empty_intersections
}

/// Counts the liberties of a stone chain.
#[inline]
pub fn count_chain_liberties<const N: usize, const WORDS: usize>(
    chain: BitBoard<WORDS>,
    empty_intersections: BitBoard<WORDS>,
    masks: &BoardMasks<N, WORDS>,
) -> u32 {
    chain_liberties(chain, empty_intersections, masks).count_ones()
}

/// Finds all opponent stones that lose their last liberty due to placing a stone at `placed_idx`.
/// `opponent_stones`: current opponent stones bitboard.
/// `empty_after_placement`: empty intersections after placing the stone (excluding `placed_idx`).
pub fn find_captured_stones<const N: usize, const WORDS: usize>(
    placed_idx: usize,
    opponent_stones: BitBoard<WORDS>,
    empty_after_placement: BitBoard<WORDS>,
    masks: &BoardMasks<N, WORDS>,
) -> BitBoard<WORDS> {
    let neighbors = masks.neighbors_of_index(placed_idx) & opponent_stones;
    if neighbors.is_empty() {
        return BitBoard::EMPTY;
    }

    let mut captured = BitBoard::EMPTY;
    for opp_idx in neighbors.iter_indices() {
        if !captured.get_bit(opp_idx) {
            let opp_chain = find_chain(opp_idx, opponent_stones, masks);
            let opp_libs = chain_liberties(opp_chain, empty_after_placement, masks);
            if opp_libs.is_empty() {
                captured |= opp_chain;
            }
        }
    }
    captured
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_stone_liberties() {
        let masks = BoardMasks::<9, 2>::new();
        let mut black = BitBoard::<2>::new();
        black.set_bit(0); // (0, 0) corner

        let empty = !black & masks.full_board;
        let chain = find_chain(0, black, &masks);
        assert_eq!(chain.count_ones(), 1);

        let libs = chain_liberties(chain, empty, &masks);
        assert_eq!(libs.count_ones(), 2); // (1,0) and (0,1)
    }

    #[test]
    fn test_capture_single_stone() {
        let masks = BoardMasks::<9, 2>::new();
        // White stone at (0, 0)
        let mut white = BitBoard::<2>::new();
        white.set_bit(0);

        // Black plays (1, 0) [idx 1] and then (0, 1) [idx 9]
        let mut black = BitBoard::<2>::new();
        black.set_bit(1);

        // Placing black at (0, 1) [idx 9]
        let placed_idx = 9;
        black.set_bit(placed_idx);

        let empty_after = !(black | white) & masks.full_board;
        let captured = find_captured_stones(placed_idx, white, empty_after, &masks);
        assert_eq!(captured.count_ones(), 1);
        assert!(captured.get_bit(0));
    }
}
