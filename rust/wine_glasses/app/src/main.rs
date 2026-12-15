//! Wine glasses puzzle ggez front-end.
//!
//! All rules decisions live in `wine_glasses_core`; this file only
//! turns mouse and key input into core API calls and asks `render` to
//! draw the resulting state.
//!
//! Interaction: click glasses to select them; the third selected
//! glass triggers an immediate flip of all three. Keys: 1-4 select
//! glasses, U undo, H hint, N new game, Esc/Q quit.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::path::{Path, PathBuf};
use wine_glasses_core::{FlippedEvent, WineGlassGame};

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame.
const SCREENSHOT_FRAME: u32 = 3;
/// Seconds a transient message stays on screen.
const MESSAGE_DURATION: f32 = 2.5;

struct WineApp {
    game: WineGlassGame,
    hover_glass: Option<usize>,
    message: Option<String>,
    message_timer: f32,
    show_hint: bool,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl WineApp {
    fn new() -> WineApp {
        WineApp {
            game: WineGlassGame::new(),
            hover_glass: None,
            message: None,
            message_timer: 0.0,
            show_hint: false,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn new_game(&mut self) {
        self.game = WineGlassGame::new();
        self.hover_glass = None;
        self.message = None;
        self.message_timer = 0.0;
        self.show_hint = false;
    }

    fn set_message(&mut self, msg: &str) {
        self.message = Some(msg.to_string());
        self.message_timer = MESSAGE_DURATION;
    }

    fn click_glass(&mut self, index: usize) {
        match self.game.toggle(index) {
            FlippedEvent::Flipped(indices) => {
                let names: Vec<String> = indices.iter().map(|i| (i + 1).to_string()).collect();
                self.set_message(&format!("Flipped glasses {}.", names.join(", ")));
            }
            FlippedEvent::Selected | FlippedEvent::Ignored => {}
        }
    }

    fn view(&self) -> render::GameView<'_> {
        render::GameView {
            hover_glass: self.hover_glass,
            message: self.message.as_deref(),
            show_hint: self.show_hint && !self.game.is_solved(),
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

impl EventHandler for WineApp {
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
        self.hover_glass = layout::glass_at(x, y);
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
            if let Some(i) = layout::glass_at(x, y) {
                self.click_glass(i);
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
            Key::Character(ref c) if c.as_str() == "h" || c.as_str() == "H" => {
                self.show_hint = !self.show_hint;
            }
            Key::Character(ref c) if c.as_str() == "n" || c.as_str() == "N" => {
                self.new_game();
            }
            Key::Character(ref c) if ("1".."5").contains(&c.as_str()) => {
                let index = c.as_str().parse::<usize>().unwrap() - 1;
                self.click_glass(index);
            }
            _ => {}
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let cb = ContextBuilder::new("wine_glasses", "godot-tetris")
        .window_setup(ggez::conf::WindowSetup::default().title("The Wine Glasses"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT)
                .resizable(false),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = WineApp::new();
    event::run(ctx, event_loop, app)
}
