//! Tests for seed scouting ([`rate_seed`]).

use klondike_core::{GameConfig, rate_seed};

#[test]
fn rating_score_matches_outcome() {
    // Whatever the deal, the score invariant must hold: wins score by
    // move count, losses score worst.
    for seed in 1..=10 {
        let rating = rate_seed(GameConfig::default(), seed, 2_000);
        if rating.won {
            assert_eq!(rating.score, rating.moves);
        } else {
            assert_eq!(rating.score, usize::MAX);
        }
        assert!(rating.face_down_at_deal <= 28);
    }
}

#[test]
fn known_winnable_seed_rates_as_win() {
    // Seed 12345 is the seeded-playthrough fixture used by the Godot
    // tests: the greedy autoplay wins it.
    let rating = rate_seed(GameConfig::default(), 12345, 2_000);
    assert!(rating.won, "seed 12345 should autoplay-win");
    assert!(!rating.hit_step_limit);
}
