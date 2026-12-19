//! Drawing: title/HUD, the big question, the answer box with a
//! blinking cursor, feedback line, help line, and the round-complete
//! summary panel.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use math_quiz_core::{MathQuiz, QuizSummary, SubmitOutcome};

use crate::layout;

/// Window background (calm classroom blue-slate).
pub fn window_bg() -> Color {
    Color::from_rgb(30, 42, 66)
}

fn panel_color() -> Color {
    Color::from_rgb(44, 60, 88)
}

fn box_color() -> Color {
    Color::from_rgb(240, 244, 250)
}

fn box_border() -> Color {
    Color::from_rgb(120, 150, 190)
}

fn text_color() -> Color {
    Color::WHITE
}

fn subtitle_color() -> Color {
    Color::from_rgb(175, 195, 220)
}

fn gold_color() -> Color {
    Color::from_rgb(255, 205, 70)
}

fn correct_color() -> Color {
    Color::from_rgb(110, 255, 140)
}

fn wrong_color() -> Color {
    Color::from_rgb(255, 130, 110)
}

/// Presentation state beyond the rules: the typed answer buffer, the
/// transient feedback outcome, and cursor blink phase.
pub struct GameView<'a> {
    pub answer_buffer: &'a str,
    pub feedback: Option<(SubmitOutcome, &'a str)>,
    pub cursor_visible: bool,
}

/// Draws the whole frame: playing view or finished summary.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    quiz: &MathQuiz,
    view: &GameView,
) -> GameResult {
    draw_title(ctx, canvas, quiz);
    draw_hud(ctx, canvas, quiz);
    if quiz.is_finished() {
        draw_summary(ctx, canvas, quiz.summary())?;
    } else {
        draw_playing(ctx, canvas, quiz, view)?;
    }
    draw_help(ctx, canvas, quiz);
    Ok(())
}

fn draw_centered(
    ctx: &Context,
    canvas: &mut Canvas,
    center_x: f32,
    y: f32,
    text: &str,
    scale: f32,
    color: Color,
) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    let dims = label.dimensions(ctx);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(center_x - dims.x / 2.0, y))
            .color(color),
    );
}

fn draw_title(ctx: &mut Context, canvas: &mut Canvas, quiz: &MathQuiz) {
    draw_centered(
        ctx,
        canvas,
        layout::center_x(),
        layout::title_y(),
        "Math Quiz",
        40.0,
        text_color(),
    );
    let _ = quiz; // title is static; level lives in the HUD
}

fn draw_hud(ctx: &mut Context, canvas: &mut Canvas, quiz: &MathQuiz) {
    let (asked, total) = quiz.progress();
    let hud = format!(
        "Score: {}    Streak: {}    Question: {}/{}    Level: {}",
        quiz.score(),
        quiz.streak(),
        asked + usize::from(!quiz.is_finished()),
        total,
        quiz.config().level
    );
    let streak_color = if quiz.streak() >= 3 {
        gold_color()
    } else {
        subtitle_color()
    };
    // Single-color HUD line; gold streak is highlighted by drawing
    // the streak segment separately when hot.
    if quiz.streak() >= 3 {
        draw_centered(
            ctx,
            canvas,
            layout::center_x(),
            layout::hud_y(),
            &hud,
            20.0,
            gold_color(),
        );
    } else {
        draw_centered(
            ctx,
            canvas,
            layout::center_x(),
            layout::hud_y(),
            &hud,
            20.0,
            streak_color,
        );
    }
}

fn draw_playing(
    ctx: &mut Context,
    canvas: &mut Canvas,
    quiz: &MathQuiz,
    view: &GameView,
) -> GameResult {
    let cx = layout::center_x();

    // Big question.
    if let Some(q) = quiz.current_question() {
        draw_centered(
            ctx,
            canvas,
            cx,
            layout::question_y(),
            &format!("{q} = ?"),
            72.0,
            text_color(),
        );
    }

    // Answer box.
    let top_left = layout::answer_box_top_left();
    let size = layout::answer_box_size();
    let border = Mesh::new_rectangle(
        ctx,
        DrawMode::stroke(3.0),
        Rect::new(top_left.x, top_left.y, size.x, size.y),
        box_border(),
    )?;
    canvas.draw(&border, DrawParam::default());
    let fill = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(top_left.x, top_left.y, size.x, size.y),
        box_color(),
    )?;
    canvas.draw(&fill, DrawParam::default());

    // Typed answer, centered in the box, with a blinking cursor bar.
    let shown = if view.answer_buffer.is_empty() {
        String::new()
    } else {
        view.answer_buffer.to_string()
    };
    let mut label = Text::new(shown.clone());
    label.set_scale(40.0);
    let dims = label.dimensions(ctx);
    let text_x = cx - dims.x / 2.0;
    let text_y = top_left.y + size.y / 2.0 - dims.y / 2.0;
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(text_x, text_y))
            .color(Color::from_rgb(25, 35, 55)),
    );
    if view.cursor_visible {
        let cursor_w = 3.0;
        let cursor_x = if shown.is_empty() {
            cx - cursor_w / 2.0
        } else {
            text_x + dims.x + 5.0
        };
        let cursor = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            Rect::new(cursor_x, text_y + 4.0, cursor_w, dims.y - 8.0),
            Color::from_rgb(25, 35, 55),
        )?;
        canvas.draw(&cursor, DrawParam::default());
    }

    draw_feedback(ctx, canvas, view);
    Ok(())
}

fn draw_feedback(ctx: &mut Context, canvas: &mut Canvas, view: &GameView) {
    let cx = layout::center_x();
    match view.feedback {
        Some((SubmitOutcome::Correct { points, streak }, _)) => {
            let text = if streak >= 3 {
                format!("Correct! +{points}  (streak x{streak})")
            } else {
                format!("Correct! +{points}")
            };
            draw_centered(
                ctx,
                canvas,
                cx,
                layout::feedback_y(),
                &text,
                26.0,
                correct_color(),
            );
        }
        Some((SubmitOutcome::Wrong { correct_answer }, question)) => {
            let text = format!("{question} = {correct_answer}");
            draw_centered(
                ctx,
                canvas,
                cx,
                layout::feedback_y(),
                &text,
                26.0,
                wrong_color(),
            );
        }
        _ => {}
    }
}

fn draw_summary(ctx: &mut Context, canvas: &mut Canvas, summary: QuizSummary) -> GameResult {
    let cx = layout::center_x();

    // Panel.
    let panel_w = 480.0;
    let panel_h = 230.0;
    let panel_x = cx - panel_w / 2.0;
    let panel_y = 150.0;
    let panel = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        Rect::new(panel_x, panel_y, panel_w, panel_h),
        panel_color(),
    )?;
    canvas.draw(&panel, DrawParam::default());
    let border = Mesh::new_rectangle(
        ctx,
        DrawMode::stroke(2.0),
        Rect::new(panel_x, panel_y, panel_w, panel_h),
        box_border(),
    )?;
    canvas.draw(&border, DrawParam::default());

    let accuracy_pct = (summary.accuracy * 100.0).round() as i64;
    let verdict = if summary.accuracy >= 0.9 {
        "Outstanding!"
    } else if summary.accuracy >= 0.7 {
        "Great job!"
    } else if summary.accuracy >= 0.5 {
        "Good effort!"
    } else {
        "Keep practicing!"
    };

    let mut y = panel_y + 26.0;
    draw_centered(ctx, canvas, cx, y, "Round complete!", 34.0, text_color());
    y += 56.0;
    draw_centered(ctx, canvas, cx, y, verdict, 22.0, gold_color());
    y += 44.0;
    draw_centered(
        ctx,
        canvas,
        cx,
        y,
        &format!("Score: {} points", summary.score),
        26.0,
        text_color(),
    );
    y += 36.0;
    draw_centered(
        ctx,
        canvas,
        cx,
        y,
        &format!(
            "Correct: {}/{}  ({}%)",
            summary.correct, summary.asked, accuracy_pct
        ),
        24.0,
        subtitle_color(),
    );
    y += 34.0;
    draw_centered(
        ctx,
        canvas,
        cx,
        y,
        &format!(
            "Best streak: {}    Level: {}",
            summary.best_streak, summary.level
        ),
        24.0,
        subtitle_color(),
    );

    y += 52.0;
    draw_centered(
        ctx,
        canvas,
        cx,
        y,
        "Press Enter to play again",
        22.0,
        correct_color(),
    );
    Ok(())
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas, quiz: &MathQuiz) {
    let help = if quiz.is_finished() {
        "Enter: play again  |  [ ]: level  |  N: new round  |  Esc/Q: quit"
    } else {
        "Type your answer, Enter to check  |  [ ]: level  |  N: new round  |  Esc/Q: quit"
    };
    draw_centered(
        ctx,
        canvas,
        layout::center_x(),
        layout::help_y(),
        help,
        15.0,
        subtitle_color(),
    );
}
