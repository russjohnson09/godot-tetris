//! Drawing the Klondike board on a ggez Canvas. All card, pile, and
//! status rendering lives here; game decisions stay in the core crate
//! and in `main.rs` input handling.

use crate::layout;
use crate::win_animation::{TRAIL_COLORS, WinAnimation};
use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use klondike_core::{Card, KlondikeGame, Source, Suit};

fn card_back_color() -> Color {
    Color::from_rgb(30, 80, 200)
}

fn card_face_color() -> Color {
    Color::WHITE
}

fn border_color() -> Color {
    Color::from_rgb(40, 40, 40)
}

fn selected_border_color() -> Color {
    Color::from_rgb(255, 210, 0)
}

fn empty_slot_color() -> Color {
    Color::from_rgba(255, 255, 255, 45)
}

fn red_color() -> Color {
    Color::from_rgb(200, 30, 30)
}

fn black_color() -> Color {
    Color::from_rgb(20, 20, 20)
}

fn border_for(selected: bool) -> Color {
    if selected {
        selected_border_color()
    } else {
        border_color()
    }
}

/// Draws a complete frame: stock/waste, foundations, tableau, status.
/// While the win animation is running, cards it has launched are
/// hidden from their foundations and drawn bouncing over the board.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    selection: Option<Source>,
    autoplay_on: bool,
    win_animation: Option<&WinAnimation>,
) -> GameResult {
    draw_stock(ctx, canvas, game)?;
    draw_waste(ctx, canvas, game, selection)?;
    draw_foundations(ctx, canvas, game, selection, win_animation)?;
    draw_tableau(ctx, canvas, game, selection)?;
    if let Some(anim) = win_animation {
        draw_win_animation(ctx, canvas, anim)?;
    }
    draw_status(canvas, game, autoplay_on);
    draw_end_message(canvas, game);
    Ok(())
}

fn draw_stock(ctx: &mut Context, canvas: &mut Canvas, game: &KlondikeGame) -> GameResult {
    let (x, y) = layout::stock_pos();
    if game.stock.is_empty() {
        let label = if game.can_redeal() { "Redeal" } else { "Empty" };
        return draw_empty_slot(ctx, canvas, x, y, label);
    }
    draw_card_back(ctx, canvas, x, y, false)?;
    draw_text(
        canvas,
        &game.stock.len().to_string(),
        x + 6.0,
        y + layout::CARD_HEIGHT + 2.0,
        20.0,
        Color::WHITE,
    );
    Ok(())
}

fn draw_waste(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    selection: Option<Source>,
) -> GameResult {
    let (x, y) = layout::waste_pos();
    let Some(&top) = game.waste.last() else {
        draw_empty_slot(ctx, canvas, x, y, "Waste")?;
        return Ok(());
    };
    let selected = selection == Some(Source::Waste);
    draw_card_face(ctx, canvas, top, x, y, selected)
}

fn draw_foundations(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    selection: Option<Source>,
    win_animation: Option<&WinAnimation>,
) -> GameResult {
    for (index, pile) in game.foundations.iter().enumerate() {
        let (x, y) = layout::foundation_pos(index);
        let label = format!("A{}", Suit::ALL[index].letter());
        // Cards the win animation has launched are gone from the pile.
        let launched = win_animation.map_or(0, |anim| anim.spawned_from_foundation(index));
        let visible = &pile[..pile.len().saturating_sub(launched)];
        match visible.last() {
            Some(&top) => {
                let selected = selection == Some(Source::Foundation(index));
                draw_card_face(ctx, canvas, top, x, y, selected)?;
            }
            None => draw_empty_slot(ctx, canvas, x, y, &label)?,
        }
    }
    Ok(())
}

/// The win celebration: fading trail ghosts first (oldest underneath),
/// then the flying cards themselves, drawn exactly like resting
/// face-up cards so they read as the same physical cards taking off.
fn draw_win_animation(ctx: &mut Context, canvas: &mut Canvas, anim: &WinAnimation) -> GameResult {
    for ghost in anim.ghosts() {
        let (r, g, b) = TRAIL_COLORS[ghost.color_index % TRAIL_COLORS.len()];
        // Cap below full opacity so freshly dropped ghosts soften
        // into the board instead of popping in as solid blocks.
        let alpha = (ghost.alpha() * 190.0) as u8;
        fill_rect(
            ctx,
            canvas,
            ghost.x,
            ghost.y,
            layout::CARD_WIDTH,
            layout::CARD_HEIGHT,
            Color::from_rgba(r, g, b, alpha),
        )?;
    }
    for flying in anim.flying_cards() {
        draw_card_face(ctx, canvas, flying.card, flying.x, flying.y, false)?;
    }
    Ok(())
}

fn draw_tableau(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    selection: Option<Source>,
) -> GameResult {
    for (pile_index, pile) in game.tableau.iter().enumerate() {
        draw_tableau_pile(ctx, canvas, selection, pile_index, pile)?;
    }
    Ok(())
}

fn draw_tableau_pile(
    ctx: &mut Context,
    canvas: &mut Canvas,
    selection: Option<Source>,
    pile_index: usize,
    pile: &[Card],
) -> GameResult {
    if pile.is_empty() {
        let (x, y) = layout::tableau_pos(pile_index, 0, pile);
        return draw_empty_slot(ctx, canvas, x, y, "K");
    }
    for (card_index, &card) in pile.iter().enumerate() {
        let (x, y) = layout::tableau_pos(pile_index, card_index, pile);
        let selected = layout::is_selected(selection, pile_index, card_index);
        if card.face_up {
            draw_card_face(ctx, canvas, card, x, y, selected)?;
        } else {
            draw_card_back(ctx, canvas, x, y, selected)?;
        }
    }
    Ok(())
}

/// A face-up card: white fill, colored border, rank/suit label and a
/// large suit letter. Colors come from the card's suit (red/black).
fn draw_card_face(
    ctx: &mut Context,
    canvas: &mut Canvas,
    card: Card,
    x: f32,
    y: f32,
    selected: bool,
) -> GameResult {
    let border = border_for(selected);
    fill_rect(
        ctx,
        canvas,
        x - 2.0,
        y - 2.0,
        layout::CARD_WIDTH + 4.0,
        layout::CARD_HEIGHT + 4.0,
        border,
    )?;
    fill_rect(
        ctx,
        canvas,
        x,
        y,
        layout::CARD_WIDTH,
        layout::CARD_HEIGHT,
        card_face_color(),
    )?;
    let color = if card.is_red() {
        red_color()
    } else {
        black_color()
    };
    draw_text(canvas, &card.label(), x + 8.0, y + 8.0, 28.0, color);
    draw_text(
        canvas,
        &card.suit.letter().to_string(),
        x + 34.0,
        y + 52.0,
        48.0,
        color,
    );
    Ok(())
}

/// A face-down card: blue patterned back (solid fill plus inner frame).
fn draw_card_back(
    ctx: &mut Context,
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    selected: bool,
) -> GameResult {
    let border = border_for(selected);
    fill_rect(
        ctx,
        canvas,
        x - 2.0,
        y - 2.0,
        layout::CARD_WIDTH + 4.0,
        layout::CARD_HEIGHT + 4.0,
        border,
    )?;
    fill_rect(
        ctx,
        canvas,
        x,
        y,
        layout::CARD_WIDTH,
        layout::CARD_HEIGHT,
        card_back_color(),
    )?;
    fill_rect(
        ctx,
        canvas,
        x + 8.0,
        y + 8.0,
        layout::CARD_WIDTH - 16.0,
        layout::CARD_HEIGHT - 16.0,
        Color::from_rgb(70, 130, 240),
    )
}

fn draw_empty_slot(
    ctx: &mut Context,
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    label: &str,
) -> GameResult {
    fill_rect(
        ctx,
        canvas,
        x,
        y,
        layout::CARD_WIDTH,
        layout::CARD_HEIGHT,
        empty_slot_color(),
    )?;
    draw_text(
        canvas,
        label,
        x + 10.0,
        y + 10.0,
        24.0,
        Color::from_rgba(255, 255, 255, 160),
    );
    Ok(())
}

fn fill_rect(
    ctx: &mut Context,
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Color,
) -> GameResult {
    let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), Rect::new(x, y, w, h), color)?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}

fn draw_text(canvas: &mut Canvas, text: &str, x: f32, y: f32, scale: f32, color: Color) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    canvas.draw(
        &label,
        DrawParam::default().dest(Vec2::new(x, y)).color(color),
    );
}

fn draw_status(canvas: &mut Canvas, game: &KlondikeGame, autoplay_on: bool) {
    let retreat = if game.config.allow_foundation_retreat {
        "on"
    } else {
        "off"
    };
    let autoplay = if autoplay_on { "on" } else { "off" };
    let status = format!(
        "Foundations: {}/52   Stock: {}   Waste: {}   Moves: {}   Draw: {}   Passes: {}   Retreat: {}   Autoplay: {}",
        game.foundation_count(),
        game.stock.len(),
        game.waste.len(),
        game.moves_made,
        game.config.draw_count,
        game.passes_used,
        retreat,
        autoplay,
    );
    draw_text(
        canvas,
        &status,
        24.0,
        layout::WINDOW_HEIGHT - 96.0,
        22.0,
        Color::WHITE,
    );
    let help = "Click stock to draw/redeal. Click a card, then a destination. Double-click: send to foundation/tableau. \
Keys: Space draw, P autoplay, U undo, A auto-finish, D debug near-win, R new, 1/3 draw 1/3, T retreat, Esc clear";
    draw_text(
        canvas,
        help,
        24.0,
        layout::WINDOW_HEIGHT - 68.0,
        20.0,
        Color::WHITE,
    );
}

fn draw_end_message(canvas: &mut Canvas, game: &KlondikeGame) {
    let message = if game.is_won() {
        Some("You win! Press R for a new game.")
    } else if game.is_lost() {
        Some("No moves left. Press R for a new game.")
    } else {
        None
    };
    if let Some(message) = message {
        draw_text(
            canvas,
            message,
            300.0,
            layout::WINDOW_HEIGHT / 2.0,
            36.0,
            Color::WHITE,
        );
    }
}
