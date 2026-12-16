//! Drawing: pegs, disks, title, status, and help text.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use tower_of_hanoi_core::HanoiGame;

use crate::layout;

/// Window background color (dark slate blue).
pub fn window_bg() -> Color {
    Color::from_rgb(32, 38, 54)
}

fn peg_color() -> Color {
    Color::from_rgb(180, 160, 120)
}

fn peg_base_color() -> Color {
    Color::from_rgb(120, 100, 70)
}

fn selected_highlight() -> Color {
    Color::from_rgba(255, 220, 80, 180)
}

fn hover_highlight() -> Color {
    Color::from_rgba(255, 255, 255, 80)
}

fn text_color() -> Color {
    Color::WHITE
}

fn subtitle_color() -> Color {
    Color::from_rgb(180, 190, 210)
}

fn solved_color() -> Color {
    Color::from_rgb(100, 255, 140)
}

/// Presentation state beyond the rules: hovered peg and transient message.
pub struct GameView<'a> {
    pub hover_peg: Option<usize>,
    pub message: Option<&'a str>,
}

/// Draws the full game frame.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &HanoiGame,
    view: &GameView,
) -> GameResult {
    draw_title(ctx, canvas, game);
    draw_pegs(ctx, canvas, game, view)?;
    draw_disks(ctx, canvas, game)?;
    draw_status(ctx, canvas, game, view);
    draw_help(ctx, canvas);
    Ok(())
}

fn draw_centered_text(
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

fn draw_title(ctx: &mut Context, canvas: &mut Canvas, game: &HanoiGame) {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, cx, 20.0, "Tower of Hanoi", 48.0, text_color());

    let subtitle = format!(
        "{} disks  |  Moves: {}  |  Optimal: {}",
        game.num_disks,
        game.moves_made,
        game.optimal_moves()
    );
    draw_centered_text(ctx, canvas, cx, 72.0, &subtitle, 20.0, subtitle_color());
}

fn draw_pegs(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &HanoiGame,
    view: &GameView,
) -> GameResult {
    let peg_top = layout::peg_top_y();
    let base_y = layout::base_y();
    let peg_width = 10.0;
    let base_width = 200.0;
    let base_height = 16.0;

    for peg_idx in 0..3 {
        let cx = layout::peg_center_x(peg_idx);

        // Hover highlight
        if view.hover_peg == Some(peg_idx) {
            let highlight = Mesh::new_rectangle(
                ctx,
                DrawMode::fill(),
                Rect::new(cx - 100.0, peg_top - 10.0, 200.0, base_y - peg_top + 40.0),
                hover_highlight(),
            )?;
            canvas.draw(&highlight, DrawParam::default());
        }

        // Selected highlight
        if game.selected_peg == Some(peg_idx) {
            let highlight = Mesh::new_rectangle(
                ctx,
                DrawMode::stroke(3.0),
                Rect::new(cx - 100.0, peg_top - 10.0, 200.0, base_y - peg_top + 40.0),
                selected_highlight(),
            )?;
            canvas.draw(&highlight, DrawParam::default());
        }

        // Peg pole
        let pole = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            Rect::new(cx - peg_width / 2.0, peg_top, peg_width, base_y - peg_top),
            peg_color(),
        )?;
        canvas.draw(&pole, DrawParam::default());

        // Peg base
        let base = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            Rect::new(cx - base_width / 2.0, base_y, base_width, base_height),
            peg_base_color(),
        )?;
        canvas.draw(&base, DrawParam::default());

        // Peg label
        let label = match peg_idx {
            0 => "Peg 1",
            1 => "Peg 2",
            _ => "Peg 3",
        };
        draw_centered_text(
            ctx,
            canvas,
            cx,
            base_y + base_height + 4.0,
            label,
            16.0,
            subtitle_color(),
        );
    }

    Ok(())
}

fn draw_disks(ctx: &mut Context, canvas: &mut Canvas, game: &HanoiGame) -> GameResult {
    for (peg_idx, peg) in game.pegs.iter().enumerate() {
        let cx = layout::peg_center_x(peg_idx);
        for (stack_idx, &disk) in peg.iter().enumerate() {
            let width = layout::disk_width(disk, game.num_disks);
            let cy = layout::disk_center_y(stack_idx);
            let (x, y, w, h) = layout::disk_rect(cx, cy, width);
            let (r, g, b) = layout::disk_color(disk, game.num_disks);
            let color = Color::from_rgb(r, g, b);

            // Disk body
            let rect = Mesh::new_rectangle(
                ctx,
                DrawMode::fill(),
                Rect::new(x, y, w, h),
                color,
            )?;
            canvas.draw(&rect, DrawParam::default());

            // Disk border
            let border = Mesh::new_rectangle(
                ctx,
                DrawMode::stroke(2.0),
                Rect::new(x, y, w, h),
                Color::from_rgba(0, 0, 0, 100),
            )?;
            canvas.draw(&border, DrawParam::default());

            // Disk number (centered)
            let mut num_text = Text::new(disk.to_string());
            num_text.set_scale(16.0);
            let dims = num_text.dimensions(ctx);
            canvas.draw(
                &num_text,
                DrawParam::default()
                    .dest(Vec2::new(cx - dims.x / 2.0, cy - dims.y / 2.0))
                    .color(Color::WHITE),
            );
        }
    }
    Ok(())
}

fn draw_status(ctx: &mut Context, canvas: &mut Canvas, game: &HanoiGame, view: &GameView) {
    let cx = layout::WINDOW_WIDTH / 2.0;
    let y = layout::base_y() + 50.0;

    let (text_str, color) = if game.is_solved() {
        let efficiency = if game.moves_made == game.optimal_moves() {
            "Optimal solution!"
        } else if game.moves_made <= game.optimal_moves() * 2 {
            "Well done!"
        } else {
            "Solved!"
        };
        (
            format!(
                "Solved in {} moves! {} Press N for a new game.",
                game.moves_made, efficiency
            ),
            solved_color(),
        )
    } else if let Some(msg) = view.message {
        (msg.to_string(), subtitle_color())
    } else if let Some(sel) = game.selected_peg {
        (
            format!("Peg {} selected - click a destination peg.", sel + 1),
            subtitle_color(),
        )
    } else {
        (
            "Move all disks to the rightmost peg. Click a peg to pick up its top disk."
                .to_string(),
            subtitle_color(),
        )
    };

    draw_centered_text(ctx, canvas, cx, y, &text_str, 18.0, color);
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    let cx = layout::WINDOW_WIDTH / 2.0;
    let y = layout::help_pos().y;
    draw_centered_text(
        ctx,
        canvas,
        cx,
        y,
        "Click pegs to move  |  U: Undo  |  N: New game  |  +/-: Disks  |  Esc/Q: Quit",
        14.0,
        subtitle_color(),
    );
}
