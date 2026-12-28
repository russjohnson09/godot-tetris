//! Drawing: felt table, overlapping pyramid cards, stock and waste
//! piles, status/hint lines, and the win/loss panel. All geometry
//! comes from `layout` so what is drawn is exactly what hit testing
//! expects.
//!
//! Card faces use the shared SVG art under `godot/board_games_godot3/assets/cards/`, rasterized at runtime with
//! `resvg`. When an SVG cannot be loaded, the card falls back to a
//! drawn white face with the rank/suit label in a corner and a large
//! suit letter in the centre (red for Hearts/Diamonds, near-black for
//! Spades/Clubs). Covered pyramid cards are dimmed so exposed cards
//! stand out.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use pyramid_core::{Card, Location, PyramidGame, Suit};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;
use std::sync::Mutex;

use crate::layout::{self, Zone};

/// Presentation state beyond the rules: the selected card (first
/// half of a pair) and the zone under the mouse cursor.
#[derive(Clone, Copy, Debug, Default)]
pub struct GameView {
    pub selected: Option<Location>,
    pub hover: Option<Zone>,
}

pub fn window_bg() -> Color {
    Color::from_rgb(21, 60, 40)
}

fn card_face() -> Color {
    Color::from_rgb(246, 244, 238)
}

fn card_face_covered() -> Color {
    Color::from_rgb(196, 198, 192)
}

fn card_back() -> Color {
    Color::from_rgb(52, 64, 140)
}

fn gold() -> Color {
    Color::from_rgb(255, 200, 40)
}

fn red_suit() -> Color {
    Color::from_rgb(200, 30, 40)
}

fn black_suit() -> Color {
    Color::from_rgb(25, 25, 30)
}

fn slot_border() -> Color {
    Color::from_rgba(255, 255, 255, 90)
}

fn text_color() -> Color {
    Color::WHITE
}

fn suit_color(suit: Suit) -> Color {
    match suit {
        Suit::Hearts | Suit::Diamonds => red_suit(),
        Suit::Spades | Suit::Clubs => black_suit(),
    }
}

/// Everything for a game in progress: status and hint lines, the
/// pyramid, the piles, the help line, and a win/loss panel over the
/// board once the game has ended.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &PyramidGame,
    view: &GameView,
) -> GameResult {
    draw_status(canvas, game);
    draw_hint(canvas, game, view.selected);
    draw_piles(ctx, canvas, game, view)?;
    draw_pyramid(ctx, canvas, game, view)?;
    draw_help(ctx, canvas);
    if game.is_won() || game.is_lost() {
        draw_game_over(ctx, canvas, game)?;
    }
    Ok(())
}

fn draw_status(canvas: &mut Canvas, game: &PyramidGame) {
    let status = format!(
        "Pyramid   Cards left: {}   Stock: {}   Waste: {}   Moves: {}",
        game.pyramid_count(),
        game.stock.len(),
        game.waste.len(),
        game.moves_made
    );
    draw_text(canvas, &status, (24.0, 14.0), 24.0, text_color());
}

fn draw_hint(canvas: &mut Canvas, game: &PyramidGame, selected: Option<Location>) {
    let hint = match selected.and_then(|loc| game.card_at(loc)) {
        Some(card) => format!(
            "Selected {} — click a card worth {} to pair with it, or click it again to cancel",
            card.label(),
            13 - card.rank
        ),
        None => "Click a King to remove it, or click two exposed cards summing to 13".to_string(),
    };
    draw_text(
        canvas,
        &hint,
        (24.0, 46.0),
        20.0,
        Color::from_rgb(240, 220, 180),
    );
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, layout::WINDOW_HEIGHT - 24.0),
        "Click stock to draw.  [Space] draw  [U] undo  [N] new game  [Esc] quit",
        19.0,
        text_color(),
    );
}

/// The pyramid, apex first so each lower row overlaps the row above.
fn draw_pyramid(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &PyramidGame,
    view: &GameView,
) -> GameResult {
    for (row, slots) in game.pyramid.iter().enumerate() {
        for (col, slot) in slots.iter().enumerate() {
            if let Some(card) = slot {
                draw_pyramid_card(ctx, canvas, game, view, row, col, *card)?;
            }
        }
    }
    Ok(())
}

fn draw_pyramid_card(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &PyramidGame,
    view: &GameView,
    row: usize,
    col: usize,
    card: Card,
) -> GameResult {
    let loc = Location::Pyramid { row, col };
    let state = card_state(game, view, loc);
    let rect = card_rect(layout::card_pos(row, col));
    draw_card_face(ctx, canvas, rect, card, state, game.is_available(loc))
}

fn draw_piles(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &PyramidGame,
    view: &GameView,
) -> GameResult {
    draw_text(
        canvas,
        "STOCK",
        (layout::stock_pos().0, layout::PILE_Y - 24.0),
        18.0,
        text_color(),
    );
    draw_text(
        canvas,
        "WASTE",
        (layout::waste_pos().0, layout::PILE_Y - 24.0),
        18.0,
        text_color(),
    );
    draw_stock(ctx, canvas, game, view.hover == Some(Zone::Stock))?;
    draw_waste(ctx, canvas, game, view)
}

fn draw_stock(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &PyramidGame,
    hovered: bool,
) -> GameResult {
    let rect = card_rect(layout::stock_pos());
    if game.stock.is_empty() {
        return draw_empty_slot(
            ctx,
            canvas,
            rect,
            if game.can_redeal() { "REDEAL" } else { "—" },
            hovered,
        );
    }
    fill_rect(ctx, canvas, rect, card_back())?;
    stroke_rect(ctx, canvas, inset(rect, 6.0), 2.0, Color::WHITE)?;
    if hovered {
        stroke_rect(ctx, canvas, rect, 3.0, Color::WHITE)?;
    }
    draw_centered_text(
        ctx,
        canvas,
        center_of(rect),
        &game.stock.len().to_string(),
        32.0,
        Color::WHITE,
    );
    Ok(())
}

fn draw_waste(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &PyramidGame,
    view: &GameView,
) -> GameResult {
    let rect = card_rect(layout::waste_pos());
    match game.waste.last() {
        Some(card) => {
            let state = card_state(game, view, Location::Waste);
            draw_card_face(ctx, canvas, rect, *card, state, true)
        }
        None => draw_empty_slot(ctx, canvas, rect, "—", view.hover == Some(Zone::Waste)),
    }
}

fn draw_empty_slot(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    label: &str,
    hovered: bool,
) -> GameResult {
    let border = if hovered { Color::WHITE } else { slot_border() };
    stroke_rect(ctx, canvas, rect, 2.0, border)?;
    draw_centered_text(ctx, canvas, center_of(rect), label, 22.0, slot_border());
    Ok(())
}

/// Border emphasis for a card: selected/partnered/hovered cards and
/// available Kings get a coloured outline, other exposed cards a
/// plain grey one, covered cards none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardState {
    Selected,
    Partner,
    Hover,
    King,
    Available,
    Covered,
}

fn card_state(game: &PyramidGame, view: &GameView, loc: Location) -> CardState {
    if !game.is_available(loc) {
        return CardState::Covered;
    }
    if view.selected == Some(loc) {
        return CardState::Selected;
    }
    if view
        .selected
        .is_some_and(|sel| game.can_remove_pair(sel, loc))
    {
        return CardState::Partner;
    }
    if view.hover == Some(zone_of(loc)) {
        return CardState::Hover;
    }
    if game.can_remove_king(loc) {
        return CardState::King;
    }
    CardState::Available
}

fn zone_of(loc: Location) -> Zone {
    match loc {
        Location::Waste => Zone::Waste,
        Location::Pyramid { row, col } => Zone::Pyramid { row, col },
    }
}

fn state_border(state: CardState) -> Option<(f32, Color)> {
    match state {
        CardState::Selected => Some((4.0, gold())),
        CardState::Partner => Some((3.0, gold())),
        CardState::Hover => Some((3.0, Color::WHITE)),
        CardState::King => Some((2.5, gold())),
        CardState::Available => Some((1.5, Color::from_rgb(120, 120, 120))),
        CardState::Covered => None,
    }
}

/// Load (and cache) the SVG card image for `card`, rasterized from
/// the shared card assets under `godot/board_games_godot3/assets/cards/` —
/// the same set Klondike uses. Returns an error when the file cannot be
/// found, so callers can fall back to the drawn text face.
fn get_or_load_card_image(
    ctx: &mut Context,
    card: Card,
) -> Result<ggez::graphics::Image, Box<dyn std::error::Error>> {
    static CACHE: Mutex<Option<HashMap<String, ggez::graphics::Image>>> = Mutex::new(None);

    let filename = card.svg_filename();
    let mut cache_guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = cache_guard.get_or_insert_with(HashMap::new);

    if let Some(img) = map.get(&filename) {
        return Ok(img.clone());
    }

    let paths = [
        format!(
            "{}/../../../godot/board_games_godot3/assets/cards/{}",
            env!("CARGO_MANIFEST_DIR"),
            filename
        ),
        format!("godot/board_games_godot3/assets/cards/{}", filename),
        format!("../godot/board_games_godot3/assets/cards/{}", filename),
        format!("../../godot/board_games_godot3/assets/cards/{}", filename),
        format!("assets/cards/{}", filename),
    ];

    let mut svg_data = None;
    for p in &paths {
        if let Ok(data) = std::fs::read(p) {
            svg_data = Some(data);
            break;
        }
    }

    let data = svg_data.ok_or_else(|| format!("SVG file not found for {}", filename))?;

    let opt = usvg::Options::default();
    let resolvers = usvg::Resolvers::default();
    let rtree = usvg::Tree::from_data(&data, &opt, &resolvers)?;
    let size = rtree.size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width() as u32, size.height() as u32)
        .ok_or("Failed to create pixmap")?;
    resvg::render(
        &rtree,
        tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );

    let pixels = pixmap.data();
    let img = ggez::graphics::Image::from_pixels(
        ctx,
        pixels,
        ggez::graphics::ImageFormat::Rgba8UnormSrgb,
        size.width() as u32,
        size.height() as u32,
    );

    map.insert(filename, img.clone());
    Ok(img)
}

fn draw_card_face(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    card: Card,
    state: CardState,
    exposed: bool,
) -> GameResult {
    let face = if exposed {
        card_face()
    } else {
        card_face_covered()
    };
    fill_rect(ctx, canvas, rect, face)?;
    if let Some((width, color)) = state_border(state) {
        stroke_rect(ctx, canvas, rect, width, color)?;
    }
    // Prefer the shared SVG card art (same as Klondike); fall back to
    // the drawn text label when the SVG is unavailable.
    let svg_loaded = if let Ok(img) = get_or_load_card_image(ctx, card) {
        canvas.draw(
            &img,
            DrawParam::default()
                .dest(Vec2::new(rect.x, rect.y))
                .scale(Vec2::new(
                    rect.w / img.width() as f32,
                    rect.h / img.height() as f32,
                )),
        );
        true
    } else {
        false
    };
    if !svg_loaded {
        draw_card_labels(ctx, canvas, rect, card);
    }
    Ok(())
}

fn draw_card_labels(ctx: &mut Context, canvas: &mut Canvas, rect: Rect, card: Card) {
    let color = suit_color(card.suit);
    draw_text(
        canvas,
        &card.label(),
        (rect.x + 6.0, rect.y + 4.0),
        21.0,
        color,
    );
    draw_centered_text(
        ctx,
        canvas,
        (rect.x + rect.w / 2.0, rect.y + rect.h * 0.62),
        &card.suit.letter().to_string(),
        42.0,
        color,
    );
    draw_text(
        canvas,
        &card.label(),
        (rect.x + rect.w - 34.0, rect.y + rect.h - 26.0),
        17.0,
        color,
    );
}

fn draw_game_over(ctx: &mut Context, canvas: &mut Canvas, game: &PyramidGame) -> GameResult {
    let full = Rect::new(0.0, 0.0, layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
    fill_rect(ctx, canvas, full, Color::from_rgba(0, 0, 0, 120))?;
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 230.0, 250.0, 460.0, 170.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 230))?;
    stroke_rect(ctx, canvas, panel, 3.0, gold())?;
    let headline = if game.is_won() {
        "You Win!"
    } else {
        "No Moves Left"
    };
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 292.0),
        headline,
        42.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 340.0),
        &format!(
            "Cards left: {}    Moves: {}",
            game.pyramid_count(),
            game.moves_made
        ),
        24.0,
        Color::from_rgb(240, 220, 180),
    );
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 382.0),
        "[N] New game    [U] undo",
        22.0,
        text_color(),
    );
    Ok(())
}

fn panel_center(panel: Rect) -> (f32, f32) {
    (panel.x + panel.w / 2.0, panel.y)
}

fn card_rect(pos: (f32, f32)) -> Rect {
    Rect::new(pos.0, pos.1, layout::CARD_WIDTH, layout::CARD_HEIGHT)
}

fn inset(rect: Rect, by: f32) -> Rect {
    Rect::new(
        rect.x + by,
        rect.y + by,
        rect.w - 2.0 * by,
        rect.h - 2.0 * by,
    )
}

fn center_of(rect: Rect) -> (f32, f32) {
    (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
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
