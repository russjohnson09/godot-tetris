//! Spider Solitaire ggez front-end.
//! All rules decisions live in `spider_solitaire_core`; this file only
//! turns mouse and key input into core API calls and asks `render` to
//! draw the resulting state.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use spider_solitaire_core::{SpiderConfig, SpiderGame, SpiderMove};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use layout::Zone;

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
const SCREENSHOT_FRAME: u32 = 3;

/// Result of clicking a card column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClickOutcome {
    Moved,
    Selected,
    Deselected,
    Ignored,
}

struct SpiderApp {
    game: SpiderGame,
    /// Column index of the card/run currently selected by the player.
    selected: Option<usize>,
    /// Start index within `selected` of the card/run being moved.
    selected_start: usize,
    /// Number of cards selected (length of the run under the cursor).
    selected_len: usize,
    hover: Option<Zone>,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

/// First click selects a face-up card/run; second click moves it if
/// legal. Clicking the same card again cancels selection.
fn handle_column_click(app: &mut SpiderApp, col: usize) -> ClickOutcome {
    let game = &mut app.game;
    if game.tableau[col].is_empty() {
        return ClickOutcome::Ignored;
    }
    // Find the face-up suffix start for this column.
    let top_idx = game.tableau[col].len() - 1;
    let mut start = top_idx;
    while start > 0 && game.tableau[col][start - 1].face_up {
        start -= 1;
    }
    // Only allow selecting at the boundary between face-down and face-up.
    if !game.tableau[col][start].face_up {
        return ClickOutcome::Ignored;
    }
    let clicked = start;

    match app.selected {
        Some(prev_col) if prev_col == col => {
            // Clicking the same column toggles selection only if it was
            // selected with the same start index.
            if app.selected_start == clicked {
                app.selected = None;
                return ClickOutcome::Deselected;
            }
            app.selected = Some(col);
            app.selected_start = clicked;
            ClickOutcome::Selected
        }
        Some(prev_col) => {
            // Attempt to move the selected run onto `col`.
            let mv = SpiderMove::MoveRun {
                src: prev_col,
                start: app.selected_start,
                dest: col,
            };
            if game.apply_move(mv) {
                app.selected = None;
                return ClickOutcome::Moved;
            }
            // Fall back to selecting the clicked column.
            app.selected = Some(col);
            app.selected_start = clicked;
            ClickOutcome::Selected
        }
        None => {
            app.selected = Some(col);
            app.selected_start = clicked;
            ClickOutcome::Selected
        }
    }
}

/// Seed for a fresh deal, from the wall clock mixed with the pid so
/// consecutive games differ even within the same nanosecond tick.
fn fresh_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED);
    nanos ^ (u64::from(std::process::id()) << 32)
}

impl SpiderApp {
    fn new() -> SpiderApp {
        SpiderApp {
            game: SpiderGame::new_game(SpiderConfig::default(), fresh_seed()),
            selected: None,
            selected_start: 0,
            selected_len: 0,
            hover: None,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn new_game(&mut self) {
        self.game = SpiderGame::new_game(SpiderConfig::default(), fresh_seed());
        self.selected = None;
        self.selected_start = 0;
        self.selected_len = 0;
        self.hover = None;
    }

    fn deal_stock(&mut self) {
        if self.game.deal_stock() {
            self.selected = None;
        }
    }

    fn undo(&mut self) {
        if self.game.undo() {
            self.selected = None;
        }
    }

    fn click_zone(&mut self, zone: Zone) {
        match zone {
            Zone::Stock => self.deal_stock(),
            Zone::Waste => {
                // For now, do nothing; could add selection logic later.
                self.selected = None;
            }
            Zone::Tableau { col } => {
                let outcome = handle_column_click(self, col);
                // Selection handling is already inside handle_column_click.
                let _ = outcome;
            }
        }
    }

    fn view(&self) -> render::GameView {
        render::GameView {
            selected: self.selected,
            selected_start: self.selected_start,
            hover: self.hover,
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

fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|value| !value.is_empty())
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

impl EventHandler for SpiderApp {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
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
        match input.event.logical_key {
            Key::Named(NamedKey::Escape) => ctx.request_quit(),
            Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
            Key::Character(ref s) if s == " " || s == "d" || s == "D" => self.deal_stock(),
            Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
            Key::Character(ref s) if s == "n" || s == "N" || s == "r" || s == "R" => {
                self.new_game()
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
        if button == MouseButton::Left
            && let Some(zone) = layout::hit_test(&self.game, (x, y))
        {
            self.click_zone(zone);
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
        self.hover = layout::hit_test(&self.game, (x, y));
        Ok(())
    }
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("spider_solitaire", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Spider Solitaire"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = SpiderApp::new();
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use spider_solitaire_core::Suit;

    fn card(suit: Suit, rank: u8, face_up: bool) -> spider_solitaire_core::Card {
        spider_solitaire_core::Card::new(suit, rank, face_up)
    }

    fn empty_game() -> SpiderGame {
        SpiderGame::empty(SpiderConfig::default())
    }

    #[test]
    fn moving_single_card_onto_empty_column_works() {
        let mut game = empty_game();
        game.tableau[0] = vec![card(Suit::Hearts, 7, true)];
        assert!(game.apply_move(SpiderMove::MoveRun {
            src: 0,
            start: 0,
            dest: 1
        }));
        assert_eq!(game.tableau[1].len(), 1);
        assert_eq!(game.tableau[0].len(), 0);
    }

    #[test]
    fn cannot_move_onto_wrong_rank() {
        let mut game = empty_game();
        game.tableau[0] = vec![card(Suit::Hearts, 7, true)];
        game.tableau[1] = vec![card(Suit::Spades, 5, true)];
        assert!(!game.apply_move(SpiderMove::MoveRun {
            src: 0,
            start: 0,
            dest: 1
        }));
        assert_eq!(game.tableau[0].len(), 1);
    }
}
