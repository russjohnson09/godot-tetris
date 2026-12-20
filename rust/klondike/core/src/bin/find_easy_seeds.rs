//! Scans a range of Klondike seeds and prints the "easiest" ones —
//! deals the greedy autoplay AI wins in the fewest moves.
//!
//! Usage:
//!   cargo run -p klondike_core --bin find_easy_seeds -- [start] [count] [max_steps] [top] [--draw3]
//!
//! Defaults: seeds 1..=500, 2000-step autoplay budget, top 10, draw-1.
//! Ratings come from [`klondike_core::rate_seed`]; losses always sort
//! after wins, so the printed list is "seeds worth trying", not a
//! guarantee of winnability for borderline deals.

use klondike_core::{GameConfig, rate_seed};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let number = |index: usize, default: u64| -> u64 {
        args.get(index)
            .and_then(|arg| arg.parse::<u64>().ok())
            .unwrap_or(default)
    };
    let start = number(1, 1);
    let count = number(2, 500);
    let max_steps = number(3, 2000) as usize;
    let top = number(4, 10) as usize;
    let draw3 = args.iter().any(|arg| arg == "--draw3");

    let config = GameConfig {
        draw_count: if draw3 { 3 } else { 1 },
        ..GameConfig::default()
    };

    let mut ratings = Vec::with_capacity(count as usize);
    for offset in 0..count {
        let seed = start + offset;
        ratings.push(rate_seed(config, seed, max_steps));
        if offset % 100 == 99 {
            eprintln!("scanned {} seeds...", offset + 1);
        }
    }
    // Wins first by fewest autoplay moves; losses (all score MAX)
    // break ties by fewest face-down cards in the initial deal.
    ratings.sort_by_key(|rating| (rating.score, rating.face_down_at_deal));

    let wins = ratings.iter().filter(|rating| rating.won).count();
    println!(
        "{} seeds scanned ({}..{}), {} autoplay wins; top {}:",
        count,
        start,
        start + count - 1,
        wins,
        top.min(ratings.len())
    );
    for rating in ratings.iter().take(top) {
        let outcome = if rating.won { "WON " } else { "lose" };
        println!(
            "  seed {:>12}  {}  moves={:<5} face_down_at_deal={} step_limit={}",
            rating.seed,
            outcome,
            rating.moves,
            rating.face_down_at_deal,
            rating.hit_step_limit
        );
    }
}
