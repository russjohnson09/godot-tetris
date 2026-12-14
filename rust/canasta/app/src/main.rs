//! Canasta ggez front-end.
//!
//! All rules decisions live in `canasta_core`; this file turns mouse
//! and key input into core API calls, paces the AI seats' turns, and
//! asks `render` to draw the resulting state.
//!
//! You are seat 0 (bottom), partnered with the AI at the top; the two
//! side seats are opponents. Flow per turn: click the stock (draw 2)
//! or the discard pile, then select cards and Meld / Discard.
//! Keys: D draw · P pile · M meld · X discard · Space pause ·
//! A all-AI (seat 0 also AI — watch all four seats) · Enter next hand ·
//! N new match · Esc/Q quit.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use canasta_core::{
    CanastaError, CanastaGame, Phase, apply_action, decide_action, take_turn,
};
use layout::{Button, Hit};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
const SCREENSHOT_FRAME: u32 = 3;

/// Seconds between AI actions so the human can follow the play.
const AI_STEP_DELAY: f32 = 0.5;

/// Seed for a fresh match, from the wall clock mixed with the pid.
fn fresh_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED);
    nanos ^ (u64::from(std::process::id()) << 32)
}

struct CanastaApp {
    game: CanastaGame,
    /// Indices into the human hand (seat 0).
    selected: HashSet<usize>,
    hover: Option<Hit>,
    /// Transient message shown instead of the contextual hint.
    status: String,
    /// Freeze AI pacing and human actions (Space / Pause button).
    paused: bool,
    /// Seat 0 is also AI-controlled: all four players are AI.
    autoplay: bool,
    ai_timer: f32,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl CanastaApp {
    fn new() -> CanastaApp {
        CanastaApp {
            game: CanastaGame::new_match(fresh_seed()),
            selected: HashSet::new(),
            hover: None,
            status: String::new(),
            paused: false,
            autoplay: false,
            ai_timer: AI_STEP_DELAY,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn phase_over(&self) -> bool {
        matches!(self.game.phase, Phase::HandOver | Phase::MatchOver)
    }

    fn human_turn(&self) -> bool {
        self.game.current_player == 0
            && !self.paused
            && !self.autoplay
            && matches!(self.game.phase, Phase::Draw | Phase::Meld)
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        if self.paused {
            // Don't burst-fire queued AI steps on resume.
            self.ai_timer = AI_STEP_DELAY;
        }
        self.status.clear();
    }

    fn toggle_autoplay(&mut self) {
        self.autoplay = !self.autoplay;
        self.selected.clear();
        self.ai_timer = AI_STEP_DELAY;
        self.status = if self.autoplay {
            "All four seats are AI — sit back and watch (A to take over again).".into()
        } else {
            "You are playing seat 0 again.".into()
        };
    }

    /// Run a core action, surfacing rejection reasons in the hint line.
    fn try_action(&mut self, result: Result<(), CanastaError>) {
        match result {
            Ok(()) => self.status.clear(),
            Err(err) => self.status = err.to_string(),
        }
    }

    fn draw_stock(&mut self) {
        if !self.human_turn() {
            return;
        }
        let result = self.game.draw_from_stock();
        let ok = result.is_ok();
        self.try_action(result);
        if ok {
            self.selected.clear();
        }
    }

    fn draw_pile(&mut self) {
        if !self.human_turn() {
            return;
        }
        let result = self.game.draw_from_pile();
        let ok = result.is_ok();
        self.try_action(result);
        if ok {
            self.selected.clear();
        }
    }

    fn meld_selected(&mut self) {
        if !self.human_turn() {
            return;
        }
        if self.selected.is_empty() {
            self.status = "Select cards to meld first (click them in your hand).".into();
            return;
        }
        let cards: Vec<_> = self
            .selected
            .iter()
            .filter_map(|&i| self.game.hands[0].get(i).copied())
            .collect();
        let result = self.game.meld(&cards);
        let ok = result.is_ok();
        self.try_action(result);
        if ok {
            self.selected.clear();
        }
    }

    fn discard_selected(&mut self) {
        if !self.human_turn() {
            return;
        }
        if self.selected.len() != 1 {
            self.status = "Select exactly one card to discard.".into();
            return;
        }
        let idx = *self.selected.iter().next().unwrap();
        let Some(card) = self.game.hands[0].get(idx).copied() else {
            self.selected.clear();
            return;
        };
        let result = self.game.discard(card);
        let ok = result.is_ok();
        self.try_action(result);
        if ok {
            self.selected.clear();
        }
    }

    fn press_button(&mut self, button: Button) {
        match button {
            Button::DrawStock => self.draw_stock(),
            Button::TakePile => self.draw_pile(),
            Button::Meld => self.meld_selected(),
            Button::Discard => self.discard_selected(),
            Button::Pause => self.toggle_pause(),
            Button::AutoPlay => self.toggle_autoplay(),
            Button::NewMatch => self.new_match(),
        }
    }

    fn new_match(&mut self) {
        self.game = CanastaGame::new_match(fresh_seed());
        self.selected.clear();
        self.status.clear();
        self.hover = None;
        self.paused = false;
        self.ai_timer = AI_STEP_DELAY;
    }

    fn next_hand(&mut self) {
        let result = self.game.next_hand();
        let ok = result.is_ok();
        self.try_action(result);
        if ok {
            self.selected.clear();
            self.paused = false;
            self.ai_timer = AI_STEP_DELAY;
        }
    }

    fn toggle_card(&mut self, index: usize) {
        if self.game.phase != Phase::Meld {
            self.status = "Draw first — click the stock or the discard pile.".into();
            return;
        }
        if !self.selected.remove(&index) {
            self.selected.insert(index);
        }
        self.status.clear();
    }

    fn on_click(&mut self, pos: (f32, f32)) {
        let hit = layout::hit_at(
            pos,
            self.game.hands[0].len(),
            &self.selected,
            self.phase_over(),
        );
        match hit {
            Some(Hit::OverlayButton) => self.next_hand(),
            Some(Hit::Button(Button::NewMatch)) => self.new_match(),
            Some(Hit::Button(button)) => self.press_button(button),
            Some(Hit::Stock) => self.draw_stock(),
            Some(Hit::DiscardPile) => self.draw_pile(),
            Some(Hit::HandCard(i)) => {
                if self.human_turn() {
                    self.toggle_card(i);
                }
            }
            None => {}
        }
    }

    /// One paced AI action for the current seat.
    fn step_ai(&mut self) {
        self.ai_timer = AI_STEP_DELAY;
        if let Some(action) = decide_action(&self.game) {
            if let Err(err) = apply_action(&mut self.game, action) {
                // The headless tests prove the AI never asks for an
                // illegal move; if it somehow happens, play the rest
                // of the turn at once and surface the reason.
                self.status = format!("AI hiccup: {err}");
                take_turn(&mut self.game);
            }
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        let view = render::View {
            selected: &self.selected,
            hover: self.hover,
            status: &self.status,
            paused: self.paused,
            autoplay: self.autoplay,
        };
        render::draw_game(ctx, canvas, &self.game, &view)
    }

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
        let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut screen, graphics::Color::BLACK);
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)?;
        self.pending_screenshot = Some((image, destination));
        Ok(())
    }

    fn finish_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some((image, destination)) = self.pending_screenshot.take() else {
            return Ok(());
        };
        image.encode(ctx, graphics::ImageEncodingFormat::Png, "/screenshot.png")?;
        copy_screenshot(ctx, &destination)?;
        ctx.request_quit();
        Ok(())
    }
}

/// Output path requested via [`SCREENSHOT_ENV_VAR`], if set non-empty.
fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Writes the PNG that `Image::encode` stored in ggez's filesystem to
/// the requested destination, creating parent directories as needed.
fn copy_screenshot(ctx: &Context, destination: &Path) -> GameResult {
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let encoded = ctx.fs.read("/screenshot.png")?;
    std::fs::write(destination, encoded)?;
    println!("Screenshot saved to {}", destination.display());
    Ok(())
}

impl EventHandler for CanastaApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32().min(0.05);
        let ai_seat =
            self.game.current_player != 0 || (self.autoplay && self.game.current_player == 0);
        if !self.paused && ai_seat && !self.phase_over() {
            self.ai_timer -= dt;
            if self.ai_timer <= 0.0 {
                self.step_ai();
            }
        } else {
            self.ai_timer = AI_STEP_DELAY;
        }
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
        let mut canvas = graphics::Canvas::from_frame(ctx, graphics::Color::BLACK);
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn mouse_motion_event(
        &mut self,
        _ctx: &mut Context,
        x: f32,
        y: f32,
        _dx: f32,
        _dy: f32,
    ) -> GameResult {
        self.hover = layout::hit_at(
            (x, y),
            self.game.hands[0].len(),
            &self.selected,
            self.phase_over(),
        );
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if button == MouseButton::Left {
            self.on_click((x, y));
        }
        Ok(())
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match input.event.logical_key {
            Key::Named(NamedKey::Escape) => ctx.request_quit(),
            Key::Named(NamedKey::Space) => self.toggle_pause(),
            Key::Named(NamedKey::Enter) => {
                if self.phase_over() {
                    self.next_hand();
                }
            }
            Key::Character(ref s) => match s.as_str() {
                "q" | "Q" => ctx.request_quit(),
                "d" | "D" => self.draw_stock(),
                "p" | "P" => self.draw_pile(),
                "m" | "M" => self.meld_selected(),
                "x" | "X" => self.discard_selected(),
                "a" | "A" => self.toggle_autoplay(),
                "n" | "N" => self.new_match(),
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("canasta", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Canasta"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = CanastaApp::new();
    event::run(ctx, event_loop, app)
}
