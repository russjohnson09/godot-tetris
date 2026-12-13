//! Pyramid solitaire ggez front-end.
//!
//! All rules decisions live in `pyramid_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state.
//!
//! Interaction: click an exposed King to remove it, click two
//! exposed cards whose ranks sum to 13 to remove the pair (the first
//! click selects, the second removes; clicking the selected card
//! again cancels), and click the stock to turn a card to the waste
//! (or redeal the waste when allowed). Keys: Space/D draw, U undo,
//! N new game, Esc/Q quit.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use pyramid_core::{Location, PyramidConfig, PyramidGame};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use layout::Zone;

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games (see
/// `build-scripts/capture-ggez-screenshots.sh`).
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// text are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;

/// Result of clicking a card location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClickOutcome {
    RemovedKing,
    RemovedPair,
    Selected,
    Deselected,
    Ignored,
}

/// Applies a click on `loc` to `game`/`selected`: an available card
/// that is not exposed is ignored (selection kept); an available
/// King is removed alone; clicking the selected card again cancels
/// it; a second card that pairs with the selection (ranks summing
/// to 13) removes both; any other available card becomes the new
/// selection.
fn handle_card_click(
    game: &mut PyramidGame,
    selected: &mut Option<Location>,
    loc: Location,
) -> ClickOutcome {
    if !game.is_available(loc) {
        return ClickOutcome::Ignored;
    }
    if game.can_remove_king(loc) {
        game.remove_king(loc);
        *selected = None;
        return ClickOutcome::RemovedKing;
    }
    match *selected {
        Some(prev) if prev == loc => deselect(selected),
        Some(prev) if game.can_remove_pair(prev, loc) => remove_pair(game, selected, prev, loc),
        _ => select(selected, loc),
    }
}

fn deselect(selected: &mut Option<Location>) -> ClickOutcome {
    *selected = None;
    ClickOutcome::Deselected
}

fn select(selected: &mut Option<Location>, loc: Location) -> ClickOutcome {
    *selected = Some(loc);
    ClickOutcome::Selected
}

fn remove_pair(
    game: &mut PyramidGame,
    selected: &mut Option<Location>,
    a: Location,
    b: Location,
) -> ClickOutcome {
    game.remove_pair(a, b);
    *selected = None;
    ClickOutcome::RemovedPair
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

struct PyramidApp {
    game: PyramidGame,
    selected: Option<Location>,
    hover: Option<Zone>,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    /// Off-screen image rendered in the previous frame whose PNG is
    /// read back on the next draw (see `capture_screenshot`).
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl PyramidApp {
    fn new() -> PyramidApp {
        PyramidApp {
            game: PyramidGame::new_game(PyramidConfig::default(), fresh_seed()),
            selected: None,
            hover: None,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        }
    }

    fn new_game(&mut self) {
        self.game = PyramidGame::new_game(PyramidConfig::default(), fresh_seed());
        self.selected = None;
        self.hover = None;
    }

    fn draw_stock(&mut self) {
        // Drawing changes the waste top, so a selected waste card
        // would silently point at the newly drawn card: clear it.
        if self.game.draw_from_stock() {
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
            Zone::Stock => self.draw_stock(),
            Zone::Waste => {
                handle_card_click(&mut self.game, &mut self.selected, Location::Waste);
            }
            Zone::Pyramid { row, col } => {
                handle_card_click(
                    &mut self.game,
                    &mut self.selected,
                    Location::Pyramid { row, col },
                );
            }
        }
    }

    fn view(&self) -> render::GameView {
        render::GameView {
            selected: self.selected,
            hover: self.hover,
        }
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

impl EventHandler for PyramidApp {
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
    let cb = ContextBuilder::new("pyramid", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Pyramid"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = PyramidApp::new();
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyramid_core::{Card, Suit};

    fn card(suit: Suit, rank: u8) -> Card {
        Card::new(suit, rank)
    }

    fn empty_game() -> PyramidGame {
        PyramidGame::empty(PyramidConfig::default())
    }

    fn bottom(row: usize, col: usize) -> Location {
        Location::Pyramid { row, col }
    }

    #[test]
    fn king_is_removed_alone() {
        let mut game = empty_game();
        game.pyramid[6][2] = Some(card(Suit::Spades, 13));
        let mut selected = None;
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(6, 2)),
            ClickOutcome::RemovedKing
        );
        assert_eq!(game.pyramid_count(), 0);
        assert_eq!(selected, None);
    }

    #[test]
    fn pair_summing_to_thirteen_is_removed() {
        let mut game = empty_game();
        game.pyramid[6][0] = Some(card(Suit::Hearts, 5));
        game.pyramid[6][1] = Some(card(Suit::Clubs, 8));
        let mut selected = None;
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(6, 0)),
            ClickOutcome::Selected
        );
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(6, 1)),
            ClickOutcome::RemovedPair
        );
        assert_eq!(game.pyramid_count(), 0);
    }

    #[test]
    fn pyramid_card_pairs_with_waste_top() {
        let mut game = empty_game();
        game.pyramid[6][3] = Some(card(Suit::Diamonds, 4));
        game.waste.push(card(Suit::Spades, 9));
        let mut selected = Some(Location::Waste);
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(6, 3)),
            ClickOutcome::RemovedPair
        );
        assert!(game.waste.is_empty());
        assert_eq!(game.pyramid_count(), 0);
    }

    #[test]
    fn non_pairing_card_reselects() {
        let mut game = empty_game();
        game.pyramid[6][0] = Some(card(Suit::Hearts, 5));
        game.pyramid[6][1] = Some(card(Suit::Clubs, 6)); // 5 + 6 != 13
        let mut selected = None;
        handle_card_click(&mut game, &mut selected, bottom(6, 0));
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(6, 1)),
            ClickOutcome::Selected
        );
        assert_eq!(selected, Some(bottom(6, 1)));
        assert_eq!(game.pyramid_count(), 2);
    }

    #[test]
    fn clicking_selected_card_deselects() {
        let mut game = empty_game();
        game.pyramid[6][0] = Some(card(Suit::Hearts, 5));
        let mut selected = None;
        handle_card_click(&mut game, &mut selected, bottom(6, 0));
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(6, 0)),
            ClickOutcome::Deselected
        );
        assert_eq!(selected, None);
    }

    #[test]
    fn covered_card_click_is_ignored() {
        let mut game = empty_game();
        game.pyramid[5][0] = Some(card(Suit::Hearts, 5)); // covered by (6, 0)
        game.pyramid[6][0] = Some(card(Suit::Clubs, 8));
        game.pyramid[6][1] = Some(card(Suit::Spades, 8));
        let mut selected = Some(bottom(6, 1));
        assert_eq!(
            handle_card_click(&mut game, &mut selected, bottom(5, 0)),
            ClickOutcome::Ignored
        );
        assert_eq!(selected, Some(bottom(6, 1)));
        assert_eq!(game.pyramid_count(), 3);
    }

    #[test]
    fn waste_king_is_removed_alone() {
        let mut game = empty_game();
        game.waste.push(card(Suit::Hearts, 13));
        let mut selected = None;
        assert_eq!(
            handle_card_click(&mut game, &mut selected, Location::Waste),
            ClickOutcome::RemovedKing
        );
        assert!(game.waste.is_empty());
    }
}
