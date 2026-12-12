//! TriPeaks solitaire ggez front-end.
//!
//! All rules decisions live in `tripeaks_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state.
//!
//! Interaction: click an available tableau card whose rank is one
//! higher or lower than the waste top to move it onto the waste, and
//! click the stock to turn a card to the waste (or redeal the waste
//! when allowed). Keys: Space/D draw, U undo, N new game, Esc/Q quit.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tripeaks_core::{Location, TriPeaksConfig, TriPeaksGame};

use layout::Zone;

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games (see
/// `build-scripts/capture-ggez-screenshots.sh`).
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// text are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;

/// Result of clicking a tableau card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClickOutcome {
    Moved,
    Ignored,
}

/// Applies a click on `loc` to `game`: an available card one rank
/// from the waste top moves onto the waste; anything else (a covered
/// peak card, a card of the wrong rank, an empty slot) is ignored.
fn handle_card_click(game: &mut TriPeaksGame, loc: Location) -> ClickOutcome {
    if game.move_to_waste(loc) {
        ClickOutcome::Moved
    } else {
        ClickOutcome::Ignored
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

struct TriPeaksApp {
    game: TriPeaksGame,
    hover: Option<Zone>,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    /// Off-screen image rendered in the previous frame whose PNG is
    /// read back on the next draw (see `capture_screenshot`).
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl TriPeaksApp {
    fn new() -> TriPeaksApp {
        TriPeaksApp {
            game: TriPeaksGame::new_game(TriPeaksConfig::default(), fresh_seed()),
            hover: None,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn new_game(&mut self) {
        self.game = TriPeaksGame::new_game(TriPeaksConfig::default(), fresh_seed());
        self.hover = None;
    }

    fn draw_stock(&mut self) {
        self.game.draw_from_stock();
    }

    fn undo(&mut self) {
        self.game.undo();
    }

    fn click_zone(&mut self, zone: Zone) {
        match zone {
            Zone::Stock => self.draw_stock(),
            // The waste top is the card other cards are played onto;
            // clicking it does nothing.
            Zone::Waste => {}
            Zone::Peak(index) => {
                handle_card_click(&mut self.game, Location::Peak(index));
            }
            Zone::Base(index) => {
                handle_card_click(&mut self.game, Location::Base(index));
            }
        }
    }

    fn view(&self) -> render::GameView {
        render::GameView { hover: self.hover }
    }

    /// Draws the current game onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot).
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        render::draw_game(ctx, canvas, &self.game, &self.view())
    }

    /// Renders one frame into an off-screen RGBA image and stashes
    /// it for [`Self::finish_screenshot`] on the next draw. The
    /// read-back must wait a frame: ggez records every canvas of a
    /// frame into one command encoder and submits it as the frame
    /// ends, so reading the image in the same frame would copy out
    /// the still-empty texture. Rendering off-screen (rather than
    /// reading back the window) keeps the capture identical on
    /// windowed and headless (Xvfb) runs.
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

    /// Encodes the previous frame's off-screen image as PNG, copies
    /// it to the requested destination, and quits.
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

impl EventHandler for TriPeaksApp {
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
            Key::Character(ref s) if s == " " || s == "d" || s == "D" => self.draw_stock(),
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
    let cb = ContextBuilder::new("tripeaks", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("TriPeaks"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = TriPeaksApp::new();
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripeaks_core::{Card, Suit};

    fn card(suit: Suit, rank: u8) -> Card {
        Card::new(suit, rank)
    }

    fn empty_game() -> TriPeaksGame {
        TriPeaksGame::empty(TriPeaksConfig::default())
    }

    #[test]
    fn playable_base_card_moves_to_waste() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        game.base[3] = Some(card(Suit::Hearts, 8));
        assert_eq!(
            handle_card_click(&mut game, Location::Base(3)),
            ClickOutcome::Moved
        );
        assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 8)));
        assert_eq!(game.base[3], None);
    }

    #[test]
    fn non_adjacent_base_card_is_ignored() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        game.base[0] = Some(card(Suit::Clubs, 3));
        assert_eq!(
            handle_card_click(&mut game, Location::Base(0)),
            ClickOutcome::Ignored
        );
        assert_eq!(game.base[0], Some(card(Suit::Clubs, 3)));
    }

    #[test]
    fn exposed_peak_top_moves_to_waste() {
        // With an otherwise empty board the peak top is uncovered
        // (its middle cards are absent), so it is available.
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        game.peaks[0] = Some(card(Suit::Diamonds, 6));
        assert_eq!(
            handle_card_click(&mut game, Location::Peak(0)),
            ClickOutcome::Moved
        );
        assert_eq!(game.peaks[0], None);
    }

    #[test]
    fn covered_peak_card_is_ignored_even_when_adjacent() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        game.peaks[0] = Some(card(Suit::Diamonds, 6)); // one rank from 7...
        game.peaks[1] = Some(card(Suit::Clubs, 2)); // ...but covered by this middle card
        assert_eq!(
            handle_card_click(&mut game, Location::Peak(0)),
            ClickOutcome::Ignored
        );
        assert_eq!(game.peaks[0], Some(card(Suit::Diamonds, 6)));
    }

    #[test]
    fn king_on_ace_wraps_around() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 1)];
        game.base[9] = Some(card(Suit::Clubs, 13));
        assert_eq!(
            handle_card_click(&mut game, Location::Base(9)),
            ClickOutcome::Moved
        );
        assert_eq!(game.waste_top(), Some(card(Suit::Clubs, 13)));
    }

    #[test]
    fn empty_slot_click_is_ignored() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        assert_eq!(
            handle_card_click(&mut game, Location::Base(5)),
            ClickOutcome::Ignored
        );
        assert_eq!(game.remaining(), 0);
    }
}
