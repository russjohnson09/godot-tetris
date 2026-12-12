//! Board geometry, premium squares, tile distribution and values.

/// Board width/height in cells.
pub const BOARD_SIZE: usize = 15;
/// Center cell coordinate (the star square).
pub const CENTER: usize = 7;
/// Tiles each player holds.
pub const RACK_SIZE: usize = 7;
/// Bonus for playing all seven rack tiles in one turn ("bingo").
pub const BINGO_BONUS: u32 = 50;
/// Consecutive scoreless turns (passes/exchanges) that end the game.
pub const MAX_SCORLESS_TURNS: u32 = 6;

/// A premium square kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Premium {
    None,
    DoubleLetter,
    TripleLetter,
    DoubleWord,
    TripleWord,
}

/// Letter value for `A`..=`Z` (case-insensitive); blanks (`' '`,`?`) are 0.
pub fn letter_value(letter: char) -> u32 {
    match letter.to_ascii_uppercase() {
        'A' | 'E' | 'I' | 'O' | 'U' | 'L' | 'N' | 'S' | 'T' | 'R' => 1,
        'D' | 'G' => 2,
        'B' | 'C' | 'M' | 'P' => 3,
        'F' | 'H' | 'V' | 'W' | 'Y' => 4,
        'K' => 5,
        'J' | 'X' => 8,
        'Q' | 'Z' => 10,
        _ => 0,
    }
}

/// Premium of cell `(x, y)` (`x` = column, `y` = row, both 0..15).
pub fn premium_at(x: usize, y: usize) -> Premium {
    const TRIPLE_WORD: [(usize, usize); 8] = [
        (0, 0),
        (7, 0),
        (14, 0),
        (0, 7),
        (14, 7),
        (0, 14),
        (7, 14),
        (14, 14),
    ];
    const DOUBLE_WORD: [(usize, usize); 17] = [
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 4),
        (10, 10),
        (11, 11),
        (12, 12),
        (13, 13),
        (1, 13),
        (2, 12),
        (3, 11),
        (4, 10),
        (10, 4),
        (11, 3),
        (12, 2),
        (13, 1),
        (7, 7),
    ];
    const TRIPLE_LETTER: [(usize, usize); 12] = [
        (5, 1),
        (9, 1),
        (1, 5),
        (5, 5),
        (9, 5),
        (13, 5),
        (1, 9),
        (5, 9),
        (9, 9),
        (13, 9),
        (5, 13),
        (9, 13),
    ];
    const DOUBLE_LETTER: [(usize, usize); 24] = [
        (3, 0),
        (11, 0),
        (6, 2),
        (8, 2),
        (0, 3),
        (7, 3),
        (14, 3),
        (2, 6),
        (6, 6),
        (8, 6),
        (12, 6),
        (3, 7),
        (11, 7),
        (0, 11),
        (7, 11),
        (14, 11),
        (2, 8),
        (6, 8),
        (8, 8),
        (12, 8),
        (3, 14),
        (11, 14),
        (6, 12),
        (8, 12),
    ];
    let cell = (x, y);
    if TRIPLE_WORD.contains(&cell) {
        Premium::TripleWord
    } else if DOUBLE_WORD.contains(&cell) {
        Premium::DoubleWord
    } else if TRIPLE_LETTER.contains(&cell) {
        Premium::TripleLetter
    } else if DOUBLE_LETTER.contains(&cell) {
        Premium::DoubleLetter
    } else {
        Premium::None
    }
}

/// The standard 100-tile distribution, as `(letter, count)` pairs.
/// Blanks are `' '`.
pub fn tile_distribution() -> [(char, u32); 27] {
    [
        ('A', 9),
        ('B', 2),
        ('C', 2),
        ('D', 4),
        ('E', 12),
        ('F', 2),
        ('G', 3),
        ('H', 2),
        ('I', 9),
        ('J', 1),
        ('K', 1),
        ('L', 4),
        ('M', 2),
        ('N', 6),
        ('O', 8),
        ('P', 2),
        ('Q', 1),
        ('R', 6),
        ('S', 4),
        ('T', 6),
        ('U', 4),
        ('V', 2),
        ('W', 2),
        ('X', 1),
        ('Y', 2),
        ('Z', 1),
        (' ', 2),
    ]
}

/// A small deterministic PRNG (SplitMix64) so seeded games shuffle
/// reproducibly without extra dependencies.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Fisher–Yates shuffle.
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            slice.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distribution_has_100_tiles() {
        assert_eq!(tile_distribution().iter().map(|(_, n)| n).sum::<u32>(), 100);
    }

    #[test]
    fn letter_values_match_official_table() {
        assert_eq!(letter_value('A'), 1);
        assert_eq!(letter_value('K'), 5);
        assert_eq!(letter_value('J'), 8);
        assert_eq!(letter_value('Q'), 10);
        assert_eq!(letter_value('z'), 10);
        assert_eq!(letter_value(' '), 0);
    }

    #[test]
    fn premiums_are_symmetric_and_center_is_double_word() {
        assert_eq!(premium_at(7, 7), Premium::DoubleWord);
        assert_eq!(premium_at(0, 0), Premium::TripleWord);
        assert_eq!(premium_at(14, 0), Premium::TripleWord);
        assert_eq!(premium_at(5, 5), Premium::TripleLetter);
        assert_eq!(premium_at(9, 9), Premium::TripleLetter);
        assert_eq!(premium_at(3, 7), Premium::DoubleLetter);
        assert_eq!(premium_at(6, 6), Premium::DoubleLetter);
        assert_eq!(premium_at(1, 0), Premium::None);
        for x in 0..15 {
            for y in 0..15 {
                assert_eq!(premium_at(x, y), premium_at(14 - x, y));
                assert_eq!(premium_at(x, y), premium_at(x, 14 - y));
            }
        }
    }

    #[test]
    fn shuffle_is_deterministic_for_a_seed() {
        let mut a: Vec<u32> = (0..20).collect();
        let mut b = a.clone();
        Rng::new(42).shuffle(&mut a);
        Rng::new(42).shuffle(&mut b);
        assert_eq!(a, b);
        let mut sorted = a.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
    }
}
