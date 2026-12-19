//! Scrabble ggez front-end.
//!
//! All rules live in `scrabble_core`; this file turns clicks/keys
//! into core calls. Human play: click a rack tile, then click board
//! cells in word order; Enter plays the word (the score is previewed
//! in the status line), Backspace removes the last tile, C clears,
//! P passes, X toggles exchange mode (click rack tiles to mark
//! them, X again to exchange), U undoes. Either player can be the
//! greedy AI from the start menu.

mod layout;
mod render;
mod sound;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use scrabble_core::{Play, ScrabbleGame, best_play};
use std::path::{Path, PathBuf};

const AI_DELAY: f32 = 0.7;
const MESSAGE_DURATION: f32 = 3.0;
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

/// One tile clicked onto the board but not yet played.
#[derive(Clone, Copy)]
struct Tentative {
    x: usize,
    y: usize,
    rack_index: usize,
    /// Letter shown on the board (for blanks, the chosen letter).
    letter: char,
    from_blank: bool,
}

struct ScrabbleApp {
    app_state: AppState,
    p1_type: PlayerType,
    p2_type: PlayerType,
    game: ScrabbleGame,
    pending_rack: Option<usize>,
    tentative: Vec<Tentative>,
    exchange_mode: bool,
    exchange_selected: Vec<usize>,
    message: Option<String>,
    message_timer: f32,
    ai_timer: f32,
    sounds: sound::BoardSounds,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
}

impl ScrabbleApp {
    fn new(ctx: &Context) -> ScrabbleApp {
        let mut app = ScrabbleApp {
            app_state: AppState::StartMenu,
            p1_type: PlayerType::Human,
            p2_type: PlayerType::Human,
            game: ScrabbleGame::new_with_seed(2026),
            pending_rack: None,
            tentative: Vec::new(),
            exchange_mode: false,
            exchange_selected: Vec::new(),
            message: None,
            message_timer: 0.0,
            ai_timer: 0.0,
            sounds: sound::BoardSounds::new(ctx),
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        };
        if app.screenshot_path.is_some() {
            app.start_game();
            // Show a populated board: let player 1 open with the AI.
            if let Some((play, _)) = best_play(&app.game, 0) {
                let _ = app.game.play(&play);
            }
        }
        app
    }

    fn is_ai(&self, player: usize) -> bool {
        match player {
            0 => self.p1_type == PlayerType::Ai,
            _ => self.p2_type == PlayerType::Ai,
        }
    }
    fn ai_to_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.is_ai(self.game.current_player)
    }

    fn start_game(&mut self) {
        self.game = ScrabbleGame::new_with_seed(2026);
        self.pending_rack = None;
        self.tentative.clear();
        self.exchange_mode = false;
        self.exchange_selected.clear();
        self.message = None;
        self.message_timer = 0.0;
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
    }

    fn go_to_menu(&mut self) {
        self.pending_rack = None;
        self.tentative.clear();
        self.exchange_mode = false;
        self.exchange_selected.clear();
        self.app_state = AppState::StartMenu;
    }

    fn say(&mut self, text: String) {
        self.message = Some(text);
        self.message_timer = MESSAGE_DURATION;
    }

    /// Build the core Play from tentative tiles, if they form one
    /// contiguous straight word.
    fn build_play(&self) -> Result<Play, String> {
        if self.tentative.is_empty() {
            return Err("Click a rack tile, then a board cell first".to_string());
        }
        let horizontal = if self.tentative.len() == 1
            || self.tentative.iter().all(|t| t.y == self.tentative[0].y)
        {
            true
        } else if self.tentative.iter().all(|t| t.x == self.tentative[0].x) {
            false
        } else {
            return Err("Tiles must lie in one row or column".to_string());
        };
        let mut tiles = self.tentative.clone();
        tiles.sort_by_key(|t| if horizontal { t.x } else { t.y });
        let (start, fixed) = if horizontal {
            (tiles[0].x, tiles[0].y)
        } else {
            (tiles[0].y, tiles[0].x)
        };
        let Some(last) = tiles.last() else {
            return Err("no tiles placed".to_string());
        };
        let end = if horizontal { last.x } else { last.y };
        let mut word = String::new();
        for pos in start..=end {
            let (x, y) = if horizontal {
                (pos, fixed)
            } else {
                (fixed, pos)
            };
            if let Some(board_tile) = self.game.tile_at(x, y) {
                word.push(board_tile.letter);
            } else if let Some(t) = tiles.iter().find(|t| t.x == x && t.y == y) {
                if t.from_blank {
                    word.push(t.letter.to_ascii_lowercase());
                } else {
                    word.push(t.letter.to_ascii_uppercase());
                }
            } else {
                return Err("There is a gap in the word".to_string());
            }
        }
        Ok(Play {
            x: if horizontal { start } else { fixed },
            y: if horizontal { fixed } else { start },
            horizontal,
            word,
        })
    }

    fn preview(&self) -> Option<u32> {
        self.build_play()
            .ok()
            .and_then(|p| self.game.score_play(&p).ok())
    }

    fn play_tentative(&mut self) {
        let play = match self.build_play() {
            Ok(p) => p,
            Err(e) => {
                self.say(e);
                return;
            }
        };
        match self.game.play(&play) {
            Ok(score) => {
                if score >= 20 {
                    self.sounds.play_capture();
                } else {
                    self.sounds.play_step();
                }
                self.say(format!(
                    "Played {play} for {score} points",
                    play = play.word
                ));
                self.tentative.clear();
                self.pending_rack = None;
                self.ai_timer = 0.0;
                if self.game.is_game_over() {
                    self.app_state = AppState::GameOverSummary;
                }
            }
            Err(e) => self.say(format!("{e}")),
        }
    }

    fn click_rack(&mut self, index: usize) {
        if self.ai_to_move() || self.game.is_game_over() {
            return;
        }
        if self.exchange_mode {
            if let Some(pos) = self.exchange_selected.iter().position(|&i| i == index) {
                self.exchange_selected.remove(pos);
            } else if self
                .game
                .rack(self.game.current_player)
                .get(index)
                .is_some()
            {
                self.exchange_selected.push(index);
            }
            return;
        }
        if self.tentative.iter().any(|t| t.rack_index == index) {
            return;
        }
        if self
            .game
            .rack(self.game.current_player)
            .get(index)
            .is_some()
        {
            self.pending_rack = Some(index);
        }
    }

    fn click_board(&mut self, x: usize, y: usize) {
        if self.ai_to_move() || self.game.is_game_over() || self.exchange_mode {
            return;
        }
        let Some(index) = self.pending_rack.take() else {
            return;
        };
        let Some(tile) = self.game.rack(self.game.current_player).get(index).copied() else {
            return;
        };
        if self.game.tile_at(x, y).is_some() || self.tentative.iter().any(|t| t.x == x && t.y == y)
        {
            self.pending_rack = Some(index);
            self.say("That cell is already occupied".to_string());
            return;
        }
        let from_blank = tile.is_blank();
        self.tentative.push(Tentative {
            x,
            y,
            rack_index: index,
            letter: if from_blank { 'A' } else { tile.letter },
            from_blank,
        });
    }

    fn toggle_exchange_mode(&mut self) {
        if !self.exchange_mode {
            self.exchange_mode = true;
            self.tentative.clear();
            self.pending_rack = None;
            self.say("Exchange mode: click tiles to swap, X again to confirm".to_string());
            return;
        }
        self.exchange_mode = false;
        if self.exchange_selected.is_empty() {
            return;
        }
        let player = self.game.current_player;
        let letters: Vec<char> = self
            .exchange_selected
            .iter()
            .filter_map(|&i| self.game.rack(player).get(i))
            .map(|t| t.display())
            .collect();
        self.exchange_selected.clear();
        match self.game.exchange(&letters) {
            Ok(()) => {
                self.sounds.play_step();
                self.say("Tiles exchanged".to_string());
                self.ai_timer = 0.0;
                if self.game.is_game_over() {
                    self.app_state = AppState::GameOverSummary;
                }
            }
            Err(e) => self.say(format!("{e}")),
        }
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
        let player = self.game.current_player;
        match best_play(&self.game, player) {
            Some((play, score)) => {
                let _ = self.game.play(&play);
                self.sounds.play_capture();
                self.say(format!(
                    "Player {} played {play:?} for {score}",
                    player + 1,
                    play = play.word
                ));
            }
            None => {
                let _ = self.game.pass_turn();
                self.say(format!("Player {} has no play and passes", player + 1));
            }
        }
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
        }
    }

    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        match self.app_state {
            AppState::StartMenu => render::draw_menu(
                ctx,
                canvas,
                self.p1_type == PlayerType::Ai,
                self.p2_type == PlayerType::Ai,
            ),
            AppState::Playing => {
                let tentative: Vec<(usize, usize, char)> = self
                    .tentative
                    .iter()
                    .map(|t| (t.x, t.y, t.letter))
                    .collect();
                let view = render::GameView {
                    tentative: &tentative,
                    exchange_selected: &self.exchange_selected,
                    p1_ai: self.p1_type == PlayerType::Ai,
                    p2_ai: self.p2_type == PlayerType::Ai,
                    message: self.message.as_deref(),
                    preview: self.preview(),
                };
                render::draw_game(ctx, canvas, &self.game, &view)
            }
            AppState::GameOverSummary => {
                let view = render::GameView {
                    tentative: &[],
                    exchange_selected: &[],
                    p1_ai: false,
                    p2_ai: false,
                    message: None,
                    preview: None,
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

impl EventHandler for ScrabbleApp {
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
                Key::Character(ref s) if s == "1" => self.p1_type = toggle(self.p1_type),
                Key::Character(ref s) if s == "2" => self.p2_type = toggle(self.p2_type),
                Key::Named(NamedKey::Enter) => self.start_game(),
                Key::Named(NamedKey::Escape) => ctx.request_quit(),
                Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
                _ => {}
            },
            AppState::Playing => match input.event.logical_key {
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Named(NamedKey::Enter) => {
                    if !self.exchange_mode && !self.ai_to_move() {
                        self.play_tentative();
                    }
                }
                Key::Named(NamedKey::Backspace) => {
                    self.tentative.pop();
                }
                Key::Character(ref s) if s == " " => self.start_game(),
                Key::Character(ref s) if s == "c" || s == "C" => {
                    self.tentative.clear();
                    self.pending_rack = None;
                }
                Key::Character(ref s) if s == "p" || s == "P" => {
                    if !self.ai_to_move() && self.game.pass_turn().is_ok() {
                        self.tentative.clear();
                        self.exchange_mode = false;
                        self.exchange_selected.clear();
                        self.say("Passed".to_string());
                        self.ai_timer = 0.0;
                        if self.game.is_game_over() {
                            self.app_state = AppState::GameOverSummary;
                        }
                    }
                }
                Key::Character(ref s) if s == "x" || s == "X" => {
                    if !self.ai_to_move() {
                        self.toggle_exchange_mode();
                    }
                }
                Key::Character(ref s) if s == "u" || s == "U" => {
                    if self.game.undo() {
                        self.tentative.clear();
                        self.pending_rack = None;
                        self.exchange_mode = false;
                        self.exchange_selected.clear();
                        self.ai_timer = 0.0;
                    }
                }
                Key::Character(ref s)
                    if s.len() == 1
                        && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) =>
                {
                    // Choose the letter for a just-placed blank tile.
                    if let Some(last) = self.tentative.last_mut()
                        && last.from_blank
                        && let Some(c) = s.chars().next()
                    {
                        last.letter = c.to_ascii_uppercase();
                    }
                }
                _ => {}
            },
            AppState::GameOverSummary => match input.event.logical_key {
                Key::Character(ref s) if s == "r" || s == "R" || s == " " => self.start_game(),
                Key::Character(ref s) if s == "m" || s == "M" => self.go_to_menu(),
                Key::Named(NamedKey::Escape) => self.go_to_menu(),
                Key::Character(ref s) if (s == "u" || s == "U") && self.game.undo() => {
                    self.app_state = AppState::Playing;
                }
                _ => {}
            },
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
        if button != MouseButton::Left || self.app_state != AppState::Playing {
            return Ok(());
        }
        if let Some(index) = layout::hit_test_rack((x, y)) {
            self.click_rack(index);
        } else if let Some((cx, cy)) = layout::hit_test_board((x, y)) {
            self.click_board(cx, cy);
        }
        Ok(())
    }
}

fn toggle(player: PlayerType) -> PlayerType {
    match player {
        PlayerType::Human => PlayerType::Ai,
        PlayerType::Ai => PlayerType::Human,
    }
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("scrabble", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Scrabble"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = ScrabbleApp::new(&ctx);
    event::run(ctx, event_loop, app)
}
