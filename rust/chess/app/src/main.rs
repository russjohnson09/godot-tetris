//! Chess ggez front-end.
//!
//! All rules live in `chess_core`; this file turns mouse/key input
//! into core calls. Human play is click-to-select then
//! click-to-move; promotions default to a queen. Either side can
//! be an AI from the start menu, at the difficulty selected there
//! (`D` cycles Novice/Casual/Skilled/Expert/Master, depths 1-5;
//! the `CHESS_DIFFICULTY` / `CHESS_AI_DIFFICULTY` environment
//! variables choose the starting level).

mod layout;
mod render;
mod sound;

use chess_core::{
    ChessGame, Color, Difficulty, GameStatus, Move, PieceKind, best_move_with_difficulty_seeded,
};
use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::path::{Path, PathBuf};

const AI_DELAY: f32 = 0.6;
const MESSAGE_DURATION: f32 = 2.5;
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
const SCREENSHOT_FRAME: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlayerType {
    Human,
    Ai,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

struct ChessApp {
    app_state: AppState,
    white_type: PlayerType,
    black_type: PlayerType,
    ai_difficulty: Difficulty,
    ai_seed: u64,
    game: ChessGame,
    selected: Option<(usize, usize)>,
    hover: Option<(usize, usize)>,
    message: Option<String>,
    message_timer: f32,
    last_move: Option<String>,
    ai_timer: f32,
    sounds: sound::BoardSounds,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl ChessApp {
    fn new(ctx: &Context) -> ChessApp {
        let mut app = ChessApp {
            app_state: AppState::StartMenu,
            white_type: PlayerType::Human,
            black_type: PlayerType::Human,
            ai_difficulty: Difficulty::from_env(),
            ai_seed: initial_ai_seed(),
            game: ChessGame::new(),
            selected: None,
            hover: None,
            message: None,
            message_timer: 0.0,
            last_move: None,
            ai_timer: 0.0,
            sounds: sound::BoardSounds::new(ctx),
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        };
        if app.screenshot_path.is_some() {
            app.start_game();
            for (from, to) in [
                ((4, 6), (4, 4)), // e4
                ((4, 1), (4, 3)), // e5
                ((6, 7), (5, 5)), // Nf3
                ((6, 0), (5, 2)), // Nf6
                ((3, 6), (3, 4)), // d4
            ] {
                app.apply_coord(from, to);
            }
        }
        app
    }

    fn is_ai(&self, color: Color) -> bool {
        match color {
            Color::White => self.white_type == PlayerType::Ai,
            Color::Black => self.black_type == PlayerType::Ai,
        }
    }
    fn ai_to_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.is_ai(self.game.current_player)
    }

    /// Fresh seed for each AI move so Novice blunders vary from
    /// move to move (other difficulties ignore the seed).
    fn next_ai_seed(&mut self) -> u64 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        self.ai_seed = self
            .ai_seed
            .wrapping_add(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(nanos.rotate_left(17));
        self.ai_seed
    }

    fn cycle_difficulty(&mut self, stronger: bool) {
        self.ai_difficulty = if stronger {
            self.ai_difficulty.next()
        } else {
            self.ai_difficulty.prev()
        };
    }

    fn start_game(&mut self) {
        self.game = ChessGame::new();
        self.selected = None;
        self.hover = None;
        self.message = None;
        self.message_timer = 0.0;
        self.last_move = None;
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
    }

    fn go_to_menu(&mut self) {
        self.selected = None;
        self.app_state = AppState::StartMenu;
    }

    /// Legal destinations of the selected piece: `(square, is_capture)`.
    fn destinations(&self) -> Vec<((usize, usize), bool)> {
        let Some(selected) = self.selected else {
            return Vec::new();
        };
        let mut dests: Vec<((usize, usize), bool)> = Vec::new();
        for mv in self.game.legal_moves_from(selected.0, selected.1) {
            if dests.iter().any(|(to, _)| *to == mv.to) {
                continue;
            }
            let is_capture = self.is_capture_move(mv);
            dests.push((mv.to, is_capture));
        }
        dests
    }

    fn is_capture_move(&self, mv: Move) -> bool {
        if self.game.piece_at(mv.to.0, mv.to.1).is_some() {
            return true;
        }
        // En passant: a pawn moving diagonally onto the empty
        // en-passant square.
        self.game.piece_at(mv.from.0, mv.from.1).is_some_and(|p| {
            p.kind == PieceKind::Pawn
                && mv.from.0 != mv.to.0
                && self.game.en_passant_square() == Some(mv.to)
        })
    }

    /// Choose the concrete move for a click: queen promotion when
    /// several promotion moves reach the square.
    fn move_for_click(&self, from: (usize, usize), to: (usize, usize)) -> Option<Move> {
        let candidates: Vec<Move> = self
            .game
            .legal_moves_from(from.0, from.1)
            .into_iter()
            .filter(|m| m.to == to)
            .collect();
        candidates
            .iter()
            .find(|m| m.promotion == Some(PieceKind::Queen))
            .copied()
            .or_else(|| candidates.into_iter().next())
    }

    fn apply_coord(&mut self, from: (usize, usize), to: (usize, usize)) {
        if let Some(mv) = self.move_for_click(from, to) {
            self.apply_move(mv);
        }
    }

    fn apply_move(&mut self, mv: Move) {
        let mover = self.game.current_player;
        let captured = self.is_capture_move(mv);
        let castle = self
            .game
            .piece_at(mv.from.0, mv.from.1)
            .is_some_and(|p| p.kind == PieceKind::King && mv.from.0.abs_diff(mv.to.0) == 2);
        let Ok(applied) = self.game.make_move(mv) else {
            return;
        };
        if captured {
            self.sounds.play_capture();
        } else {
            self.sounds.play_step();
        }
        self.last_move = Some(applied.to_coordinate());
        self.selected = None;
        let mut notes: Vec<String> = Vec::new();
        if castle {
            notes.push(mover.name().to_string());
            notes.push(if mv.to.0 == 6 {
                "castled kingside".into()
            } else {
                "castled queenside".into()
            });
        }
        if applied.promotion.is_some() {
            notes.push(format!("{} promoted to queen", mover.name()));
        }
        if self.game.in_check(self.game.current_player) && !self.game.is_game_over() {
            notes.push(format!("{} is in check!", self.game.current_player.name()));
        }
        if !notes.is_empty() {
            self.message = Some(notes.join(" — "));
            self.message_timer = MESSAGE_DURATION;
        }
        self.ai_timer = 0.0;
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
        }
    }

    fn click_square(&mut self, square: (usize, usize)) {
        if let Some(selected) = self.selected
            && let Some(mv) = self.move_for_click(selected, square)
        {
            self.apply_move(mv);
            return;
        }
        self.selected = if self
            .game
            .piece_at(square.0, square.1)
            .is_some_and(|p| p.color == self.game.current_player)
            && !self.game.legal_moves_from(square.0, square.1).is_empty()
        {
            Some(square)
        } else {
            None
        };
    }

    fn update_ai(&mut self, dt: f32) {
        if !self.ai_to_move() {
            self.ai_timer = 0.0;
            return;
        }
        self.ai_timer += dt;
        if self.ai_timer < AI_DELAY {
            return;
        }
        self.ai_timer = 0.0;
        let seed = self.next_ai_seed();
        if let Some(mv) = best_move_with_difficulty_seeded(
            &self.game,
            self.game.current_player,
            self.ai_difficulty,
            seed,
        ) {
            self.apply_move(mv);
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        match self.app_state {
            AppState::StartMenu => render::draw_menu(
                ctx,
                canvas,
                self.white_type == PlayerType::Ai,
                self.black_type == PlayerType::Ai,
                self.ai_difficulty,
            ),
            AppState::Playing => {
                let destinations = self.destinations();
                let view = render::GameView {
                    selected: self.selected,
                    destinations: &destinations,
                    hover: self.hover,
                    white_ai: self.white_type == PlayerType::Ai,
                    black_ai: self.black_type == PlayerType::Ai,
                    difficulty: self.ai_difficulty,
                    message: self.message.as_deref(),
                    last_move: self.last_move.clone(),
                };
                render::draw_game(ctx, canvas, &self.game, &view)
            }
            AppState::GameOverSummary => {
                let view = render::GameView {
                    selected: None,
                    destinations: &[],
                    hover: None,
                    white_ai: false,
                    black_ai: false,
                    difficulty: self.ai_difficulty,
                    message: None,
                    last_move: self.last_move.clone(),
                };
                render::draw_game_over(ctx, canvas, &self.game, &view)
            }
        }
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

fn initial_ai_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x853c_49e6_748f_ea9b)
}

fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|v| !v.is_empty())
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

fn toggle(player: PlayerType) -> PlayerType {
    match player {
        PlayerType::Human => PlayerType::Ai,
        PlayerType::Ai => PlayerType::Human,
    }
}

impl EventHandler for ChessApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }
        if self.app_state == AppState::Playing {
            self.update_ai(dt);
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

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match self.app_state {
            AppState::StartMenu => match input.event.logical_key {
                Key::Character(ref s) if s == "1" => self.white_type = toggle(self.white_type),
                Key::Character(ref s) if s == "2" => self.black_type = toggle(self.black_type),
                Key::Character(ref s) if s == "d" || s == "3" => self.cycle_difficulty(true),
                Key::Character(ref s) if s == "D" => self.cycle_difficulty(false),
                Key::Named(NamedKey::Enter) => self.start_game(),
                Key::Named(NamedKey::Escape) => ctx.request_quit(),
                Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
                _ => {}
            },
            AppState::Playing => match input.event.logical_key {
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Character(ref s) if s == "q" || s == "Q" => self.go_to_menu(),
                Key::Character(ref s) if s == "d" => self.cycle_difficulty(true),
                Key::Character(ref s) if s == "D" => self.cycle_difficulty(false),
                Key::Character(ref s) if s == " " => self.start_game(),
                Key::Character(ref s) if s == "u" || s == "U" => {
                    if self.game.undo() {
                        self.selected = None;
                        self.last_move = None;
                        self.ai_timer = 0.0;
                    }
                }
                _ => {}
            },
            AppState::GameOverSummary => match input.event.logical_key {
                Key::Character(ref s) if s == "r" || s == "R" || s == " " => self.start_game(),
                Key::Character(ref s) if s == "m" || s == "M" => self.go_to_menu(),
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Character(ref s) if s == "u" || s == "U" => {
                    if self.game.undo() {
                        self.app_state = AppState::Playing;
                        self.last_move = None;
                    }
                }
                _ => {}
            },
        }
        let _ = GameStatus::Playing;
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
            && self.app_state == AppState::Playing
            && !self.ai_to_move()
            && !self.game.is_game_over()
            && let Some(square) = layout::hit_test((x, y))
        {
            self.click_square(square);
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
        self.hover = if self.app_state == AppState::Playing {
            layout::hit_test((x, y))
        } else {
            None
        };
        Ok(())
    }
}

/// Window/taskbar icon: a chess set photograph from Wikimedia Commons
/// (CC BY-SA 3.0 by Alan Light — see `assets/ATTRIBUTION.MD`). The
/// JPEG is embedded at compile time so the executable carries its
/// icon with no external files.
const ICON_JPEG: &[u8] = include_bytes!("../assets/chess_set.jpg");

/// Decodes the embedded icon JPEG into the RGBA form winit expects
/// for the window (taskbar / Alt-Tab) icon. Returns `None` if the
/// image cannot be decoded — the game then simply runs without a
/// custom icon instead of failing to start.
fn window_icon() -> Option<ggez::winit::window::Icon> {
    let img = image::load_from_memory(ICON_JPEG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    ggez::winit::window::Icon::from_rgba(img.into_raw(), width, height).ok()
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("chess", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Chess"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    if let Some(icon) = window_icon() {
        ctx.gfx.window().set_window_icon(Some(icon));
    }
    let app = ChessApp::new(&ctx);
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod icon_tests {
    use super::*;

    #[test]
    fn embedded_icon_decodes_to_a_usable_window_icon() {
        // Headless-safe: decoding JPEG bytes needs no GPU or display.
        let icon = window_icon().expect("embedded chess_set.jpg must decode");
        let _ = icon;
    }
}
