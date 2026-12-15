//! Tower of Hanoi ggez front-end.
//!
//! All rules decisions live in `tower_of_hanoi_core`; this file only
//! turns mouse and key input into core API calls and asks `render` to
//! draw the resulting state.
//!
//! Interaction: click a peg to select it, then click a destination peg
//! to move the top disk. Keys: U undo, N new game, +/- change disk
//! count, Esc/Q quit.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::path::{Path, PathBuf};
use tower_of_hanoi_core::{HanoiGame, MoveError};

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame.
const SCREENSHOT_FRAME: u32 = 3;
/// Seconds a transient message stays on screen.
const MESSAGE_DURATION: f32 = 2.5;
/// Default number of disks.
const DEFAULT_DISKS: u8 = 4;
/// Minimum and maximum disk counts.
const MIN_DISKS: u8 = 1;
const MAX_DISKS: u8 = 8;

struct HanoiApp {
    game: HanoiGame,
    hover_peg: Option<usize>,
    message: Option<String>,
    message_timer: f32,
    num_disks: u8,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl HanoiApp {
    fn new() -> HanoiApp {
        HanoiApp {
            game: HanoiGame::new(DEFAULT_DISKS),
            hover_peg: None,
            message: None,
            message_timer: 0.0,
            num_disks: DEFAULT_DISKS,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn new_game(&mut self, disks: u8) {
        self.num_disks = disks;
        self.game = HanoiGame::new(disks);
        self.hover_peg = None;
        self.message = None;
        self.message_timer = 0.0;
    }

    fn set_message(&mut self, msg: &str) {
        self.message = Some(msg.to_string());
        self.message_timer = MESSAGE_DURATION;
    }

    fn click_peg(&mut self, peg: usize) {
        if self.game.is_solved() {
            return;
        }
        match self.game.select_peg(peg) {
            None => {}
            Some(Ok(())) => {
                // Move succeeded; clear any message
                self.message = None;
            }
            Some(Err(MoveError::LargerOnSmaller)) => {
                self.set_message("Cannot place a larger disk on a smaller disk!");
            }
            Some(Err(MoveError::EmptySource)) => {
                self.set_message("That peg is empty.");
            }
            Some(Err(e)) => {
                self.set_message(&format!("Invalid move: {e}"));
            }
        }
    }

    fn view(&self) -> render::GameView<'_> {
        render::GameView {
            hover_peg: self.hover_peg,
            message: self.message.as_deref(),
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        render::draw_game(ctx, canvas, &self.game, &self.view())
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

impl EventHandler for HanoiApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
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

    fn mouse_motion_event(
        &mut self,
        _ctx: &mut Context,
        x: f32,
        y: f32,
        _dx: f32,
        _dy: f32,
    ) -> GameResult {
        self.hover_peg = layout::peg_at(x, y);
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
            if let Some(peg) = layout::peg_at(x, y) {
                self.click_peg(peg);
            }
        }
        Ok(())
    }

    fn key_down_event(
        &mut self,
        ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> GameResult {
        match input.event.logical_key {
            Key::Named(NamedKey::Escape) => ctx.request_quit(),
            Key::Character(ref c) if c.as_str() == "q" || c.as_str() == "Q" => {
                ctx.request_quit()
            }
            Key::Character(ref c) if c.as_str() == "u" || c.as_str() == "U" => {
                if self.game.undo() {
                    self.set_message("Undone.");
                }
            }
            Key::Character(ref c) if c.as_str() == "n" || c.as_str() == "N" => {
                self.new_game(self.num_disks);
            }
            Key::Character(ref c) if c.as_str() == "+" || c.as_str() == "=" => {
                if self.num_disks < MAX_DISKS {
                    self.new_game(self.num_disks + 1);
                }
            }
            Key::Character(ref c) if c.as_str() == "-" => {
                if self.num_disks > MIN_DISKS {
                    self.new_game(self.num_disks - 1);
                }
            }
            Key::Character(ref c) if c.as_str() == "1" => {
                self.click_peg(0);
            }
            Key::Character(ref c) if c.as_str() == "2" => {
                self.click_peg(1);
            }
            Key::Character(ref c) if c.as_str() == "3" => {
                self.click_peg(2);
            }
            _ => {}
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let cb = ContextBuilder::new("tower_of_hanoi", "godot-tetris")
        .window_setup(ggez::conf::WindowSetup::default().title("Tower of Hanoi"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT)
                .resizable(false),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = HanoiApp::new();
    event::run(ctx, event_loop, app)
}
