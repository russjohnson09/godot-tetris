//! TriPeaks solitaire macroquad front-end, aimed at the Raspberry
//! Pi 3B.
//!
//! The Pi 3B's VideoCore IV GPU only exposes OpenGL ES 2.0, which is
//! below Godot 4's GLES3 requirement but exactly what macroquad's
//! miniquad backend targets — so this front-end can run GPU-
//! accelerated on the Pi where the Godot 4 build cannot (see
//! `docs/technical/deploy_targets/raspberry_pi/RASPBERRY_PI_3.MD`).
//!
//! All rules decisions live in `tripeaks_core`; this file only turns
//! mouse, touch, and key input into core API calls and asks `render`
//! to draw the resulting state.
//!
//! Interaction: click/tap an available tableau card whose rank is
//! one higher or lower than the waste top to move it onto the waste,
//! and click the stock to turn a card to the waste (or redeal the
//! waste when allowed). Keys: Space/D draw, U undo, N new game,
//! Esc/Q quit.
//!
//! Environment:
//! - `TRIPEAKS_SEED=<u64>` deals a deterministic game (useful for
//!   smoke tests and reproducible screenshots).
//! - `TRIPEAKS_FULLSCREEN=1` starts fullscreen, for HDMI kiosk-style
//!   deployment on the Pi.
//! - `TRIPEAKS_WINDOW_SIZE=<w>x<h>` overrides the window size, e.g.
//!   `480x320` on small Pi handheld panels.
//! - `MACROQUAD_SCREENSHOT=/path/out.png` renders a few frames,
//!   writes the framebuffer to a PNG, and quits — the macroquad
//!   analogue of the ggez app's `GGEZ_SCREENSHOT`.

mod layout;
mod render;

use macroquad::miniquad;
use macroquad::prelude::*;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tripeaks_core::{Location, TriPeaksConfig, TriPeaksGame};

use layout::Zone;

/// Environment variable that turns a run into a screenshot capture,
/// mirroring `GGEZ_SCREENSHOT` in the ggez app.
const SCREENSHOT_ENV_VAR: &str = "MACROQUAD_SCREENSHOT";
/// Environment variable overriding the deal seed for deterministic
/// runs.
const SEED_ENV_VAR: &str = "TRIPEAKS_SEED";
/// Environment variable that starts the window fullscreen.
const FULLSCREEN_ENV_VAR: &str = "TRIPEAKS_FULLSCREEN";
/// Environment variable overriding the window size, `"<w>x<h>"` —
/// e.g. `480x320` for the small displays on Pi handheld builds.
const WINDOW_SIZE_ENV_VAR: &str = "TRIPEAKS_WINDOW_SIZE";
/// Frames drawn before the framebuffer is captured, so card textures
/// are fully uploaded on the captured frame.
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
/// `TRIPEAKS_SEED` overrides it for deterministic runs.
fn fresh_seed() -> u64 {
    if let Some(seed) = std::env::var(SEED_ENV_VAR)
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        return seed;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED);
    nanos ^ (u64::from(std::process::id()) << 32)
}

fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn fullscreen_requested() -> bool {
    std::env::var(FULLSCREEN_ENV_VAR)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Parses a `"<w>x<h>"` window size; anything malformed or
/// non-positive yields `None` so the caller keeps the default.
fn parse_window_size(value: &str) -> Option<(i32, i32)> {
    let (w, h) = value.split_once(['x', 'X'])?;
    match (w.trim().parse::<i32>(), h.trim().parse::<i32>()) {
        (Ok(w), Ok(h)) if w > 0 && h > 0 => Some((w, h)),
        _ => None,
    }
}

/// `TRIPEAKS_WINDOW_SIZE` as `"<w>x<h>"`; invalid or missing values
/// keep the virtual layout size.
fn requested_window_size() -> (i32, i32) {
    std::env::var(WINDOW_SIZE_ENV_VAR)
        .ok()
        .and_then(|value| parse_window_size(&value))
        .unwrap_or((
            layout::WINDOW_WIDTH as i32,
            layout::WINDOW_HEIGHT as i32,
        ))
}

fn window_conf() -> Conf {
    let (width, height) = requested_window_size();
    Conf {
        window_title: "TriPeaks".to_string(),
        window_width: width,
        window_height: height,
        window_resizable: true,
        fullscreen: fullscreen_requested(),
        ..Default::default()
    }
}

/// Camera zoom and target fitting the virtual layout into a
/// `screen_w`x`screen_h` framebuffer: `scale` is the largest uniform
/// scale that keeps the whole board visible, and the visible world
/// is centred on the board so any excess becomes felt-coloured
/// margin.
fn fit_view(screen_w: f32, screen_h: f32) -> (Vec2, Vec2) {
    // Guard against a zero-size framebuffer (minimised window).
    let (screen_w, screen_h) = (screen_w.max(1.0), screen_h.max(1.0));
    let scale = (screen_w / layout::WINDOW_WIDTH).min(screen_h / layout::WINDOW_HEIGHT);
    let view_w = screen_w / scale;
    let view_h = screen_h / scale;
    (
        // zoom maps world units to NDC: a view `view_w` world units
        // wide maps to clip space [-1, 1]. `Camera2D::matrix`
        // negates zoom.y when rendering to the screen, so a positive
        // zoom.y sends NDC +y (the top of the screen) to the
        // layout's y = 0 and keeps the y-down ggez-style layout
        // upright.
        vec2(2.0 / view_w, 2.0 / view_h),
        vec2(layout::WINDOW_WIDTH / 2.0, layout::WINDOW_HEIGHT / 2.0),
    )
}

/// Camera fitting the virtual 900x660 layout into the current
/// framebuffer while preserving aspect ratio: the board is centred
/// and uniformly scaled, and any letterbox margin stays the felt
/// colour so it is invisible. This keeps the game usable on the
/// small displays (480x320-class) common on Pi handheld builds as
/// well as desktop windows.
fn fit_camera() -> Camera2D {
    let (zoom, target) = fit_view(screen_width(), screen_height());
    Camera2D {
        zoom,
        target,
        ..Default::default()
    }
}

/// The pointer position in virtual layout coordinates: an active
/// touch wins over the mouse so tapping works on touchscreens.
fn pointer_world(camera: &Camera2D) -> (f32, f32) {
    let touches = touches();
    let screen = touches
        .iter()
        .find(|t| t.phase != TouchPhase::Ended && t.phase != TouchPhase::Cancelled)
        .map(|t| t.position)
        .unwrap_or_else(|| vec2(mouse_position().0, mouse_position().1));
    let world = camera.screen_to_world(screen);
    (world.x, world.y)
}

struct TriPeaksApp {
    game: TriPeaksGame,
    hover: Option<Zone>,
    screenshot_path: Option<PathBuf>,
    frames: u32,
}

impl TriPeaksApp {
    fn new() -> TriPeaksApp {
        TriPeaksApp {
            game: TriPeaksGame::new_game(TriPeaksConfig::default(), fresh_seed()),
            hover: None,
            screenshot_path: screenshot_destination(),
            frames: 0,
        }
    }

    fn new_game(&mut self) {
        self.game = TriPeaksGame::new_game(TriPeaksConfig::default(), fresh_seed());
        self.hover = None;
    }

    fn click_zone(&mut self, zone: Zone) {
        match zone {
            Zone::Stock => {
                self.game.draw_from_stock();
            }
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

    fn click_world(&mut self, camera: &Camera2D, screen: Vec2) {
        let world = camera.screen_to_world(screen);
        if let Some(zone) = layout::hit_test(&self.game, (world.x, world.y)) {
            self.click_zone(zone);
        }
    }

    fn handle_input(&mut self, camera: &Camera2D) {
        // macroquad's `simulate_mouse_with_touch` (on by default)
        // delivers a tap as a synthesized left-button press at the
        // touch position in the same frame, so polling `touches()`
        // here as well would fire `click_world` twice per tap.
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            self.click_world(camera, vec2(x, y));
        }
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Q) {
            miniquad::window::quit();
        }
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::D) {
            self.game.draw_from_stock();
        }
        if is_key_pressed(KeyCode::U) {
            self.game.undo();
        }
        if is_key_pressed(KeyCode::N) || is_key_pressed(KeyCode::R) {
            self.new_game();
        }
    }

    /// Writes the framebuffer to the requested PNG after
    /// `SCREENSHOT_FRAME` frames and quits.
    fn maybe_capture_screenshot(&mut self) {
        let Some(destination) = &self.screenshot_path else {
            return;
        };
        self.frames += 1;
        if self.frames < SCREENSHOT_FRAME {
            return;
        }
        if let Some(parent) = destination
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            && let Err(err) = std::fs::create_dir_all(parent)
        {
            eprintln!("failed to create {}: {err}", parent.display());
        }
        // `get_screen_data` reads the framebuffer bottom-up (raw GL
        // readback) and `Image::export_png` flips rows on save, so
        // the PNG comes out upright with no extra work here.
        let frame = get_screen_data();
        frame.export_png(&destination.to_string_lossy());
        println!("Screenshot saved to {}", destination.display());
        self.screenshot_path = None;
        miniquad::window::quit();
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = TriPeaksApp::new();
    loop {
        let camera = fit_camera();
        clear_background(render::window_bg());
        set_camera(&camera);
        app.hover = layout::hit_test(&app.game, pointer_world(&camera));
        app.handle_input(&camera);
        render::draw_game(&app.game, &render::GameView { hover: app.hover });
        app.maybe_capture_screenshot();
        next_frame().await
    }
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

    #[test]
    fn window_size_parses_wxh() {
        assert_eq!(parse_window_size("480x320"), Some((480, 320)));
        assert_eq!(parse_window_size("1920X1080"), Some((1920, 1080)));
        assert_eq!(parse_window_size(" 640 x 480 "), Some((640, 480)));
    }

    #[test]
    fn window_size_rejects_malformed_values() {
        assert_eq!(parse_window_size(""), None);
        assert_eq!(parse_window_size("480"), None);
        assert_eq!(parse_window_size("axb"), None);
        assert_eq!(parse_window_size("0x480"), None);
        assert_eq!(parse_window_size("-480x320"), None);
    }

    #[test]
    fn fit_view_letterboxes_small_screens() {
        // A 480x320 Pi panel is shorter than the board: the vertical
        // fit dominates (320/660) and the board stays centred with
        // wider felt margins left and right.
        let (zoom, target) = fit_view(480.0, 320.0);
        let view_w = 2.0 / zoom.x;
        let view_h = 2.0 / zoom.y;
        assert!((view_h - layout::WINDOW_HEIGHT).abs() < 1e-3);
        assert!(view_w > layout::WINDOW_WIDTH);
        assert_eq!(
            target,
            vec2(layout::WINDOW_WIDTH / 2.0, layout::WINDOW_HEIGHT / 2.0)
        );
    }

    #[test]
    fn fit_view_matches_window_at_native_size() {
        let (zoom, target) = fit_view(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
        assert!((2.0 / zoom.x - layout::WINDOW_WIDTH).abs() < 1e-3);
        assert!((2.0 / zoom.y - layout::WINDOW_HEIGHT).abs() < 1e-3);
        assert_eq!(
            target,
            vec2(layout::WINDOW_WIDTH / 2.0, layout::WINDOW_HEIGHT / 2.0)
        );
    }

    #[test]
    fn fit_view_survives_zero_height() {
        let (zoom, _) = fit_view(480.0, 0.0);
        assert!(zoom.x.is_finite() && zoom.y.is_finite());
    }

    #[test]
    fn fit_view_keeps_layout_upright_on_screen() {
        // macroquad's `Camera2D::matrix` (screen render, no render
        // target) negates zoom.y, so the fit camera must use a
        // positive zoom.y for the y-down virtual layout to come out
        // upright: layout y = 0 must land at the top of the screen
        // (NDC +y) and y = WINDOW_HEIGHT at the bottom (NDC -y).
        let (zoom, target) = fit_view(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT);
        let camera = Camera2D {
            zoom,
            target,
            ..Default::default()
        };
        let matrix = camera.matrix();
        let top_left = matrix.transform_point3(vec3(0.0, 0.0, 0.0));
        let bottom_right = matrix.transform_point3(vec3(
            layout::WINDOW_WIDTH,
            layout::WINDOW_HEIGHT,
            0.0,
        ));
        assert!((top_left.x + 1.0).abs() < 1e-4);
        assert!((top_left.y - 1.0).abs() < 1e-4);
        assert!((bottom_right.x - 1.0).abs() < 1e-4);
        assert!((bottom_right.y + 1.0).abs() < 1e-4);
    }
}
