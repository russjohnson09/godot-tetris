//! After Dark Marbles ggez front-end.
//!
//! All simulation logic lives in `marbles_core`; this file draws the
//! pins, falling marbles, and settled pile, and handles keyboard
//! controls for settings.
//!
//! Controls: [1/2/3] pin count (few/many/lots), [4/5/6] pin size,
//! [F] fullscreen toggle, [,]/.] max marbles in flight,
//! [[]/[]] drop delay (arms the spawn timer for the next release),
//! [Space] pause, [R] reset, [Esc/Q] quit (Esc first leaves
//! fullscreen). Command-line args:
//! --pins none|few|many|lots --pin-size xsmall|medium|big
//! --speed slow|medium|fast --delay <seconds>
//! --max-concurrent <n> --fullscreen

use ggez::conf::FullscreenType;
use ggez::event::{self, EventHandler};
use ggez::glam::Vec2;
use ggez::graphics::{
    self, Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text,
};
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use marbles_core::{MarblesSim, PinCount, PinSize, SimConfig, Speed};
use marbles_core::marble::{RADIUS, SHOCKED, SMILEY};
use std::path::{Path, PathBuf};

/// Environment variable that turns a run into a screenshot capture.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
const SCREENSHOT_FRAME: u32 = 3;

const WINDOW_WIDTH: f32 = 1024.0;
const WINDOW_HEIGHT: f32 = 768.0;

/// Colours for marble types 0-7, plus smiley (yellow) and shocked (orange).
fn marble_color(marble_type: usize) -> Color {
    match marble_type {
        0 => Color::from_rgb(255, 80, 80),   // red
        1 => Color::from_rgb(80, 200, 80),   // green
        2 => Color::from_rgb(80, 120, 255),  // blue
        3 => Color::from_rgb(255, 220, 80),  // yellow
        4 => Color::from_rgb(200, 80, 255),  // purple
        5 => Color::from_rgb(80, 220, 220),  // cyan
        6 => Color::from_rgb(255, 140, 40),  // orange
        7 => Color::from_rgb(255, 160, 200), // pink
        SMILEY => Color::from_rgb(255, 230, 100), // smiley yellow
        SHOCKED => Color::from_rgb(255, 120, 40), // shocked orange
        _ => Color::from_rgb(200, 200, 200),
    }
}

/// Parse CLI args into (simulation config, start-in-fullscreen flag).
fn parse_config_from_args() -> (SimConfig, bool) {
    let args: Vec<String> = std::env::args().collect();
    let mut config = SimConfig::default();
    let mut fullscreen = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--fullscreen" => fullscreen = true,
            "--pins" if i + 1 < args.len() => {
                config.pin_count = match args[i + 1].to_lowercase().as_str() {
                    "none" => PinCount::None,
                    "few" => PinCount::Few,
                    "lots" => PinCount::Lots,
                    _ => PinCount::Many,
                };
                i += 1;
            }
            "--pin-size" if i + 1 < args.len() => {
                config.pin_size = match args[i + 1].to_lowercase().as_str() {
                    "xsmall" | "x-small" => PinSize::XSmall,
                    "medium" => PinSize::Medium,
                    _ => PinSize::Big,
                };
                i += 1;
            }
            "--speed" if i + 1 < args.len() => {
                config.speed = match args[i + 1].to_lowercase().as_str() {
                    "slow" => Speed::Slow,
                    "fast" => Speed::Fast,
                    _ => Speed::Medium,
                };
                i += 1;
            }
            "--delay" if i + 1 < args.len() => {
                if let Ok(secs) = args[i + 1].parse::<f32>() {
                    config.drop_delay = secs.max(0.0);
                }
                i += 1;
            }
            "--max-concurrent" if i + 1 < args.len() => {
                if let Ok(n) = args[i + 1].parse::<usize>() {
                    config.max_concurrent = n.max(1);
                }
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    (config, fullscreen)
}

struct MarblesApp {
    sim: MarblesSim,
    /// Current drawable width/height (windowed or fullscreen). Kept in
    /// sync via `resize_event`; the sim is reset to this size.
    width: f32,
    height: f32,
    fullscreen: bool,
    paused: bool,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl MarblesApp {
    fn new(ctx: &Context) -> MarblesApp {
        let (config, fullscreen) = parse_config_from_args();
        let (width, height) = ctx.gfx.drawable_size();
        MarblesApp {
            sim: MarblesSim::new(config, width, height),
            width,
            height,
            fullscreen,
            paused: false,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn reset_with_config(&mut self, config: SimConfig) {
        self.sim.config = config;
        let (w, h) = (self.width, self.height);
        self.sim.reset(w, h);
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        // Black background (like the original)
        let full = Rect::new(0.0, 0.0, self.width, self.height);
        let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), full, Color::BLACK)?;
        canvas.draw(&mesh, DrawParam::default());

        // Draw pins (silver/grey circles)
        for pin in &self.sim.pins {
            draw_circle(
                ctx,
                canvas,
                pin.pos,
                pin.radius,
                Color::from_rgb(180, 180, 190),
            )?;
            // Pin highlight
            let hl = (pin.pos.0 - pin.radius * 0.3, pin.pos.1 - pin.radius * 0.3);
            draw_circle(
                ctx,
                canvas,
                hl,
                pin.radius * 0.35,
                Color::from_rgba(255, 255, 255, 120),
            )?;
        }

        // Draw settled pile
        for settled in &self.sim.pile {
            self.draw_marble(ctx, canvas, settled.pos, settled.marble_type)?;
        }

        // Draw falling marbles
        for marble in &self.sim.falling {
            self.draw_marble(ctx, canvas, marble.pos, marble.display_type())?;
        }

        // HUD (small, bottom corner)
        let hud = format!(
            "Marbles: {}  Falling: {}  Pins: {}  Delay: {:.2}s  Max falling: {}  {}",
            self.sim.pile_count(),
            self.sim.falling_count(),
            self.sim.pin_count(),
            self.sim.config.drop_delay,
            self.sim.config.max_concurrent,
            if self.paused { "[PAUSED]" } else { "" }
        );
        let hud_color = Color::from_rgba(150, 150, 150, 180);
        draw_text(
            canvas,
            &hud,
            (10.0, self.height - 22.0),
            16.0,
            hud_color,
        );
        draw_text(
            canvas,
            "[F] fullscreen  [,]/.] max falling  [[]/[]] delay  [Space] pause  [R] reset",
            (10.0, self.height - 42.0),
            14.0,
            Color::from_rgba(110, 110, 110, 160),
        );

        Ok(())
    }

    fn draw_marble(
        &self,
        ctx: &mut Context,
        canvas: &mut Canvas,
        pos: (f32, f32),
        marble_type: usize,
    ) -> GameResult {
        let color = marble_color(marble_type);
        // Marble body
        draw_circle(ctx, canvas, pos, RADIUS, color)?;
        // Highlight (top-left)
        let hl = (pos.0 - RADIUS * 0.3, pos.1 - RADIUS * 0.35);
        draw_circle(
            ctx,
            canvas,
            hl,
            RADIUS * 0.32,
            Color::from_rgba(255, 255, 255, 140),
        )?;
        // Smiley face for sensitive marble
        if marble_type == SMILEY || marble_type == SHOCKED {
            let eye_y = pos.1 - 2.0;
            let eye_dx = 3.0;
            let eye_color = Color::from_rgb(40, 40, 40);
            draw_circle(ctx, canvas, (pos.0 - eye_dx, eye_y), 1.8, eye_color)?;
            draw_circle(ctx, canvas, (pos.0 + eye_dx, eye_y), 1.8, eye_color)?;
            if marble_type == SHOCKED {
                // Open "O" mouth
                draw_circle(
                    ctx,
                    canvas,
                    (pos.0, pos.1 + 3.5),
                    2.2,
                    eye_color,
                )?;
            } else {
                // Smile arc approximated with small dots
                for i in 0..5 {
                    let t = i as f32 / 4.0; // 0..1
                    let angle = std::f32::consts::PI * (0.15 + 0.7 * t);
                    let mx = pos.0 + 3.5 * angle.cos();
                    let my = pos.1 + 1.5 + 3.0 * angle.sin() * 0.5;
                    draw_circle(ctx, canvas, (mx, my), 1.0, eye_color)?;
                }
            }
        }
        Ok(())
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
        let mut canvas =
            graphics::Canvas::from_screen_image(ctx, &mut screen, Color::BLACK);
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

impl EventHandler for MarblesApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        if !self.paused {
            let dt = ctx.time.delta().as_secs_f32().min(0.05);
            self.sim.update(dt);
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
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn resize_event(&mut self, _ctx: &mut Context, width: f32, height: f32) -> GameResult {
        // Entering/leaving fullscreen (or dragging the window) lands
        // here: re-fit the simulation to the new drawable size.
        if (width - self.width).abs() > 0.5 || (height - self.height).abs() > 0.5 {
            self.width = width;
            self.height = height;
            let config = self.sim.config.clone();
            self.reset_with_config(config);
        }
        Ok(())
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match input.event.logical_key {
            // Esc leaves fullscreen first, then quits.
            Key::Named(NamedKey::Escape) => {
                if self.fullscreen {
                    self.fullscreen = false;
                    ctx.gfx.set_fullscreen(FullscreenType::Windowed)?;
                } else {
                    ctx.request_quit();
                }
            }
            Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
            Key::Character(ref s) if s == "f" || s == "F" => {
                self.fullscreen = !self.fullscreen;
                let kind = if self.fullscreen {
                    FullscreenType::Desktop
                } else {
                    FullscreenType::Windowed
                };
                ctx.gfx.set_fullscreen(kind)?;
            }
            Key::Character(ref s) if s == " " => {
                self.paused = !self.paused;
            }
            Key::Character(ref s) if s == "r" || s == "R" => {
                let config = self.sim.config.clone();
                self.reset_with_config(config);
            }
            // Drop delay: [/] halves/doubles (applies from next release).
            Key::Character(ref s) if s == "[" => {
                self.sim.config.drop_delay =
                    (self.sim.config.drop_delay * 0.5).clamp(0.02, 10.0);
            }
            Key::Character(ref s) if s == "]" => {
                self.sim.config.drop_delay =
                    (self.sim.config.drop_delay * 2.0).clamp(0.02, 10.0);
            }
            // Max concurrent marbles: ,/. -- (live, no reset needed).
            Key::Character(ref s) if s == "," => {
                let n = self.sim.config.max_concurrent;
                self.sim.config.max_concurrent = n.saturating_sub(1).max(1);
            }
            Key::Character(ref s) if s == "." => {
                let n = self.sim.config.max_concurrent;
                self.sim.config.max_concurrent = (n + 1).min(50);
            }
            // Pin count: 1=few, 2=many, 3=lots
            Key::Character(ref s) if s == "1" => {
                let mut c = self.sim.config.clone();
                c.pin_count = PinCount::Few;
                self.reset_with_config(c);
            }
            Key::Character(ref s) if s == "2" => {
                let mut c = self.sim.config.clone();
                c.pin_count = PinCount::Many;
                self.reset_with_config(c);
            }
            Key::Character(ref s) if s == "3" => {
                let mut c = self.sim.config.clone();
                c.pin_count = PinCount::Lots;
                self.reset_with_config(c);
            }
            // Pin size: 4=xsmall, 5=medium, 6=big
            Key::Character(ref s) if s == "4" => {
                let mut c = self.sim.config.clone();
                c.pin_size = PinSize::XSmall;
                self.reset_with_config(c);
            }
            Key::Character(ref s) if s == "5" => {
                let mut c = self.sim.config.clone();
                c.pin_size = PinSize::Medium;
                self.reset_with_config(c);
            }
            Key::Character(ref s) if s == "6" => {
                let mut c = self.sim.config.clone();
                c.pin_size = PinSize::Big;
                self.reset_with_config(c);
            }
            _ => {}
        }
        Ok(())
    }
}

fn draw_circle(
    ctx: &mut Context,
    canvas: &mut Canvas,
    pos: (f32, f32),
    radius: f32,
    color: Color,
) -> GameResult {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::fill(),
        Vec2::new(pos.0, pos.1),
        radius,
        0.1,
        color,
    )?;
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

pub fn main() -> GameResult {
    let start_fullscreen = std::env::args().any(|a| a == "--fullscreen");
    let mut window_mode = ggez::conf::WindowMode::default()
        .dimensions(WINDOW_WIDTH, WINDOW_HEIGHT)
        .resizable(true);
    if start_fullscreen {
        window_mode = window_mode.fullscreen_type(FullscreenType::Desktop);
    }
    let cb = ContextBuilder::new("marbles", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Marbles"))
        .window_mode(window_mode);
    let (ctx, event_loop) = cb.build()?;
    let app = MarblesApp::new(&ctx);
    event::run(ctx, event_loop, app)
}
