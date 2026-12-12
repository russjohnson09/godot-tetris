//! Drawing: the star board with connecting lines, home/target
//! tints, pieces, selection/legal-move highlights, menu and
//! game-over screens.

use chinese_checkers_core::{ChineseCheckersGame, Cube, GameStatus, all_holes};
use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};

use crate::layout;

pub fn window_bg() -> Color {
    Color::from_rgb(24, 54, 40)
}
fn hole_color() -> Color {
    Color::from_rgb(232, 214, 178)
}
fn line_color() -> Color {
    Color::from_rgb(160, 140, 100)
}
fn text_color() -> Color {
    Color::WHITE
}
fn label_color() -> Color {
    Color::from_rgb(240, 220, 180)
}
fn accent() -> Color {
    Color::from_rgb(255, 200, 40)
}

/// Per-player piece colours (player 0 at the bottom, then around).
pub fn player_color(player: usize) -> Color {
    match player % 6 {
        0 => Color::from_rgb(198, 52, 40),
        1 => Color::from_rgb(45, 95, 190),
        2 => Color::from_rgb(46, 150, 70),
        3 => Color::from_rgb(225, 175, 35),
        4 => Color::from_rgb(140, 80, 190),
        _ => Color::from_rgb(225, 125, 40),
    }
}

pub struct GameView<'a> {
    pub selected: Option<Cube>,
    /// `(hole, is_jump)` legal destinations.
    pub destinations: &'a [(Cube, bool)],
    pub hover: Option<Cube>,
    pub ai_flags: &'a [bool],
    pub message: Option<&'a str>,
}

pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ChineseCheckersGame,
    view: &GameView,
) -> GameResult {
    draw_board(ctx, canvas, game, view)?;
    draw_status(canvas, game, view);
    if let Some(text) = view.message {
        draw_centered_text(
            ctx,
            canvas,
            (layout::WINDOW_WIDTH / 2.0, 858.0),
            text,
            24.0,
            accent(),
        );
    }
    draw_help(ctx, canvas);
    Ok(())
}

pub fn draw_menu(
    ctx: &mut Context,
    canvas: &mut Canvas,
    player_count: usize,
    ai_flags: &[bool],
) -> GameResult {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(
        ctx,
        canvas,
        (cx, 120.0),
        "CHINESE CHECKERS",
        56.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 185.0),
        "Race your ten pieces across the star to the opposite point",
        24.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 255.0),
        &format!("Players: {player_count}    [C] change count"),
        28.0,
        accent(),
    );
    for player in 0..player_count {
        let kind = if ai_flags.get(player).copied().unwrap_or(false) {
            "AI"
        } else {
            "Human"
        };
        draw_centered_text(
            ctx,
            canvas,
            (cx, 310.0 + player as f32 * 40.0),
            &format!("Player {}: {kind}  [{}]", player + 1, player + 1),
            26.0,
            text_color(),
        );
    }
    let y = 310.0 + player_count as f32 * 40.0 + 30.0;
    draw_centered_text(ctx, canvas, (cx, y), "Press ENTER to start", 30.0, accent());
    let rules = [
        "Click a piece, then a neighbouring empty hole to step, or jump over any piece.",
        "Jumps can chain in one turn — click the same piece (or press ENTER) to stop.",
        "First to fill the opposite point with all ten pieces wins. No captures!",
    ];
    for (i, line) in rules.iter().enumerate() {
        draw_centered_text(
            ctx,
            canvas,
            (cx, y + 70.0 + i as f32 * 32.0),
            line,
            20.0,
            text_color(),
        );
    }
    Ok(())
}

pub fn draw_game_over(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ChineseCheckersGame,
) -> GameResult {
    let view = GameView {
        selected: None,
        destinations: &[],
        hover: None,
        ai_flags: &[],
        message: None,
    };
    draw_board(ctx, canvas, game, &view)?;
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 250.0, 360.0, 500.0, 200.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 230))?;
    stroke_rect(ctx, canvas, panel, 3.0, label_color())?;
    let headline = match game.status() {
        GameStatus::Won(player) => format!("Player {} Wins!", player + 1),
        GameStatus::Draw => "Draw by Repetition!".to_string(),
        GameStatus::Playing => "Game Over".to_string(),
    };
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 410.0), &headline, 40.0, text_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 470.0),
        "[R] Play again    [M] Menu",
        24.0,
        text_color(),
    );
    Ok(())
}

fn draw_board(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ChineseCheckersGame,
    view: &GameView,
) -> GameResult {
    let holes = all_holes();
    // Connecting lines between neighbours (three forward dirs).
    for &hole in &holes {
        let from = layout::hole_center(hole);
        for dir in [
            Cube::DIRECTIONS[0],
            Cube::DIRECTIONS[1],
            Cube::DIRECTIONS[2],
        ] {
            let to_hole = hole.neighbor(dir);
            if to_hole.is_valid() {
                let to = layout::hole_center(to_hole);
                let mesh = Mesh::new_line(
                    ctx,
                    &[Vec2::new(from.0, from.1), Vec2::new(to.0, to.1)],
                    2.0,
                    line_color(),
                )?;
                canvas.draw(&mesh, DrawParam::default());
            }
        }
    }
    // Holes, tinted by whose home/target point they belong to.
    for &hole in &holes {
        let center = layout::hole_center(hole);
        let mut color = hole_color();
        for player in 0..game.player_count() {
            if game.player_home(player).contains(hole) {
                color = blend(color, player_color(player), 0.35);
            }
            if game.player_target(player).contains(hole) {
                color = blend(color, player_color(player), 0.18);
            }
        }
        fill_circle(
            ctx,
            canvas,
            center,
            layout::HOLE_RADIUS + 2.0,
            Color::from_rgb(60, 50, 30),
        )?;
        fill_circle(ctx, canvas, center, layout::HOLE_RADIUS, color)?;
    }
    // Destination markers (under pieces, like checkers).
    for &(hole, is_jump) in view.destinations {
        let center = layout::hole_center(hole);
        if is_jump {
            stroke_circle(
                ctx,
                canvas,
                center,
                layout::HOLE_RADIUS + 5.0,
                4.0,
                accent(),
            )?;
        } else {
            fill_circle(ctx, canvas, center, 7.0, accent())?;
        }
    }
    // Pieces.
    for hole in all_holes() {
        if let Some(player) = game.piece_at(hole) {
            let center = layout::hole_center(hole);
            fill_circle(
                ctx,
                canvas,
                center,
                layout::HOLE_RADIUS + 1.0,
                Color::from_rgb(20, 16, 12),
            )?;
            fill_circle(
                ctx,
                canvas,
                center,
                layout::HOLE_RADIUS - 1.0,
                player_color(player),
            )?;
            stroke_circle(
                ctx,
                canvas,
                center,
                layout::HOLE_RADIUS - 6.0,
                2.0,
                hole_color(),
            )?;
        }
    }
    // Selection / hover rings.
    if let Some(selected) = view.selected {
        let center = layout::hole_center(selected);
        stroke_circle(
            ctx,
            canvas,
            center,
            layout::HOLE_RADIUS + 5.0,
            4.0,
            accent(),
        )?;
    }
    if let Some(hover) = view.hover
        && game.piece_at(hover) == Some(game.current_player)
        && game.mid_jump_piece().is_none_or(|p| p == hover)
    {
        let center = layout::hole_center(hover);
        stroke_circle(
            ctx,
            canvas,
            center,
            layout::HOLE_RADIUS + 7.0,
            3.0,
            text_color(),
        )?;
    }
    Ok(())
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgba(
        ((a.r * (1.0 - t) + b.r * t) * 255.0) as u8,
        ((a.g * (1.0 - t) + b.g * t) * 255.0) as u8,
        ((a.b * (1.0 - t) + b.b * t) * 255.0) as u8,
        255,
    )
}

fn draw_status(canvas: &mut Canvas, game: &ChineseCheckersGame, view: &GameView) {
    let current = game.current_player;
    let suffix = if view.ai_flags.get(current).copied().unwrap_or(false) {
        " (AI)"
    } else {
        ""
    };
    let mid = if game.is_mid_jump() {
        " — jump again, or stop the turn"
    } else {
        ""
    };
    let in_target: Vec<String> = (0..game.player_count())
        .map(|p| {
            let target = game.player_target(p);
            let count = game
                .pieces_of(p)
                .iter()
                .filter(|&&c| target.contains(c))
                .count();
            format!("P{}: {count}/10", p + 1)
        })
        .collect();
    let at_home = game
        .pieces_of(current)
        .iter()
        .filter(|&&c| game.player_home(current).contains(c))
        .count();
    let status = format!(
        "Player {} to move{suffix}{mid}    At home: {at_home}/10    {}",
        current + 1,
        in_target.join("   ")
    );
    draw_text(canvas, &status, (60.0, 24.0), 23.0, text_color());
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, 895.0),
        "Click a piece, then a highlighted hole. ENTER stops a jump chain. [Space] new game [U] undo [Esc] menu",
        18.0,
        text_color(),
    );
}

fn fill_rect(ctx: &mut Context, canvas: &mut Canvas, rect: Rect, color: Color) -> GameResult {
    let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), rect, color)?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn stroke_rect(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    width: f32,
    color: Color,
) -> GameResult {
    let mesh = Mesh::new_rectangle(ctx, DrawMode::stroke(width), rect, color)?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn fill_circle(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    radius: f32,
    color: Color,
) -> GameResult {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::fill(),
        Vec2::new(center.0, center.1),
        radius,
        0.1,
        color,
    )?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn stroke_circle(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    radius: f32,
    width: f32,
    color: Color,
) -> GameResult {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::stroke(width),
        Vec2::new(center.0, center.1),
        radius,
        0.1,
        color,
    )?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn draw_text(canvas: &mut Canvas, text: &str, pos: (f32, f32), scale: f32, color: Color) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(pos.0, pos.1))
            .color(color),
    );
}
fn draw_centered_text(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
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
            .dest(Vec2::new(center.0 - dims.w / 2.0, center.1 - dims.h / 2.0))
            .color(color),
    );
}
