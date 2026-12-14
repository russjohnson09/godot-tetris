//! Drawing: checkerboard squares, pieces (men and crowned kings),
//! selection/legal-move highlights, status/help lines, the start
//! menu, and the game-over summary. All geometry comes from
//! `layout` so what is drawn is exactly what hit testing expects.

use checkers_core::{BOARD_SIZE, CheckersGame, Color as PlayerColor, GameState, Piece};
use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};

use crate::layout;
use crate::{MenuField, MenuState};

// Palette: dark-green felt window, cream/brown board, red vs black
// pieces. (`Color::from_rgb` is not a const fn in ggez 0.10, so —
// like the mancala app — colours are small functions.)
pub fn window_bg() -> Color {
    Color::from_rgb(21, 60, 40)
}

fn light_square() -> Color {
    Color::from_rgb(238, 214, 175)
}

fn dark_square() -> Color {
    Color::from_rgb(122, 79, 48)
}

fn red_piece() -> Color {
    Color::from_rgb(198, 52, 40)
}

fn black_piece() -> Color {
    Color::from_rgb(32, 32, 38)
}

fn piece_edge() -> Color {
    Color::from_rgb(20, 16, 12)
}

fn highlight_selected() -> Color {
    Color::from_rgb(255, 200, 40)
}

fn highlight_dest() -> Color {
    Color::from_rgb(255, 220, 90)
}

fn highlight_capture() -> Color {
    Color::from_rgb(255, 90, 50)
}

fn text_color() -> Color {
    Color::WHITE
}

fn label_color() -> Color {
    Color::from_rgb(240, 220, 180)
}

/// Radius of a drawn piece within its square.
const PIECE_RADIUS: f32 = 24.0;

/// Presentation state for an in-progress game, beyond the rules
/// state itself: which piece is selected and where it may move,
/// cursor hover, who is computer-controlled, and the transient
/// feedback message.
pub struct GameView<'a> {
    pub selected: Option<(usize, usize)>,
    /// Legal destinations for the selected piece: `(square, is_jump)`.
    pub destinations: &'a [((usize, usize), bool)],
    pub hover: Option<(usize, usize)>,
    pub red_ai: bool,
    pub black_ai: bool,
    pub message: Option<&'a str>,
    /// Persistent WebRTC status line (session / opponent), if networked.
    pub net_status: Option<&'a str>,
    /// Which side is at the bottom: Red normally, Black for a
    /// networked Black player (see `layout::Orientation`).
    pub orientation: layout::Orientation,
}

/// Everything for an in-progress game: board, status line, optional
/// event message, and help line.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CheckersGame,
    view: &GameView,
) -> GameResult {
    draw_board(ctx, canvas, game, view)?;
    draw_status(canvas, game, view.red_ai, view.black_ai);
    if let Some(text) = view.message {
        draw_centered_text(
            ctx,
            canvas,
            (layout::WINDOW_WIDTH / 2.0, 636.0),
            text,
            26.0,
            highlight_selected(),
        );
    }
    // In a networked game the status line takes the help line's slot:
    // the local help text (Space/U/Esc shortcuts) does not apply there.
    if let Some(text) = view.net_status {
        draw_centered_text(
            ctx,
            canvas,
            (layout::WINDOW_WIDTH / 2.0, 668.0),
            text,
            20.0,
            label_color(),
        );
    } else {
        draw_help(ctx, canvas);
    }
    Ok(())
}

/// The pre-game (main) menu: title, per-side Human/AI toggles, the
/// online-play fields and actions (your name, email/password +
/// `[L]` sign-in, the session to join, `[H]` host / `[J]` join),
/// the local-game start, a typing/status hint line, and the rules
/// recap. Row y-positions come from `layout` so the clickable rows
/// match what is drawn. The password is only ever drawn masked
/// (one `*` per character, via `MenuState::password_display`).
pub fn draw_menu(
    ctx: &mut Context,
    canvas: &mut Canvas,
    red_ai: bool,
    black_ai: bool,
    menu: &MenuState,
) -> GameResult {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 60.0), "CHECKERS", 64.0, text_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 114.0),
        "English draughts: 8x8 board, 12 men per side",
        24.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_RED_Y),
        &player_label("Red (bottom)", red_ai, "[1]"),
        28.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_BLACK_Y),
        &player_label("Black (top)", black_ai, "[2]"),
        28.0,
        text_color(),
    );

    // Online play: the text fields (name, email/password, session)
    // and the sign-in/host/join actions. A field being typed into
    // is highlighted and ends in a cursor.
    let name_line = format!(
        "Your name: {}{}",
        field_display(&menu.name, "(press N to type)"),
        cursor(menu.editing == Some(MenuField::Name)),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_NAME_Y),
        &name_line,
        26.0,
        field_color(menu.editing == Some(MenuField::Name)),
    );
    let email_line = format!(
        "Email: {}{}",
        field_display(&menu.email, "(press E to type)"),
        cursor(menu.editing == Some(MenuField::Email)),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_EMAIL_Y),
        &email_line,
        26.0,
        field_color(menu.editing == Some(MenuField::Email)),
    );
    // Masked: the password itself is never drawn, only its length.
    let password_line = format!(
        "Password: {}{}",
        if menu.password.is_empty() {
            "(press P to type)".to_string()
        } else {
            menu.password_display()
        },
        cursor(menu.editing == Some(MenuField::Password)),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_PASSWORD_Y),
        &password_line,
        26.0,
        field_color(menu.editing == Some(MenuField::Password)),
    );
    let login_line = if menu.signing_in {
        "[L] Signing in…".to_string()
    } else if let Some(email) = &menu.signed_in_email {
        format!("[L] Signed in as {email} — sign in again")
    } else {
        "[L] Sign in with email/password (Firebase token for host/join)".to_string()
    };
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_LOGIN_Y),
        &login_line,
        24.0,
        if menu.signed_in_email.is_some() && !menu.signing_in {
            highlight_selected()
        } else {
            text_color()
        },
    );
    let session_line = format!(
        "Session to join: {}{}",
        field_display(&menu.session, "(press S to type the host's code)"),
        cursor(menu.editing == Some(MenuField::Session)),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_SESSION_Y),
        &session_line,
        26.0,
        field_color(menu.editing == Some(MenuField::Session)),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_HOST_Y),
        "[H] Host online game — you play Red, share the session code",
        26.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_JOIN_Y),
        "[J] Join online game — you play Black, using the session above",
        26.0,
        text_color(),
    );

    draw_centered_text(
        ctx,
        canvas,
        (cx, layout::MENU_START_Y),
        "Press ENTER to start a local game",
        30.0,
        highlight_selected(),
    );

    // One hint/status line under the actions: while typing it says
    // how to finish the field; otherwise it carries the last menu
    // message (e.g. "type a session code first") or the key summary.
    let (hint, hint_color) = match menu.editing {
        Some(MenuField::Name) => (
            "Typing your name — ENTER confirms, Tab switches field, Esc stops, Backspace deletes"
                .to_string(),
            highlight_selected(),
        ),
        Some(MenuField::Email) => (
            "Typing email — ENTER moves to password, Tab switches field, Esc stops, Backspace deletes"
                .to_string(),
            highlight_selected(),
        ),
        Some(MenuField::Password) => (
            "Typing password (masked) — ENTER signs in, Tab switches field, Esc stops, Backspace deletes"
                .to_string(),
            highlight_selected(),
        ),
        Some(MenuField::Session) => (
            "Typing session — ENTER joins the game, Tab switches field, Esc stops, Backspace deletes"
                .to_string(),
            highlight_selected(),
        ),
        None => match &menu.status {
            Some(status) => (status.clone(), highlight_capture()),
            None => (
                "N name   E email   P password   L sign in   S session   H host   J join"
                    .to_string(),
                label_color(),
            ),
        },
    };
    draw_centered_text(ctx, canvas, (cx, 556.0), &hint, 19.0, hint_color);

    let rules = [
        "Men move diagonally forward; kings move and jump both ways.",
        "Jumping is mandatory, and a multi-jump must be completed.",
        "Reach the far rank to be crowned — crowning ends the turn.",
        "Capture every enemy piece, or leave them with no move, to win.",
    ];
    for (i, line) in rules.iter().enumerate() {
        draw_centered_text(
            ctx,
            canvas,
            (cx, 592.0 + i as f32 * 28.0),
            line,
            19.0,
            text_color(),
        );
    }
    Ok(())
}

/// What a menu text field shows: its contents, or a parenthesised
/// placeholder (dimmer is handled by the caller only for the active
/// field, so an untouched field still reads clearly).
fn field_display<'a>(value: &'a str, placeholder: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() { placeholder } else { trimmed }
}

fn cursor(editing: bool) -> &'static str {
    if editing { " |" } else { "" }
}

fn field_color(editing: bool) -> Color {
    if editing {
        highlight_selected()
    } else {
        text_color()
    }
}

/// Finished-game summary: the board dimmed under a result panel.
/// `orientation` is the finished game's own view, so a networked
/// Black player still sees Black at the bottom here.
pub fn draw_game_over(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CheckersGame,
    orientation: layout::Orientation,
) -> GameResult {
    let view = GameView {
        selected: None,
        destinations: &[],
        hover: None,
        red_ai: false,
        black_ai: false,
        message: None,
        net_status: None,
        orientation,
    };
    draw_board(ctx, canvas, game, &view)?;

    let board_rect = Rect::new(layout::BOARD_X - 10.0, layout::BOARD_Y - 10.0, 532.0, 532.0);
    fill_rect(ctx, canvas, board_rect, Color::from_rgba(0, 0, 0, 120))?;
    let panel = Rect::new(200.0, 260.0, 480.0, 200.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 225))?;
    stroke_rect(ctx, canvas, panel, 3.0, label_color())?;

    let headline = match game.state {
        GameState::GameOver {
            winner: Some(winner),
        } => format!("{} Wins!", winner.name()),
        GameState::GameOver { winner: None } => "It's a Draw!".to_string(),
        GameState::Playing => "Game Over".to_string(),
    };
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 310.0), &headline, 40.0, text_color());
    let score_line = format!(
        "Remaining — Red: {}   Black: {}",
        game.piece_count(PlayerColor::Red),
        game.piece_count(PlayerColor::Black)
    );
    draw_centered_text(ctx, canvas, (cx, 366.0), &score_line, 26.0, label_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 418.0),
        "[R] Play again    [M] Menu",
        24.0,
        text_color(),
    );
    Ok(())
}

fn player_label(side: &str, is_ai: bool, key_hint: &str) -> String {
    let kind = if is_ai { "AI" } else { "Human" };
    format!("{side}: {kind}  {key_hint}")
}

/// Board squares, destination markers, selection/hover rings, pieces.
/// Every position goes through `layout` under the view's
/// orientation, so a networked Black player sees the whole board
/// (squares, pieces and highlights alike) rotated with Black at
/// the bottom, while the logical game state is untouched.
fn draw_board(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CheckersGame,
    view: &GameView,
) -> GameResult {
    for file in 0..BOARD_SIZE {
        for rank in 0..BOARD_SIZE {
            draw_square(ctx, canvas, (file, rank), view.orientation)?;
        }
    }
    draw_destinations(ctx, canvas, view)?;
    for file in 0..BOARD_SIZE {
        for rank in 0..BOARD_SIZE {
            if let Some(piece) = game.piece_at((file, rank)) {
                draw_piece(ctx, canvas, (file, rank), piece, view.orientation)?;
            }
        }
    }
    draw_overlays(ctx, canvas, game, view)
}

fn draw_square(
    ctx: &mut Context,
    canvas: &mut Canvas,
    square: (usize, usize),
    orientation: layout::Orientation,
) -> GameResult {
    // Colour follows the logical square; the 180° rotation maps
    // dark squares to dark squares, so the pattern is unchanged.
    let color = if (square.0 + square.1) % 2 == 1 {
        dark_square()
    } else {
        light_square()
    };
    let (file, rank) = orientation.display_square(square);
    let rect = Rect::new(
        layout::BOARD_X + file as f32 * layout::CELL_SIZE,
        layout::BOARD_Y + rank as f32 * layout::CELL_SIZE,
        layout::CELL_SIZE,
        layout::CELL_SIZE,
    );
    fill_rect(ctx, canvas, rect, color)
}

/// Gold dots on quiet destinations, orange rings on jumps.
fn draw_destinations(ctx: &mut Context, canvas: &mut Canvas, view: &GameView) -> GameResult {
    for &(square, is_jump) in view.destinations {
        let center = layout::square_center_oriented(square, view.orientation);
        if is_jump {
            stroke_circle(
                ctx,
                canvas,
                center,
                PIECE_RADIUS + 4.0,
                4.0,
                highlight_capture(),
            )?;
        } else {
            fill_circle(ctx, canvas, center, 8.0, highlight_dest())?;
        }
    }
    Ok(())
}

/// Selection and hover rings, drawn over the pieces.
fn draw_overlays(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CheckersGame,
    view: &GameView,
) -> GameResult {
    if let Some(selected) = view.selected {
        let center = layout::square_center_oriented(selected, view.orientation);
        stroke_circle(
            ctx,
            canvas,
            center,
            layout::CELL_SIZE / 2.0 - 3.0,
            4.0,
            highlight_selected(),
        )?;
    }
    if let Some(hover) = view.hover
        && game
            .piece_at(hover)
            .is_some_and(|p| p.color() == game.current_player)
    {
        let center = layout::square_center_oriented(hover, view.orientation);
        stroke_circle(ctx, canvas, center, PIECE_RADIUS + 6.0, 3.0, text_color())?;
    }
    Ok(())
}

/// One piece: dark outline disc, coloured disc, inner ring; kings
/// additionally get five crown dots in an arc.
fn draw_piece(
    ctx: &mut Context,
    canvas: &mut Canvas,
    square: (usize, usize),
    piece: Piece,
    orientation: layout::Orientation,
) -> GameResult {
    let center = layout::square_center_oriented(square, orientation);
    let base = match piece.color() {
        PlayerColor::Red => red_piece(),
        PlayerColor::Black => black_piece(),
    };
    fill_circle(ctx, canvas, center, PIECE_RADIUS + 2.0, piece_edge())?;
    fill_circle(ctx, canvas, center, PIECE_RADIUS, base)?;
    stroke_circle(ctx, canvas, center, PIECE_RADIUS - 7.0, 2.5, light_square())?;
    if piece.is_king() {
        draw_crown_dots(ctx, canvas, center);
    }
    Ok(())
}

/// Five small light dots arcing over the piece centre (kings only).
fn draw_crown_dots(ctx: &mut Context, canvas: &mut Canvas, center: (f32, f32)) {
    for i in 0..5 {
        let angle = std::f32::consts::PI * (0.15 + 0.175 * i as f32);
        let dot = (center.0 + angle.cos() * 9.0, center.1 - angle.sin() * 9.0);
        let _ = fill_circle(ctx, canvas, dot, 2.6, light_square());
    }
}

fn draw_status(canvas: &mut Canvas, game: &CheckersGame, red_ai: bool, black_ai: bool) {
    let current = game.current_player;
    let suffix = match current {
        PlayerColor::Red if red_ai => " (AI)",
        PlayerColor::Black if black_ai => " (AI)",
        _ => "",
    };
    let middle = if game.must_jump_again() {
        " — jump again!"
    } else {
        ""
    };
    let status = format!(
        "Turn: {}{suffix}{middle}    Red pieces: {}    Black pieces: {}    Moves: {}",
        current.name(),
        game.piece_count(PlayerColor::Red),
        game.piece_count(PlayerColor::Black),
        game.moves_made
    );
    draw_text(canvas, &status, (layout::BOARD_X, 24.0), 24.0, text_color());
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, 668.0),
        "Click a piece, then a highlighted square.    [Space] new game    [U] undo    [Esc] menu",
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
