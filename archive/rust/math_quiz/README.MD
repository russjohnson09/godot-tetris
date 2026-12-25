# Math Quiz

A simple arithmetic quiz in Rust — addition and subtraction to start,
with five difficulty levels that widen the operand range. The rules
(scoring, streaks, question generation) live in a display-independent
core crate (`math_quiz_core`); the ggez app (`math_quiz_app`) only
renders that state and translates keyboard input into core API calls.
This mirrors the layout used by `rust/mancala` (`core` + `app`).

## How to play

A round asks 10 questions, one at a time. Type your answer and press
**Enter** to check it.

| Action | Input |
|--------|-------|
| Type answer | Digit keys (and `-` for a negative) |
| Delete a character | `Backspace` |
| Check answer | `Enter` |
| Play again (round over) | `Enter` |
| New round, same level | `N` |
| Level down/up (new round) | `[` / `]` (also `+`/`=`, and `-` when finished) |
| Quit | `Esc` / `Q` |

Scoring: a correct answer earns **10 points**, plus a streak bonus of
+1 for each consecutive correct answer already banked (capped at +10,
so a long streak earns up to 20 per answer). A wrong answer scores 0,
resets the streak, and shows the correct answer (e.g. `7 + 5 = 12`).
The HUD turns gold once your streak reaches 3.

### Difficulty levels

| Level | Operands | Example |
|-------|----------|---------|
| 1 | 1–10 | `7 + 5`, `9 - 4` |
| 2 | 1–20 | `13 + 8`, `17 - 6` |
| 3 | 1–50 | `27 + 14`, `42 - 19` |
| 4 | 1–100 | `63 + 28`, `81 - 37` |
| 5 | 1–250 | `147 + 96`, `230 - 85` |

Subtraction always presents the larger operand first, so answers are
never negative — a good fit for early learners. Multiplication and
division can slot into the same `Operation` enum later.

## Layout

```
rust/math_quiz/
├── core/                     math_quiz_core — pure game logic, no dependencies
│   ├── src/quiz.rs           MathQuiz, Question, Operation, QuizConfig, scoring, summary
│   ├── src/rng.rs            SplitMix64 seeded generator (mirrors golf_core)
│   └── tests/quiz_tests.rs   13 integration tests (ranges, scoring, streaks, finish)
└── app/                      math_quiz_app — ggez 0.10 front-end (binary: math_quiz)
    ├── src/main.rs           app state, keyboard input, screenshot capture
    ├── src/layout.rs         window/element positions
    └── src/render.rs         question, answer box + cursor, feedback, summary panel
```

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/Cargo.toml -p math_quiz_app
cargo run --manifest-path rust/Cargo.toml -p math_quiz_app
cargo test --manifest-path rust/Cargo.toml -p math_quiz_core
```

## Core API sketch

```rust
use math_quiz_core::{MathQuiz, QuizConfig, SubmitOutcome};

let mut quiz = MathQuiz::new(QuizConfig::for_level(1), 42);
let question = quiz.current_question().unwrap();   // e.g. 7 + 5
match quiz.submit(question.answer()) {
    SubmitOutcome::Correct { points, streak } => {
        // 10 points for the first correct answer
        assert_eq!(points, 10);
    }
    _ => unreachable!(),
}
let summary = quiz.summary();  // asked / correct / accuracy / score / best streak
```
