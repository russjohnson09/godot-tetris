//! Random solitaire fun facts for the ggez front-end to show at
//! startup. The facts themselves are plain strings and the pick is
//! seeded (via the same `SmallRng` as the shuffle), so this stays
//! display-independent like the rest of the core crate and is easy
//! to test deterministically.
//!
//! Facts were checked against:
//! - <https://en.wikipedia.org/wiki/Klondike_(solitaire)>
//! - <https://en.wikipedia.org/wiki/Microsoft_Solitaire>

use crate::shuffle::SmallRng;

/// Solitaire fun facts, one of which is shown on each launch. Kept
/// short enough to fit on a single status line in the front-end.
pub const FUN_FACTS: &[&str] = &[
    "Windows' 1990 Solitaire taught many first-time users to drag and drop with a mouse.",
    "In the US, \"Solitaire\" alone usually means Klondike; in the UK it's often \"Patience\".",
    "Microsoft Solitaire was coded by intern Wes Cherry, with cards designed by Susan Kare.",
    "Nobody knows Klondike's exact win odds; that's been called an embarrassment of probability.",
    "The earliest known Klondike rules are \"Seven-Card Klondike\" in Hoyle's Games (1907).",
    "A cut boss key hid the first Windows Solitaire behind a fake Excel spreadsheet.",
    "A Klondike deal puts 28 cards in the tableau: 1 + 2 + ... + 7.",
    "Thoughtful Klondike (all cards seen) is winnable roughly 82% of the time at draw 3.",
    "Microsoft Solitaire entered the World Video Game Hall of Fame in 2019.",
    "Klondike's name may echo the Gold Rush, but there's no evidence for that story.",
    "Windows Solitaire's won cards bounce off-screen; this game's win animation echoes that.",
    "By 2020 Microsoft counted 35 million monthly Solitaire players and 100 million games a day.",
];

/// Picks a fun fact pseudo-randomly from `seed` (the same seed always
/// picks the same fact, which keeps tests deterministic).
pub fn random_fun_fact(seed: u64) -> &'static str {
    let mut rng = SmallRng::new(seed);
    FUN_FACTS[rng.below(FUN_FACTS.len() as u64) as usize]
}
