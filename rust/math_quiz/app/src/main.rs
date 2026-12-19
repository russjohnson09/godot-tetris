//! Math quiz ggez front-end.
//!
//! All rules decisions live in `math_quiz_core`; this file only turns
//! keyboard input into core API calls and asks `render` to draw the
//! resulting state.
//!
//! Interaction: type the answer (digits, optional leading `-`),
//! Backspace to correct, Enter to check. `[` / `]` change level
//! (starts a new round), `N` starts a new round at the same level,
//! Esc/Q quits. On the round-complete screen, Enter plays again.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use math_quiz_core::{MathQuiz, QuizConfig, SubmitOutcome, MAX_LEVEL};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame.
const SCREENSHOT_FRAME: u32 = 3;
/// Seconds feedback ("Correct! +12" / the right answer) stays visible.
const FEEDBACK_DURATION: f32 = 4.0;
/// Maximum characters in the answer buffer (sign + digits).
const MAX_BUFFER_LEN: usize = 7;

struct MathApp {
    quiz: MathQuiz,
    answer_buffer: String,
    feedback: Option<(SubmitOutcome, String)>,
    feedback_timer: f32,
    /// Accumulated seconds, for the blinking text cursor.
    elapsed: f32,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

/// Seed for a fresh round, from the wall clock mixed with the pid so
/// consecutive rounds differ even within the same tick.
fn fresh_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED);
    nanos ^ (u64::from(std::process::id()) << 32)
}

impl MathApp {
    fn new() -> MathApp {
        MathApp {
            quiz: MathQuiz::new(QuizConfig::for_level(1), fresh_seed()),
            answer_buffer: String::new(),
            feedback: None,
            feedback_timer: 0.0,
            elapsed: 0.0,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn new_round(&mut self, level: u8) {
        self.quiz.reset(QuizConfig::for_level(level), fresh_seed());
        self.answer_buffer.clear();
        self.feedback = None;
        self.feedback_timer = 0.0;
    }

    fn type_char(&mut self, c: char) {
        if self.quiz.is_finished() || self.answer_buffer.len() >= MAX_BUFFER_LEN {
            return;
        }
        match c {
            '0'..='9' => self.answer_buffer.push(c),
            '-' if self.answer_buffer.is_empty() => self.answer_buffer.push(c),
            _ => {}
        }
    }

    fn backspace(&mut self) {
        self.answer_buffer.pop();
    }

    fn submit(&mut self) {
        if self.quiz.is_finished() {
            let level = self.quiz.config().level;
            self.new_round(level);
            return;
        }
        let Ok(answer) = self.answer_buffer.parse::<i64>() else {
            return; // empty or a lone "-": nothing to check yet
        };
        let question_text = self
            .quiz
            .current_question()
            .map(|q| q.to_string())
            .unwrap_or_default();
        let outcome = self.quiz.submit(answer);
        self.answer_buffer.clear();
        self.feedback = Some((outcome, question_text));
        self.feedback_timer = FEEDBACK_DURATION;
    }

    fn change_level(&mut self, delta: i16) {
        let level = self.quiz.config().level;
        let next = (level as i16 + delta).clamp(1, MAX_LEVEL as i16) as u8;
        self.new_round(next);
    }

    fn view(&self) -> render::GameView<'_> {
        let cursor_visible = ((self.elapsed * 2.0) as u64).is_multiple_of(2);
        render::GameView {
            answer_buffer: &self.answer_buffer,
            feedback: self
                .feedback
                .as_ref()
                .map(|(outcome, text)| (*outcome, text.as_str())),
            cursor_visible,
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        render::draw_game(ctx, canvas, &self.quiz, &self.view())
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

impl EventHandler for MathApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        self.elapsed += dt;
        if self.feedback_timer > 0.0 {
            self.feedback_timer -= dt;
            if self.feedback_timer <= 0.0 {
                self.feedback = None;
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

    fn key_down_event(
        &mut self,
        ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> GameResult {
        match input.event.logical_key {
            Key::Named(NamedKey::Escape) => ctx.request_quit(),
            Key::Named(NamedKey::Enter) => self.submit(),
            Key::Named(NamedKey::Backspace) => self.backspace(),
            Key::Character(ref c) => {
                let s = c.as_str();
                match s {
                    "q" | "Q" => ctx.request_quit(),
                    "n" | "N" => {
                        let level = self.quiz.config().level;
                        self.new_round(level);
                    }
                    "[" => self.change_level(-1),
                    "]" | "+" | "=" => self.change_level(1),
                    "-" if self.quiz.is_finished() => self.change_level(-1),
                    _ => {
                        for ch in s.chars() {
                            self.type_char(ch);
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let cb = ContextBuilder::new("math_quiz", "godot-tetris")
        .window_setup(ggez::conf::WindowSetup::default().title("Math Quiz"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT)
                .resizable(false),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = MathApp::new();
    event::run(ctx, event_loop, app)
}
