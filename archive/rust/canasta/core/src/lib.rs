//! Canasta (simplified classic rules) — display-independent core:
//! card/deck definitions, the full rules engine (draw, meld, discard,
//! frozen piles, red threes, minimum meld, going out, scoring) and a
//! heuristic AI that plays every seat. The ggez front-end lives in
//! `canasta_app`; see `rust/canasta/README.MD` for the rule list.

pub mod ai;
pub mod card;
pub mod game;

pub use ai::{AiAction, apply_action, decide_action, take_turn};
pub use card::{Card, Rank, Suit};
pub use game::{
    ALL_RED_THREES_POINTS, CANASTA_SIZE, CLEAN_CANASTA_BONUS, CanastaError, CanastaGame,
    DIRTY_CANASTA_BONUS, GOING_OUT_BONUS, HAND_SIZE, MATCH_TARGET_SCORE, Meld, NUM_PLAYERS,
    NUM_TEAMS, Phase, RED_THREE_POINTS, minimum_meld, partner_of, player_name, team_of,
};
