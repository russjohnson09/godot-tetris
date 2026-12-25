//! Math quiz core game logic, independent of any display layer.
//!
//! A round presents a series of arithmetic questions — addition and
//! subtraction at first — one at a time. The player types an answer
//! for each; correct answers score points (with a streak bonus) and
//! wrong answers reset the streak and reveal the correct answer.
//! Difficulty levels widen the operand range; subtraction questions
//! always ask `larger - smaller` so results are never negative.
//!
//! This crate provides the pure game logic (question generation,
//! scoring, round state); front-ends (like the ggez app in `../app`)
//! handle rendering and input. Randomness uses a small seeded
//! SplitMix64 generator, mirroring `golf_core::shuffle`, so the core
//! stays dependency-free and rounds are reproducible from a seed.

pub mod quiz;
pub mod rng;

pub use quiz::{
    MathQuiz, Operation, Question, QuizConfig, QuizState, QuizSummary, SubmitOutcome, MAX_LEVEL,
    POINTS_PER_CORRECT,
};
pub use rng::SmallRng;
