//! Klondike Solitaire ggez front-end.
//!
//! All rules decisions live in `klondike_core`; this file only turns
//! mouse clicks and key presses into core API calls (select a source,
//! then a destination; double-click auto-moves) and asks `render` to
//! draw the resulting state.

mod layout;
mod render;
mod win_animation;

use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color};
use ggez::input::keyboard::{Key, KeyInput};
use ggez::{Context, ContextBuilder, GameResult};
use klondike_core::{
    Autoplay, GameConfig, KlondikeGame, Source, apply_move, is_valid_sequence, random_fun_fact,
};
use layout::Zone;
use render::DeckStyle;
use soundboard::Soundboard;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use win_animation::WinAnimation;

const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(400);

/// Pause between two autoplay moves, so the AI's play stays watchable.
const AUTOPLAY_STEP_INTERVAL: Duration = Duration::from_millis(150);

struct KlondikeApp {
    game: KlondikeGame,
    selection: Option<Source>,
    last_click: Option<(Instant, Source)>,
    /// `Some` while the greedy AI is driving the game (key `P`).
    autoplay: Option<Autoplay>,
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
}

impl KlondikeApp {
    fn new() -> KlondikeApp {
        KlondikeApp {
            game: KlondikeGame::new_game(GameConfig::default(), seed_from_time()),
            selection: None,
            last_click: None,
            autoplay: None,
            last_autoplay_step: Instant::now(),
            win_animation: None,
            soundboard: Soundboard::new().ok(),
            deck_style: DeckStyle::Classic,
            show_card_debug: false,
            startup_fun_fact: Some(random_fun_fact(seed_from_time())),
        }
    }

    fn new_game(&mut self, draw_count: usize) {
        let mut config = self.game.config;
        config.draw_count = draw_count;
        self.game = KlondikeGame::new_game(config, seed_from_time());
        self.selection = None;
        self.last_click = None;
        self.autoplay = None;
        self.win_animation = None;
    }

    /// Debug shortcut (`D`): jump to a position one foundation move
    /// from winning, keeping the current rules configuration. Lets
    /// the win state (message, autoplay finish) be reached instantly.
    fn debug_one_move_from_win(&mut self) {
        self.game.set_debug_one_move_from_win();
        self.selection = None;
        self.last_click = None;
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

    fn toggle_autoplay(&mut self) {
        if self.autoplay.is_some() {
            self.autoplay = None;
        } else {
            self.autoplay = Some(Autoplay::new());
            self.last_autoplay_step = Instant::now();
            self.selection = None;
            self.last_click = None;
        }
    }

    /// Applies one AI move per [`AUTOPLAY_STEP_INTERVAL`] while autoplay
    /// is on; stops (and switches autoplay off) on a win, a loss, or
    /// when the AI has no unvisited move left.
    fn step_autoplay(&mut self) {
        if self.autoplay.is_none() {
            return;
        }
        if self.game.is_won() || self.game.is_lost() {
            self.autoplay = None;
            return;
        }
        if self.last_autoplay_step.elapsed() < AUTOPLAY_STEP_INTERVAL {
            return;
        }
        let mv = self
            .autoplay
            .as_mut()
            .expect("checked above")
            .next_move(&self.game);
        match mv {
            Some(mv) => {
                self.last_autoplay_step = Instant::now();
                apply_move(&mut self.game, mv);
                self.selection = None;
                self.last_click = None;
            }
            None => self.autoplay = None,
        }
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
            NamedKey::Escape => self.selection = None,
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
            "r" | "R" => self.new_game(self.game.config.draw_count),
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

fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0)
}

impl EventHandler for KlondikeApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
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
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(20, 90, 50));
        render::draw_game(
            ctx,
            &mut canvas,
            &self.game,
            render::FrameState {
                selection: self.selection,
                autoplay_on: self.autoplay.is_some(),
                deck_style: self.deck_style,
                win_animation: self.win_animation.as_ref(),
                startup_fun_fact: self.startup_fun_fact,
                show_card_debug: self.show_card_debug,
            },
        )?;
        canvas.finish(ctx)?;
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: ggez::winit::event::MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if button == ggez::winit::event::MouseButton::Left {
            self.handle_click((x, y));
        }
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
    let state = KlondikeApp::new();
    if let Some(fact) = state.startup_fun_fact {
        println!("Fun fact: {fact}");
    }
    event::run(ctx, event_loop, state)
}
