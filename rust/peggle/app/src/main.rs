//! Peggle ggez front-end.
//!
//! All rules decisions live in `peggle_core`; this file only turns
//! mouse and key input into core API calls and draws the result.
//!
//! Interaction: move the mouse to aim the launcher, click to shoot
//! a ball. The ball bounces off pegs; clear all orange pegs to
//! advance. Keys: R restart level, N next level (after win), Esc/Q quit.

use ggez::event::{self, EventHandler};
use ggez::glam::Vec2;
use ggez::graphics::{
    self, Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect, Text,
};
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use peggle_core::{GameState, PegColor, PeggleGame};
use std::path::{Path, PathBuf};

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame.
const SCREENSHOT_FRAME: u32 = 3;

const WINDOW_WIDTH: f32 = 800.0;
const WINDOW_HEIGHT: f32 = 600.0;

fn window_bg() -> Color {
    Color::from_rgb(30, 30, 50)
}

fn peg_color(color: PegColor, hit: bool) -> Color {
    if hit {
        // Dimmed/grey for hit pegs
        return Color::from_rgba(100, 100, 100, 100);
    }
    match color {
        PegColor::Blue => Color::from_rgb(60, 120, 255),
        PegColor::Orange => Color::from_rgb(255, 140, 30),
        PegColor::Green => Color::from_rgb(60, 220, 100),
        PegColor::Purple => Color::from_rgb(180, 80, 255),
    }
}

struct PeggleApp {
    game: PeggleGame,
    mouse_pos: (f32, f32),
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl PeggleApp {
    fn new() -> PeggleApp {
        PeggleApp {
            game: PeggleGame::new(),
            mouse_pos: (WINDOW_WIDTH / 2.0, WINDOW_HEIGHT / 2.0),
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn update_aim(&mut self) {
        if self.game.state == GameState::Aiming {
            let (lx, ly) = self.game.launcher_pos;
            let dx = self.mouse_pos.0 - lx;
            let dy = self.mouse_pos.1 - ly;
            if dy > 0.0 || (dx.abs() > 10.0 && dy > -50.0) {
                let angle = dy.atan2(dx);
                self.game.set_aim_angle(angle);
            }
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        self.draw_background(ctx, canvas)?;
        self.draw_pegs(ctx, canvas)?;
        self.draw_launcher(ctx, canvas)?;
        self.draw_ball(ctx, canvas)?;
        self.draw_hud(canvas);
        if self.game.state == GameState::LevelWon || self.game.state == GameState::LevelLost {
            self.draw_game_over(ctx, canvas)?;
        }
        Ok(())
    }

    fn draw_background(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let full = Rect::new(0.0, 0.0, WINDOW_WIDTH, WINDOW_HEIGHT);
        let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), full, window_bg())?;
        canvas.draw(&mesh, DrawParam::default());
        Ok(())
    }

    fn draw_pegs(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        for peg in &self.game.level.pegs {
            if !peg.hit {
                let color = peg_color(peg.color, false);
                draw_circle(ctx, canvas, peg.pos, peg.radius, color)?;
                // Highlight
                let highlight = (peg.pos.0 - peg.radius * 0.3, peg.pos.1 - peg.radius * 0.3);
                let hl_color = Color::from_rgba(255, 255, 255, 100);
                draw_circle(ctx, canvas, highlight, peg.radius * 0.35, hl_color)?;
            }
        }
        Ok(())
    }

    fn draw_launcher(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let (lx, ly) = self.game.launcher_pos;

        // Launcher base
        draw_circle(ctx, canvas, (lx, ly), 20.0, Color::from_rgb(150, 150, 150))?;

        // Aim line
        if self.game.state == GameState::Aiming {
            let angle = self.game.aim_angle;
            let len = 60.0;
            let end = (lx + len * angle.cos(), ly + len * angle.sin());
            // Draw aim arrow as small circles along the line
            for i in 1..=4 {
                let t = i as f32 / 4.0;
                let x = lx + (end.0 - lx) * t;
                let y = ly + (end.1 - ly) * t;
                let alpha = (255.0 * (1.0 - t * 0.5)) as u8;
                draw_circle(
                    ctx,
                    canvas,
                    (x, y),
                    4.0,
                    Color::from_rgba(255, 255, 255, alpha),
                )?;
            }
        }

        // Ball at launcher when aiming
        if self.game.state == GameState::Aiming && self.game.balls_remaining > 0 {
            draw_circle(
                ctx,
                canvas,
                (lx, ly),
                self.game.ball.radius,
                Color::from_rgb(255, 255, 255),
            )?;
        }

        Ok(())
    }

    fn draw_ball(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        if self.game.state == GameState::BallFlying {
            let pos = self.game.ball.pos;
            draw_circle(
                ctx,
                canvas,
                pos,
                self.game.ball.radius,
                Color::from_rgb(255, 255, 255),
            )?;
            // Trail effect - draw fading circles at recent positions would require history
        }
        Ok(())
    }

    fn draw_hud(&self, canvas: &mut Canvas) {
        let orange_left = self.game.orange_remaining();
        let orange_total = self.game.total_orange();
        let status = format!(
            "Level {}   Score: {}   Balls: {}   Orange: {}/{}",
            self.game.level_number,
            self.game.score,
            self.game.balls_remaining,
            orange_left,
            orange_total
        );
        draw_text(canvas, &status, (16.0, 12.0), 22.0, Color::WHITE);

        // Controls hint at bottom
        let hint = "Move mouse to aim, click to shoot. [R] restart  [N] next level  [Esc] quit";
        draw_text(
            canvas,
            hint,
            (16.0, WINDOW_HEIGHT - 24.0),
            16.0,
            Color::from_rgb(180, 180, 180),
        );
    }

    fn draw_game_over(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let full = Rect::new(0.0, 0.0, WINDOW_WIDTH, WINDOW_HEIGHT);
        fill_rect(ctx, canvas, full, Color::from_rgba(0, 0, 0, 140))?;

        let panel = Rect::new(WINDOW_WIDTH / 2.0 - 200.0, 220.0, 400.0, 160.0);
        fill_rect(ctx, canvas, panel, Color::from_rgba(40, 40, 40, 240))?;
        stroke_rect(ctx, canvas, panel, 3.0, Color::from_rgb(255, 200, 40))?;

        let (headline, subline) = match self.game.state {
            GameState::LevelWon => (
                "Level Cleared!",
                format!(
                    "Score: {}   [N] Next Level",
                    self.game.score
                ),
            ),
            GameState::LevelLost => (
                "Out of Balls!",
                format!(
                    "Orange pegs left: {}   [R] Try Again",
                    self.game.orange_remaining()
                ),
            ),
            _ => unreachable!(),
        };

        draw_centered_text(
            ctx,
            canvas,
            (WINDOW_WIDTH / 2.0, 280.0),
            headline,
            36.0,
            Color::WHITE,
        );
        draw_centered_text(
            ctx,
            canvas,
            (WINDOW_WIDTH / 2.0, 330.0),
            &subline,
            22.0,
            Color::from_rgb(240, 220, 180),
        );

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
        let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut screen, window_bg());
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

impl EventHandler for PeggleApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32().min(0.033);
        self.update_aim();
        self.game.update(dt);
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
        let mut canvas = graphics::Canvas::from_frame(ctx, window_bg());
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match input.event.logical_key {
            Key::Named(NamedKey::Escape) => ctx.request_quit(),
            Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
            Key::Character(ref s) if s == "r" || s == "R" => {
                self.game.restart_level();
            }
            Key::Character(ref s) if s == "n" || s == "N" => {
                if self.game.state == GameState::LevelWon {
                    let score = self.game.score;
                    self.game.next_level();
                    self.game.score = score;
                }
            }
            Key::Character(ref s) if s == " " => {
                if self.game.state == GameState::Aiming {
                    self.game.shoot();
                }
            }
            _ => {}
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
        self.mouse_pos = (x, y);
        self.update_aim();
        if button == MouseButton::Left && self.game.state == GameState::Aiming {
            self.game.shoot();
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
        self.mouse_pos = (x, y);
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

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("peggle", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Peggle"))
        .window_mode(
            ggez::conf::WindowMode::default().dimensions(WINDOW_WIDTH, WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = PeggleApp::new();
    event::run(ctx, event_loop, app)
}
