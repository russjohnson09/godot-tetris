//! Chinese checkers ggez front-end.
//!
//! All rules live in `chinese_checkers_core`; this file turns
//! mouse/key input into core calls. Human play is
//! click-to-select then click-to-move, one step at a time (which
//! makes jump chains natural: after a jump the same piece stays
//! selected, and clicking it again — or pressing Enter — stops
//! the chain). AI turns play a whole turn one hop at a time.
//! The menu picks 2/3/4/6 players and toggles each Human/AI.

mod layout;
mod render;
mod sound;

use chinese_checkers_core::{ChineseCheckersGame, Cube, StepOutcome, best_turn};
use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

const AI_HOP_DELAY: f32 = 0.4;
const MESSAGE_DURATION: f32 = 2.5;
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
const SCREENSHOT_FRAME: u32 = 3;
const PLAYER_COUNTS: [usize; 4] = [2, 3, 4, 6];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

struct App {
    app_state: AppState,
    player_count: usize,
    ai_flags: Vec<bool>,
    game: ChineseCheckersGame,
    selected: Option<Cube>,
    hover: Option<Cube>,
    message: Option<String>,
    message_timer: f32,
    ai_hops: VecDeque<(Cube, Cube)>,
    ai_timer: f32,
    sounds: sound::BoardSounds,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl App {
    fn new(ctx: &Context) -> App {
        let mut app = App {
            app_state: AppState::StartMenu,
            player_count: 2,
            ai_flags: vec![false; 6],
            game: ChineseCheckersGame::new(),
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
        if app.screenshot_path.is_some() {
            app.start_game();
            // Show pieces developed from both points.
            for _ in 0..2 {
                let player = app.game.current_player;
                if let Some(turn) = best_turn(&app.game, player) {
                    let _ = app.game.make_turn(&turn);
                }
            }
            app.selected = None;
        }
        app
    }

    fn is_ai(&self, player: usize) -> bool {
        self.ai_flags.get(player).copied().unwrap_or(false)
    }
    fn ai_to_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.is_ai(self.game.current_player)
    }
    fn ai_flags(&self) -> Vec<bool> {
        (0..self.player_count).map(|p| self.is_ai(p)).collect()
    }

    fn start_game(&mut self) {
        let Some(game) = ChineseCheckersGame::new_with_player_count(self.player_count) else {
            return;
        };
        self.game = game;
        self.selected = None;
        self.hover = None;
        self.message = None;
        self.message_timer = 0.0;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
    }

    fn go_to_menu(&mut self) {
        self.selected = None;
        self.ai_hops.clear();
        self.app_state = AppState::StartMenu;
    }

    fn cycle_player_count(&mut self) {
        let idx = PLAYER_COUNTS
            .iter()
            .position(|&c| c == self.player_count)
            .unwrap_or(0);
        self.player_count = PLAYER_COUNTS[(idx + 1) % PLAYER_COUNTS.len()];
        let Some(game) = ChineseCheckersGame::new_with_player_count(self.player_count) else {
            return;
        };
        self.game = game;
    }

    fn destinations(&self) -> Vec<(Cube, bool)> {
        let Some(selected) = self.selected else {
            return Vec::new();
        };
        self.game
            .legal_steps_from(selected)
            .into_iter()
            .map(|s| (s.to, s.jumped.is_some()))
            .collect()
    }

    fn click_hole(&mut self, hole: Cube) {
        // Clicking the jumping piece itself stops the chain.
        if self.game.mid_jump_piece() == Some(hole) {
            self.end_chain();
            return;
        }
        if let Some(selected) = self.selected
            && self
                .game
                .legal_steps_from(selected)
                .iter()
                .any(|s| s.to == hole)
        {
            self.apply_step(selected, hole);
            return;
        }
        self.selected = if self.game.piece_at(hole) == Some(self.game.current_player)
            && !self.game.legal_steps_from(hole).is_empty()
        {
            Some(hole)
        } else if self.game.is_mid_jump() {
            self.game.mid_jump_piece()
        } else {
            None
        };
    }

    fn apply_step(&mut self, from: Cube, to: Cube) {
        let mover = self.game.current_player;
        let Ok(outcome) = self.game.make_step(from, to) else {
            return;
        };
        self.report(outcome, mover);
    }

    fn report(&mut self, outcome: StepOutcome, mover: usize) {
        if outcome.jumped.is_some() {
            self.sounds.play_capture();
        } else {
            self.sounds.play_step();
        }
        self.selected = if outcome.can_jump_again {
            Some(outcome.to)
        } else {
            None
        };
        if outcome.can_jump_again {
            self.message = Some(format!(
                "Player {} — jump again? Click the piece to stop",
                mover + 1
            ));
            self.message_timer = MESSAGE_DURATION;
        }
        self.ai_timer = 0.0;
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
        }
    }

    fn end_chain(&mut self) {
        if self.game.end_turn().is_ok() {
            self.selected = None;
            self.message = None;
            self.ai_timer = 0.0;
            if self.game.is_game_over() {
                self.app_state = AppState::GameOverSummary;
            }
        }
    }

    fn queue_ai_turn(&mut self) {
        let player = self.game.current_player;
        match best_turn(&self.game, player) {
            Some(turn) => {
                self.ai_hops = turn.path.windows(2).map(|w| (w[0], w[1])).collect();
                self.ai_timer = AI_HOP_DELAY;
            }
            None => {
                let _ = self.game.pass_turn();
                self.message = Some(format!("Player {} has no move and passes", player + 1));
                self.message_timer = MESSAGE_DURATION;
                if self.game.is_game_over() {
                    self.app_state = AppState::GameOverSummary;
                }
            }
        }
    }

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
            if self.ai_hops.is_empty() && self.game.is_mid_jump() {
                // The AI's planned turn ended mid-chain: stop here.
                self.end_chain();
            }
        }
    }

    fn undo(&mut self) {
        if self.game.undo() {
            self.selected = None;
            self.message = None;
            self.ai_hops.clear();
            self.ai_timer = 0.0;
            if self.app_state == AppState::GameOverSummary {
                self.app_state = AppState::Playing;
            }
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        match self.app_state {
            AppState::StartMenu => {
                render::draw_menu(ctx, canvas, self.player_count, &self.ai_flags())
            }
            AppState::Playing => {
                let destinations = self.destinations();
                let flags = self.ai_flags();
                let view = render::GameView {
                    selected: self.selected,
                    destinations: &destinations,
                    hover: self.hover,
                    ai_flags: &flags,
                    message: self.message.as_deref(),
                };
                render::draw_game(ctx, canvas, &self.game, &view)
            }
            AppState::GameOverSummary => render::draw_game_over(ctx, canvas, &self.game),
        }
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
        let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut screen, render::window_bg());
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

fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn copy_screenshot(ctx: &Context, destination: &Path) -> GameResult {
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let encoded = ctx.fs.read("/screenshot.png")?;
    std::fs::write(destination, encoded)?;
    println!("Screenshot saved to {}", destination.display());
    Ok(())
}

impl EventHandler for App {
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
                Key::Character(ref s) if s == "c" || s == "C" => self.cycle_player_count(),
                Key::Character(ref s) if s.len() == 1 => {
                    if let Some(digit) = s.chars().next().and_then(|c| c.to_digit(10)) {
                        let player = (digit as usize).saturating_sub(1);
                        if player < self.player_count {
                            self.ai_flags[player] = !self.ai_flags[player];
                        }
                    }
                }
                Key::Named(NamedKey::Enter) => self.start_game(),
                Key::Named(NamedKey::Escape) => ctx.request_quit(),
                Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
                _ => {}
            },
            AppState::Playing => match input.event.logical_key {
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Named(NamedKey::Enter) => {
                    if !self.ai_to_move() {
                        self.end_chain();
                    }
                }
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
        if button == MouseButton::Left
            && self.app_state == AppState::Playing
            && !self.ai_to_move()
            && self.ai_hops.is_empty()
            && !self.game.is_game_over()
            && let Some(hole) = layout::hit_test((x, y))
        {
            self.click_hole(hole);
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

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("chinese_checkers", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Chinese Checkers"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = App::new(&ctx);
    event::run(ctx, event_loop, app)
}
