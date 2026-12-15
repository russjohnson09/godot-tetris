//! Math quiz round state, question generation, and scoring.
//!
//! A round asks `questions_per_round` questions (default 10), mixing
//! addition and subtraction. Operands come from `1..=max_operand` for
//! the configured level. Subtraction always presents the larger
//! operand first so every answer is non-negative.
//!
//! Scoring: a correct answer earns [`POINTS_PER_CORRECT`] points plus
//! a streak bonus of +1 per consecutive correct answer already banked
//! (capped at +10). A wrong answer earns nothing, resets the streak,
//! and the outcome reveals the correct answer.

use std::fmt;

use crate::rng::SmallRng;

/// Base points for a correct answer (before the streak bonus).
pub const POINTS_PER_CORRECT: u32 = 10;

/// Highest difficulty level.
pub const MAX_LEVEL: u8 = 5;

/// Operand ceiling per level (index 0 = level 1).
const LEVEL_MAX_OPERAND: [i64; MAX_LEVEL as usize] = [10, 20, 50, 100, 250];

/// Arithmetic operation of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Addition,
    Subtraction,
}

impl Operation {
    /// Display symbol ("+" / "-").
    pub fn symbol(self) -> char {
        match self {
            Operation::Addition => '+',
            Operation::Subtraction => '-',
        }
    }
}

/// One arithmetic question: `a op b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    pub a: i64,
    pub b: i64,
    pub op: Operation,
}

impl Question {
    /// The correct answer.
    pub fn answer(&self) -> i64 {
        match self.op {
            Operation::Addition => self.a + self.b,
            Operation::Subtraction => self.a - self.b,
        }
    }
}

impl fmt::Display for Question {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.a, self.op.symbol(), self.b)
    }
}

/// Round configuration: difficulty level and length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuizConfig {
    /// Difficulty level, clamped to `1..=MAX_LEVEL`.
    pub level: u8,
    /// Questions per round.
    pub questions_per_round: usize,
}

impl Default for QuizConfig {
    fn default() -> Self {
        Self::for_level(1)
    }
}

impl QuizConfig {
    /// Config for `level` (clamped) with the default round length of 10.
    pub fn for_level(level: u8) -> Self {
        QuizConfig {
            level: level.clamp(1, MAX_LEVEL),
            questions_per_round: 10,
        }
    }

    /// Largest operand allowed at this config's level.
    pub fn max_operand(&self) -> i64 {
        LEVEL_MAX_OPERAND[(self.level.clamp(1, MAX_LEVEL) - 1) as usize]
    }
}

/// Whether the round is still running or has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuizState {
    Playing,
    Finished,
}

/// Result of submitting one answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitOutcome {
    /// Correct: points earned for this answer and the new streak length.
    Correct { points: u32, streak: u32 },
    /// Wrong: the question's correct answer (for display/feedback).
    Wrong { correct_answer: i64 },
    /// The round was already finished; nothing was recorded.
    AlreadyFinished,
}

/// End-of-round (or so-far) statistics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuizSummary {
    pub level: u8,
    pub asked: usize,
    pub correct: usize,
    /// Fraction correct in `0.0..=1.0` (0.0 when nothing was asked).
    pub accuracy: f64,
    pub score: u32,
    pub best_streak: u32,
}

/// A math quiz round.
#[derive(Clone, Debug)]
pub struct MathQuiz {
    config: QuizConfig,
    rng: SmallRng,
    current: Option<Question>,
    previous: Option<Question>,
    state: QuizState,
    score: u32,
    streak: u32,
    best_streak: u32,
    asked: usize,
    correct_count: usize,
}

impl MathQuiz {
    /// Starts a round with `config`, generating questions from `seed`.
    pub fn new(config: QuizConfig, seed: u64) -> Self {
        let mut quiz = MathQuiz {
            config,
            rng: SmallRng::new(seed),
            current: None,
            previous: None,
            state: QuizState::Playing,
            score: 0,
            streak: 0,
            best_streak: 0,
            asked: 0,
            correct_count: 0,
        };
        quiz.current = Some(quiz.generate_question());
        quiz
    }

    /// The active round configuration.
    pub fn config(&self) -> QuizConfig {
        self.config
    }

    /// Current round state.
    pub fn state(&self) -> QuizState {
        self.state
    }

    /// True when the round has ended.
    pub fn is_finished(&self) -> bool {
        self.state == QuizState::Finished
    }

    /// The question currently being asked (`None` once finished).
    pub fn current_question(&self) -> Option<Question> {
        self.current
    }

    /// `(asked, total)` progress through the round.
    pub fn progress(&self) -> (usize, usize) {
        (self.asked, self.config.questions_per_round)
    }

    /// Current score.
    pub fn score(&self) -> u32 {
        self.score
    }

    /// Current consecutive-correct streak.
    pub fn streak(&self) -> u32 {
        self.streak
    }

    /// Best streak this round.
    pub fn best_streak(&self) -> u32 {
        self.best_streak
    }

    /// Statistics so far (final once the round is finished).
    pub fn summary(&self) -> QuizSummary {
        QuizSummary {
            level: self.config.level,
            asked: self.asked,
            correct: self.correct_count,
            accuracy: if self.asked == 0 {
                0.0
            } else {
                self.correct_count as f64 / self.asked as f64
            },
            score: self.score,
            best_streak: self.best_streak,
        }
    }

    /// Records an answer to the current question and advances.
    pub fn submit(&mut self, answer: i64) -> SubmitOutcome {
        let Some(question) = self.current else {
            return SubmitOutcome::AlreadyFinished;
        };

        self.asked += 1;
        let outcome = if answer == question.answer() {
            let bonus = self.streak.min(10);
            let points = POINTS_PER_CORRECT + bonus;
            self.score += points;
            self.streak += 1;
            self.best_streak = self.best_streak.max(self.streak);
            self.correct_count += 1;
            SubmitOutcome::Correct {
                points,
                streak: self.streak,
            }
        } else {
            self.streak = 0;
            SubmitOutcome::Wrong {
                correct_answer: question.answer(),
            }
        };

        self.previous = Some(question);
        if self.asked >= self.config.questions_per_round {
            self.state = QuizState::Finished;
            self.current = None;
        } else {
            self.current = Some(self.generate_question());
        }

        outcome
    }

    /// Abandons the current round and starts a fresh one with the
    /// given config, generating questions from `seed`.
    pub fn reset(&mut self, config: QuizConfig, seed: u64) {
        *self = MathQuiz::new(config, seed);
    }

    /// Draws one question within the level's operand range. Subtraction
    /// orders operands so the answer is never negative. Retries a few
    /// times to avoid immediately repeating the previous question.
    fn generate_question(&mut self) -> Question {
        let max = self.config.max_operand() as u64;
        let mut question = self.draw_question(max);
        let mut retries = 0;
        while Some(question) == self.previous && retries < 8 {
            question = self.draw_question(max);
            retries += 1;
        }
        question
    }

    fn draw_question(&mut self, max: u64) -> Question {
        let op = if self.rng.coin_flip() {
            Operation::Addition
        } else {
            Operation::Subtraction
        };
        let mut a = self.rng.range_inclusive(1, max) as i64;
        let mut b = self.rng.range_inclusive(1, max) as i64;
        if op == Operation::Subtraction && b > a {
            std::mem::swap(&mut a, &mut b);
        }
        Question { a, b, op }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_answers() {
        assert_eq!(
            Question {
                a: 7,
                b: 5,
                op: Operation::Addition
            }
            .answer(),
            12
        );
        assert_eq!(
            Question {
                a: 9,
                b: 4,
                op: Operation::Subtraction
            }
            .answer(),
            5
        );
        assert_eq!(
            format!(
                "{}",
                Question {
                    a: 7,
                    b: 5,
                    op: Operation::Addition
                }
            ),
            "7 + 5"
        );
    }

    #[test]
    fn level_clamping_and_max_operands() {
        assert_eq!(QuizConfig::for_level(0).level, 1);
        assert_eq!(QuizConfig::for_level(99).level, MAX_LEVEL);
        assert_eq!(QuizConfig::for_level(1).max_operand(), 10);
        assert_eq!(QuizConfig::for_level(3).max_operand(), 50);
        assert_eq!(QuizConfig::for_level(5).max_operand(), 250);
    }
}
