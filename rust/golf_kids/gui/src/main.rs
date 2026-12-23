//! Kid-friendly Golf ggez GUI front-end with spoken instructions.
//!
//! All rules decisions live in `golf_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state. Every instruction is spoken through
//! `tts_wrapper` (the repo's preferred text-to-speech library).
//!
//! Interaction: click a tableau pile whose top card is one rank from
//! the waste top to move that card onto the waste, and click the
//! stock to turn a card to the waste (or redeal the waste when
//! allowed). Keys: Space/D draw, U undo, N new game, H help, Esc/Q quit.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use golf_core::{GolfConfig, GolfGame};
use golf_kids_app::instructions;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tts_wrapper::Speaker;

use layout::Zone;

/// Environment variable that turns a run into a screenshot capture,
/// mirroring the other ggez games (see
/// `build-scripts/capture-ggez-screenshots.sh`).
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// text are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;

/// Result of clicking a tableau pile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClickOutcome {
    Moved,
    Ignored,
}

/// Applies a click on pile `pile` to `game`: the pile's top card
/// moves to the waste when it is one rank from the waste top,
/// otherwise the click is ignored.
fn handle_pile_click(game: &mut GolfGame, pile: usize) -> ClickOutcome {
    if game.move_to_waste(pile) {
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

struct GolfKidsApp {
    game: GolfGame,
    hover: Option<Zone>,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    /// Off-screen image rendered in the previous frame whose PNG is
    /// read back on the next draw (see `capture_screenshot`).
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
    speaker: Box<dyn Speaker>,
    current_instruction: String,
}

impl GolfKidsApp {
    fn new() -> GolfKidsApp {
        let mut app = GolfKidsApp {
            game: GolfGame::new_game(GolfConfig::kid_friendly(), fresh_seed()),
            hover: None,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
            speaker: tts_wrapper::best_effort_speaker(),
            current_instruction: String::new(),
        };
        app.announce(instructions::welcome_instructions());
        app.announce(&instructions::turn_instructions(&app.game.clone()));
        app
    }

    fn announce(&mut self, text: &str) {
        self.current_instruction = text.to_string();
        if let Err(e) = self.speaker.say_now(text) {
            eprintln!("(could not speak that: {e})");
        }
    }

    fn announce_turn_if_playing(&mut self) {
        if !self.game.is_won() && !self.game.is_lost() {
            let text = instructions::turn_instructions(&self.game);
            self.announce(&text);
        }
    }

    fn new_game(&mut self) {
        self.game = GolfGame::new_game(GolfConfig::kid_friendly(), fresh_seed());
        self.hover = None;
        self.announce("New game!");
        self.announce_turn_if_playing();
    }

    fn draw_stock(&mut self) {
        let redeals_before = self.game.redeals_used;
        if !self.game.draw_from_stock() {
            self.announce("There are no cards left to draw. Press N to play a new game.");
            return;
        }
        if self.game.redeals_used > redeals_before {
            self.announce(instructions::redeal_instructions());
        } else if let Some(top) = self.game.waste_top() {
            let text = instructions::draw_instructions(top);
            self.announce(&text);
        }
        self.finish_turn();
    }

    fn undo(&mut self) {
        if self.game.undo() {
            self.announce("Undid the last move.");
            self.announce_turn_if_playing();
        } else {
            self.announce("There is nothing to undo yet.");
        }
    }

    fn play_pile(&mut self, pile: usize) {
        let (card, waste) = (self.game.tableau_top(pile), self.game.waste_top());
        if handle_pile_click(&mut self.game, pile) == ClickOutcome::Moved {
            if let (Some(card), Some(_)) = (card, waste) {
                if let Some(top) = self.game.waste_top() {
                    // Clone game state for instruction (need to move)
                    let game_clone = self.game.clone();
                    let text = instructions::move_instructions(pile, card, top);
                    drop(game_clone);
                    self.announce(&text);
                    self.announce_turn_if_playing();
                }
            }
        } else {
            let text = instructions::invalid_move_instructions(&self.game, pile);
            self.announce(&text);
        }
        self.finish_turn();
    }

    fn finish_turn(&mut self) -> bool {
        if self.game.is_won() {
            self.announce(instructions::win_instructions());
            return true;
        }
        if self.game.is_lost() {
            let text = instructions::lose_instructions(&self.game);
            self.announce(&text);
            return true;
        }
        false
    }

    fn click_zone(&mut self, zone: Zone) {
        match zone {
            Zone::Stock => self.draw_stock(),
            // The waste top is the card other cards are played onto;
            // clicking it does nothing.
            Zone::Waste => {}
            Zone::Pile(pile) => {
                self.play_pile(pile);
            }
        }
    }

    fn view(&self) -> render::GameView {
        render::GameView { hover: self.hover }
    }

    /// Draws the current game onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot).
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        render::draw_game(
            ctx,
            canvas,
            &self.game,
            &self.view(),
            &self.current_instruction,
        )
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

impl EventHandler for GolfKidsApp {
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
            Key::Character(ref s) if s == "h" || s == "H" => {
                self.announce(instructions::help_instructions());
                self.announce_turn_if_playing();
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
        if button == MouseButton::Left {
            if let Some(zone) = layout::hit_test(&self.game, (x, y)) {
                self.click_zone(zone);
            }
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
    let cb = ContextBuilder::new("golf_kids_gui", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Golf Kids"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = GolfKidsApp::new();
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use golf_core::{Card, Suit};

    fn card(suit: Suit, rank: u8) -> Card {
        Card::new(suit, rank)
    }

    fn empty_game() -> GolfGame {
        GolfGame::empty(GolfConfig::kid_friendly())
    }

    #[test]
    fn playable_pile_top_moves_to_waste() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        game.tableau[1] = vec![card(Suit::Hearts, 8)];
        assert_eq!(handle_pile_click(&mut game, 1), ClickOutcome::Moved);
        assert_eq!(game.waste_top(), Some(card(Suit::Hearts, 8)));
        assert!(game.tableau[1].is_empty());
    }

    #[test]
    fn non_adjacent_pile_top_is_ignored() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        game.tableau[0] = vec![card(Suit::Clubs, 3)];
        assert_eq!(handle_pile_click(&mut game, 0), ClickOutcome::Ignored);
        assert_eq!(game.waste_top(), Some(card(Suit::Spades, 7)));
        assert_eq!(game.tableau_top(0), Some(card(Suit::Clubs, 3)));
    }

    #[test]
    fn buried_adjacent_card_does_not_move() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        // 8 is one rank from 7 but buried under a 3 (the pile top).
        game.tableau[2] = vec![card(Suit::Hearts, 8), card(Suit::Diamonds, 3)];
        assert_eq!(handle_pile_click(&mut game, 2), ClickOutcome::Ignored);
        assert_eq!(game.tableau_top(2), Some(card(Suit::Diamonds, 3)));
    }

    #[test]
    fn ace_wraps_on_ten() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 10)];
        game.tableau[3] = vec![card(Suit::Clubs, 1)];
        assert_eq!(handle_pile_click(&mut game, 3), ClickOutcome::Moved);
        assert_eq!(game.waste_top(), Some(card(Suit::Clubs, 1)));
    }

    #[test]
    fn empty_pile_click_is_ignored() {
        let mut game = empty_game();
        game.waste = vec![card(Suit::Spades, 7)];
        assert_eq!(handle_pile_click(&mut game, 0), ClickOutcome::Ignored);
        assert_eq!(game.score(), 0);
    }
}
