use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Sub, SubAssign};
use crate::coord::Point;

/// A fixed-size bitboard holding up to `WORDS * 64` bits in contiguous `u64` words.
/// Bit `i` is located at `words[i / 64] & (1 << (i % 64))`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BitBoard<const WORDS: usize> {
    pub words: [u64; WORDS],
}

impl<const WORDS: usize> BitBoard<WORDS> {
    pub const EMPTY: Self = Self::new();

    #[inline]
    pub const fn new() -> Self {
        Self { words: [0; WORDS] }
    }

    #[inline]
    pub const fn from_words(words: [u64; WORDS]) -> Self {
        Self { words }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    #[inline]
    pub fn is_not_empty(&self) -> bool {
        !self.is_empty()
    }

    #[inline]
    pub fn count_ones(&self) -> u32 {
        self.words.iter().map(|w| w.count_ones()).sum()
    }

    #[inline]
    pub fn get_bit(&self, idx: usize) -> bool {
        let word_idx = idx / 64;
        if word_idx < WORDS {
            let bit_idx = idx % 64;
            (self.words[word_idx] & (1u64 << bit_idx)) != 0
        } else {
            false
        }
    }

    #[inline]
    pub fn set_bit(&mut self, idx: usize) {
        let word_idx = idx / 64;
        if word_idx < WORDS {
            let bit_idx = idx % 64;
            self.words[word_idx] |= 1u64 << bit_idx;
        }
    }

    #[inline]
    pub fn clear_bit(&mut self, idx: usize) {
        let word_idx = idx / 64;
        if word_idx < WORDS {
            let bit_idx = idx % 64;
            self.words[word_idx] &= !(1u64 << bit_idx);
        }
    }

    #[inline]
    pub fn toggle_bit(&mut self, idx: usize) {
        let word_idx = idx / 64;
        if word_idx < WORDS {
            let bit_idx = idx % 64;
            self.words[word_idx] ^= 1u64 << bit_idx;
        }
    }

    #[inline]
    pub fn from_point(pt: Point, size: usize) -> Self {
        let mut bb = Self::new();
        bb.set_bit(pt.to_index(size));
        bb
    }

    #[inline]
    pub fn from_index(idx: usize) -> Self {
        let mut bb = Self::new();
        bb.set_bit(idx);
        bb
    }

    /// Shift all bits forward by `k` positions (bit `i` -> bit `i + k`).
    /// In Go coordinate terms: increases linear index (e.g. +1 for East, +N for South).
    #[allow(clippy::needless_range_loop)]
    pub fn shift_idx_plus(&self, k: usize) -> Self {
        if k == 0 {
            return *self;
        }
        let word_shift = k / 64;
        let bit_shift = k % 64;
        let mut result = [0u64; WORDS];

        if word_shift >= WORDS {
            return Self { words: result };
        }

        for w in (word_shift..WORDS).rev() {
            let src_w = w - word_shift;
            let mut val = self.words[src_w];
            if bit_shift == 0 {
                result[w] = val;
            } else {
                val <<= bit_shift;
                if src_w > 0 {
                    let carry = self.words[src_w - 1] >> (64 - bit_shift);
                    val |= carry;
                }
                result[w] = val;
            }
        }
        Self { words: result }
    }

    /// Shift all bits backward by `k` positions (bit `i` -> bit `i - k`).
    /// In Go coordinate terms: decreases linear index (e.g. -1 for West, -N for North).
    #[allow(clippy::needless_range_loop)]
    pub fn shift_idx_minus(&self, k: usize) -> Self {
        if k == 0 {
            return *self;
        }
        let word_shift = k / 64;
        let bit_shift = k % 64;
        let mut result = [0u64; WORDS];

        if word_shift >= WORDS {
            return Self { words: result };
        }

        for w in 0..(WORDS - word_shift) {
            let src_w = w + word_shift;
            let mut val = self.words[src_w];
            if bit_shift == 0 {
                result[w] = val;
            } else {
                val >>= bit_shift;
                if src_w + 1 < WORDS {
                    let carry = self.words[src_w + 1] << (64 - bit_shift);
                    val |= carry;
                }
                result[w] = val;
            }
        }
        Self { words: result }
    }

    /// Iterates over all set bit indices in ascending order using trailing_zeros.
    pub fn iter_indices(&self) -> BitBoardIndexIter<WORDS> {
        BitBoardIndexIter {
            words: self.words,
            current_word: 0,
        }
    }

    /// Iterates over all set bit points for a board of size `N`.
    pub fn iter_points<const N: usize>(&self) -> BitBoardPointIter<N, WORDS> {
        BitBoardPointIter {
            iter: self.iter_indices(),
        }
    }
}

impl<const WORDS: usize> Default for BitBoard<WORDS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const WORDS: usize> BitAnd for BitBoard<WORDS> {
    type Output = Self;

    #[inline]
    fn bitand(self, rhs: Self) -> Self::Output {
        let mut words = [0; WORDS];
        for (w, (&a, &b)) in words.iter_mut().zip(self.words.iter().zip(rhs.words.iter())) {
            *w = a & b;
        }
        Self { words }
    }
}

impl<const WORDS: usize> BitAndAssign for BitBoard<WORDS> {
    #[inline]
    fn bitand_assign(&mut self, rhs: Self) {
        for (a, &b) in self.words.iter_mut().zip(rhs.words.iter()) {
            *a &= b;
        }
    }
}

impl<const WORDS: usize> BitOr for BitBoard<WORDS> {
    type Output = Self;

    #[inline]
    fn bitor(self, rhs: Self) -> Self::Output {
        let mut words = [0; WORDS];
        for (w, (&a, &b)) in words.iter_mut().zip(self.words.iter().zip(rhs.words.iter())) {
            *w = a | b;
        }
        Self { words }
    }
}

impl<const WORDS: usize> BitOrAssign for BitBoard<WORDS> {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        for (a, &b) in self.words.iter_mut().zip(rhs.words.iter()) {
            *a |= b;
        }
    }
}

impl<const WORDS: usize> BitXor for BitBoard<WORDS> {
    type Output = Self;

    #[inline]
    fn bitxor(self, rhs: Self) -> Self::Output {
        let mut words = [0; WORDS];
        for (w, (&a, &b)) in words.iter_mut().zip(self.words.iter().zip(rhs.words.iter())) {
            *w = a ^ b;
        }
        Self { words }
    }
}

impl<const WORDS: usize> BitXorAssign for BitBoard<WORDS> {
    #[inline]
    fn bitxor_assign(&mut self, rhs: Self) {
        for (a, &b) in self.words.iter_mut().zip(rhs.words.iter()) {
            *a ^= b;
        }
    }
}

impl<const WORDS: usize> Not for BitBoard<WORDS> {
    type Output = Self;

    #[inline]
    fn not(self) -> Self::Output {
        let mut words = [0; WORDS];
        for (w, &a) in words.iter_mut().zip(self.words.iter()) {
            *w = !a;
        }
        Self { words }
    }
}

impl<const WORDS: usize> Sub for BitBoard<WORDS> {
    type Output = Self;

    /// Subtract bitboard: `self & !rhs`
    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        self & (!rhs)
    }
}

impl<const WORDS: usize> SubAssign for BitBoard<WORDS> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self &= !rhs;
    }
}

impl<const WORDS: usize> fmt::Debug for BitBoard<WORDS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BitBoard({:?})", self.words)
    }
}

/// Iterator over active bit indices in a BitBoard.
pub struct BitBoardIndexIter<const WORDS: usize> {
    words: [u64; WORDS],
    current_word: usize,
}

impl<const WORDS: usize> Iterator for BitBoardIndexIter<WORDS> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        while self.current_word < WORDS {
            let w = self.words[self.current_word];
            if w != 0 {
                let tz = w.trailing_zeros() as usize;
                // clear lowest set bit: w & (w - 1)
                self.words[self.current_word] = w & (w - 1);
                return Some(self.current_word * 64 + tz);
            }
            self.current_word += 1;
        }
        None
    }
}

/// Iterator over active Points in a BitBoard for board size `N`.
pub struct BitBoardPointIter<const N: usize, const WORDS: usize> {
    iter: BitBoardIndexIter<WORDS>,
}

impl<const N: usize, const WORDS: usize> Iterator for BitBoardPointIter<N, WORDS> {
    type Item = Point;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(|idx| Point {
            x: (idx % N) as u8,
            y: (idx / N) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitboard_basic() {
        let mut bb = BitBoard::<2>::new();
        assert!(bb.is_empty());
        assert_eq!(bb.count_ones(), 0);

        bb.set_bit(0);
        bb.set_bit(63);
        bb.set_bit(64);
        bb.set_bit(80);

        assert!(!bb.is_empty());
        assert_eq!(bb.count_ones(), 4);
        assert!(bb.get_bit(0));
        assert!(bb.get_bit(63));
        assert!(bb.get_bit(64));
        assert!(bb.get_bit(80));
        assert!(!bb.get_bit(1));

        bb.clear_bit(63);
        assert!(!bb.get_bit(63));
        assert_eq!(bb.count_ones(), 3);
    }

    #[test]
    fn test_bitboard_shifts_across_words() {
        let mut bb = BitBoard::<2>::new();
        bb.set_bit(63);

        let shifted_plus_1 = bb.shift_idx_plus(1);
        assert_eq!(shifted_plus_1.count_ones(), 1);
        assert!(shifted_plus_1.get_bit(64));
        assert!(!shifted_plus_1.get_bit(63));

        let shifted_back = shifted_plus_1.shift_idx_minus(1);
        assert_eq!(shifted_back, bb);

        let mut bb19 = BitBoard::<6>::new();
        bb19.set_bit(190); // in word 2 (190 / 64 = 2, bit 62)
        let shifted_19 = bb19.shift_idx_plus(19); // 190 + 19 = 209 (word 3, bit 17)
        assert!(shifted_19.get_bit(209));
        let back_19 = shifted_19.shift_idx_minus(19);
        assert_eq!(back_19, bb19);
    }

    #[test]
    fn test_bitboard_iterators() {
        let mut bb = BitBoard::<2>::new();
        bb.set_bit(5);
        bb.set_bit(70);
        bb.set_bit(100);

        let indices: Vec<usize> = bb.iter_indices().collect();
        assert_eq!(indices, vec![5, 70, 100]);

        let pts: Vec<Point> = bb.iter_points::<9>().collect();
        assert_eq!(pts.len(), 3);
        assert_eq!(pts[0], Point::new(5, 5 / 9));
        assert_eq!(pts[1], Point::new(70 % 9, 70 / 9));
        assert_eq!(pts[2], Point::new(100 % 9, 100 / 9));
    }
}
