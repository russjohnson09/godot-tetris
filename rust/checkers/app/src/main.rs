//! Checkers (English draughts) ggez front-end.
//!
//! All rules decisions live in `checkers_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state. Each side can be human or the greedy AI
//! (toggled from the start menu), so a game can be played, watched,
//! or demoed AI-versus-AI. Human play is click-to-select then
//! click-to-move, one hop at a time (which makes mandatory
//! multi-jumps natural to follow); AI turns are queued hop by hop
//! so a multi-jump plays out at a watchable pace.

mod layout;
mod render;
mod sound;

use std::collections::VecDeque;

use checkers_core::{CheckersGame, Color, StepOutcome, best_turn};
use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::path::{Path, PathBuf};

/// Pause before each AI hop, so AI turns stay watchable.
const AI_HOP_DELAY: f32 = 0.45;
/// Seconds a move message ("Red captured!") stays on screen.
const MESSAGE_DURATION: f32 = 2.5;
/// Environment variable that turns a run into a screenshot capture:
/// when set to an output PNG path, the app draws a few frames of a
/// fresh game, renders one frame off-screen, saves it to that path,
/// and quits. See `capture_screenshot`.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// text are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlayerType {
    Human,
    Ai,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

struct CheckersApp {
    app_state: AppState,
    red_type: PlayerType,
    black_type: PlayerType,
    game: CheckersGame,
    /// Piece selected by the human (kept on the landing square while
    /// a multi-jump continues).
    selected: Option<(usize, usize)>,
    hover: Option<(usize, usize)>,
    message: Option<String>,
    message_timer: f32,
    /// AI turn hops queued for playback, one every [`AI_HOP_DELAY`].
    ai_hops: VecDeque<((usize, usize), (usize, usize))>,
    ai_timer: f32,
    sounds: sound::BoardSounds,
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

impl CheckersApp {
    fn new(ctx: &Context) -> CheckersApp {
        let mut app = CheckersApp {
            app_state: AppState::StartMenu,
            red_type: PlayerType::Human,
            black_type: PlayerType::Human,
            game: CheckersGame::new(),
            selected: None,
            hover: None,
            message: None,
            message_timer: 0.0,
            ai_hops: VecDeque::new(),
            ai_timer: 0.0,
            sounds: sound::BoardSounds::new(ctx),
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        };
        // A screenshot should show a game in progress, not the menu.
        if app.screenshot_path.is_some() {
            app.start_game();
        }
        app
    }

    fn red_is_ai(&self) -> bool {
        self.red_type == PlayerType::Ai
    }

    fn black_is_ai(&self) -> bool {
        self.black_type == PlayerType::Ai
    }

    /// Whether the side to move is computer-controlled and no AI
    /// turn is already being played out.
    fn ai_to_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.ai_hops.is_empty()
            && match self.game.current_player {
                Color::Red => self.red_is_ai(),
                Color::Black => self.black_is_ai(),
            }
    }

    fn start_game(&mut self) {
        self.game = CheckersGame::new();
        self.selected = None;
        self.hover = None;
        self.message = None;
        self.message_timer = 0.0;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
    }

    /// Destinations the selected piece may hop to: `(square, is_jump)`.
    fn destinations(&self) -> Vec<((usize, usize), bool)> {
        let Some(selected) = self.selected else {
            return Vec::new();
        };
        self.game
            .legal_steps_from(selected)
            .into_iter()
            .map(|(to, captured)| (to, captured.is_some()))
            .collect()
    }

    /// Handle a click on `square` during a human turn: move the
    /// selected piece there, select a new piece, or deselect.
    fn click_square(&mut self, square: (usize, usize)) {
        if self.game.must_jump_again() {
            // Only the jumping piece's destinations are clickable.
            if self.destinations().iter().any(|(to, _)| *to == square) {
                self.apply_step(self.selected.unwrap(), square);
            }
            return;
        }
        if let Some(selected) = self.selected
            && self.destinations().iter().any(|(to, _)| *to == square)
        {
            self.apply_step(selected, square);
            return;
        }
        self.selected = if self.game.piece_at(square).is_some_and(|p| {
            p.color() == self.game.current_player && !self.game.legal_steps_from(square).is_empty()
        }) {
            Some(square)
        } else {
            None
        };
    }

    /// Play one hop through the core and update feedback (sound,
    /// message, selection, and the jump-to-summary on game over).
    fn apply_step(&mut self, from: (usize, usize), to: (usize, usize)) {
        let mover = self.game.current_player;
        let Ok(outcome) = self.game.make_step(from, to) else {
            return;
        };
        self.report_step(mover, outcome);
    }

    /// Feedback/selection bookkeeping for a successful hop.
    fn report_step(&mut self, mover: Color, outcome: StepOutcome) {
        if outcome.captured.is_some() {
            self.sounds.play_capture();
        } else {
            self.sounds.play_step();
        }
        self.message = outcome_message(mover, outcome);
        self.message_timer = if self.message.is_some() {
            MESSAGE_DURATION
        } else {
            0.0
        };
        self.selected = if outcome.must_jump_again {
            Some(outcome.to)
        } else {
            None
        };
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
        }
    }

    /// Queue the AI's whole turn hop by hop for paced playback.
    fn queue_ai_turn(&mut self) {
        let Some(turn) = best_turn(&self.game, self.game.current_player) else {
            return;
        };
        self.ai_hops = turn.path.windows(2).map(|hop| (hop[0], hop[1])).collect();
        self.ai_timer = AI_HOP_DELAY;
    }

    /// Play the next queued AI hop, if its pause has elapsed.
    fn update_ai(&mut self, dt: f32) {
        if self.ai_hops.is_empty() {
            if self.ai_to_move() {
                self.ai_timer += dt;
                if self.ai_timer >= AI_HOP_DELAY {
                    self.ai_timer = 0.0;
                    self.queue_ai_turn();
                }
            }
            return;
        }
        self.ai_timer += dt;
        if self.ai_timer >= AI_HOP_DELAY {
            self.ai_timer = 0.0;
            if let Some((from, to)) = self.ai_hops.pop_front() {
                self.apply_step(from, to);
            }
        }
    }

    fn undo(&mut self) {
        if self.game.undo() {
            self.selected = None;
            self.message = None;
            self.message_timer = 0.0;
            self.ai_hops.clear();
            self.ai_timer = 0.0;
            if self.app_state == AppState::GameOverSummary {
                self.app_state = AppState::Playing;
            }
        }
    }

    fn toggle_red(&mut self) {
        self.red_type = match self.red_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    fn toggle_black(&mut self) {
        self.black_type = match self.black_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    /// Draws the current screen onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot).
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        match self.app_state {
            AppState::StartMenu => {
                render::draw_menu(ctx, canvas, self.red_is_ai(), self.black_is_ai())?;
            }
            AppState::Playing => {
                let destinations = self.destinations();
                let view = render::GameView {
                    selected: self.selected,
                    destinations: &destinations,
                    hover: self.hover,
                    red_ai: self.red_is_ai(),
                    black_ai: self.black_is_ai(),
                    message: self.message.as_deref(),
                };
                render::draw_game(ctx, canvas, &self.game, &view)?;
            }
            AppState::GameOverSummary => {
                render::draw_game_over(ctx, canvas, &self.game)?;
            }
        }
        Ok(())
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
        let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut screen, render::window_bg());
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
}

/// Short feedback line for a hop, if there is anything to report.
fn outcome_message(mover: Color, outcome: StepOutcome) -> Option<String> {
    if outcome.crowned {
        Some(format!("{} crowned a king!", mover.name()))
    } else if outcome.must_jump_again {
        Some(format!("{} captures — jump again!", mover.name()))
    } else if outcome.captured.is_some() {
        Some(format!("{} captured a piece!", mover.name()))
    } else {
        None
    }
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

impl EventHandler for CheckersApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }
        if self.app_state == AppState::Playing && !self.game.is_game_over() {
            self.update_ai(dt);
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
        let mut canvas = graphics::Canvas::from_frame(ctx, render::window_bg());
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match self.app_state {
            AppState::StartMenu => match input.event.logical_key {
                Key::Character(ref s) if s == "1" => self.toggle_red(),
                Key::Character(ref s) if s == "2" => self.toggle_black(),
                Key::Named(NamedKey::Enter) => self.start_game(),
                Key::Named(NamedKey::Escape) => ctx.request_quit(),
                Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
                _ => {}
            },
            AppState::Playing => match input.event.logical_key {
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Character(ref s) if s == "q" || s == "Q" => self.go_to_menu(),
                Key::Character(ref s) if s == " " => self.start_game(),
                Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
                _ => {}
            },
            AppState::GameOverSummary => match input.event.logical_key {
                Key::Character(ref s) if s == "r" || s == "R" || s == " " => self.start_game(),
                Key::Character(ref s) if s == "m" || s == "M" => self.go_to_menu(),
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
                _ => {}
            },
        }
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if self.app_state != AppState::Playing
            || self.ai_to_move()
            || !self.ai_hops.is_empty()
            || self.game.is_game_over()
        {
            return Ok(());
        }
        if button == MouseButton::Left
            && let Some(square) = layout::hit_test((x, y))
        {
            self.click_square(square);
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
        self.hover = if self.app_state == AppState::Playing {
            layout::hit_test((x, y))
        } else {
            None
        };
        Ok(())
    }
}

impl CheckersApp {
    fn go_to_menu(&mut self) {
        self.selected = None;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.app_state = AppState::StartMenu;
    }
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("checkers", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Checkers"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = CheckersApp::new(&ctx);
    event::run(ctx, event_loop, app)
}
