//! Drawing: premium-coloured board, placed/tentative tiles, racks,
//! start menu and game-over summary.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use scrabble_core::{BOARD_SIZE, Premium, ScrabbleGame, premium_at};

use crate::layout;

pub fn window_bg() -> Color {
    Color::from_rgb(24, 54, 40)
}
fn normal_cell() -> Color {
    Color::from_rgb(232, 214, 178)
}
fn double_letter() -> Color {
    Color::from_rgb(150, 200, 225)
}
fn triple_letter() -> Color {
    Color::from_rgb(80, 140, 210)
}
fn double_word() -> Color {
    Color::from_rgb(240, 170, 180)
}
fn triple_word() -> Color {
    Color::from_rgb(215, 70, 60)
}
fn tile_bg() -> Color {
    Color::from_rgb(245, 234, 205)
}
fn tile_bg_tentative() -> Color {
    Color::from_rgb(255, 214, 110)
}
fn rack_bg() -> Color {
    Color::from_rgb(245, 234, 205)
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

/// Tentative placements: `(x, y, letter)` chosen but not yet played.
pub struct GameView<'a> {
    pub tentative: &'a [(usize, usize, char)],
    pub exchange_selected: &'a [usize],
    pub p1_ai: bool,
    pub p2_ai: bool,
    pub message: Option<&'a str>,
    pub preview: Option<u32>,
}

pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ScrabbleGame,
    view: &GameView,
) -> GameResult {
    draw_board(ctx, canvas, game, view)?;
    draw_status(canvas, game, view);
    draw_rack(ctx, canvas, game, view)?;
    if let Some(text) = view.message {
        draw_centered_text(
            ctx,
            canvas,
            (layout::WINDOW_WIDTH / 2.0, 770.0),
            text,
            24.0,
            accent(),
        );
    }
    draw_help(ctx, canvas);
    Ok(())
}

pub fn draw_menu(ctx: &mut Context, canvas: &mut Canvas, p1_ai: bool, p2_ai: bool) -> GameResult {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 150.0), "SCRABBLE", 64.0, text_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 220.0),
        "The classic word game on a 15x15 board",
        24.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 300.0),
        &player_label("Player 1", p1_ai, "[1]"),
        28.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 355.0),
        &player_label("Player 2", p2_ai, "[2]"),
        28.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 430.0),
        "Press ENTER to start",
        30.0,
        accent(),
    );
    let rules = [
        "Click a rack tile, then click board cells in order to lay a word.",
        "ENTER plays the word, Backspace removes one tile, C clears all.",
        "Type a letter while a blank ('?') is placed to choose its letter.",
        "P passes. X toggles exchange mode, X again exchanges the marked tiles.",
        "First play must cover the centre star. Higher score wins!",
    ];
    for (i, line) in rules.iter().enumerate() {
        draw_centered_text(
            ctx,
            canvas,
            (cx, 500.0 + i as f32 * 32.0),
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
    game: &ScrabbleGame,
    view: &GameView,
) -> GameResult {
    draw_game(ctx, canvas, game, view)?;
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 240.0, 330.0, 480.0, 210.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 230))?;
    stroke_rect(ctx, canvas, panel, 3.0, label_color())?;
    let headline = match game.winner() {
        Some(p) => format!("Player {} Wins!", p + 1),
        None => "It's a Tie!".to_string(),
    };
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 375.0), &headline, 40.0, text_color());
    let scores = game.scores();
    draw_centered_text(
        ctx,
        canvas,
        (cx, 435.0),
        &format!("Player 1: {}    Player 2: {}", scores[0], scores[1]),
        26.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 485.0),
        "[R] Play again    [M] Menu",
        24.0,
        text_color(),
    );
    Ok(())
}

fn player_label(side: &str, is_ai: bool, key: &str) -> String {
    format!("{side}: {}  {key}", if is_ai { "AI" } else { "Human" })
}

fn draw_board(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ScrabbleGame,
    view: &GameView,
) -> GameResult {
    for y in 0..BOARD_SIZE {
        for x in 0..BOARD_SIZE {
            let color = match premium_at(x, y) {
                Premium::TripleWord => triple_word(),
                Premium::DoubleWord => double_word(),
                Premium::TripleLetter => triple_letter(),
                Premium::DoubleLetter => double_letter(),
                Premium::None => normal_cell(),
            };
            let rect = Rect::new(
                layout::BOARD_X + x as f32 * layout::CELL_SIZE,
                layout::BOARD_Y + y as f32 * layout::CELL_SIZE,
                layout::CELL_SIZE,
                layout::CELL_SIZE,
            );
            fill_rect(ctx, canvas, rect, color)?;
            let center = layout::cell_center(x, y);
            if x == 7 && y == 7 && game.tile_at(x, y).is_none() {
                centered(canvas, "*", center, 34.0, Color::BLACK);
            } else if game.tile_at(x, y).is_none()
                && !view.tentative.iter().any(|&(tx, ty, _)| tx == x && ty == y)
            {
                let label = match premium_at(x, y) {
                    Premium::TripleWord => "TW",
                    Premium::DoubleWord => "DW",
                    Premium::TripleLetter => "TL",
                    Premium::DoubleLetter => "DL",
                    Premium::None => "",
                };
                if !label.is_empty() {
                    centered(
                        canvas,
                        label,
                        center,
                        16.0,
                        Color::from_rgba(60, 50, 30, 200),
                    );
                }
            }
        }
    }
    for y in 0..BOARD_SIZE {
        for x in 0..BOARD_SIZE {
            if let Some(tile) = game.tile_at(x, y) {
                draw_tile(
                    ctx,
                    canvas,
                    layout::cell_center(x, y),
                    tile.letter,
                    scrabble_core::letter_value(tile.letter),
                    tile_bg(),
                    false,
                )?;
            }
        }
    }
    for &(x, y, letter) in view.tentative {
        draw_tile(
            ctx,
            canvas,
            layout::cell_center(x, y),
            letter,
            scrabble_core::letter_value(letter),
            tile_bg_tentative(),
            true,
        )?;
    }
    Ok(())
}

fn draw_tile(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    letter: char,
    value: u32,
    bg: Color,
    tentative: bool,
) -> GameResult {
    let size = layout::CELL_SIZE - 6.0;
    let rect = Rect::new(center.0 - size / 2.0, center.1 - size / 2.0, size, size);
    fill_rect(ctx, canvas, rect, bg)?;
    if tentative {
        stroke_rect(ctx, canvas, rect, 3.0, accent())?;
    }
    let ch = if letter == ' ' { '?' } else { letter };
    centered(
        canvas,
        &ch.to_string(),
        (center.0 - 4.0, center.1),
        30.0,
        Color::from_rgb(30, 25, 15),
    );
    if value > 0 {
        draw_text(
            canvas,
            &value.to_string(),
            (center.0 + 14.0, center.1 + 10.0),
            15.0,
            Color::from_rgb(30, 25, 15),
        );
    }
    Ok(())
}

fn draw_rack(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ScrabbleGame,
    view: &GameView,
) -> GameResult {
    let rack = game.rack(game.current_player);
    for i in 0..7 {
        let center = layout::rack_tile_center(i);
        match rack.get(i) {
            Some(tile) => {
                let selected = view.exchange_selected.contains(&i);
                draw_tile(
                    ctx,
                    canvas,
                    center,
                    tile.display(),
                    tile.value(),
                    if selected {
                        tile_bg_tentative()
                    } else {
                        rack_bg()
                    },
                    selected,
                )?;
            }
            None => {
                let rect = Rect::new(
                    center.0 - layout::RACK_TILE / 2.0,
                    center.1 - layout::RACK_TILE / 2.0,
                    layout::RACK_TILE,
                    layout::RACK_TILE,
                );
                fill_rect(ctx, canvas, rect, Color::from_rgba(0, 0, 0, 60))?;
            }
        }
    }
    let _ = view.p1_ai;
    Ok(())
}

fn draw_status(canvas: &mut Canvas, game: &ScrabbleGame, view: &GameView) {
    let scores = game.scores();
    let ai = |p: usize| match p {
        0 if view.p1_ai => " (AI)",
        1 if view.p2_ai => " (AI)",
        _ => "",
    };
    let preview = view
        .preview
        .map(|s| format!("  = {s} pts"))
        .unwrap_or_default();
    let status = format!(
        "Player {} to move{}    Scores: {} - {}    Bag: {}{preview}",
        game.current_player + 1,
        ai(game.current_player),
        scores[0],
        scores[1],
        game.tiles_in_bag()
    );
    draw_text(canvas, &status, (layout::BOARD_X, 28.0), 24.0, text_color());
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, 880.0),
        "Click rack tile + board cells, then ENTER. Backspace undo tile, C clear, P pass, X exchange, U undo, Esc menu",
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
fn centered(canvas: &mut Canvas, text: &str, center: (f32, f32), scale: f32, color: Color) {
    // Text/draw without ctx: approximate centering by offsetting a
    // little; final exact centering is done in draw_centered_text.
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(center.0 - scale * 0.28, center.1 - scale * 0.42))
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
