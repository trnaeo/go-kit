use crate::color::Color;

pub const MAX_POINTS: usize = 361; // 19x19

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ZobristTable {
    pub black_stones: [u64; MAX_POINTS],
    pub white_stones: [u64; MAX_POINTS],
    pub black_to_move: u64,
    pub ko_points: [u64; MAX_POINTS],
}

const fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

impl ZobristTable {
    pub const fn init() -> Self {
        let mut state = 0x123456789ABCDEF0u64;
        let mut black_stones = [0u64; MAX_POINTS];
        let mut white_stones = [0u64; MAX_POINTS];
        let mut ko_points = [0u64; MAX_POINTS];

        let mut i = 0;
        while i < MAX_POINTS {
            black_stones[i] = splitmix64(&mut state);
            white_stones[i] = splitmix64(&mut state);
            ko_points[i] = splitmix64(&mut state);
            i += 1;
        }
        let black_to_move = splitmix64(&mut state);

        Self {
            black_stones,
            white_stones,
            black_to_move,
            ko_points,
        }
    }

    #[inline]
    pub fn stone_hash(&self, color: Color, idx: usize) -> u64 {
        if idx < MAX_POINTS {
            match color {
                Color::Black => self.black_stones[idx],
                Color::White => self.white_stones[idx],
            }
        } else {
            0
        }
    }

    #[inline]
    pub fn turn_hash(&self) -> u64 {
        self.black_to_move
    }

    #[inline]
    pub fn ko_hash(&self, idx: usize) -> u64 {
        if idx < MAX_POINTS {
            self.ko_points[idx]
        } else {
            0
        }
    }
}

pub static ZOBRIST: ZobristTable = ZobristTable::init();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zobrist_values() {
        let z = &ZOBRIST;
        assert_ne!(z.black_stones[0], z.white_stones[0]);
        assert_ne!(z.black_stones[0], z.black_stones[1]);
        assert_ne!(z.black_to_move, 0);
    }
}
