//! SplitMix64 pseudo-random generator.
//!
//! Mirrors `golf_core::shuffle::SmallRng`: a hand-rolled generator
//! keeps the core crate free of external dependencies while giving
//! reproducible, seedable question streams. Not suitable for security.

/// SplitMix64 pseudo-random generator. Not suitable for security.
#[derive(Clone, Debug)]
pub struct SmallRng {
    state: u64,
}

impl SmallRng {
    pub fn new(seed: u64) -> SmallRng {
        SmallRng { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform-ish value in `0..bound` (modulo bias is fine for a quiz).
    pub fn below(&mut self, bound: u64) -> u64 {
        debug_assert!(bound > 0);
        self.next_u64() % bound
    }

    /// Value in the inclusive range `low..=high`.
    pub fn range_inclusive(&mut self, low: u64, high: u64) -> u64 {
        debug_assert!(low <= high);
        low + self.below(high - low + 1)
    }

    /// True roughly half the time.
    pub fn coin_flip(&mut self) -> bool {
        self.below(2) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = SmallRng::new(42);
        let mut b = SmallRng::new(42);
        for _ in 0..16 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn range_bounds_respected() {
        let mut rng = SmallRng::new(7);
        for _ in 0..1000 {
            let v = rng.range_inclusive(3, 9);
            assert!((3..=9).contains(&v), "{v} out of range");
        }
    }
}
