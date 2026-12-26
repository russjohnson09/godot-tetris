//! Drawing: felt table, three overlapping peaks, the base row,
//! stock and waste piles, status/hint lines, and the win/loss panel.
//! All geometry comes from `layout` in the app's virtual
//! 900x660 space so what is drawn is exactly what hit testing
//! expects; `main` maps the virtual space onto whatever real
//! framebuffer the window has with a `Camera2D`.
//!
//! Card faces use the shared SVG art under `godot/board_games/assets/cards/`,
//! rasterized once with `resvg` at twice the card size and cached as
//! textures. When an SVG cannot be loaded, the card falls back to a
//! drawn white face with the rank/suit label in a corner and a large
//! suit letter in the centre (red for Hearts/Diamonds, near-black
//! for Spades/Clubs). Still-covered peak cards are drawn face-down;
//! available cards that may move to the waste get a gold outline.

use macroquad::prelude::*;
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;
use std::sync::Mutex;
use tripeaks_core::{BASE_CARDS, Card, Location, Suit, TriPeaksGame};

use crate::layout::{self, Zone};

/// Presentation state beyond the rules: the zone under the pointer.
#[derive(Clone, Copy, Debug, Default)]
pub struct GameView {
    pub hover: Option<Zone>,
}

/// Texture pixels per card: twice the virtual card size keeps faces
/// sharp when the camera scales up while staying small enough for
/// the Pi 3B's 1 GB of RAM (52 cards ≈ 9 MiB of texture memory).
const CARD_TEXTURE_SCALE: f32 = 2.0;

pub fn window_bg() -> Color {
    Color::from_rgba(21, 60, 40, 255)
}

fn card_back() -> Color {
    Color::from_rgba(52, 64, 140, 255)
}

fn gold() -> Color {
    Color::from_rgba(255, 200, 40, 255)
}

fn red_suit() -> Color {
    Color::from_rgba(200, 30, 40, 255)
}

fn black_suit() -> Color {
    Color::from_rgba(25, 25, 30, 255)
}

fn slot_border() -> Color {
    Color::from_rgba(255, 255, 255, 90)
}

fn suit_color(suit: Suit) -> Color {
    match suit {
        Suit::Hearts | Suit::Diamonds => red_suit(),
        Suit::Spades | Suit::Clubs => black_suit(),
    }
}

/// Everything for a game in progress: status and hint lines, the
/// peaks and base row, the piles, the help line, and a win/loss
/// panel over the board once the game has ended.
pub fn draw_game(game: &TriPeaksGame, view: &GameView) {
    draw_status(game);
    draw_hint(game);
    draw_peaks(game, view);
    draw_base(game, view);
    draw_piles(game, view);
    draw_help();
    if game.is_won() || game.is_lost() {
        draw_game_over(game);
    }
}

fn draw_status(game: &TriPeaksGame) {
    let status = format!(
        "TriPeaks   Cards left: {}   Stock: {}   Waste: {}   Moves: {}",
        game.remaining(),
        game.stock.len(),
        game.waste.len(),
        game.moves_made
    );
    draw_label(&status, (24.0, 14.0), 24.0, WHITE);
}

fn draw_hint(game: &TriPeaksGame) {
    let hint = match game.waste_top() {
        Some(top) if !game.legal_moves().is_empty() => format!(
            "Click a gold card one rank from the waste {} to move it",
            top.label()
        ),
        Some(top) if !game.stock.is_empty() => format!(
            "No card is one rank from waste {} — click stock to draw",
            top.label()
        ),
        Some(top) if game.can_redeal() => format!(
            "No card is one rank from waste {} — click stock to redeal",
            top.label()
        ),
        Some(_) => "No moves left".to_string(),
        None => "Click the stock to draw".to_string(),
    };
    draw_label(&hint, (24.0, 46.0), 20.0, Color::from_rgba(240, 220, 180, 255));
}

fn draw_help() {
    draw_centered_label(
        (layout::WINDOW_WIDTH / 2.0, layout::WINDOW_HEIGHT - 24.0),
        "Click a card to move it to the waste.  [Space] draw  [U] undo  [N] new  [Esc] quit",
        19.0,
        WHITE,
    );
}

/// The peaks, top row first so each lower row overlaps the row above.
fn draw_peaks(game: &TriPeaksGame, view: &GameView) {
    for index in layout::peaks_in_draw_order() {
        if let Some(card) = game.peaks[index] {
            let loc = Location::Peak(index);
            let rect = card_rect(layout::peak_pos(index));
            draw_tableau_card(game, view, loc, rect, card);
        }
    }
}

/// The base row, drawn last (frontmost) over the peaks' lower cards.
fn draw_base(game: &TriPeaksGame, view: &GameView) {
    for index in 0..BASE_CARDS {
        if let Some(card) = game.base[index] {
            let loc = Location::Base(index);
            let rect = card_rect(layout::base_pos(index));
            draw_tableau_card(game, view, loc, rect, card);
        }
    }
}

fn draw_tableau_card(
    game: &TriPeaksGame,
    view: &GameView,
    loc: Location,
    rect: Rect,
    card: Card,
) {
    if game.is_available(loc) {
        draw_card_face(rect, card, card_state(game, view, loc));
    } else {
        // Covered peak card: still face-down.
        draw_card_back(rect);
    }
}

fn draw_piles(game: &TriPeaksGame, view: &GameView) {
    draw_label(
        "STOCK",
        (layout::stock_pos().0, layout::PILE_Y - 24.0),
        18.0,
        WHITE,
    );
    draw_label(
        "WASTE",
        (layout::waste_pos().0, layout::PILE_Y - 24.0),
        18.0,
        WHITE,
    );
    draw_stock(game, view.hover == Some(Zone::Stock));
    draw_waste(game, view);
}

fn draw_stock(game: &TriPeaksGame, hovered: bool) {
    let rect = card_rect(layout::stock_pos());
    if game.stock.is_empty() {
        draw_empty_slot(
            rect,
            if game.can_redeal() { "REDEAL" } else { "—" },
            hovered,
        );
        return;
    }
    draw_card_back(rect);
    if hovered {
        stroke_rect(rect, 3.0, WHITE);
    }
    draw_centered_label(
        center_of(rect),
        &game.stock.len().to_string(),
        32.0,
        WHITE,
    );
}

fn draw_waste(game: &TriPeaksGame, view: &GameView) {
    let rect = card_rect(layout::waste_pos());
    match game.waste_top() {
        Some(card) => {
            let state = if view.hover == Some(Zone::Waste) {
                CardState::Hover
            } else {
                CardState::Available
            };
            draw_card_face(rect, card, state);
        }
        None => draw_empty_slot(rect, "—", view.hover == Some(Zone::Waste)),
    }
}

fn draw_empty_slot(rect: Rect, label: &str, hovered: bool) {
    let border = if hovered { WHITE } else { slot_border() };
    stroke_rect(rect, 2.0, border);
    draw_centered_label(center_of(rect), label, 22.0, slot_border());
}

fn draw_card_back(rect: Rect) {
    fill_rect(rect, card_back());
    stroke_rect(inset(rect, 6.0), 2.0, WHITE);
}

/// Border emphasis for a face-up card: a card that may move to the
/// waste gets a gold outline, a hovered available card a white one,
/// and any other available card a plain grey one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardState {
    Playable,
    Hover,
    Available,
}

fn card_state(game: &TriPeaksGame, view: &GameView, loc: Location) -> CardState {
    if game.can_move_to_waste(loc) {
        CardState::Playable
    } else if view.hover == Some(zone_of(loc)) {
        CardState::Hover
    } else {
        CardState::Available
    }
}

fn zone_of(loc: Location) -> Zone {
    match loc {
        Location::Peak(index) => Zone::Peak(index),
        Location::Base(index) => Zone::Base(index),
    }
}

fn state_border(state: CardState) -> Option<(f32, Color)> {
    match state {
        CardState::Playable => Some((4.0, gold())),
        CardState::Hover => Some((3.0, WHITE)),
        CardState::Available => Some((1.5, Color::from_rgba(120, 120, 120, 255))),
    }
}

/// Load (and cache) the SVG card texture for `card`, rasterized from
/// the shared card assets under `godot/board_games/assets/cards/` —
/// same set Klondike, Pyramid, and Golf use. Returns an error when
/// the file cannot be found, so callers can fall back to the drawn
/// text face.
fn get_or_load_card_texture(card: Card) -> Result<Texture2D, Box<dyn std::error::Error>> {
    static CACHE: Mutex<Option<HashMap<String, Texture2D>>> = Mutex::new(None);

    let filename = card.svg_filename();
    let mut cache_guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = cache_guard.get_or_insert_with(HashMap::new);

    if let Some(tex) = map.get(&filename) {
        return Ok(tex.clone());
    }

    let paths = [
        format!(
            "{}/../../../godot/board_games/assets/cards/{}",
            env!("CARGO_MANIFEST_DIR"),
            filename
        ),
        format!("godot/board_games/assets/cards/{}", filename),
        format!("../godot/board_games/assets/cards/{}", filename),
        format!("../../godot/board_games/assets/cards/{}", filename),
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
    let tex_w = (layout::CARD_WIDTH * CARD_TEXTURE_SCALE) as u32;
    let tex_h = (layout::CARD_HEIGHT * CARD_TEXTURE_SCALE) as u32;
    let mut pixmap =
        tiny_skia::Pixmap::new(tex_w, tex_h).ok_or("Failed to create pixmap")?;
    resvg::render(
        &rtree,
        tiny_skia::Transform::from_scale(
            tex_w as f32 / size.width(),
            tex_h as f32 / size.height(),
        ),
        &mut pixmap.as_mut(),
    );

    let tex = Texture2D::from_rgba8(tex_w as u16, tex_h as u16, pixmap.data());
    tex.set_filter(FilterMode::Linear);
    map.insert(filename, tex.clone());
    Ok(tex)
}

fn draw_card_face(rect: Rect, card: Card, state: CardState) {
    // Prefer the shared SVG card art (same as Klondike); fall back to
    // the drawn text label when the SVG is unavailable.
    let svg_loaded = if let Ok(tex) = get_or_load_card_texture(card) {
        draw_texture_ex(
            &tex,
            rect.x,
            rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rect.w, rect.h)),
                ..Default::default()
            },
        );
        true
    } else {
        fill_rect(rect, Color::from_rgba(246, 244, 238, 255));
        false
    };
    if !svg_loaded {
        draw_card_labels(rect, card);
    }
    if let Some((width, color)) = state_border(state) {
        stroke_rect(rect, width, color);
    }
}

fn draw_card_labels(rect: Rect, card: Card) {
    let color = suit_color(card.suit);
    draw_label(&card.label(), (rect.x + 6.0, rect.y + 4.0), 21.0, color);
    draw_centered_label(
        (rect.x + rect.w / 2.0, rect.y + rect.h * 0.62),
        &card.suit.letter().to_string(),
        42.0,
        color,
    );
    draw_label(
        &card.label(),
        (rect.x + rect.w - 34.0, rect.y + rect.h - 26.0),
        17.0,
        color,
    );
}

fn draw_game_over(game: &TriPeaksGame) {
    let full = Rect::new(0.0, 0.0, layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
    fill_rect(full, Color::from_rgba(0, 0, 0, 120));
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 230.0, 260.0, 460.0, 170.0);
    fill_rect(panel, Color::from_rgba(40, 40, 40, 230));
    stroke_rect(panel, 3.0, gold());
    let headline = if game.is_won() {
        "You Win!"
    } else {
        "No Moves Left"
    };
    draw_centered_label(
        (panel.x + panel.w / 2.0, 302.0),
        headline,
        42.0,
        WHITE,
    );
    draw_centered_label(
        (panel.x + panel.w / 2.0, 350.0),
        &format!(
            "Cards left: {}    Moves: {}",
            game.remaining(),
            game.moves_made
        ),
        24.0,
        Color::from_rgba(240, 220, 180, 255),
    );
    draw_centered_label(
        (panel.x + panel.w / 2.0, 392.0),
        "[N] New game    [U] undo",
        22.0,
        WHITE,
    );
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

fn fill_rect(rect: Rect, color: Color) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
}

fn stroke_rect(rect: Rect, width: f32, color: Color) {
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, width, color);
}

/// `pos` is the top-left corner of the text box; `draw_text` expects
/// a baseline, so the y is shifted down by the font ascent.
fn draw_label(text: &str, pos: (f32, f32), size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, pos.0, pos.1 + dims.offset_y, size, color);
}

/// Draws `text` centred on `center` (both axes).
fn draw_centered_label(center: (f32, f32), text: &str, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(
        text,
        center.0 - dims.width / 2.0,
        center.1 - dims.height / 2.0 + dims.offset_y,
        size,
        color,
    );
}
