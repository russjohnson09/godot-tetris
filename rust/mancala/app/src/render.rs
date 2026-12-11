//! Drawing: wooden board, pits and stores with seeds, highlights,
//! status/help lines, the start menu, and the game-over summary.
//! All geometry comes from `layout` so what is drawn is exactly what
//! hit testing expects.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use mancala_core::{GameState, MancalaGame, Player};

use crate::layout;

// Palette helpers: dark-green felt window, wooden board, carved
// pits, cream seeds. (`Color::from_rgb` is not a const fn in ggez
// 0.10, so — like the klondike app — colours are small functions.)
pub fn window_bg() -> Color {
    Color::from_rgb(21, 60, 40)
}

fn board_outer() -> Color {
    Color::from_rgb(110, 72, 38)
}

fn board_inner() -> Color {
    Color::from_rgb(146, 99, 54)
}

fn pit_color() -> Color {
    Color::from_rgb(56, 36, 20)
}

fn store_color() -> Color {
    Color::from_rgb(48, 30, 17)
}

fn seed_color() -> Color {
    Color::from_rgb(240, 214, 160)
}

fn highlight_legal() -> Color {
    Color::from_rgb(255, 200, 40)
}

fn highlight_hover() -> Color {
    Color::WHITE
}

fn highlight_last() -> Color {
    Color::from_rgba(160, 200, 255, 200)
}

fn text_color() -> Color {
    Color::WHITE
}

fn label_color() -> Color {
    Color::from_rgb(240, 220, 180)
}

const SEED_DOT_RADIUS: f32 = 6.0;
/// Greatest seed count drawn as dots in one pit/store (the exact
/// count is always shown as a number on top).
const MAX_DRAWN_SEEDS: usize = 19;

/// Presentation state for an in-progress game, beyond the rules
/// state itself: cursor hover, where the last move ended, who is
/// computer-controlled, and the transient feedback message.
pub struct GameView<'a> {
    pub hover_pit: Option<usize>,
    pub last_pit: Option<usize>,
    pub south_ai: bool,
    pub north_ai: bool,
    pub message: Option<&'a str>,
}

/// Everything for an in-progress game: board, status line, optional
/// event message (capture/free turn), and help line.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &MancalaGame,
    view: &GameView,
) -> GameResult {
    let interactive = !game.is_game_over() && is_human_turn(game, view.south_ai, view.north_ai);
    draw_board(
        ctx,
        canvas,
        game,
        view.hover_pit,
        view.last_pit,
        interactive,
    )?;
    draw_status(canvas, game, view.south_ai, view.north_ai);
    draw_labels(canvas);
    if let Some(text) = view.message {
        draw_centered_text(
            ctx,
            canvas,
            (layout::WINDOW_WIDTH / 2.0, 486.0),
            text,
            26.0,
            highlight_legal(),
        );
    }
    draw_help(ctx, canvas);
    Ok(())
}

/// The pre-game menu: title, per-side Human/AI toggles, rules recap.
pub fn draw_menu(
    ctx: &mut Context,
    canvas: &mut Canvas,
    south_ai: bool,
    north_ai: bool,
) -> GameResult {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 96.0), "MANCALA", 64.0, text_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 168.0),
        "Kalah variant: 6 pits per side, 4 seeds per pit",
        24.0,
        label_color(),
    );

    let south_label = player_kind_label("South (bottom)", south_ai, "[1]");
    draw_centered_text(ctx, canvas, (cx, 246.0), &south_label, 28.0, text_color());
    let north_label = player_kind_label("North (top)", north_ai, "[2]");
    draw_centered_text(ctx, canvas, (cx, 300.0), &north_label, 28.0, text_color());

    draw_centered_text(
        ctx,
        canvas,
        (cx, 372.0),
        "Press ENTER to start",
        30.0,
        highlight_legal(),
    );

    draw_centered_text(
        ctx,
        canvas,
        (cx, 438.0),
        "Sow counter-clockwise, skipping your opponent's store.",
        20.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 466.0),
        "Last seed in your store: take another turn.",
        20.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 494.0),
        "Last seed in an empty own pit: capture it and the pit across.",
        20.0,
        text_color(),
    );
    Ok(())
}

/// Finished-game summary: the board dimmed under a result panel.
pub fn draw_game_over(ctx: &mut Context, canvas: &mut Canvas, game: &MancalaGame) -> GameResult {
    draw_board(ctx, canvas, game, None, None, false)?;
    draw_labels(canvas);

    let board_rect = Rect::new(
        layout::BOARD_X,
        layout::BOARD_Y,
        layout::BOARD_WIDTH,
        layout::BOARD_HEIGHT,
    );
    fill_rect(ctx, canvas, board_rect, Color::from_rgba(0, 0, 0, 130))?;

    let panel = Rect::new(240.0, 180.0, 480.0, 210.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 225))?;
    stroke_rect(ctx, canvas, panel, 3.0, label_color())?;

    let (south, north) = game.scores();
    let headline = match game.state {
        GameState::GameOver {
            winner: Some(winner),
        } => format!("{} Wins!", winner.name()),
        GameState::GameOver { winner: None } => "It's a Draw!".to_string(),
        GameState::Playing => "Game Over".to_string(),
    };
    let center = (layout::WINDOW_WIDTH / 2.0, 240.0);
    draw_centered_text(ctx, canvas, center, &headline, 40.0, text_color());

    let score_line = format!("Final score — South: {south}   North: {north}");
    draw_centered_text(
        ctx,
        canvas,
        (center.0, 300.0),
        &score_line,
        26.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (center.0, 348.0),
        "[R] Play again    [M] Menu",
        24.0,
        text_color(),
    );
    Ok(())
}

fn player_kind_label(side: &str, is_ai: bool, key_hint: &str) -> String {
    let kind = if is_ai { "AI" } else { "Human" };
    format!("{side}: {kind}  {key_hint}")
}

/// Whether it is currently a human's turn to click.
fn is_human_turn(game: &MancalaGame, south_ai: bool, north_ai: bool) -> bool {
    match game.current_player {
        Player::South => !south_ai,
        Player::North => !north_ai,
    }
}

/// Board panel, pits, stores, seed dots, counts, and highlights.
fn draw_board(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &MancalaGame,
    hover_pit: Option<usize>,
    last_pit: Option<usize>,
    interactive: bool,
) -> GameResult {
    let board = Rect::new(
        layout::BOARD_X,
        layout::BOARD_Y,
        layout::BOARD_WIDTH,
        layout::BOARD_HEIGHT,
    );
    fill_rect(ctx, canvas, board, board_outer())?;
    let inner = Rect::new(
        board.x + 10.0,
        board.y + 10.0,
        board.w - 20.0,
        board.h - 20.0,
    );
    fill_rect(ctx, canvas, inner, board_inner())?;
    stroke_rect(ctx, canvas, board, 2.0, pit_color())?;

    for player in [Player::South, Player::North] {
        draw_store(ctx, canvas, game, player)?;
    }
    for pit in Player::South.pit_range().chain(Player::North.pit_range()) {
        draw_pit(ctx, canvas, game, pit, hover_pit, last_pit, interactive)?;
    }
    Ok(())
}

fn draw_pit(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &MancalaGame,
    pit: usize,
    hover_pit: Option<usize>,
    last_pit: Option<usize>,
    interactive: bool,
) -> GameResult {
    let center = layout::pit_center(pit);
    fill_circle(ctx, canvas, center, layout::PIT_RADIUS, pit_color())?;

    draw_seeds(
        ctx,
        canvas,
        center,
        game.pits[pit],
        layout::PIT_RADIUS - SEED_DOT_RADIUS - 2.0,
    )?;
    draw_count(ctx, canvas, center, game.pits[pit], 24.0);

    if Some(pit) == last_pit {
        stroke_circle(
            ctx,
            canvas,
            center,
            layout::PIT_RADIUS + 3.0,
            2.5,
            highlight_last(),
        )?;
    }
    if interactive && game.is_legal_move(pit) {
        stroke_circle(
            ctx,
            canvas,
            center,
            layout::PIT_RADIUS + 5.0,
            3.0,
            highlight_legal(),
        )?;
        if hover_pit == Some(pit) {
            stroke_circle(
                ctx,
                canvas,
                center,
                layout::PIT_RADIUS + 9.0,
                4.0,
                highlight_hover(),
            )?;
        }
    }
    Ok(())
}

fn draw_store(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &MancalaGame,
    player: Player,
) -> GameResult {
    let center = layout::store_center(player);
    let seeds = game.store_seeds(player);
    fill_ellipse(
        ctx,
        canvas,
        center,
        layout::STORE_RADIUS_X,
        layout::STORE_RADIUS_Y,
        store_color(),
    )?;
    draw_seeds(
        ctx,
        canvas,
        center,
        seeds,
        layout::STORE_RADIUS_X - SEED_DOT_RADIUS - 2.0,
    )?;
    draw_count(ctx, canvas, center, seeds, 34.0);
    Ok(())
}

/// Seed dots for one pit/store, followed by the exact count on top
/// (black-outlined white text so it stays readable over the dots).
fn draw_seeds(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    count: u8,
    max_radius: f32,
) -> GameResult {
    for (dx, dy) in seed_offsets(count, max_radius) {
        fill_circle(
            ctx,
            canvas,
            (center.0 + dx, center.1 + dy),
            SEED_DOT_RADIUS,
            seed_color(),
        )?;
    }
    Ok(())
}

fn draw_count(ctx: &mut Context, canvas: &mut Canvas, center: (f32, f32), count: u8, scale: f32) {
    let text = count.to_string();
    for (dx, dy) in [(1.5, 0.0), (-1.5, 0.0), (0.0, 1.5), (0.0, -1.5)] {
        draw_centered_text(
            ctx,
            canvas,
            (center.0 + dx, center.1 + dy),
            &text,
            scale,
            Color::BLACK,
        );
    }
    draw_centered_text(ctx, canvas, center, &text, scale, text_color());
}

/// Dot positions inside a pit of radius `max_radius`: one centre dot,
/// a ring of 6, then a ring of 12 — capped at [`MAX_DRAWN_SEEDS`]
/// dots (the numeral still shows the exact count beyond that).
fn seed_offsets(count: u8, max_radius: f32) -> Vec<(f32, f32)> {
    let total = usize::from(count).min(MAX_DRAWN_SEEDS);
    let mut offsets = Vec::with_capacity(total);
    if total == 0 {
        return offsets;
    }
    offsets.push((0.0, 0.0));
    push_ring(
        &mut offsets,
        total,
        6,
        max_radius * 0.42,
        -std::f32::consts::FRAC_PI_2,
    );
    push_ring(
        &mut offsets,
        total,
        12,
        max_radius * 0.78,
        -std::f32::consts::FRAC_PI_2 + 0.5,
    );
    offsets
}

fn push_ring(
    offsets: &mut Vec<(f32, f32)>,
    total: usize,
    dots: usize,
    radius: f32,
    start_angle: f32,
) {
    for i in 0..dots {
        if offsets.len() >= total {
            return;
        }
        let angle = start_angle + i as f32 * std::f32::consts::TAU / dots as f32;
        offsets.push((angle.cos() * radius, angle.sin() * radius));
    }
}

fn draw_status(canvas: &mut Canvas, game: &MancalaGame, south_ai: bool, north_ai: bool) {
    let current = game.current_player;
    let suffix = match current {
        Player::South if south_ai => " (AI)",
        Player::North if north_ai => " (AI)",
        _ => "",
    };
    let (south, north) = game.scores();
    let status = format!(
        "Turn: {}{}    South store: {south}    North store: {north}    Moves: {}",
        current.name(),
        suffix,
        game.moves_made
    );
    draw_text(canvas, &status, (layout::BOARD_X, 22.0), 24.0, text_color());
}

fn draw_labels(canvas: &mut Canvas) {
    let north_x = layout::store_center(Player::North).0;
    let south_x = layout::store_center(Player::South).0;
    let north_y = layout::BOARD_Y - 24.0;
    let south_y = layout::BOARD_Y + layout::BOARD_HEIGHT + 12.0;
    draw_text(
        canvas,
        "NORTH",
        (north_x - 34.0, north_y),
        20.0,
        label_color(),
    );
    draw_text(
        canvas,
        "SOUTH",
        (south_x - 34.0, south_y),
        20.0,
        label_color(),
    );
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, 522.0),
        "Click a pit to sow.    [Space] new game    [U] undo    [Esc] menu",
        20.0,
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

/// A tall oval: a unit circle mesh stretched to the store radii.
fn fill_ellipse(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    radius_x: f32,
    radius_y: f32,
    color: Color,
) -> GameResult {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::fill(),
        Vec2::new(0.0, 0.0),
        1.0,
        0.005,
        color,
    )?;
    canvas.draw(
        &mesh,
        DrawParam::default()
            .dest(Vec2::new(center.0, center.1))
            .scale(Vec2::new(radius_x, radius_y)),
    );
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
