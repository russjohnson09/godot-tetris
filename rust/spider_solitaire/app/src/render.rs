//! Drawing: felt table, 10 tableau columns, stock and waste piles,
//! status/hint lines, and the win/loss panel.
//! All geometry comes from `layout` so what is drawn is exactly what
//! hit testing expects.
//!
//! Card faces use the shared SVG art under `godot/board_games_godot3/assets/cards/`, rasterized at runtime with `resvg`. When an SVG
//! cannot be loaded, the card falls back to a drawn white face with
//! the rank/suit label in a corner and a large suit letter in the
//! centre (red for Hearts/Diamonds, near-black for Spades/Clubs).
//! Face-down cards are drawn as card backs.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use resvg::{tiny_skia, usvg};
use spider_solitaire_core::{Card, NUM_TABLEAU, SpiderGame};
use std::collections::HashMap;
use std::sync::Mutex;

use crate::layout::{self, Zone};

/// Presentation state beyond the rules: the selected card (first
/// half of a pair) and the zone under the mouse cursor.
#[derive(Clone, Copy, Debug, Default)]
pub struct GameView {
    pub selected: Option<usize>,
    pub selected_start: usize,
    pub hover: Option<Zone>,
}

pub fn window_bg() -> Color {
    ggez::graphics::Color::from_rgb(21, 60, 40)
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

fn suit_color(suit: spider_solitaire_core::Suit) -> Color {
    match suit {
        spider_solitaire_core::Suit::Hearts | spider_solitaire_core::Suit::Diamonds => red_suit(),
        spider_solitaire_core::Suit::Spades | spider_solitaire_core::Suit::Clubs => black_suit(),
    }
}

/// Everything for a game in progress: status and hint lines, the
/// tableau columns, the piles, the help line, and a win/loss
/// panel over the board once the game has ended.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &SpiderGame,
    view: &GameView,
) -> GameResult {
    draw_status(canvas, game);
    draw_hint(canvas, game);
    draw_tableau(ctx, canvas, game, view)?;
    draw_piles(ctx, canvas, game, view)?;
    draw_help(ctx, canvas);
    if game.is_won() || game.is_lost() {
        draw_game_over(ctx, canvas, game)?;
    }
    Ok(())
}

fn draw_status(canvas: &mut Canvas, game: &SpiderGame) {
    let status = format!(
        "Spider Solitaire   Cards in play: {}   Stock: {}   Moves: {}   Passes: {}",
        game.cards_in_play(),
        game.stock.len(),
        game.moves_made,
        game.passes_used
    );
    draw_text(canvas, &status, (24.0, 14.0), 24.0, text_color());
}

fn draw_hint(canvas: &mut Canvas, game: &SpiderGame) {
    let hint = if game.is_won() {
        "You won! Press [N] for a new game.".to_string()
    } else if game.is_lost() {
        "No moves left. Press [U] to undo or [N] for a new game.".to_string()
    } else if game.can_deal_stock() {
        "Click stock to deal a new row, or drag a run onto another column.".to_string()
    } else {
        "No empty columns — move cards to free one, then deal stock [Space].".to_string()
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
        "Click a column to select a run, then click another column to move it.  [Space] deal  [U] undo  [N] new  [Esc] quit",
        19.0,
        text_color(),
    );
}

/// Draw all tableau columns, bottom row first so upper cards overlap.
fn draw_tableau(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &SpiderGame,
    view: &GameView,
) -> GameResult {
    for col in 0..NUM_TABLEAU {
        let cards = &game.tableau[col];
        if cards.is_empty() {
            // Draw empty column slot
            let x = layout::column_x(col);
            let rect = Rect::new(
                x,
                layout::TABLEAU_Y,
                layout::CARD_WIDTH,
                layout::CARD_HEIGHT,
            );
            draw_empty_slot(ctx, canvas, rect, false)?;
            continue;
        }
        for (i, &card) in cards.iter().enumerate() {
            let x = layout::column_x(col);
            // Card `i` sits above every card below it (indices i+1..):
            // each card's offset pushes the cards beneath it further down,
            // so the top-facing card ends up furthest down the screen.
            let y = layout::card_y(game, col, i);
            let rect = Rect::new(x, y, layout::CARD_WIDTH, layout::CARD_HEIGHT);
            let loc = (col, i);
            draw_tableau_card(ctx, canvas, game, view, loc, rect, card)?;
        }
    }
    Ok(())
}

fn draw_tableau_card(
    ctx: &mut Context,
    canvas: &mut Canvas,
    _game: &SpiderGame,
    view: &GameView,
    loc: (usize, usize),
    rect: Rect,
    card: Card,
) -> GameResult {
    let (col, idx) = loc;
    let is_selected = view.selected == Some(col) && idx >= view.selected_start;
    let is_hovered = view.hover == Some(Zone::Tableau { col });

    if card.face_up {
        let state = if is_selected {
            CardState::Selected
        } else if is_hovered {
            CardState::Hover
        } else {
            CardState::Normal
        };
        draw_card_face(ctx, canvas, rect, card, state)
    } else {
        draw_card_back(ctx, canvas, rect)
    }
}

fn draw_piles(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &SpiderGame,
    view: &GameView,
) -> GameResult {
    let (sx, sy) = layout::STOCK_POS;
    let (wx, wy) = layout::WASTE_POS;

    draw_text(canvas, "STOCK", (sx, sy - 24.0), 18.0, text_color());
    draw_text(canvas, "WASTE", (wx, wy - 24.0), 18.0, text_color());

    draw_stock(ctx, canvas, game, view.hover == Some(Zone::Stock))?;
    draw_waste(ctx, canvas, game, view)
}

fn draw_stock(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &SpiderGame,
    hovered: bool,
) -> GameResult {
    let rect = Rect::new(
        layout::STOCK_POS.0,
        layout::STOCK_POS.1,
        layout::CARD_WIDTH,
        layout::CARD_HEIGHT,
    );
    if game.stock.is_empty() {
        return draw_empty_slot(ctx, canvas, rect, hovered);
    }
    draw_card_back(ctx, canvas, rect)?;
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
    _game: &SpiderGame,
    view: &GameView,
) -> GameResult {
    let rect = Rect::new(
        layout::WASTE_POS.0,
        layout::WASTE_POS.1,
        layout::CARD_WIDTH,
        layout::CARD_HEIGHT,
    );
    // Spider Solitaire doesn't have a waste pile in the traditional sense,
    // but we draw the last dealt card if there's a recent deal, or just an empty slot
    // For now, just draw an empty slot since Spider deals to all columns
    draw_empty_slot(ctx, canvas, rect, view.hover == Some(Zone::Waste))
}

fn draw_empty_slot(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    hovered: bool,
) -> GameResult {
    let border = if hovered { Color::WHITE } else { slot_border() };
    stroke_rect(ctx, canvas, rect, 2.0, border)?;
    Ok(())
}

fn draw_card_back(ctx: &mut Context, canvas: &mut Canvas, rect: Rect) -> GameResult {
    fill_rect(ctx, canvas, rect, card_back())?;
    stroke_rect(ctx, canvas, inset(rect, 6.0), 2.0, Color::WHITE)
}

/// Border emphasis for a face-up card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardState {
    Selected,
    Hover,
    Normal,
}

fn state_border(state: CardState) -> Option<(f32, Color)> {
    match state {
        CardState::Selected => Some((4.0, gold())),
        CardState::Hover => Some((3.0, Color::WHITE)),
        CardState::Normal => Some((1.5, Color::from_rgb(120, 120, 120))),
    }
}

/// Load (and cache) the SVG card image for `card`, rasterized from
/// the shared card assets under `godot/board_games_godot3/assets/cards/` —
/// same set Klondike, Pyramid, and Golf use. Returns an error when
/// the file cannot be found, so callers can fall back to the drawn
/// text face.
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
) -> GameResult {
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
        fill_rect(ctx, canvas, rect, Color::from_rgb(246, 244, 238))?;
        false
    };
    if !svg_loaded {
        draw_card_labels(ctx, canvas, rect, card);
    }
    if let Some((width, color)) = state_border(state) {
        stroke_rect(ctx, canvas, rect, width, color)?;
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

fn draw_game_over(ctx: &mut Context, canvas: &mut Canvas, game: &SpiderGame) -> GameResult {
    let full = Rect::new(0.0, 0.0, layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
    fill_rect(ctx, canvas, full, Color::from_rgba(0, 0, 0, 120))?;
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 230.0, 260.0, 460.0, 170.0);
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
        (panel_center(panel).0, 302.0),
        headline,
        42.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 350.0),
        &format!(
            "Cards in play: {}    Moves: {}",
            game.cards_in_play(),
            game.moves_made
        ),
        24.0,
        Color::from_rgb(240, 220, 180),
    );
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 392.0),
        "[N] New game    [U] undo",
        22.0,
        text_color(),
    );
    Ok(())
}

fn panel_center(panel: Rect) -> (f32, f32) {
    (panel.x + panel.w / 2.0, panel.y)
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
