//! Klondike Solitaire ggez front-end.
//!
//! All rules decisions live in `klondike_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state. Cards move two ways: drag a card (or run) with
//! the mouse and release it over a destination, or click to select a
//! source and then click a destination (double-click auto-moves). A
//! press that barely moves counts as a click, so both styles share
//! the same press/release handling (`on_mouse_down` /
//! `on_mouse_motion` / `on_mouse_up`).

mod layout;
mod render;
mod win_animation;

use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color};
use ggez::input::keyboard::{Key, KeyInput};
use ggez::{Context, ContextBuilder, GameResult};
use klondike_core::{
    Autoplay, GameConfig, KlondikeGame, Source, apply_move, is_valid_sequence, is_winnable,
    random_fun_fact,
};
use layout::Zone;
use render::{DeckStyle, DragView};
use soundboard::Soundboard;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use win_animation::WinAnimation;

const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(400);

/// Environment variable that turns a run into a screenshot capture:
/// when set to an output PNG path, the app draws a few frames of a
/// fresh deal, renders one frame off-screen, saves it to that path,
/// and quits. See `capture_screenshot`.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// card textures are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;
/// Clear colour of the table, shared by window and screenshot.
fn table_bg() -> Color {
    Color::from_rgb(20, 90, 50)
}

/// Mouse travel (in pixels) after a press before it counts as the
/// start of a drag instead of a click.
const DRAG_THRESHOLD: f32 = 6.0;

/// Environment variable configuring the pause between two autoplay
/// moves, as a whole number of milliseconds (e.g.
/// `KLONDIKE_AUTOPLAY_DELAY_MS=150`). Unset, empty, or invalid values
/// fall back to [`DEFAULT_AUTOPLAY_DELAY`].
const AUTOPLAY_DELAY_ENV_VAR: &str = "KLONDIKE_AUTOPLAY_DELAY_MS";

/// Environment variable for a fixed game seed (e.g. `KLONDIKE_SEED=42`).
/// If set, overrides the `--seed` command-line argument. Useful for
/// daily challenges or reproducible deals without modifying the launch
/// command.
const SEED_ENV_VAR: &str = "KLONDIKE_SEED";

/// Command-line flag for a fixed game seed: `--seed 42`.
const SEED_FLAG: &str = "--seed";

/// Default pause between two autoplay moves: none, so the AI runs as
/// fast as it can instead of waiting between moves. Set
/// [`AUTOPLAY_DELAY_ENV_VAR`] to pace it out (one move per interval)
/// when you would rather watch it play. Even with no pause, a single
/// frame only does a bounded amount of AI work (see
/// [`MAX_AUTOPLAY_MOVES_PER_FRAME`] / [`AUTOPLAY_FRAME_BUDGET`]), so
/// the window keeps redrawing and accepting input while the AI runs.
const DEFAULT_AUTOPLAY_DELAY: Duration = Duration::ZERO;

/// Most autoplay moves applied in one frame with a zero delay. At
/// typical frame rates this still finishes (or dead-ends) ordinary
/// games in well under a second, while guaranteeing `update` returns
/// promptly and the window never stops responding, however long the
/// AI would otherwise keep finding unvisited positions.
const MAX_AUTOPLAY_MOVES_PER_FRAME: usize = 8;

/// Wall-clock budget for AI work in one frame with a zero delay: if
/// applying the moves above somehow takes longer (a slow machine, a
/// pathological position), the rest of the moves wait for the next
/// frame instead of starving drawing and input.
const AUTOPLAY_FRAME_BUDGET: Duration = Duration::from_millis(8);

/// A left-button press that has not been released yet. `candidate` is
/// the movable source under the press, if any: moving past
/// [`DRAG_THRESHOLD`] turns the press into a drag of that source,
/// while releasing in place replays it as a plain click.
#[derive(Clone, Copy, Debug)]
struct Press {
    point: (f32, f32),
    candidate: Option<Source>,
}

/// A run being dragged: its cards stay in their piles in the core
/// state (so a cancelled drag needs no undo) and are only drawn
/// floating at the pointer by `render`. `grab_offset` is where inside
/// the run's first card the press landed, so the run stays glued to
/// the mouse exactly where it was grabbed.
#[derive(Clone, Copy, Debug)]
struct Drag {
    source: Source,
    grab_offset: (f32, f32),
    pointer: (f32, f32),
}

struct KlondikeApp {
    game: KlondikeGame,
    /// The random seed used for the current game deal.
    seed: u64,
    winnable: Option<bool>,
    winnable_receiver: Option<mpsc::Receiver<bool>>,
    selection: Option<Source>,
    last_click: Option<(Instant, Source)>,
    /// Press in flight between mouse-down and mouse-up. Set on every
    /// press except the stock (which acts immediately on press, as
    /// before); decides click-vs-drag on release.
    press: Option<Press>,
    /// `Some` while a press has moved far enough to be dragging.
    drag: Option<Drag>,
    /// `Some` while the greedy AI is driving the game (key `P`).
    autoplay: Option<Autoplay>,
    /// Pause between autoplay moves (see [`AUTOPLAY_DELAY_ENV_VAR`]);
    /// `Duration::ZERO` (the default) means no pacing between moves,
    /// but work per frame is still bounded (see
    /// [`MAX_AUTOPLAY_MOVES_PER_FRAME`]) so the window stays
    /// responsive during a long AI run.
    autoplay_delay: Duration,
    last_autoplay_step: Instant,
    /// `Some` while the game is won: foundation cards take off and
    /// bounce around the window (see `win_animation`).
    win_animation: Option<WinAnimation>,
    /// Soundboard used for the "you win" jingle, opened once at
    /// startup and kept alive for the app's lifetime so queued
    /// playback can finish. `None` on machines with no audio output
    /// device (e.g. headless runs), where the game plays silently.
    soundboard: Option<Soundboard>,
    /// Card colour scheme (key `C`): traditional two-colour deck or
    /// the four-color deck where every suit has its own colour.
    /// Presentation-only — it survives new games and never changes
    /// the rules.
    deck_style: DeckStyle,
    /// Debug overlay (key `F`): when on, every face-up card shows its
    /// suit and rank as text on top of the SVG artwork, so the card
    /// type can be verified at a glance. Presentation-only.
    show_card_debug: bool,
    /// Random solitaire fun fact chosen at startup and shown in the
    /// status area until the first click or key press dismisses it —
    /// a new game (`R`) does not bring it back.
    startup_fun_fact: Option<&'static str>,
    /// Destination PNG when [`SCREENSHOT_ENV_VAR`] requested a
    /// screenshot at startup; `None` in normal play.
    screenshot_path: Option<PathBuf>,
    /// Frames drawn so far, used to time the screenshot capture.
    screenshot_frames: u32,
    /// Off-screen image rendered in the previous frame whose PNG
    /// is read back on the next draw — ggez only submits a frame's
    /// GPU commands when the frame ends, so the pixels cannot be
    /// read in the same frame they were drawn.
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl KlondikeApp {
    fn new(seed: u64) -> KlondikeApp {
        let game = KlondikeGame::new_game(GameConfig::default(), seed);
        let (tx, rx) = mpsc::channel();
        {
            let game_for_check = game.clone();
            std::thread::spawn(move || {
                let result = is_winnable(&game_for_check);
                let _ = tx.send(result);
            });
        }
        let mut app = KlondikeApp {
            game,
            seed,
            winnable: None,
            winnable_receiver: Some(rx),
            selection: None,
            last_click: None,
            press: None,
            drag: None,
            autoplay: None,
            autoplay_delay: autoplay_delay_from_env(),
            last_autoplay_step: Instant::now(),
            win_animation: None,
            soundboard: Soundboard::new().ok(),
            deck_style: DeckStyle::Classic,
            show_card_debug: false,
            startup_fun_fact: Some(random_fun_fact(seed)),
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        };
        // A screenshot should show the dealt game, not the fun fact.
        if app.screenshot_path.is_some() {
            app.startup_fun_fact = None;
        }
        app
    }

    fn new_game(&mut self, draw_count: usize) {
        let seed = seed_from_time();
        self.new_game_with_seed(draw_count, seed);
    }

    fn new_game_with_seed(&mut self, draw_count: usize, seed: u64) {
        let mut config = self.game.config;
        config.draw_count = draw_count;
        self.game = KlondikeGame::new_game(config, seed);
        self.seed = seed;
        self.winnable = None;
        {
            let (tx, rx) = mpsc::channel();
            let game_for_check = self.game.clone();
            std::thread::spawn(move || {
                let result = is_winnable(&game_for_check);
                let _ = tx.send(result);
            });
            self.winnable_receiver = Some(rx);
        }
        self.selection = None;
        self.last_click = None;
        self.press = None;
        self.drag = None;
        self.autoplay = None;
        self.win_animation = None;
        println!("New game dealt with seed: {seed}");
    }

    /// Debug shortcut (`D`): jump to a position one foundation move
    /// from winning, keeping the current rules configuration. Lets
    /// the win state (message, autoplay finish) be reached instantly.
    fn debug_one_move_from_win(&mut self) {
        self.game.set_debug_one_move_from_win();
        self.winnable = None;
        {
            let (tx, rx) = mpsc::channel();
            let game_for_check = self.game.clone();
            std::thread::spawn(move || {
                let result = is_winnable(&game_for_check);
                let _ = tx.send(result);
            });
            self.winnable_receiver = Some(rx);
        }
        self.selection = None;
        self.last_click = None;
        self.press = None;
        self.drag = None;
        self.autoplay = None;
        self.win_animation = None;
    }

    /// Starts the win animation when the game has just been won and
    /// drops it as soon as it no longer is (new game, undo, …), so
    /// the animation's lifetime always follows the game state. The
    /// "you win" jingle plays at that same transition — exactly once
    /// per entry into the won state, and again if the player undoes
    /// out of a win and wins again.
    fn sync_win_animation(&mut self) {
        if self.game.is_won() {
            if self.win_animation.is_none() {
                self.win_animation = Some(WinAnimation::new(&self.game));
                self.play_win_jingle();
            }
        } else {
            self.win_animation = None;
        }
    }

    /// Queues the soundboard's "you win" jingle (asynchronous rodio
    /// playback, so the window never freezes waiting for it). A
    /// missing audio device — or any decode failure — just leaves
    /// the win silent; it never blocks or breaks the game.
    fn play_win_jingle(&self) {
        if let Some(board) = &self.soundboard {
            let _ = board.play_you_win_jingle();
        }
    }

    /// Draws the current game onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot).
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        let drag = self.drag.as_ref().map(|drag| DragView {
            source: drag.source,
            cards: layout::source_cards(&self.game, drag.source),
            x: drag.pointer.0 - drag.grab_offset.0,
            y: drag.pointer.1 - drag.grab_offset.1,
        });
        render::draw_game(
            ctx,
            canvas,
            &self.game,
            render::FrameState {
                selection: self.selection,
                autoplay_on: self.autoplay.is_some(),
                autoplay_delay: self.autoplay_delay,
                deck_style: self.deck_style,
                win_animation: self.win_animation.as_ref(),
                startup_fun_fact: self.startup_fun_fact,
                show_card_debug: self.show_card_debug,
                drag,
                winnable: self.winnable,
            },
        )
    }

    /// Renders one frame into an off-screen RGBA image and stashes
    /// it for [`Self::finish_screenshot`] on the next draw. The
    /// read-back must wait a frame: ggez records every canvas of a
    /// frame into one command encoder and submits it as the frame
    /// ends, so reading the image in the same frame would copy
    /// out the still-empty texture. Rendering off-screen (rather
    /// than reading back the window) keeps the capture identical
    /// on windowed and headless (Xvfb) runs.
    fn capture_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some(destination) = self.screenshot_path.take() else {
            return Ok(());
        };
        let mut screen = graphics::ScreenImage::new_raw(
            ctx,
            Some(graphics::ImageFormat::Rgba8UnormSrgb),
            1.0,
            1.0,
            1,
        );
        let image = screen.image(ctx);
        let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut screen, table_bg());
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)?;
        self.pending_screenshot = Some((image, destination));
        Ok(())
    }

    /// Encodes the previous frame's off-screen image as PNG,
    /// copies it to the requested destination, and quits.
    fn finish_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some((image, destination)) = self.pending_screenshot.take() else {
            return Ok(());
        };
        image.encode(ctx, graphics::ImageEncodingFormat::Png, "/screenshot.png")?;
        copy_screenshot(ctx, &destination)?;
        ctx.request_quit();
        Ok(())
    }

    fn toggle_autoplay(&mut self) {
        if self.autoplay.is_some() {
            self.autoplay = None;
        } else {
            self.autoplay = Some(Autoplay::new());
            self.last_autoplay_step = Instant::now();
            self.selection = None;
            self.last_click = None;
            self.press = None;
            self.drag = None;
        }
    }

    /// Applies AI moves while autoplay is on, paced by
    /// `autoplay_delay`: with a non-zero delay at most one move per
    /// interval; with the default zero delay, moves in bursts bounded
    /// by [`MAX_AUTOPLAY_MOVES_PER_FRAME`] and
    /// [`AUTOPLAY_FRAME_BUDGET`]. The zero-delay case must stay
    /// bounded: playing the whole run inside one `update` call (the
    /// old behaviour) froze the window solid for as long as the AI
    /// kept finding new positions, so it could not be redrawn,
    /// clicked, closed, or stopped. Stops (and switches autoplay
    /// off) on a win, a loss, or when the AI has no unvisited move left.
    fn step_autoplay(&mut self) {
        if self.autoplay.is_none() {
            return;
        }
        if self.game.is_won() || self.game.is_lost() {
            self.autoplay = None;
            return;
        }
        if self.autoplay_delay.is_zero() {
            let deadline = Instant::now() + AUTOPLAY_FRAME_BUDGET;
            for _ in 0..MAX_AUTOPLAY_MOVES_PER_FRAME {
                if !self.apply_autoplay_move() || Instant::now() >= deadline {
                    break;
                }
            }
            return;
        }
        if self.last_autoplay_step.elapsed() < self.autoplay_delay {
            return;
        }
        if self.apply_autoplay_move() {
            self.last_autoplay_step = Instant::now();
        }
    }

    /// Applies the AI's next move, if any. Returns false — and
    /// switches autoplay off — when the AI has no unvisited move
    /// left or its chosen move somehow cannot be applied.
    fn apply_autoplay_move(&mut self) -> bool {
        let Some(mv) = self
            .autoplay
            .as_mut()
            .and_then(|ai| ai.next_move(&self.game))
        else {
            self.autoplay = None;
            return false;
        };
        if !apply_move(&mut self.game, mv) {
            self.autoplay = None;
            return false;
        }
        self.selection = None;
        self.last_click = None;
        self.press = None;
        self.drag = None;
        true
    }

    /// Left button pressed. The stock acts immediately, as before;
    /// any other zone only records the press — releasing in place
    /// replays it as a click ([`handle_click`]), while moving past
    /// [`DRAG_THRESHOLD`] starts dragging the card under the press.
    /// Clicking empty space still clears the selection right away.
    fn on_mouse_down(&mut self, point: (f32, f32)) {
        // The first interaction dismisses the startup fun fact.
        self.startup_fun_fact = None;
        // Manual play always takes over from the AI.
        self.autoplay = None;
        match layout::hit_test(&self.game, point) {
            Some(Zone::Stock) => {
                self.press = None;
                self.drag = None;
                self.click_stock();
            }
            Some(zone) => {
                let candidate = self.drag_candidate(zone);
                self.press = Some(Press { point, candidate });
                self.drag = None;
            }
            None => {
                self.press = None;
                self.drag = None;
                self.selection = None;
            }
        }
    }

    /// Mouse moved. Once a press with a draggable card under it has
    /// travelled past the threshold, the press becomes a drag and the
    /// run follows the pointer; before that (or without a candidate)
    /// motion changes nothing.
    fn on_mouse_motion(&mut self, point: (f32, f32)) {
        let Some(press) = self.press else {
            return;
        };
        if let Some(drag) = &mut self.drag {
            drag.pointer = point;
            return;
        }
        let Some(source) = press.candidate else {
            return;
        };
        let dx = point.0 - press.point.0;
        let dy = point.1 - press.point.1;
        if dx * dx + dy * dy < DRAG_THRESHOLD * DRAG_THRESHOLD {
            return;
        }
        let origin = layout::source_pos(&self.game, source);
        self.selection = Some(source);
        self.drag = Some(Drag {
            source,
            grab_offset: (press.point.0 - origin.0, press.point.1 - origin.1),
            pointer: point,
        });
    }

    /// Left button released. A drag tries to drop its run on the zone
    /// under the pointer (or, failing that, under the dragged card's
    /// top-left corner); an invalid drop simply puts the cards back,
    /// leaving the selection cleared. A press that never became a
    /// drag is replayed as the original click at the press point.
    fn on_mouse_up(&mut self, point: (f32, f32)) {
        if let Some(drag) = self.drag.take() {
            self.press = None;
            self.drop_dragged(drag.source, point, drag.grab_offset);
            return;
        }
        if let Some(press) = self.press.take() {
            self.handle_click(press.point);
        }
    }

    /// The source a drag would pick up from `zone`: the waste top, a
    /// foundation top when retreat is allowed, or a valid face-up
    /// tableau run starting at the pressed card. `None` for the stock,
    /// empty slots, and face-down/invalid runs — presses there can
    /// only ever be clicks.
    fn drag_candidate(&self, zone: Zone) -> Option<Source> {
        match zone {
            Zone::Waste if !self.game.waste.is_empty() => Some(Source::Waste),
            Zone::Foundation(index)
                if self.game.config.allow_foundation_retreat
                    && !self.game.foundations[index].is_empty() =>
            {
                Some(Source::Foundation(index))
            }
            Zone::Tableau {
                pile,
                card: Some(index),
            } => {
                let run = &self.game.tableau[pile][index..];
                (!run.is_empty() && is_valid_sequence(run))
                    .then_some(Source::Tableau { pile, start: index })
            }
            _ => None,
        }
    }

    /// Drops the dragged run: a foundation slot takes a single card
    /// heading up, a tableau pile takes a legal run (dropping a run
    /// back onto its own pile is a cancel, never a move). The core
    /// rules have the final say; either way the drag ends with no
    /// selection, exactly like a completed click-to-move.
    fn drop_dragged(&mut self, source: Source, point: (f32, f32), grab_offset: (f32, f32)) {
        let card_origin = (point.0 - grab_offset.0, point.1 - grab_offset.1);
        let zone = layout::hit_test(&self.game, point)
            .or_else(|| layout::hit_test(&self.game, card_origin));
        match zone {
            Some(Zone::Foundation(_)) => {
                self.game.move_to_foundation(source);
            }
            Some(Zone::Tableau { pile, .. }) => {
                let own_pile = matches!(source, Source::Tableau { pile: src, .. } if src == pile);
                if !own_pile {
                    self.game.move_to_tableau(source, pile);
                }
            }
            _ => {}
        }
        self.selection = None;
        self.last_click = None;
    }

    fn handle_click(&mut self, point: (f32, f32)) {
        // The first interaction dismisses the startup fun fact.
        self.startup_fun_fact = None;
        // Manual play always takes over from the AI.
        self.autoplay = None;
        match layout::hit_test(&self.game, point) {
            Some(Zone::Stock) => self.click_stock(),
            Some(Zone::Waste) => self.click_waste(),
            Some(Zone::Foundation(index)) => self.click_foundation(index),
            Some(Zone::Tableau { pile, card }) => self.click_tableau(pile, card),
            None => self.selection = None,
        }
    }

    fn click_stock(&mut self) {
        self.selection = None;
        self.last_click = None;
        self.game.draw_from_stock();
    }

    fn click_waste(&mut self) {
        if self.game.waste.is_empty() {
            self.selection = None;
            return;
        }
        self.select_or_auto(Source::Waste);
    }

    fn click_foundation(&mut self, index: usize) {
        if let Some(source) = self.selection
            && self.game.move_to_foundation(source)
        {
            self.selection = None;
            return;
        }
        if self.game.config.allow_foundation_retreat
            && self.game.foundations[index].last().is_some()
        {
            self.select_or_auto(Source::Foundation(index));
        }
    }

    fn click_tableau(&mut self, pile: usize, card: Option<usize>) {
        if let Some(source) = self.selection
            && self.game.move_to_tableau(source, pile)
        {
            self.selection = None;
            self.last_click = None;
            return;
        }
        self.select_from_tableau(pile, card);
    }

    fn select_from_tableau(&mut self, pile: usize, card: Option<usize>) {
        let Some(index) = card else {
            self.selection = None;
            return;
        };
        let run = &self.game.tableau[pile][index..];
        if run.is_empty() || !is_valid_sequence(run) {
            self.selection = None;
            return;
        }
        self.select_or_auto(Source::Tableau { pile, start: index });
    }

    /// Selects `source`, or auto-moves it when it was already selected
    /// a moment ago (double-click).
    fn select_or_auto(&mut self, source: Source) {
        if self.selection == Some(source) && self.is_double_click(source) {
            self.auto_move(source);
            self.selection = None;
            self.last_click = None;
            return;
        }
        self.selection = Some(source);
        self.last_click = Some((Instant::now(), source));
    }

    fn is_double_click(&self, source: Source) -> bool {
        match self.last_click {
            Some((when, clicked)) => clicked == source && when.elapsed() <= DOUBLE_CLICK_WINDOW,
            None => false,
        }
    }

    /// Double-click move: foundation first for single cards, otherwise
    /// the first tableau pile that legally accepts the selection.
    fn auto_move(&mut self, source: Source) {
        if self.game.move_to_foundation(source) {
            return;
        }
        for dest in 0..self.game.tableau.len() {
            if self.game.move_to_tableau(source, dest) {
                return;
            }
        }
    }

    fn handle_key(&mut self, ctx: &mut Context, input: KeyInput) {
        // The first interaction dismisses the startup fun fact.
        self.startup_fun_fact = None;
        // A key press cancels any press/drag in flight, so a stale
        // source can never drop onto a state the key just changed
        // (undo, new game, …).
        self.press = None;
        self.drag = None;
        // Any key other than the autoplay toggle hands control back to
        // the player.
        let is_autoplay_toggle = matches!(
            &input.event.logical_key,
            Key::Character(text) if text == "p" || text == "P"
        );
        if !is_autoplay_toggle {
            self.autoplay = None;
        }
        match input.event.logical_key {
            Key::Named(key) => self.handle_named_key(key),
            Key::Character(text) => self.handle_character_key(ctx, &text),
            _ => {}
        }
    }

    fn handle_named_key(&mut self, key: ggez::winit::keyboard::NamedKey) {
        use ggez::winit::keyboard::NamedKey;
        match key {
            NamedKey::Space => self.click_stock(),
            NamedKey::Escape => {
                self.selection = None;
                self.press = None;
                self.drag = None;
            }
            _ => {}
        }
    }

    fn handle_character_key(&mut self, ctx: &mut Context, text: &str) {
        match text {
            "s" | "S" => self.click_stock(),
            "u" | "U" => {
                self.game.undo();
                self.selection = None;
            }
            "a" | "A" => {
                self.game.auto_to_foundations();
                self.selection = None;
            }
            "r" | "R" => self.new_game_with_seed(self.game.config.draw_count, self.seed),
            "1" => self.new_game(1),
            "3" => self.new_game(3),
            "t" | "T" => {
                self.game.config.allow_foundation_retreat =
                    !self.game.config.allow_foundation_retreat
            }
            "p" | "P" => self.toggle_autoplay(),
            "c" | "C" => self.deck_style = self.deck_style.next(),
            "d" | "D" => self.debug_one_move_from_win(),
            "f" | "F" => self.show_card_debug = !self.show_card_debug,
            "q" | "Q" => ctx.request_quit(),
            _ => {}
        }
    }
}

/// Resolves the game seed from [`SEED_ENV_VAR`], command-line arguments
/// (`--seed` or `--seed=VALUE`), or falls back to time-based seed.
fn parse_seed() -> u64 {
    if let Ok(val) = std::env::var(SEED_ENV_VAR) {
        if let Ok(seed) = val.trim().parse::<u64>() {
            return seed;
        }
    }
    let mut args = std::env::args().peekable();
    while let Some(arg) = args.next() {
        if arg == SEED_FLAG {
            if let Some(val) = args.next() {
                if let Ok(seed) = val.trim().parse::<u64>() {
                    return seed;
                }
            }
        } else if let Some(val) = arg.strip_prefix("--seed=") {
            if let Ok(seed) = val.trim().parse::<u64>() {
                return seed;
            }
        }
    }
    seed_from_time()
}

fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0)
}

/// Autoplay pause requested via [`AUTOPLAY_DELAY_ENV_VAR`].
/// Unset/empty means [`DEFAULT_AUTOPLAY_DELAY`]; an invalid value
/// warns on stderr and falls back to that default too.
fn autoplay_delay_from_env() -> Duration {
    let value = std::env::var(AUTOPLAY_DELAY_ENV_VAR).ok();
    if let Some(raw) = &value {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && trimmed.parse::<u64>().is_err() {
            eprintln!(
                "warning: ignoring invalid {AUTOPLAY_DELAY_ENV_VAR}={raw:?} \
                 (expected whole milliseconds, e.g. 150); using no autoplay delay"
            );
        }
    }
    parse_autoplay_delay(value.as_deref())
}

/// Parses an autoplay-delay value (whole milliseconds) for
/// [`AUTOPLAY_DELAY_ENV_VAR`]: `None`, empty, or invalid values mean
/// [`DEFAULT_AUTOPLAY_DELAY`].
fn parse_autoplay_delay(value: Option<&str>) -> Duration {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .map_or(DEFAULT_AUTOPLAY_DELAY, Duration::from_millis)
}

/// Output path requested via [`SCREENSHOT_ENV_VAR`], if set non-empty.
fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Writes the PNG that `Image::encode` stored in ggez's filesystem
/// to the requested destination, creating parent directories as
/// needed, so a missing screenshot fails the run instead of
/// exiting cleanly. Reading it back through `ctx.fs` avoids
/// depending on which platform directory ggez writes to.
fn copy_screenshot(ctx: &Context, destination: &Path) -> GameResult {
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let encoded = ctx.fs.read("/screenshot.png")?;
    std::fs::write(destination, encoded)?;
    println!("Screenshot saved to {}", destination.display());
    Ok(())
}

impl EventHandler for KlondikeApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        // Check if the background thread has finished determining winnability.
        if self.winnable.is_none() {
            let result = if let Some(receiver) = &self.winnable_receiver {
                receiver.try_recv().ok()
            } else {
                None
            };
            if let Some(result) = result {
                self.winnable_receiver = None;
                self.winnable = Some(result);
            }
        }
        self.sync_win_animation();
        if let Some(anim) = &mut self.win_animation {
            // Cap the step so a long frame cannot fling cards through
            // walls; the animation sub-steps smaller still internally.
            let dt = ctx.time.delta().min(Duration::from_millis(50));
            anim.update(dt);
        }
        self.step_autoplay();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        if self.pending_screenshot.is_some() {
            return self.finish_screenshot(ctx);
        }
        self.screenshot_frames += 1;
        if self.screenshot_path.is_some() && self.screenshot_frames >= SCREENSHOT_FRAME {
            return self.capture_screenshot(ctx);
        }
        let mut canvas = graphics::Canvas::from_frame(ctx, table_bg());
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: ggez::winit::event::MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if button == ggez::winit::event::MouseButton::Left {
            self.on_mouse_down((x, y));
        }
        Ok(())
    }

    fn mouse_button_up_event(
        &mut self,
        _ctx: &mut Context,
        button: ggez::winit::event::MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if button == ggez::winit::event::MouseButton::Left {
            self.on_mouse_up((x, y));
        }
        Ok(())
    }

    fn mouse_motion_event(
        &mut self,
        _ctx: &mut Context,
        x: f32,
        y: f32,
        _dx: f32,
        _dy: f32,
    ) -> GameResult {
        self.on_mouse_motion((x, y));
        Ok(())
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        self.handle_key(ctx, input);
        Ok(())
    }
}

pub fn main() -> GameResult {
    let window_mode =
        ggez::conf::WindowMode::default().dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
    let window_setup = ggez::conf::WindowSetup::default().title("Klondike Solitaire");
    let cb = ContextBuilder::new("klondike", "ggez")
        .window_mode(window_mode)
        .window_setup(window_setup);
    let (ctx, event_loop) = cb.build()?;
    let state = KlondikeApp::new(parse_seed());
    if let Some(fact) = state.startup_fun_fact {
        println!("Fun fact: {fact}");
    }
    event::run(ctx, event_loop, state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ggez::winit::keyboard::NamedKey;
    use klondike_core::{Card, Suit};

    /// An app over a hand-built position, with no audio device opened.
    fn app_with(game: KlondikeGame) -> KlondikeApp {
        let winnable = Some(is_winnable(&game));
        KlondikeApp {
            game,
            seed: 0,
            winnable_receiver: None,
            selection: None,
            last_click: None,
            press: None,
            drag: None,
            autoplay: None,
            autoplay_delay: Duration::ZERO,
            last_autoplay_step: Instant::now(),
            win_animation: None,
            soundboard: None,
            deck_style: DeckStyle::Classic,
            show_card_debug: false,
            startup_fun_fact: None,
            screenshot_path: None,
            screenshot_frames: 0,
            pending_screenshot: None,
            winnable,
        }
    }

    fn center(pos: (f32, f32)) -> (f32, f32) {
        (
            pos.0 + layout::CARD_WIDTH / 2.0,
            pos.1 + layout::CARD_HEIGHT / 2.0,
        )
    }

    fn tableau_center(game: &KlondikeGame, pile: usize, index: usize) -> (f32, f32) {
        center(layout::tableau_pos(pile, index, &game.tableau[pile]))
    }

    /// 7♥ alone on pile 0, 8♠ on pile 1: the 7♥ can move onto the 8♠.
    fn two_pile_game() -> KlondikeGame {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.tableau[0] = vec![Card::new(Suit::Hearts, 7, true)];
        game.tableau[1] = vec![Card::new(Suit::Spades, 8, true)];
        game
    }

    fn click(app: &mut KlondikeApp, point: (f32, f32)) {
        app.on_mouse_down(point);
        app.on_mouse_up(point);
    }

    fn drag(app: &mut KlondikeApp, from: (f32, f32), to: (f32, f32)) {
        app.on_mouse_down(from);
        app.on_mouse_motion(to);
        app.on_mouse_up(to);
    }

    #[test]
    fn dragging_a_tableau_card_onto_a_pile_moves_it() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);
        let to = tableau_center(&app.game, 1, 0);

        app.on_mouse_down(from);
        app.on_mouse_motion(to);
        let Some(drag) = app.drag else {
            unreachable!("press past the threshold must drag")
        };
        assert_eq!(drag.source, Source::Tableau { pile: 0, start: 0 });
        assert_eq!(app.selection, Some(drag.source));
        // Nothing has moved in the core state yet.
        assert_eq!(app.game.tableau[0].len(), 1);

        app.on_mouse_up(to);
        assert!(app.game.tableau[0].is_empty());
        assert_eq!(
            app.game.tableau[1],
            vec![
                Card::new(Suit::Spades, 8, true),
                Card::new(Suit::Hearts, 7, true)
            ]
        );
        assert!(app.drag.is_none());
        assert_eq!(app.selection, None);
    }

    #[test]
    fn dragging_a_multi_card_run_moves_the_whole_run() {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.tableau[0] = vec![
            Card::new(Suit::Hearts, 8, true),
            Card::new(Suit::Spades, 7, true),
        ];
        game.tableau[1] = vec![Card::new(Suit::Clubs, 9, true)];
        let mut app = app_with(game);
        // Press the visible strip of the 8♥: its centre is covered by
        // the 7♠ fanned on top of it.
        let (first_x, first_y) = layout::tableau_pos(0, 0, &app.game.tableau[0]);
        let from = (first_x + layout::CARD_WIDTH / 2.0, first_y + 15.0);
        let to = tableau_center(&app.game, 1, 0);

        app.on_mouse_down(from);
        app.on_mouse_motion(to);
        let Some(drag) = app.drag else {
            unreachable!("run must be dragging")
        };
        let source = drag.source;
        assert_eq!(
            layout::source_cards(&app.game, source),
            vec![
                Card::new(Suit::Hearts, 8, true),
                Card::new(Suit::Spades, 7, true)
            ]
        );

        app.on_mouse_up(to);
        assert!(app.game.tableau[0].is_empty());
        assert_eq!(
            app.game.tableau[1],
            vec![
                Card::new(Suit::Clubs, 9, true),
                Card::new(Suit::Hearts, 8, true),
                Card::new(Suit::Spades, 7, true)
            ]
        );
    }

    #[test]
    fn dragging_the_waste_ace_to_its_foundation_moves_it() {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.waste = vec![Card::new(Suit::Hearts, 1, true)];
        let mut app = app_with(game);

        drag(
            &mut app,
            center(layout::waste_pos()),
            center(layout::foundation_pos(Suit::Hearts.index())),
        );

        assert_eq!(
            app.game.foundations[Suit::Hearts.index()],
            vec![Card::new(Suit::Hearts, 1, true)]
        );
        assert!(app.game.waste.is_empty());
        assert_eq!(app.selection, None);
    }

    #[test]
    fn dropping_a_drag_on_empty_space_cancels_it() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);

        // Open board between the tableau and the status line.
        drag(&mut app, from, (500.0, 420.0));

        assert_eq!(app.game.tableau[0], vec![Card::new(Suit::Hearts, 7, true)]);
        assert_eq!(app.game.tableau[1].len(), 1);
        assert!(app.drag.is_none());
        assert_eq!(app.selection, None);
    }

    #[test]
    fn dropping_a_drag_on_an_illegal_pile_cancels_it() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);
        let elsewhere = tableau_center(&app.game, 1, 0);

        // Drag out and back: dropping a run onto its own pile is a
        // cancel, never a move.
        app.on_mouse_down(from);
        app.on_mouse_motion(elsewhere);
        assert!(app.drag.is_some());
        app.on_mouse_motion(from);
        app.on_mouse_up(from);

        assert_eq!(app.game.tableau[0], vec![Card::new(Suit::Hearts, 7, true)]);
        assert_eq!(app.game.tableau[1].len(), 1);
        assert_eq!(app.selection, None);
    }

    #[test]
    fn a_press_that_barely_moves_is_still_a_click() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);

        app.on_mouse_down(from);
        app.on_mouse_motion((from.0 + 2.0, from.1 + 1.0));
        assert!(app.drag.is_none(), "below the threshold must not drag");

        app.on_mouse_up((from.0 + 2.0, from.1 + 1.0));
        assert_eq!(app.selection, Some(Source::Tableau { pile: 0, start: 0 }));
        assert_eq!(app.game.tableau[0].len(), 1);
    }

    #[test]
    fn click_select_then_click_destination_still_moves() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);
        let to = tableau_center(&app.game, 1, 0);

        click(&mut app, from);
        assert_eq!(app.selection, Some(Source::Tableau { pile: 0, start: 0 }));
        assert_eq!(app.game.tableau[0].len(), 1);

        click(&mut app, to);
        assert!(app.game.tableau[0].is_empty());
        assert_eq!(app.game.tableau[1].len(), 2);
        assert_eq!(app.selection, None);
    }

    #[test]
    fn double_click_still_auto_moves() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);

        click(&mut app, from);
        click(&mut app, from);

        // 7♥ cannot head a foundation, so the double-click lands it
        // on the 8♠ pile instead.
        assert!(app.game.tableau[0].is_empty());
        assert_eq!(app.game.tableau[1].len(), 2);
        assert_eq!(app.selection, None);
    }

    #[test]
    fn escape_cancels_a_drag_in_flight() {
        let mut app = app_with(two_pile_game());
        let from = tableau_center(&app.game, 0, 0);
        let to = tableau_center(&app.game, 1, 0);

        app.on_mouse_down(from);
        app.on_mouse_motion(to);
        assert!(app.drag.is_some());

        app.handle_named_key(NamedKey::Escape);
        assert!(app.drag.is_none());
        assert_eq!(app.selection, None);

        // The late release must not complete the cancelled drag.
        app.on_mouse_up(to);
        assert_eq!(app.game.tableau[0], vec![Card::new(Suit::Hearts, 7, true)]);
        assert_eq!(app.game.tableau[1].len(), 1);
    }

    #[test]
    fn stock_press_still_draws_immediately_and_release_is_a_noop() {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.stock = vec![
            Card::new(Suit::Clubs, 4, false),
            Card::new(Suit::Diamonds, 9, false),
        ];
        let mut app = app_with(game);
        let stock = center(layout::stock_pos());

        app.on_mouse_down(stock);
        assert_eq!(app.game.waste, vec![Card::new(Suit::Diamonds, 9, true)]);

        app.on_mouse_up(stock);
        assert_eq!(app.game.waste.len(), 1);
        assert_eq!(app.game.stock.len(), 1);
    }

    #[test]
    fn autoplay_delay_defaults_to_zero_and_parses_milliseconds() {
        assert_eq!(parse_autoplay_delay(None), Duration::ZERO);
        assert_eq!(parse_autoplay_delay(Some("")), Duration::ZERO);
        assert_eq!(parse_autoplay_delay(Some("0")), Duration::ZERO);
        assert_eq!(
            parse_autoplay_delay(Some("150")),
            Duration::from_millis(150)
        );
        assert_eq!(
            parse_autoplay_delay(Some(" 250 ")),
            Duration::from_millis(250)
        );
        // Invalid values fall back to no delay rather than failing.
        assert_eq!(parse_autoplay_delay(Some("abc")), Duration::ZERO);
        assert_eq!(parse_autoplay_delay(Some("-1")), Duration::ZERO);
        assert_eq!(parse_autoplay_delay(Some("1.5")), Duration::ZERO);
    }

    /// A♥ on pile 0 and 2♥ on pile 1: the AI sends both to the heart
    /// foundation, in that order — two moves in total.
    fn two_foundation_move_game() -> KlondikeGame {
        let mut game = KlondikeGame::empty(GameConfig::default());
        game.tableau[0] = vec![Card::new(Suit::Hearts, 1, true)];
        game.tableau[1] = vec![Card::new(Suit::Hearts, 2, true)];
        game
    }

    #[test]
    fn zero_autoplay_delay_applies_a_short_games_moves_in_one_step() {
        let mut app = app_with(two_foundation_move_game());
        assert_eq!(app.autoplay_delay, Duration::ZERO);
        app.autoplay = Some(Autoplay::new());

        app.step_autoplay();

        assert_eq!(app.game.foundation_count(), 2);
        assert!(
            app.autoplay.is_none(),
            "autoplay stops once the AI runs out of moves"
        );
    }

    #[test]
    fn zero_autoplay_delay_bounds_moves_per_step_so_the_window_stays_responsive() {
        // 24 unplayable stock cards: the AI's only moves are draws,
        // one new position per draw, so there are far more moves
        // available than one frame may apply. A single step must stop
        // at the per-frame bound with autoplay still on (the window
        // gets to redraw and accept input), and repeated steps must
        // still finish the run: after the stock is exhausted the
        // redeal would revisit the opening position, so the AI stops.
        let mut game = KlondikeGame::empty(GameConfig::default());
        // Duplicates are fine here: a 5 can never leave the waste (no
        // tableau target, and foundations need an Ace first), so
        // drawing is the AI's only move. Pile lengths alone make each
        // drawn position distinct.
        game.stock = (0..24).map(|_| Card::new(Suit::Clubs, 5, false)).collect();
        let mut app = app_with(game);
        assert_eq!(app.autoplay_delay, Duration::ZERO);
        app.autoplay = Some(Autoplay::new());

        app.step_autoplay();
        assert_eq!(
            app.game.waste.len(),
            MAX_AUTOPLAY_MOVES_PER_FRAME,
            "one frame must not apply the whole run"
        );
        assert!(
            app.autoplay.is_some(),
            "autoplay continues on the next frame"
        );

        for _ in 0..100 {
            if app.autoplay.is_none() {
                break;
            }
            app.step_autoplay();
        }
        assert!(
            app.autoplay.is_none(),
            "bounded steps still terminate the run"
        );
        assert_eq!(app.game.waste.len(), 24);
        assert!(app.game.stock.is_empty());
    }

    #[test]
    fn nonzero_autoplay_delay_applies_at_most_one_move_per_interval() {
        let mut app = app_with(two_foundation_move_game());
        app.autoplay_delay = Duration::from_millis(150);
        app.autoplay = Some(Autoplay::new());

        // The interval has not elapsed yet: no move at all.
        app.step_autoplay();
        assert_eq!(app.game.foundation_count(), 0);

        // After the interval: exactly one move, autoplay stays on.
        app.last_autoplay_step = Instant::now() - Duration::from_secs(1);
        app.step_autoplay();
        assert_eq!(app.game.foundation_count(), 1);
        assert!(app.autoplay.is_some());
    }
}
