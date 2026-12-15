//! Integration tests for the math quiz rules.

use math_quiz_core::{
    MathQuiz, Operation, QuizConfig, QuizState, SubmitOutcome, MAX_LEVEL, POINTS_PER_CORRECT,
};

/// Answers the current question correctly and returns the outcome.
fn answer_correctly(quiz: &mut MathQuiz) -> SubmitOutcome {
    let answer = quiz.current_question().expect("round in progress").answer();
    quiz.submit(answer)
}

#[test]
fn first_question_present_and_in_range() {
    let config = QuizConfig::for_level(1);
    let quiz = MathQuiz::new(config, 42);
    let q = quiz.current_question().expect("first question exists");
    assert!((1..=10).contains(&q.a));
    assert!((1..=10).contains(&q.b));
    assert_eq!(quiz.state(), QuizState::Playing);
    assert_eq!(quiz.progress(), (0, 10));
    assert_eq!(quiz.score(), 0);
}

#[test]
fn same_seed_same_first_question() {
    let a = MathQuiz::new(QuizConfig::for_level(2), 1234);
    let b = MathQuiz::new(QuizConfig::for_level(2), 1234);
    assert_eq!(a.current_question(), b.current_question());
}

#[test]
fn subtraction_never_negative_across_levels_and_seeds() {
    for level in 1..=MAX_LEVEL {
        for seed in 0..40u64 {
            let mut quiz = MathQuiz::new(QuizConfig::for_level(level), seed * 7919 + level as u64);
            let max = QuizConfig::for_level(level).max_operand();
            for _ in 0..10 {
                let q = quiz.current_question().expect("question");
                assert!((1..=max).contains(&q.a), "a out of range: {q:?}");
                assert!((1..=max).contains(&q.b), "b out of range: {q:?}");
                if q.op == Operation::Subtraction {
                    assert!(q.a >= q.b, "subtraction not ordered: {q:?}");
                    assert!(q.answer() >= 0);
                }
                answer_correctly(&mut quiz);
            }
            assert!(quiz.is_finished());
        }
    }
}

#[test]
fn correct_answer_scores_with_streak_bonus() {
    let mut quiz = MathQuiz::new(QuizConfig::for_level(1), 5);

    let first = answer_correctly(&mut quiz);
    assert_eq!(
        first,
        SubmitOutcome::Correct {
            points: POINTS_PER_CORRECT,
            streak: 1
        }
    );

    // Second consecutive correct: +1 bonus.
    let second = answer_correctly(&mut quiz);
    assert_eq!(
        second,
        SubmitOutcome::Correct {
            points: POINTS_PER_CORRECT + 1,
            streak: 2
        }
    );
    assert_eq!(quiz.score(), POINTS_PER_CORRECT * 2 + 1);
    assert_eq!(quiz.streak(), 2);
    assert_eq!(quiz.best_streak(), 2);
}

#[test]
fn wrong_answer_reveals_answer_and_resets_streak() {
    let mut quiz = MathQuiz::new(QuizConfig::for_level(1), 5);
    answer_correctly(&mut quiz);
    assert_eq!(quiz.streak(), 1);

    let q = quiz.current_question().unwrap();
    let outcome = quiz.submit(q.answer() + 1);
    assert_eq!(
        outcome,
        SubmitOutcome::Wrong {
            correct_answer: q.answer()
        }
    );
    assert_eq!(quiz.streak(), 0);
    assert_eq!(quiz.best_streak(), 1, "best streak is retained");
    assert_eq!(quiz.score(), POINTS_PER_CORRECT, "wrong answer scores 0");
}

#[test]
fn round_finishes_after_configured_question_count() {
    let config = QuizConfig {
        level: 1,
        questions_per_round: 3,
    };
    let mut quiz = MathQuiz::new(config, 11);
    answer_correctly(&mut quiz);
    answer_correctly(&mut quiz);
    assert_eq!(quiz.state(), QuizState::Playing);
    assert!(quiz.current_question().is_some());

    answer_correctly(&mut quiz);
    assert_eq!(quiz.state(), QuizState::Finished);
    assert!(quiz.is_finished());
    assert_eq!(quiz.current_question(), None);
    assert_eq!(quiz.progress(), (3, 3));
}

#[test]
fn submit_after_finish_is_ignored() {
    let config = QuizConfig {
        level: 1,
        questions_per_round: 1,
    };
    let mut quiz = MathQuiz::new(config, 3);
    answer_correctly(&mut quiz);
    let score = quiz.score();
    assert_eq!(quiz.submit(999), SubmitOutcome::AlreadyFinished);
    assert_eq!(quiz.score(), score);
    assert_eq!(quiz.summary().asked, 1);
}

#[test]
fn summary_accuracy_and_totals() {
    let config = QuizConfig {
        level: 2,
        questions_per_round: 4,
    };
    let mut quiz = MathQuiz::new(config, 21);

    answer_correctly(&mut quiz); // correct
    let q = quiz.current_question().unwrap();
    quiz.submit(q.answer() + 5); // wrong
    answer_correctly(&mut quiz); // correct
    answer_correctly(&mut quiz); // correct

    let summary = quiz.summary();
    assert_eq!(summary.level, 2);
    assert_eq!(summary.asked, 4);
    assert_eq!(summary.correct, 3);
    assert!((summary.accuracy - 0.75).abs() < 1e-9);
    assert_eq!(summary.best_streak, 2);
    // 10 + 0 + 10 + 11
    assert_eq!(summary.score, 31);
}

#[test]
fn empty_round_summary_accuracy_is_zero() {
    let quiz = MathQuiz::new(QuizConfig::for_level(1), 1);
    let summary = quiz.summary();
    assert_eq!(summary.asked, 0);
    assert_eq!(summary.accuracy, 0.0);
}

#[test]
fn streak_bonus_caps_at_ten() {
    let config = QuizConfig {
        level: 1,
        questions_per_round: 20,
    };
    let mut quiz = MathQuiz::new(config, 99);
    let mut last_points = 0;
    for _ in 0..15 {
        match answer_correctly(&mut quiz) {
            SubmitOutcome::Correct { points, .. } => last_points = points,
            other => panic!("expected correct, got {other:?}"),
        }
    }
    // Streak was 14 before the last answer: bonus capped at +10.
    assert_eq!(last_points, POINTS_PER_CORRECT + 10);
}

#[test]
fn no_immediate_repeats_within_a_round() {
    // With level-1 ranges and the retry logic, consecutive questions
    // should virtually never repeat; check a long deterministic run.
    let config = QuizConfig {
        level: 1,
        questions_per_round: 50,
    };
    let mut quiz = MathQuiz::new(config, 123);
    let mut previous = quiz.current_question();
    while !quiz.is_finished() {
        answer_correctly(&mut quiz);
        if let Some(q) = quiz.current_question() {
            assert_ne!(Some(q), previous, "question repeated back-to-back");
            previous = Some(q);
        }
    }
}

#[test]
fn reset_starts_a_fresh_round() {
    let mut quiz = MathQuiz::new(QuizConfig::for_level(1), 5);
    answer_correctly(&mut quiz);
    answer_correctly(&mut quiz);

    quiz.reset(QuizConfig::for_level(3), 777);
    assert_eq!(quiz.config().level, 3);
    assert_eq!(quiz.state(), QuizState::Playing);
    assert_eq!(quiz.score(), 0);
    assert_eq!(quiz.streak(), 0);
    assert_eq!(quiz.progress(), (0, 10));
    assert!(quiz.current_question().is_some());
}

#[test]
fn addition_operands_can_exceed_single_digits_at_higher_levels() {
    // Level 5 max operand is 250; over a seeded round at least one
    // operand above 10 must appear (deterministic for this seed sweep).
    let mut saw_big = false;
    for seed in 0..20u64 {
        let mut quiz = MathQuiz::new(QuizConfig::for_level(5), seed);
        while !quiz.is_finished() {
            let q = quiz.current_question().unwrap();
            if q.a > 10 || q.b > 10 {
                saw_big = true;
            }
            answer_correctly(&mut quiz);
        }
    }
    assert!(saw_big, "level 5 should produce operands above 10");
}
