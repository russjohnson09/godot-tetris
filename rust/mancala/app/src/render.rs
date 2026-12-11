//! Drawing: wooden board, pits and stores with seeds, the sowing
//! hand gliding between them, highlights, status/help lines, the
//! start menu, and the game-over summary. All geometry comes from
//! `layout` so what is drawn is exactly what hit testing expects.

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

fn skin_color() -> Color {
    Color::from_rgb(233, 184, 138)
}

fn sleeve_south() -> Color {
    Color::from_rgb(32, 110, 120)
}

fn sleeve_north() -> Color {
    Color::from_rgb(130, 45, 60)
}

const SEED_DOT_RADIUS: f32 = 6.0;
/// Greatest seed count drawn as dots in one pit/store (the exact
/// count is always shown as a number on top).
const MAX_DRAWN_SEEDS: usize = 19;

/// The sowing hand for one frame: fingertip position (pit centre
/// while gliding, eased between centres), the seeds still held,
/// and whose hand it is (South fingers point up-board, North's
/// down-board, sleeves on the player's own side).
#[derive(Clone, Copy, Debug)]
pub struct HandView {
    pub position: (f32, f32),
    pub seeds: u8,
    pub player: Player,
}

/// Presentation state for an in-progress game, beyond the rules
/// state itself: cursor hover, where the last move ended, who is
/// computer-controlled, and the transient feedback message.
pub struct GameView<'a> {
    pub hover_pit: Option<usize>,
    pub last_pit: Option<usize>,
    pub south_ai: bool,
    pub north_ai: bool,
    pub message: Option<&'a str>,
    pub hand: Option<HandView>,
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
    if let Some(hand) = view.hand {
        draw_hand(ctx, canvas, &hand)?;
    }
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

/// Direction the fingers point: away from the mover's own side —
/// up-board for South (bottom), down-board for North (top).
fn hand_toward(player: Player) -> (f32, f32) {
    match player {
        Player::South => (0.0, -1.0),
        Player::North => (0.0, 1.0),
    }
}

/// Palm centre behind the fingertip (`tip` is the pit being aimed at).
fn palm_center(tip: (f32, f32), toward: (f32, f32)) -> (f32, f32) {
    (tip.0 - toward.0 * 30.0, tip.1 - toward.1 * 30.0)
}

fn sleeve_color(player: Player) -> Color {
    match player {
        Player::South => sleeve_south(),
        Player::North => sleeve_north(),
    }
}

/// The sowing hand on top of the board: shadow, sleeve and cuff on
/// the mover's side, palm/fingers reaching to the fingertip, and
/// the seeds still held cupped in the palm.
fn draw_hand(ctx: &mut Context, canvas: &mut Canvas, hand: &HandView) -> GameResult {
    let toward = hand_toward(hand.player);
    let palm = palm_center(hand.position, toward);
    let shadow_at = (palm.0 + 6.0, palm.1 + 10.0);
    fill_ellipse(
        ctx,
        canvas,
        shadow_at,
        36.0,
        32.0,
        Color::from_rgba(0, 0, 0, 80),
    )?;
    draw_sleeve(ctx, canvas, palm, toward, hand.player)?;
    draw_palm(ctx, canvas, palm, toward)?;
    draw_held_seeds(ctx, canvas, palm, toward, hand.seeds)
}

fn draw_sleeve(
    ctx: &mut Context,
    canvas: &mut Canvas,
    palm: (f32, f32),
    toward: (f32, f32),
    player: Player,
) -> GameResult {
    let sleeve_at = (palm.0 - toward.0 * 32.0, palm.1 - toward.1 * 32.0);
    let sleeve = Rect::new(sleeve_at.0 - 22.0, sleeve_at.1 - 20.0, 44.0, 40.0);
    fill_rect(ctx, canvas, sleeve, sleeve_color(player))?;
    let cuff_at = (palm.0 - toward.0 * 14.0, palm.1 - toward.1 * 14.0);
    let cuff = Rect::new(cuff_at.0 - 24.0, cuff_at.1 - 5.0, 48.0, 10.0);
    fill_rect(ctx, canvas, cuff, label_color())
}

/// One finger/thumb: a dark outline ellipse under a skin ellipse.
fn draw_digit(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    radius_x: f32,
    radius_y: f32,
) -> GameResult {
    fill_ellipse(
        ctx,
        canvas,
        center,
        radius_x + 1.5,
        radius_y + 1.5,
        pit_color(),
    )?;
    fill_ellipse(ctx, canvas, center, radius_x, radius_y, skin_color())
}

fn draw_palm(
    ctx: &mut Context,
    canvas: &mut Canvas,
    palm: (f32, f32),
    toward: (f32, f32),
) -> GameResult {
    for lateral in [-18.0, -6.0, 6.0, 18.0] {
        let finger = (palm.0 + lateral, palm.1 + toward.1 * 20.0);
        draw_digit(ctx, canvas, finger, 6.5, 17.0)?;
    }
    let thumb = (palm.0 - 27.0, palm.1 + toward.1 * 10.0);
    draw_digit(ctx, canvas, thumb, 6.5, 14.0)?;
    fill_ellipse(ctx, canvas, palm, 30.0, 26.0, pit_color())?;
    fill_ellipse(ctx, canvas, palm, 28.0, 24.0, skin_color())
}

/// Cream seed dots still held in the hand, cupped over the palm.
fn draw_held_seeds(
    ctx: &mut Context,
    canvas: &mut Canvas,
    palm: (f32, f32),
    toward: (f32, f32),
    count: u8,
) -> GameResult {
    let held_at = (palm.0, palm.1 + toward.1 * 10.0);
    for (dx, dy) in seed_offsets(count, 14.0) {
        fill_circle(
            ctx,
            canvas,
            (held_at.0 + dx, held_at.1 + dy),
            5.0,
            seed_color(),
        )?;
    }
    Ok(())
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
