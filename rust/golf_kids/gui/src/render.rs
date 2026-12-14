//! Drawing: felt table, stock and waste piles, the four stacked
//! tableau piles, status/hint lines, and the win/loss panel. All
//! geometry comes from `layout` so what is drawn is exactly what hit
//! testing expects.
//!
//! Card faces use the same SVG art as Klondike (`rust/klondike/
//! assets/cards/`), rasterized at runtime with `resvg`. When an SVG
//! cannot be loaded, the card falls back to a drawn white face with
//! the rank/suit label in a corner and a large suit letter in the
//! centre (red for Hearts/Diamonds, near-black for Spades/Clubs).
//! Tableau pile tops that may move to the waste get a gold outline.

use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use golf_core::{Card, GolfGame, NUM_PILES, Suit};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;
use std::sync::Mutex;

use crate::layout::{self, Zone};

/// Presentation state beyond the rules: the zone under the mouse.
#[derive(Clone, Copy, Debug, Default)]
pub struct GameView {
    pub hover: Option<Zone>,
}

pub fn window_bg() -> Color {
    Color::from_rgb(21, 60, 40)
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
/// piles, the help line, and a win/loss panel over the board once the
/// game has ended.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &GolfGame,
    view: &GameView,
    instruction: &str,
) -> GameResult {
    draw_status(canvas, game);
    draw_hint(canvas, game);
    draw_piles_row(ctx, canvas, game, view)?;
    draw_tableau(ctx, canvas, game, view)?;
    draw_instruction(ctx, canvas, instruction);
    draw_help(ctx, canvas);
    if game.is_won() || game.is_lost() {
        draw_game_over(ctx, canvas, game)?;
    }
    Ok(())
}

fn draw_status(canvas: &mut Canvas, game: &GolfGame) {
    let status = format!(
        "Golf Kids   Cards left: {}   Draw pile: {}   Moves: {}",
        game.score(),
        game.stock.len(),
        game.moves_made
    );
    draw_text(canvas, &status, (24.0, 14.0), 24.0, text_color());
}

fn draw_hint(canvas: &mut Canvas, game: &GolfGame) {
    let hint = match game.waste_top() {
        Some(top) if !game.legal_moves().is_empty() => format!(
            "Click a gold pile top (one rank from {}) to move it",
            top.label()
        ),
        Some(top) if !game.stock.is_empty() => format!(
            "No pile top is one rank from {} — click the draw pile",
            top.label()
        ),
        Some(top) if game.can_redeal() => format!(
            "No pile top is one rank from {} — click to redeal",
            top.label()
        ),
        Some(_) => "No moves left".to_string(),
        None => "Click the draw pile to start".to_string(),
    };
    draw_text(
        canvas,
        &hint,
        (24.0, 46.0),
        20.0,
        Color::from_rgb(240, 220, 180),
    );
}

fn draw_instruction(ctx: &mut Context, canvas: &mut Canvas, instruction: &str) {
    if instruction.is_empty() {
        return;
    }
    // Wrap long instruction text across multiple lines
    let max_width = layout::WINDOW_WIDTH - 48.0;
    let lines = wrap_text(ctx, instruction, 20.0, max_width);
    let start_y = layout::WINDOW_HEIGHT - 80.0 - (lines.len() as f32 * 24.0);
    for (i, line) in lines.iter().enumerate() {
        draw_text(
            canvas,
            line,
            (24.0, start_y + i as f32 * 24.0),
            20.0,
            Color::from_rgb(255, 255, 200),
        );
    }
}

fn wrap_text(ctx: &mut Context, text: &str, scale: f32, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();
    
    for word in text.split_whitespace() {
        let test_line = if current_line.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current_line, word)
        };
        
        let mut label = Text::new(test_line.clone());
        label.set_scale(scale);
        let dims = label.dimensions(ctx);
        
        if dims.w > max_width && !current_line.is_empty() {
            lines.push(current_line);
            current_line = word.to_string();
        } else {
            current_line = test_line;
        }
    }
    
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    
    lines
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, layout::WINDOW_HEIGHT - 24.0),
        "Click pile / draw pile.  [Space] draw  [U] undo  [N] new  [Esc] quit",
        19.0,
        text_color(),
    );
}

fn draw_piles_row(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &GolfGame,
    view: &GameView,
) -> GameResult {
    draw_text(
        canvas,
        "DRAW PILE",
        (layout::stock_pos().0, layout::PILE_Y - 24.0),
        18.0,
        text_color(),
    );
    draw_text(
        canvas,
        "MIDDLE CARD",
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
    game: &GolfGame,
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
    game: &GolfGame,
    view: &GameView,
) -> GameResult {
    let rect = card_rect(layout::waste_pos());
    match game.waste_top() {
        Some(card) => {
            let state = if view.hover == Some(Zone::Waste) {
                CardState::Hover
            } else {
                CardState::Top
            };
            draw_card_face(ctx, canvas, rect, card, state)
        }
        None => draw_empty_slot(ctx, canvas, rect, "—", view.hover == Some(Zone::Waste)),
    }
}

/// The tableau, pile by pile and bottom card first so each pile's top
/// card ends up fully visible at the bottom of its stack.
fn draw_tableau(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &GolfGame,
    view: &GameView,
) -> GameResult {
    for pile in 0..NUM_PILES {
        draw_text(
            canvas,
            &format!("PILE {}", pile + 1),
            (layout::pile_pos(pile).0, layout::TABLEAU_Y - 24.0),
            18.0,
            text_color(),
        );
        if game.tableau[pile].is_empty() {
            draw_empty_slot(
                ctx,
                canvas,
                card_rect(layout::pile_pos(pile)),
                "—",
                false,
            )?;
            continue;
        }
        for (depth, card) in game.tableau[pile].iter().enumerate() {
            let is_top = depth + 1 == game.tableau[pile].len();
            let state = pile_card_state(game, view, pile, is_top);
            draw_card_face(ctx, canvas, card_rect(layout::card_pos(pile, depth)), *card, state)?;
        }
        // Re-stroke the top card so its outline is not covered by the
        // cards drawn underneath it.
        let rect = card_rect(layout::top_card_pos(game, pile));
        let state = pile_card_state(game, view, pile, true);
        if let Some((width, color)) = state_border(state) {
            stroke_rect(ctx, canvas, rect, width, color)?;
        }
    }
    Ok(())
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

/// Border emphasis for a card: a pile top that may move to the waste
/// gets a gold outline, a hovered top card a white one, any other
/// pile top a plain grey one, and buried cards none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardState {
    Playable,
    Hover,
    Top,
    Buried,
}

fn pile_card_state(game: &GolfGame, view: &GameView, pile: usize, is_top: bool) -> CardState {
    if !is_top {
        return CardState::Buried;
    }
    if game.can_move_to_waste(pile) {
        return CardState::Playable;
    }
    if view.hover == Some(Zone::Pile(pile)) {
        return CardState::Hover;
    }
    CardState::Top
}

fn state_border(state: CardState) -> Option<(f32, Color)> {
    match state {
        CardState::Playable => Some((4.0, gold())),
        CardState::Hover => Some((3.0, Color::WHITE)),
        CardState::Top => Some((1.5, Color::from_rgb(120, 120, 120))),
        CardState::Buried => None,
    }
}

/// Load (and cache) the SVG card image for `card`, rasterized from
/// the shared card assets under `rust/klondike/assets/cards/` — the
/// same set Klondike and Golf use. Returns an error when the file
/// cannot be found, so callers can fall back to the drawn text face.
fn get_or_load_card_image(
    ctx: &mut Context,
    card: Card,
) -> Result<ggez::graphics::Image, Box<dyn std::error::Error>> {
    static CACHE: Mutex<Option<HashMap<String, ggez::graphics::Image>>> = Mutex::new(None);

    let filename = card.svg_filename();
    let mut cache_guard = CACHE.lock().unwrap();
    let map = cache_guard.get_or_insert_with(HashMap::new);

    if let Some(img) = map.get(&filename) {
        return Ok(img.clone());
    }

    let paths = [
        format!(
            "{}/../../klondike/assets/cards/{}",
            env!("CARGO_MANIFEST_DIR"),
            filename
        ),
        format!("../assets/cards/{}", filename),
        format!("assets/cards/{}", filename),
        format!("rust/klondike/assets/cards/{}", filename),
        format!("../klondike/assets/cards/{}", filename),
        format!("../../klondike/assets/cards/{}", filename),
        format!("../../../klondike/assets/cards/{}", filename),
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
    let fontdb = usvg::fontdb::Database::new();
    let rtree = usvg::Tree::from_data(&data, &opt, &fontdb)?;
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
    // Prefer the shared SVG card art (same as Golf); fall back to
    // the drawn text label when the SVG is unavailable.
    let svg_loaded = if let Ok(img) = get_or_load_card_image(ctx, card) {
        canvas.draw(
            &img,
            DrawParam::default().dest(Vec2::new(rect.x, rect.y)).scale(Vec2::new(
                rect.w / img.width() as f32,
                rect.h / img.height() as f32,
            )),
        );
        true
    } else {
        false
    };
    if !svg_loaded {
        fill_rect(
            ctx,
            canvas,
            rect,
            Color::from_rgb(246, 244, 238),
        )?;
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

fn draw_game_over(ctx: &mut Context, canvas: &mut Canvas, game: &GolfGame) -> GameResult {
    let full = Rect::new(0.0, 0.0, layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
    fill_rect(ctx, canvas, full, Color::from_rgba(0, 0, 0, 120))?;
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 230.0, 280.0, 460.0, 170.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 230))?;
    stroke_rect(ctx, canvas, panel, 3.0, gold())?;
    let headline = if game.is_won() {
        "You Did It! You Win!"
    } else {
        "No Moves Left"
    };
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 322.0),
        headline,
        42.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 370.0),
        &format!("Cards left: {}    Moves: {}", game.score(), game.moves_made),
        24.0,
        Color::from_rgb(240, 220, 180),
    );
    draw_centered_text(
        ctx,
        canvas,
        (panel_center(panel).0, 412.0),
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
