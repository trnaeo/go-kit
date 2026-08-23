use crate::bitboard::bitboard::BitBoard;

/// Precomputed bitmasks for boundary protection and board bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardMasks<const N: usize, const WORDS: usize> {
    pub full_board: BitBoard<WORDS>,
    pub not_left_edge: BitBoard<WORDS>,
    pub not_right_edge: BitBoard<WORDS>,
    pub not_top_edge: BitBoard<WORDS>,
    pub not_bottom_edge: BitBoard<WORDS>,
}

impl<const N: usize, const WORDS: usize> Default for BoardMasks<N, WORDS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize, const WORDS: usize> BoardMasks<N, WORDS> {
    pub const fn new() -> Self {
        let mut full = [0u64; WORDS];
        let mut not_left = [0u64; WORDS];
        let mut not_right = [0u64; WORDS];
        let mut not_top = [0u64; WORDS];
        let mut not_bottom = [0u64; WORDS];

        let mut y = 0;
        while y < N {
            let mut x = 0;
            while x < N {
                let idx = y * N + x;
                let w = idx / 64;
                let b = idx % 64;
                if w < WORDS {
                    let bit = 1u64 << b;
                    full[w] |= bit;

                    if x > 0 {
                        not_left[w] |= bit;
                    }
                    if x + 1 < N {
                        not_right[w] |= bit;
                    }
                    if y > 0 {
                        not_top[w] |= bit;
                    }
                    if y + 1 < N {
                        not_bottom[w] |= bit;
                    }
                }
                x += 1;
            }
            y += 1;
        }

        Self {
            full_board: BitBoard::from_words(full),
            not_left_edge: BitBoard::from_words(not_left),
            not_right_edge: BitBoard::from_words(not_right),
            not_top_edge: BitBoard::from_words(not_top),
            not_bottom_edge: BitBoard::from_words(not_bottom),
        }
    }

    /// Dilates the input mask by 1 step in all 4 orthogonal directions,
    /// properly masked to prevent wrapping across board edges.
    #[inline]
    pub fn dilate_4way(&self, mask: BitBoard<WORDS>) -> BitBoard<WORDS> {
        let west = (mask & self.not_left_edge).shift_idx_minus(1);
        let east = (mask & self.not_right_edge).shift_idx_plus(1);
        let north = (mask & self.not_top_edge).shift_idx_minus(N);
        let south = (mask & self.not_bottom_edge).shift_idx_plus(N);

        (west | east | north | south) & self.full_board
    }

    /// Returns the 4 orthogonal neighbor points of a single point as a bitboard.
    #[inline]
    pub fn neighbors_of_index(&self, idx: usize) -> BitBoard<WORDS> {
        let single = BitBoard::from_index(idx);
        self.dilate_4way(single)
    }
}

// Precomputed static masks for standard sizes
pub static MASKS_9: BoardMasks<9, 2> = BoardMasks::new();
pub static MASKS_13: BoardMasks<13, 3> = BoardMasks::new();
pub static MASKS_19: BoardMasks<19, 6> = BoardMasks::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_generation_9() {
        let masks = BoardMasks::<9, 2>::new();
        assert_eq!(masks.full_board.count_ones(), 81);

        // (0, 0) neighbors on 9x9 are (1,0) [idx 1] and (0,1) [idx 9]
        let neighbors_0_0 = masks.neighbors_of_index(0);
        assert_eq!(neighbors_0_0.count_ones(), 2);
        assert!(neighbors_0_0.get_bit(1));
        assert!(neighbors_0_0.get_bit(9));
        assert!(!neighbors_0_0.get_bit(8)); // no wrapping

        // (8, 0) is index 8 (right edge). Neighbors: (7, 0) [idx 7] and (8, 1) [idx 17]
        let neighbors_8_0 = masks.neighbors_of_index(8);
        assert_eq!(neighbors_8_0.count_ones(), 2);
        assert!(neighbors_8_0.get_bit(7));
        assert!(neighbors_8_0.get_bit(17));
        assert!(!neighbors_8_0.get_bit(9)); // must NOT wrap to (0, 1)
    }

    #[test]
    fn test_mask_generation_19() {
        let masks = BoardMasks::<19, 6>::new();
        assert_eq!(masks.full_board.count_ones(), 361);

        // Center point (9, 9) = idx 9 * 19 + 9 = 180
        let neighbors_center = masks.neighbors_of_index(180);
        assert_eq!(neighbors_center.count_ones(), 4);
        assert!(neighbors_center.get_bit(179)); // West
        assert!(neighbors_center.get_bit(181)); // East
        assert!(neighbors_center.get_bit(180 - 19)); // North
        assert!(neighbors_center.get_bit(180 + 19)); // South
    }
}
