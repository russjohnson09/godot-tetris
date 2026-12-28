//! Drawing the Klondike board on a ggez Canvas. All card, pile, and
//! status rendering lives here; game decisions stay in the core crate
//! and in `main.rs` input handling.

use crate::layout;
use crate::win_animation::{TRAIL_COLORS, WinAnimation};
use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use klondike_core::{Card, KlondikeGame, Source, Suit};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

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

fn diamonds_color() -> Color {
    Color::from_rgb(25, 80, 210)
}

fn clubs_color() -> Color {
    Color::from_rgb(18, 120, 52)
}

fn empty_slot_label_color() -> Color {
    Color::from_rgba(255, 255, 255, 160)
}

/// Which colour scheme face-up cards are drawn with. This is purely a
/// presentation choice: the alternating red/black tableau rules in
/// `klondike_core` (`Suit::is_red`) are the same in both styles, so in
/// the four-color deck a blue diamond still builds on black-group
/// spades/clubs and never on a heart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeckStyle {
    /// Traditional deck: hearts/diamonds red, spades/clubs black.
    #[default]
    Classic,
    /// Four-color deck: spades black, hearts red, diamonds blue and
    /// clubs green, so all four suits can be told apart by colour
    /// alone (as in four-color bridge/poker decks).
    FourColor,
}

impl DeckStyle {
    /// The style to switch to when the player presses `C`.
    pub fn next(self) -> DeckStyle {
        match self {
            DeckStyle::Classic => DeckStyle::FourColor,
            DeckStyle::FourColor => DeckStyle::Classic,
        }
    }

    /// Short name shown in the status line.
    pub fn label(self) -> &'static str {
        match self {
            DeckStyle::Classic => "classic",
            DeckStyle::FourColor => "four-color",
        }
    }
}

/// Ink colour for a suit's rank/suit text on a white card face.
fn suit_color(suit: Suit, style: DeckStyle) -> Color {
    match style {
        DeckStyle::Classic => {
            if suit.is_red() {
                red_color()
            } else {
                black_color()
            }
        }
        DeckStyle::FourColor => match suit {
            Suit::Spades => black_color(),
            Suit::Hearts => red_color(),
            Suit::Diamonds => diamonds_color(),
            Suit::Clubs => clubs_color(),
        },
    }
}

/// Label colour for an empty foundation placeholder. The placeholder
/// sits on a translucent slot over the green board, where the plain
/// card-face colours would be hard to read (near-black spades in
/// particular), so the four-color style uses a brightened version of
/// each suit's colour; the classic style keeps the original plain
/// translucent white.
fn suit_placeholder_color(suit: Suit, style: DeckStyle) -> Color {
    match style {
        DeckStyle::Classic => empty_slot_label_color(),
        DeckStyle::FourColor => match suit {
            Suit::Spades => Color::from_rgb(190, 190, 190),
            Suit::Hearts => Color::from_rgb(255, 110, 110),
            Suit::Diamonds => Color::from_rgb(110, 160, 255),
            Suit::Clubs => Color::from_rgb(105, 215, 145),
        },
    }
}

fn border_for(selected: bool) -> Color {
    if selected {
        selected_border_color()
    } else {
        border_color()
    }
}

/// Presentation-only state for one frame: everything `draw_game`
/// needs besides the game itself. `startup_fun_fact` is the random
/// solitaire fact shown at startup (see `main.rs`); `None` once the
/// player has interacted. `drag` is the run currently following the
/// mouse while dragging (`None` in click mode).
pub struct FrameState<'a> {
    pub selection: Option<Source>,
    pub autoplay_on: bool,
    /// Pause between autoplay moves, shown next to the autoplay
    /// status; `Duration::ZERO` (the default) means unpaced.
    pub autoplay_delay: Duration,
    pub deck_style: DeckStyle,
    pub win_animation: Option<&'a WinAnimation>,
    pub startup_fun_fact: Option<&'static str>,
    pub show_card_debug: bool,
    pub drag: Option<DragView>,
    pub winnable: Option<bool>,
}

/// The cards that left their pile to follow the mouse while dragging,
/// drawn floating on top of the board at `(x, y)` (the first card's
/// top-left corner; later cards fan out below it). Their originals
/// are hidden in their piles for the duration of the drag.
#[derive(Clone, Debug)]
pub struct DragView {
    pub source: Source,
    pub cards: Vec<Card>,
    pub x: f32,
    pub y: f32,
}

/// Per-frame presentation state shared by every pile's drawing: the
/// click selection, the source being dragged (its cards are hidden
/// in place), the deck colour scheme, and the card-label debug flag.
#[derive(Clone, Copy)]
struct PileView {
    selection: Option<Source>,
    drag_source: Option<Source>,
    deck_style: DeckStyle,
    show_card_debug: bool,
}

/// Draws a complete frame: stock/waste, foundations, tableau, status.
/// While the win animation is running, cards it has launched are
/// hidden from their foundations and drawn bouncing over the board.
pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    frame: FrameState<'_>,
) -> GameResult {
    let FrameState {
        selection,
        autoplay_on,
        autoplay_delay,
        deck_style,
        win_animation,
        startup_fun_fact,
        show_card_debug,
        drag,
        winnable,
    } = frame;
    let drag_source = drag.as_ref().map(|drag| drag.source);
    let view = PileView {
        selection,
        drag_source,
        deck_style,
        show_card_debug,
    };
    draw_stock(ctx, canvas, game)?;
    draw_waste(ctx, canvas, game, view)?;
    draw_foundations(ctx, canvas, game, view, win_animation)?;
    draw_tableau(ctx, canvas, game, view)?;
    if let Some(anim) = win_animation {
        draw_win_animation(ctx, canvas, anim, deck_style, show_card_debug)?;
    }
    if let Some(drag) = &drag {
        draw_dragged(ctx, canvas, drag, deck_style, show_card_debug)?;
    }
    draw_status(
        canvas,
        game,
        autoplay_on,
        autoplay_delay,
        deck_style,
        show_card_debug,
        winnable,
    );
    draw_startup_fun_fact(canvas, startup_fun_fact);
    draw_end_message(canvas, game);
    Ok(())
}

fn draw_stock(ctx: &mut Context, canvas: &mut Canvas, game: &KlondikeGame) -> GameResult {
    let (x, y) = layout::stock_pos();
    if game.stock.is_empty() {
        let label = if game.can_redeal() { "Redeal" } else { "Empty" };
        return draw_empty_slot(ctx, canvas, x, y, label, empty_slot_label_color());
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
    view: PileView,
) -> GameResult {
    let PileView {
        selection,
        drag_source,
        deck_style,
        show_card_debug,
    } = view;
    let (x, y) = layout::waste_pos();
    // While the waste top is being dragged it floats with the mouse,
    // revealing the card underneath it in the waste pile if any remain.
    let (top, selected) = if drag_source == Some(Source::Waste) {
        (
            if game.waste.len() > 1 {
                game.waste.get(game.waste.len() - 2)
            } else {
                None
            },
            false,
        )
    } else {
        (game.waste.last(), selection == Some(Source::Waste))
    };
    let Some(&top) = top else {
        draw_empty_slot(ctx, canvas, x, y, "Waste", empty_slot_label_color())?;
        return Ok(());
    };
    draw_card_face(
        ctx,
        canvas,
        top,
        (x, y),
        selected,
        deck_style,
        show_card_debug,
    )
}

fn draw_foundations(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    view: PileView,
    win_animation: Option<&WinAnimation>,
) -> GameResult {
    let PileView {
        selection,
        drag_source,
        deck_style,
        show_card_debug,
    } = view;
    for (index, pile) in game.foundations.iter().enumerate() {
        let (x, y) = layout::foundation_pos(index);
        let suit = Suit::ALL[index];
        let label = format!("A{}", suit.letter());
        // Cards the win animation has launched are gone from the pile,
        // and so is the top card while it is being dragged.
        let launched = win_animation.map_or(0, |anim| anim.spawned_from_foundation(index));
        let dragged = usize::from(drag_source == Some(Source::Foundation(index)));
        let visible = &pile[..pile.len().saturating_sub(launched + dragged)];
        match visible.last() {
            Some(&top) => {
                let selected = selection == Some(Source::Foundation(index));
                draw_card_face(
                    ctx,
                    canvas,
                    top,
                    (x, y),
                    selected,
                    deck_style,
                    show_card_debug,
                )?;
            }
            None => draw_empty_slot(
                ctx,
                canvas,
                x,
                y,
                &label,
                suit_placeholder_color(suit, deck_style),
            )?,
        }
    }
    Ok(())
}

/// The win celebration: fading trail ghosts first (oldest underneath),
/// then the flying cards themselves, drawn exactly like resting
/// face-up cards so they read as the same physical cards taking off.
fn draw_win_animation(
    ctx: &mut Context,
    canvas: &mut Canvas,
    anim: &WinAnimation,
    deck_style: DeckStyle,
    show_card_debug: bool,
) -> GameResult {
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
        draw_card_face(
            ctx,
            canvas,
            flying.card,
            (flying.x, flying.y),
            false,
            deck_style,
            show_card_debug,
        )?;
    }
    Ok(())
}

fn draw_tableau(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &KlondikeGame,
    view: PileView,
) -> GameResult {
    for (pile_index, pile) in game.tableau.iter().enumerate() {
        draw_tableau_pile(ctx, canvas, view, pile_index, pile)?;
    }
    Ok(())
}

fn draw_tableau_pile(
    ctx: &mut Context,
    canvas: &mut Canvas,
    view: PileView,
    pile_index: usize,
    pile: &[Card],
) -> GameResult {
    let PileView {
        selection,
        drag_source,
        deck_style,
        show_card_debug,
    } = view;
    // While a run is being dragged it floats with the mouse, so only
    // the cards below the run's start stay in the pile (an empty
    // remainder reads as an empty pile).
    let visible_len = match drag_source {
        Some(Source::Tableau { pile: p, start }) if p == pile_index => start.min(pile.len()),
        _ => pile.len(),
    };
    if visible_len == 0 {
        let (x, y) = layout::tableau_pos(pile_index, 0, pile);
        return draw_empty_slot(ctx, canvas, x, y, "K", empty_slot_label_color());
    }
    for (card_index, &card) in pile[..visible_len].iter().enumerate() {
        let (x, y) = layout::tableau_pos(pile_index, card_index, pile);
        let selected = layout::is_selected(selection, pile_index, card_index);
        if card.face_up {
            draw_card_face(
                ctx,
                canvas,
                card,
                (x, y),
                selected,
                deck_style,
                show_card_debug,
            )?;
        } else {
            draw_card_back(ctx, canvas, x, y, selected)?;
        }
    }
    Ok(())
}

/// The run being dragged, floating under the mouse on top of the
/// board: the picked-up cards fan out below the first one with the
/// same step as a tableau run, gold-bordered like a selection.
fn draw_dragged(
    ctx: &mut Context,
    canvas: &mut Canvas,
    drag: &DragView,
    deck_style: DeckStyle,
    show_card_debug: bool,
) -> GameResult {
    for (index, &card) in drag.cards.iter().enumerate() {
        draw_card_face(
            ctx,
            canvas,
            card,
            (drag.x, drag.y + index as f32 * layout::RUN_OFFSET_Y),
            true,
            deck_style,
            show_card_debug,
        )?;
    }
    Ok(())
}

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

/// A face-up card: white fill, colored border, rank/suit label and a
/// large suit letter. The text colour comes from the card's suit
/// under the active `DeckStyle` (classic two-colour, or four-color).
/// When `show_card_debug` is on, the suit/rank text is drawn as an
/// overlay on top of the SVG image so it can be verified at a glance.
fn draw_card_face(
    ctx: &mut Context,
    canvas: &mut Canvas,
    card: Card,
    pos: (f32, f32),
    selected: bool,
    deck_style: DeckStyle,
    show_card_debug: bool,
) -> GameResult {
    let (x, y) = pos;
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
    let svg_loaded = if let Ok(img) = get_or_load_card_image(ctx, card) {
        canvas.draw(
            &img,
            DrawParam::default().dest(Vec2::new(x, y)).scale(Vec2::new(
                layout::CARD_WIDTH / img.width() as f32,
                layout::CARD_HEIGHT / img.height() as f32,
            )),
        );
        true
    } else {
        fill_rect(
            ctx,
            canvas,
            x,
            y,
            layout::CARD_WIDTH,
            layout::CARD_HEIGHT,
            card_face_color(),
        )?;
        false
    };
    if !svg_loaded || show_card_debug {
        let color = suit_color(card.suit, deck_style);
        draw_text(canvas, &card.label(), x + 8.0, y + 8.0, 28.0, color);
        draw_text(
            canvas,
            &card.suit.letter().to_string(),
            x + 34.0,
            y + 52.0,
            48.0,
            color,
        );
    }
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
    label_color: Color,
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
    draw_text(canvas, label, x + 10.0, y + 10.0, 24.0, label_color);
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

fn draw_status(
    canvas: &mut Canvas,
    game: &KlondikeGame,
    autoplay_on: bool,
    autoplay_delay: Duration,
    deck_style: DeckStyle,
    show_card_debug: bool,
    winnable: Option<bool>,
) {
    let retreat = if game.config.allow_foundation_retreat {
        "on"
    } else {
        "off"
    };
    let autoplay = if autoplay_on { "on" } else { "off" };
    let card_debug = if show_card_debug { "on" } else { "off" };
    let winnable_str = match winnable {
        Some(true) => "yes",
        Some(false) => "no",
        None => "checking...",
    };
    let status = format!(
        "Foundations: {}/52   Stock: {}   Waste: {}   Moves: {}   Winnable: {}   Draw: {}   Passes: {}   Retreat: {}   Autoplay: {} ({} ms)   Deck: {}   CardLabels: {}",
        game.foundation_count(),
        game.stock.len(),
        game.waste.len(),
        game.moves_made,
        winnable_str,
        game.config.draw_count,
        game.passes_used,
        retreat,
        autoplay,
        autoplay_delay.as_millis(),
        deck_style.label(),
        card_debug,
    );
    draw_text(
        canvas,
        &status,
        24.0,
        layout::WINDOW_HEIGHT - 96.0,
        22.0,
        Color::WHITE,
    );
    let help = "Click stock to draw/redeal. Drag a card to move it, or click it then a destination. Double-click: send to foundation/tableau. \
Keys: Space draw, P autoplay, U undo, A auto-finish, D debug near-win, F card labels, R new, 1/3 draw 1/3, T retreat, C deck colors, Esc clear";
    draw_text(
        canvas,
        help,
        24.0,
        layout::WINDOW_HEIGHT - 68.0,
        20.0,
        Color::WHITE,
    );
}

/// The random solitaire fun fact shown at startup, under the help
/// line and in a warm yellow so it stands apart from the white
/// status/help text. Nothing is drawn once it has been dismissed.
fn draw_startup_fun_fact(canvas: &mut Canvas, startup_fun_fact: Option<&str>) {
    let Some(fact) = startup_fun_fact else {
        return;
    };
    let fact = format!("Fun fact: {fact}");
    draw_text(
        canvas,
        &fact,
        24.0,
        layout::WINDOW_HEIGHT - 40.0,
        18.0,
        Color::from_rgb(255, 225, 130),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_deck_is_traditional_two_color() {
        assert_eq!(
            suit_color(Suit::Hearts, DeckStyle::Classic),
            suit_color(Suit::Diamonds, DeckStyle::Classic)
        );
        assert_eq!(
            suit_color(Suit::Spades, DeckStyle::Classic),
            suit_color(Suit::Clubs, DeckStyle::Classic)
        );
        assert_ne!(
            suit_color(Suit::Hearts, DeckStyle::Classic),
            suit_color(Suit::Spades, DeckStyle::Classic)
        );
    }

    #[test]
    fn four_color_deck_gives_every_suit_its_own_color() {
        let colors: Vec<Color> = Suit::ALL
            .iter()
            .map(|&suit| suit_color(suit, DeckStyle::FourColor))
            .collect();
        for (i, &a) in colors.iter().enumerate() {
            for &b in &colors[i + 1..] {
                assert_ne!(a, b, "four-color deck must tell every suit apart");
            }
        }
        // The two pre-existing suits keep their traditional colours;
        // only diamonds (blue) and clubs (green) change.
        assert_eq!(colors[Suit::Spades.index()], black_color());
        assert_eq!(colors[Suit::Hearts.index()], red_color());
        assert_eq!(colors[Suit::Diamonds.index()], diamonds_color());
        assert_eq!(colors[Suit::Clubs.index()], clubs_color());
    }

    #[test]
    fn four_color_placeholders_are_distinct_and_classic_is_plain() {
        let colors: Vec<Color> = Suit::ALL
            .iter()
            .map(|&suit| suit_placeholder_color(suit, DeckStyle::FourColor))
            .collect();
        for (i, &a) in colors.iter().enumerate() {
            for &b in &colors[i + 1..] {
                assert_ne!(a, b);
            }
        }
        for suit in Suit::ALL {
            assert_eq!(
                suit_placeholder_color(suit, DeckStyle::Classic),
                empty_slot_label_color()
            );
        }
    }

    #[test]
    fn deck_style_cycles_and_labels() {
        assert_eq!(DeckStyle::Classic.next(), DeckStyle::FourColor);
        assert_eq!(DeckStyle::FourColor.next(), DeckStyle::Classic);
        assert_eq!(DeckStyle::default(), DeckStyle::Classic);
        assert_ne!(DeckStyle::Classic.label(), DeckStyle::FourColor.label());
    }

    #[test]
    fn every_card_maps_to_an_existing_svg_file() {
        let mut filenames: Vec<String> = Vec::new();
        for &suit in &Suit::ALL {
            for rank in 1..=13 {
                let card = Card::new(suit, rank, true);
                let filename = card.svg_filename();
                filenames.push(filename.clone());
                // Same candidate paths the loader tries in
                // `get_or_load_card_image`.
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
                assert!(
                    paths.iter().any(|p| std::path::Path::new(p).is_file()),
                    "no SVG asset file found for {} (tried {:?})",
                    filename,
                    paths
                );
            }
        }
        filenames.sort();
        filenames.dedup();
        assert_eq!(filenames.len(), 52, "each card must map to its own SVG");
    }
}
