//! Drawing the canasta table: header scores, partner/opponent card
//! backs, team meld strips with red-three pips, stock & discard
//! piles, your fanned hand, action buttons, and the hand-over
//! overlay. All geometry comes from `layout` so what is drawn is
//! exactly what hit testing expects.
//!
//! Card faces use the shared SVG art from `godot/board_games_godot3/assets/cards/` (same set as Klondike/Golf/Pyramid),
//! rasterized with `resvg`; unavailable art (including jokers, which
//! have no SVG) falls back to a drawn text face.

use canasta_core::{CanastaGame, Card, Phase, Suit};
use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use resvg::{tiny_skia, usvg};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use crate::layout::{self, Button, Hit};

/// Presentation state beyond the rules.
pub struct View<'a> {
    /// Indices into the human hand (seat 0) currently selected.
    pub selected: &'a HashSet<usize>,
    pub hover: Option<Hit>,
    /// Transient message (last action error / guidance override).
    pub status: &'a str,
    /// Gameplay frozen (AI pacing and human actions suspended).
    pub paused: bool,
    /// Seat 0 is AI-controlled too (all four seats are AI).
    pub autoplay: bool,
}

fn felt() -> Color {
    Color::from_rgb(21, 60, 40)
}

fn card_back_color() -> Color {
    Color::from_rgb(52, 64, 140)
}

fn gold() -> Color {
    Color::from_rgb(255, 200, 40)
}

fn slot_border() -> Color {
    Color::from_rgba(255, 255, 255, 90)
}

fn suit_color(suit: Suit) -> Color {
    if suit.is_red() {
        Color::from_rgb(200, 30, 40)
    } else {
        Color::from_rgb(25, 25, 30)
    }
}

pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CanastaGame,
    view: &View,
) -> GameResult {
    fill_rect(
        ctx,
        canvas,
        Rect::new(0.0, 0.0, layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        felt(),
    )?;
    draw_header(ctx, canvas, game);
    draw_partner(ctx, canvas, game)?;
    draw_meld_strip(ctx, canvas, game, 0, layout::US_MELDS_Y, "US")?;
    draw_meld_strip(ctx, canvas, game, 1, layout::THEM_MELDS_Y, "THEM")?;
    draw_opponents(ctx, canvas, game)?;
    draw_piles(ctx, canvas, game, view)?;
    draw_your_hand(ctx, canvas, game, view)?;
    draw_hint(ctx, canvas, game, view);
    draw_buttons(ctx, canvas, game, view)?;
    if matches!(game.phase, Phase::HandOver | Phase::MatchOver) {
        draw_overlay(ctx, canvas, game)?;
    }
    Ok(())
}

fn draw_header(ctx: &mut Context, canvas: &mut Canvas, game: &CanastaGame) {
    let header = format!(
        "CANASTA   Us (You+Partner): {}    Them: {}    Hand {}    Stock {}",
        game.scores[0],
        game.scores[1],
        game.hand_number,
        game.stock.len()
    );
    draw_text(canvas, &header, layout::SCORES_POS, 22.0, Color::WHITE);
    if let Some(line) = game.recent_log(1).first() {
        // Keep the ticker clear of the centred partner label.
        let line = truncate_to_width(ctx, line, 18.0, 600.0);
        draw_text(
            canvas,
            &line,
            layout::TICKER_POS,
            18.0,
            Color::from_rgb(195, 220, 195),
        );
    }
}

fn draw_partner(ctx: &mut Context, canvas: &mut Canvas, game: &CanastaGame) -> GameResult {
    let count = game.hands[2].len();
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, layout::PARTNER_LABEL_Y),
        &format!("Partner · {} cards", count),
        18.0,
        Color::WHITE,
    );
    let step = 18.0;
    for (x, y) in layout::fan_positions(
        count.min(28),
        layout::WINDOW_WIDTH / 2.0,
        layout::PARTNER_TOP,
        step,
    ) {
        draw_card_back(
            ctx,
            canvas,
            Rect::new(x, y, layout::CARD_WIDTH, layout::CARD_HEIGHT),
        )?;
    }
    Ok(())
}

fn draw_opponents(ctx: &mut Context, canvas: &mut Canvas, game: &CanastaGame) -> GameResult {
    // Left (seat 3) and right (seat 1): vertical back fans.
    let sides = [
        (
            3usize,
            layout::LEFT_X,
            layout::LEFT_TOP,
            layout::LEFT_LABEL_POS,
            "Left",
        ),
        (
            1usize,
            layout::RIGHT_X,
            layout::RIGHT_TOP,
            layout::RIGHT_LABEL_POS,
            "Right",
        ),
    ];
    for (seat, x, top, label_pos, name) in sides {
        let count = game.hands[seat].len();
        draw_text(
            canvas,
            &format!("{} · {}", name, count),
            label_pos,
            18.0,
            Color::WHITE,
        );
        let shown = count.min(28);
        let step = if shown > 1 {
            (200.0 / (shown - 1) as f32).min(16.0)
        } else {
            16.0
        };
        for (cx, cy) in layout::column_positions(shown, x, top, step) {
            draw_card_back(
                ctx,
                canvas,
                Rect::new(cx, cy, layout::CARD_WIDTH, layout::CARD_HEIGHT),
            )?;
        }
    }
    Ok(())
}

fn draw_meld_strip(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CanastaGame,
    team: usize,
    y: f32,
    label: &str,
) -> GameResult {
    draw_text(
        canvas,
        label,
        (layout::MELD_LABEL_X, y + 7.0),
        18.0,
        Color::WHITE,
    );
    let melds = &game.melds[team];
    if melds.is_empty() {
        draw_text(
            canvas,
            "no melds yet",
            (layout::MELDS_START_X, y + 7.0),
            16.0,
            Color::from_rgba(255, 255, 255, 120),
        );
    }
    for (idx, meld) in melds.iter().enumerate() {
        let rect = layout::meld_chip_rect(idx, melds.len(), y);
        fill_rect(ctx, canvas, rect, Color::from_rgba(18, 38, 28, 220))?;
        let border = if meld.is_canasta() {
            gold()
        } else {
            Color::WHITE
        };
        let width = if meld.is_canasta() { 3.0 } else { 1.5 };
        stroke_rect(ctx, canvas, rect, width, border)?;
        let mut text = format!("{}:{}", meld.rank.label(), meld.cards.len());
        if meld.wild_count() > 0 {
            text.push_str(&format!(" (+{}W)", meld.wild_count()));
        }
        if meld.is_clean() {
            text.push('*');
        }
        // Shrink to fit: with many melds the chips narrow and full-size
        // text used to spill into the neighbouring chips.
        draw_centered_text_fit(
            ctx,
            canvas,
            center_of(rect),
            &text,
            rect.w - 8.0,
            17.0,
            Color::WHITE,
        );
    }
    draw_red_three_pips(ctx, canvas, game.red_threes_down[team], y);
    Ok(())
}

fn draw_red_three_pips(ctx: &mut Context, canvas: &mut Canvas, down: u8, strip_y: f32) {
    let (cx, cy) = layout::red_three_pips_center(strip_y);
    draw_text(
        canvas,
        "R3",
        (layout::MELDS_END_X + 6.0, strip_y + 7.0),
        16.0,
        Color::WHITE,
    );
    for i in 0..4u8 {
        // Pips start clear of the "R3" label (which ends ~END+32).
        let px = cx - 27.0 + i as f32 * 18.0;
        let filled = Color::from_rgb(220, 40, 50);
        let empty = Color::from_rgba(255, 255, 255, 70);
        let color = if i < down { filled } else { empty };
        if let Ok(mesh) =
            Mesh::new_circle(ctx, DrawMode::fill(), Vec2::new(px, cy), 6.5, 0.1, color)
        {
            canvas.draw(&mesh, DrawParam::default());
        }
    }
}

fn draw_piles(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CanastaGame,
    view: &View,
) -> GameResult {
    // Stock (left).
    draw_text(
        canvas,
        "STOCK",
        (layout::STOCK_POS.0 + 4.0, layout::STOCK_POS.1 - 24.0),
        18.0,
        Color::WHITE,
    );
    let stock_rect = layout::stock_rect();
    if game.stock.is_empty() {
        draw_empty_slot(ctx, canvas, stock_rect, "—", view.hover == Some(Hit::Stock))?;
    } else {
        draw_card_back(ctx, canvas, stock_rect)?;
        if view.hover == Some(Hit::Stock) {
            stroke_rect(ctx, canvas, stock_rect, 3.0, Color::WHITE)?;
        }
        draw_centered_text(
            ctx,
            canvas,
            center_of(stock_rect),
            &game.stock.len().to_string(),
            26.0,
            Color::WHITE,
        );
    }

    // Discard pile (right of stock).
    draw_text(
        canvas,
        "DISCARD",
        (layout::DISCARD_POS.0 - 6.0, layout::DISCARD_POS.1 - 24.0),
        18.0,
        Color::WHITE,
    );
    let discard_rect = layout::discard_rect();
    match game.top_discard() {
        Some(top) => {
            let border = if view.hover == Some(Hit::DiscardPile) {
                Some((3.0, Color::WHITE))
            } else {
                Some((1.5, Color::from_rgb(120, 120, 120)))
            };
            draw_card_face(ctx, canvas, discard_rect, top, border)?;
        }
        None => draw_empty_slot(
            ctx,
            canvas,
            discard_rect,
            "—",
            view.hover == Some(Hit::DiscardPile),
        )?,
    }
    let mut pile_text = format!("pile: {}", game.discard_pile.len());
    if game.pile_frozen {
        pile_text.push_str("  FROZEN");
    }
    draw_text(
        canvas,
        &pile_text,
        (
            layout::DISCARD_POS.0 - 18.0,
            layout::DISCARD_POS.1 + layout::CARD_HEIGHT + 6.0,
        ),
        16.0,
        if game.pile_frozen {
            Color::from_rgb(140, 220, 255)
        } else {
            Color::from_rgb(200, 220, 200)
        },
    );
    Ok(())
}

fn draw_your_hand(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CanastaGame,
    view: &View,
) -> GameResult {
    let hand = &game.hands[0];
    for (i, &card) in hand.iter().enumerate() {
        let selected = view.selected.contains(&i);
        let rect = layout::hand_card_rect(i, hand.len(), selected);
        let border = if selected {
            Some((3.5, gold()))
        } else if view.hover == Some(Hit::HandCard(i)) {
            Some((2.5, Color::WHITE))
        } else {
            Some((1.0, Color::from_rgb(110, 110, 110)))
        };
        draw_card_face(ctx, canvas, rect, card, border)?;
    }
    Ok(())
}

fn draw_hint(ctx: &mut Context, canvas: &mut Canvas, game: &CanastaGame, view: &View) {
    let human_playing = game.current_player == 0 && !view.autoplay;
    let hint = if !view.status.is_empty() {
        view.status.to_string()
    } else if view.paused {
        "Paused — press Space or click Resume to continue.".to_string()
    } else {
        match game.phase {
            Phase::Draw if human_playing => {
                "Your draw — click the stock (2) or the discard pile.".to_string()
            }
            Phase::Meld if human_playing => {
                "Select cards, then Meld — or select one card, then Discard.".to_string()
            }
            Phase::HandOver | Phase::MatchOver => String::new(),
            _ => format!(
                "{} is playing…",
                canasta_core::player_name(game.current_player)
            ),
        }
    };
    if !hint.is_empty() {
        // Long error/status text used to run across the whole row;
        // cap it at the window width.
        let hint = truncate_to_width(ctx, &hint, 19.0, 990.0);
        draw_text(
            canvas,
            &hint,
            layout::HINT_POS,
            19.0,
            Color::from_rgb(240, 220, 180),
        );
    }
    draw_text(
        canvas,
        "Keys: D draw · P pile · M meld · X discard · Space pause · A all-AI · N new match · Esc quit",
        layout::HELP_POS,
        14.0,
        Color::from_rgba(255, 255, 255, 130),
    );
}

fn button_enabled(game: &CanastaGame, button: Button, view: &View) -> bool {
    let human_turn = game.current_player == 0 && !view.paused && !view.autoplay;
    match button {
        Button::DrawStock | Button::TakePile => human_turn && game.phase == Phase::Draw,
        Button::Meld | Button::Discard => human_turn && game.phase == Phase::Meld,
        Button::Pause | Button::AutoPlay | Button::NewMatch => true,
    }
}

fn draw_buttons(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &CanastaGame,
    view: &View,
) -> GameResult {
    for button in layout::ALL_BUTTONS {
        let rect = layout::button_rect(button);
        let enabled = button_enabled(game, button, view);
        let hovered = view.hover == Some(Hit::Button(button));
        let fill = if !enabled {
            Color::from_rgb(52, 66, 58)
        } else if hovered {
            Color::from_rgb(64, 110, 84)
        } else {
            Color::from_rgb(38, 84, 60)
        };
        fill_rect(ctx, canvas, rect, fill)?;
        stroke_rect(
            ctx,
            canvas,
            rect,
            if hovered && enabled { 3.0 } else { 2.0 },
            if enabled {
                Color::WHITE
            } else {
                Color::from_rgba(255, 255, 255, 70)
            },
        )?;
        draw_centered_text_fit(
            ctx,
            canvas,
            center_of(rect),
            layout::button_label(
                button,
                layout::button_active(button, view.paused, view.autoplay),
            ),
            rect.w - 12.0,
            20.0,
            if enabled {
                Color::WHITE
            } else {
                Color::from_rgba(255, 255, 255, 110)
            },
        );
    }
    Ok(())
}

fn draw_overlay(ctx: &mut Context, canvas: &mut Canvas, game: &CanastaGame) -> GameResult {
    let full = Rect::new(0.0, 0.0, layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
    fill_rect(ctx, canvas, full, Color::from_rgba(0, 0, 0, 150))?;
    let panel = Rect::new(layout::WINDOW_WIDTH / 2.0 - 260.0, 190.0, 520.0, 360.0);
    fill_rect(ctx, canvas, panel, Color::from_rgba(30, 42, 36, 245))?;
    stroke_rect(ctx, canvas, panel, 3.0, gold())?;

    let cx = panel.x + panel.w / 2.0;
    let (title, button_text) = match game.phase {
        Phase::MatchOver => {
            let us_won = game.winner_team == Some(0);
            (
                if us_won {
                    "Match over — You win!"
                } else {
                    "Match over — Opponents win"
                },
                "New match",
            )
        }
        _ => ("Hand over", "Next hand"),
    };
    draw_centered_text(ctx, canvas, (cx, 232.0), title, 36.0, Color::WHITE);

    let mut y = 288.0;
    if let Some(went_out) = game.went_out {
        draw_centered_text(
            ctx,
            canvas,
            (cx, y),
            &format!(
                "{} went out (+{})",
                canasta_core::player_name(went_out),
                canasta_core::GOING_OUT_BONUS
            ),
            22.0,
            Color::from_rgb(240, 220, 180),
        );
        y += 36.0;
    }
    if let Some(hand_scores) = game.last_hand_scores {
        draw_centered_text(
            ctx,
            canvas,
            (cx, y),
            &format!(
                "This hand:  Us {} — Them {}",
                hand_scores[0], hand_scores[1]
            ),
            24.0,
            Color::WHITE,
        );
        y += 38.0;
    }
    draw_centered_text(
        ctx,
        canvas,
        (cx, y),
        &format!("Match:  Us {} — Them {}", game.scores[0], game.scores[1]),
        28.0,
        gold(),
    );

    let rect = layout::overlay_button_rect();
    fill_rect(ctx, canvas, rect, Color::from_rgb(38, 84, 60))?;
    stroke_rect(ctx, canvas, rect, 2.5, Color::WHITE)?;
    draw_centered_text(
        ctx,
        canvas,
        center_of(rect),
        button_text,
        22.0,
        Color::WHITE,
    );
    Ok(())
}

// --- Card faces / backs ----------------------------------------------------------

/// Load (and cache) an image from the shared card assets under
/// `godot/board_games_godot3/assets/cards/` by file name. Errors fall back to
/// drawn faces/backs.
fn get_or_load_image(
    ctx: &mut Context,
    filename: &str,
) -> Result<ggez::graphics::Image, Box<dyn std::error::Error>> {
    static CACHE: Mutex<Option<HashMap<String, ggez::graphics::Image>>> = Mutex::new(None);
    let mut cache_guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = cache_guard.get_or_insert_with(HashMap::new);
    if let Some(img) = map.get(filename) {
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
    let data = svg_data.ok_or_else(|| format!("asset not found: {filename}"))?;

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

    let img = ggez::graphics::Image::from_pixels(
        ctx,
        pixmap.data(),
        ggez::graphics::ImageFormat::Rgba8UnormSrgb,
        size.width() as u32,
        size.height() as u32,
    );
    map.insert(filename.to_string(), img.clone());
    Ok(img)
}

fn draw_card_face(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    card: Card,
    border: Option<(f32, Color)>,
) -> GameResult {
    let mut drawn_svg = false;
    if let Some(filename) = card.svg_filename()
        && let Ok(img) = get_or_load_image(ctx, &filename)
    {
        canvas.draw(
            &img,
            DrawParam::default()
                .dest(Vec2::new(rect.x, rect.y))
                .scale(Vec2::new(
                    rect.w / img.width() as f32,
                    rect.h / img.height() as f32,
                )),
        );
        drawn_svg = true;
    }
    if !drawn_svg {
        draw_fallback_face(ctx, canvas, rect, card)?;
    }
    if let Some((width, color)) = border {
        stroke_rect(ctx, canvas, rect, width, color)?;
    }
    Ok(())
}

fn draw_fallback_face(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    card: Card,
) -> GameResult {
    if card.is_joker() {
        fill_rect(ctx, canvas, rect, Color::from_rgb(248, 225, 140))?;
        draw_centered_text(
            ctx,
            canvas,
            center_of(rect),
            "JOKER",
            19.0,
            Color::from_rgb(160, 40, 30),
        );
        return Ok(());
    }
    fill_rect(ctx, canvas, rect, Color::from_rgb(246, 244, 238))?;
    let color = card.suit.map_or(Color::BLACK, suit_color);
    draw_text(
        canvas,
        &card.label(),
        (rect.x + 5.0, rect.y + 3.0),
        19.0,
        color,
    );
    if let Some(suit) = card.suit {
        draw_centered_text(
            ctx,
            canvas,
            (rect.x + rect.w / 2.0, rect.y + rect.h * 0.6),
            &suit.letter().to_string(),
            36.0,
            color,
        );
    }
    Ok(())
}

fn draw_card_back(ctx: &mut Context, canvas: &mut Canvas, rect: Rect) -> GameResult {
    let mut drawn_svg = false;
    if let Ok(img) = get_or_load_image(ctx, "Back01.svg") {
        canvas.draw(
            &img,
            DrawParam::default()
                .dest(Vec2::new(rect.x, rect.y))
                .scale(Vec2::new(
                    rect.w / img.width() as f32,
                    rect.h / img.height() as f32,
                )),
        );
        drawn_svg = true;
    }
    if !drawn_svg {
        fill_rect(ctx, canvas, rect, card_back_color())?;
        stroke_rect(ctx, canvas, inset(rect, 5.0), 2.0, Color::WHITE)?;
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

// --- Small drawing helpers (same shapes as Golf's render) -------------------------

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

/// Like [`draw_centered_text`] but shrinks the font (down to 9px) so
/// the text never exceeds `max_width` — used for meld chips and
/// buttons, where fixed-size text used to overlap neighbours.
fn draw_centered_text_fit(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    text: &str,
    max_width: f32,
    base_scale: f32,
    color: Color,
) {
    let mut label = Text::new(text.to_string());
    label.set_scale(base_scale);
    let dims = label.dimensions(ctx);
    let scale = if dims.w > max_width && dims.w > 0.0 {
        (base_scale * max_width / dims.w).clamp(9.0, base_scale)
    } else {
        base_scale
    };
    draw_centered_text(ctx, canvas, center, text, scale, color);
}

/// Truncates `text` (with an ellipsis) until it renders no wider
/// than `max_width` at `scale`. For the ticker and hint lines,
/// whose long strings used to collide with neighbouring labels.
fn truncate_to_width(ctx: &mut Context, text: &str, scale: f32, max_width: f32) -> String {
    let width_of = |s: &str| {
        let mut label = Text::new(s.to_string());
        label.set_scale(scale);
        label.dimensions(ctx).w
    };
    if width_of(text) <= max_width {
        return text.to_string();
    }
    let mut out = text.to_string();
    while width_of(&out) > max_width && out.chars().count() > 1 {
        out.pop();
    }
    format!("{out}…")
}
