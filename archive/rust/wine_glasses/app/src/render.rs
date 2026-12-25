//! Drawing: the table, four wine glasses (foot/stem/bowl polygons,
//! mirrored when upside down), selection highlights, title/status/
//! help text, and the solved banner.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Text};
use ggez::{Context, GameResult};
use wine_glasses_core::{WineGlassGame, GLASS_COUNT, OPTIMAL_MOVES};

use crate::layout;

/// Window background color (deep burgundy lounge).
pub fn window_bg() -> Color {
    Color::from_rgb(38, 24, 34)
}

fn table_color() -> Color {
    Color::from_rgb(96, 62, 40)
}

fn table_edge() -> Color {
    Color::from_rgb(140, 96, 58)
}

/// Pale translucent glass material.
fn glass_fill() -> Color {
    Color::from_rgba(205, 225, 235, 110)
}

fn glass_outline() -> Color {
    Color::from_rgba(230, 240, 245, 220)
}

/// Deep red wine.
fn wine_color() -> Color {
    Color::from_rgba(150, 18, 38, 210)
}

fn selected_glow() -> Color {
    Color::from_rgba(255, 205, 60, 170)
}

fn hover_tint() -> Color {
    Color::from_rgba(255, 255, 255, 45)
}

fn text_color() -> Color {
    Color::WHITE
}

fn subtitle_color() -> Color {
    Color::from_rgb(214, 196, 205)
}

fn solved_color() -> Color {
    Color::from_rgb(120, 255, 150)
}

/// Presentation state beyond the rules: hovered glass, transient
/// message, and whether the hint line is showing.
pub struct GameView<'a> {
    pub hover_glass: Option<usize>,
    pub message: Option<&'a str>,
    pub show_hint: bool,
}

/// Draws the full game frame.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &WineGlassGame,
    view: &GameView,
) -> GameResult {
    draw_title(ctx, canvas, game);
    draw_table(ctx, canvas)?;
    for i in 0..GLASS_COUNT {
        draw_glass(ctx, canvas, game, i, view)?;
    }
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

fn draw_title(ctx: &mut Context, canvas: &mut Canvas, game: &WineGlassGame) {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(
        ctx,
        canvas,
        cx,
        layout::title_y(),
        "The Wine Glasses",
        44.0,
        text_color(),
    );

    let subtitle = format!(
        "Moves: {}   |   Upright: {}/{}   |   Best possible: {}",
        game.moves_made,
        game.upright_count(),
        GLASS_COUNT,
        OPTIMAL_MOVES
    );
    draw_centered_text(
        ctx,
        canvas,
        cx,
        layout::title_y() + 52.0,
        &subtitle,
        19.0,
        subtitle_color(),
    );
}

/// Convenience: convert a height-above-table point to screen coords.
fn pt(cx: f32, half: f32, height: f32, upright: bool) -> Vec2 {
    Vec2::new(cx + half, layout::screen_y(height, upright))
}

fn draw_glass(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &WineGlassGame,
    index: usize,
    view: &GameView,
) -> GameResult {
    let cx = layout::glass_center_x(index);
    let upright = game.glasses[index];
    let table = layout::table_y();

    // Selection / hover backdrop.
    let backdrop = |color: Color| -> GameResult<Mesh> {
        Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            ggez::graphics::Rect::new(
                cx - layout::BOWL_TOP_HALF - 18.0,
                table - layout::GLASS_HEIGHT - 14.0,
                (layout::BOWL_TOP_HALF + 18.0) * 2.0,
                layout::GLASS_HEIGHT + 28.0,
            ),
            color,
        )
    };
    if view.hover_glass == Some(index) {
        canvas.draw(&backdrop(hover_tint())?, DrawParam::default());
    }
    if game.is_selected(index) {
        let glow = Mesh::new_rectangle(
            ctx,
            DrawMode::stroke(3.0),
            ggez::graphics::Rect::new(
                cx - layout::BOWL_TOP_HALF - 18.0,
                table - layout::GLASS_HEIGHT - 14.0,
                (layout::BOWL_TOP_HALF + 18.0) * 2.0,
                layout::GLASS_HEIGHT + 28.0,
            ),
            selected_glow(),
        )?;
        canvas.draw(&glow, DrawParam::default());
    }

    let bowl_bottom = layout::FOOT_H + layout::STEM_H;
    let rim = layout::GLASS_HEIGHT;

    // Bowl (filled) — points clockwise in screen space. For upside-down
    // glasses the winding flips, so reverse the point order to keep
    // clockwise winding on screen.
    let mut bowl = vec![
        pt(cx, -layout::BOWL_TOP_HALF, rim, upright),
        pt(cx, layout::BOWL_TOP_HALF, rim, upright),
        pt(cx, layout::BOWL_BOTTOM_HALF, bowl_bottom, upright),
        pt(cx, -layout::BOWL_BOTTOM_HALF, bowl_bottom, upright),
    ];
    if !upright {
        bowl.reverse();
    }
    let bowl_mesh = Mesh::new_polygon(ctx, DrawMode::fill(), &bowl, glass_fill())?;
    canvas.draw(&bowl_mesh, DrawParam::default());

    // Wine liquid, only when upright (an upside-down glass is empty).
    if upright {
        let mut liquid = vec![
            pt(cx, -layout::LIQUID_TOP_HALF, layout::LIQUID_TOP_H, true),
            pt(cx, layout::LIQUID_TOP_HALF, layout::LIQUID_TOP_H, true),
            pt(
                cx,
                layout::LIQUID_BOTTOM_HALF,
                layout::LIQUID_BOTTOM_H,
                true,
            ),
            pt(
                cx,
                -layout::LIQUID_BOTTOM_HALF,
                layout::LIQUID_BOTTOM_H,
                true,
            ),
        ];
        liquid.reverse(); // keep clockwise winding on screen
        let wine = Mesh::new_polygon(ctx, DrawMode::fill(), &liquid, wine_color())?;
        canvas.draw(&wine, DrawParam::default());
    }

    // Stem.
    let mut stem = vec![
        pt(cx, -layout::STEM_HALF, layout::FOOT_H, upright),
        pt(cx, layout::STEM_HALF, layout::FOOT_H, upright),
        pt(cx, layout::STEM_HALF, bowl_bottom, upright),
        pt(cx, -layout::STEM_HALF, bowl_bottom, upright),
    ];
    if !upright {
        stem.reverse();
    }
    let stem_mesh = Mesh::new_polygon(ctx, DrawMode::fill(), &stem, glass_fill())?;
    canvas.draw(&stem_mesh, DrawParam::default());

    // Foot.
    let mut foot = vec![
        pt(cx, -layout::FOOT_HALF, 0.0, upright),
        pt(cx, layout::FOOT_HALF, 0.0, upright),
        pt(cx, layout::FOOT_HALF, layout::FOOT_H, upright),
        pt(cx, -layout::FOOT_HALF, layout::FOOT_H, upright),
    ];
    if !upright {
        foot.reverse();
    }
    let foot_mesh = Mesh::new_polygon(ctx, DrawMode::fill(), &foot, glass_fill())?;
    canvas.draw(&foot_mesh, DrawParam::default());

    // Outlines: bowl rim ellipse, bowl sides, stem edges, foot.
    let rim_center = Vec2::new(cx, layout::screen_y(rim, upright));
    let rim_mesh = Mesh::new_ellipse(
        ctx,
        DrawMode::stroke(2.0),
        rim_center,
        layout::BOWL_TOP_HALF,
        6.0,
        1.5,
        glass_outline(),
    )?;
    canvas.draw(&rim_mesh, DrawParam::default());

    let outline = Mesh::new_polygon(ctx, DrawMode::stroke(2.0), &bowl, glass_outline())?;
    canvas.draw(&outline, DrawParam::default());
    let stem_outline = Mesh::new_polygon(ctx, DrawMode::stroke(1.5), &stem, glass_outline())?;
    canvas.draw(&stem_outline, DrawParam::default());
    let foot_outline = Mesh::new_polygon(ctx, DrawMode::stroke(1.5), &foot, glass_outline())?;
    canvas.draw(&foot_outline, DrawParam::default());

    // Number label under the glass.
    let label_y = table + 16.0;
    let mut label = Text::new(format!("{}", index + 1));
    label.set_scale(16.0);
    let dims = label.dimensions(ctx);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(cx - dims.x / 2.0, label_y))
            .color(subtitle_color()),
    );

    Ok(())
}

fn draw_table(ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    let y = layout::table_y();
    let top = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        ggez::graphics::Rect::new(30.0, y, layout::WINDOW_WIDTH - 60.0, 12.0),
        table_color(),
    )?;
    canvas.draw(&top, DrawParam::default());
    let edge = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        ggez::graphics::Rect::new(30.0, y, layout::WINDOW_WIDTH - 60.0, 3.0),
        table_edge(),
    )?;
    canvas.draw(&edge, DrawParam::default());
    Ok(())
}

fn draw_status(ctx: &mut Context, canvas: &mut Canvas, game: &WineGlassGame, view: &GameView) {
    let cx = layout::WINDOW_WIDTH / 2.0;
    let y = layout::status_y();

    let (text_str, color) = if game.is_solved() {
        let verdict = if game.moves_made == OPTIMAL_MOVES {
            "A perfect solution!"
        } else if game.moves_made <= OPTIMAL_MOVES + 2 {
            "Elegantly done!"
        } else {
            "Persistence pays off!"
        };
        (
            format!(
                "All four glasses are up! Solved in {} moves. {} Press N to play again.",
                game.moves_made, verdict
            ),
            solved_color(),
        )
    } else if let Some(msg) = view.message {
        (msg.to_string(), subtitle_color())
    } else if view.show_hint {
        (
            "Hint: each turn leaves one glass untouched. Leave a different glass out each turn."
                .to_string(),
            subtitle_color(),
        )
    } else {
        let picked = game.selected.len();
        (
            format!(
                "Click 3 glasses to flip them over ({picked} selected). Goal: all 4 right-side up."
            ),
            subtitle_color(),
        )
    };

    draw_centered_text(ctx, canvas, cx, y, &text_str, 18.0, color);
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    let pos = layout::help_pos();
    draw_centered_text(
        ctx,
        canvas,
        pos.x,
        pos.y,
        "Click glasses or press 1-4  |  U: Undo  |  H: Hint  |  N: New game  |  Esc/Q: Quit",
        14.0,
        subtitle_color(),
    );
}
