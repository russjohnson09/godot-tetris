//! Mancala (Kalah) ggez front-end.
//!
//! All rules decisions live in `mancala_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state. Each side can be human or the greedy AI
//! (toggled from the start menu), so a game can be played, watched,
//! or demoed AI-versus-AI.

mod layout;
mod render;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use mancala_core::{MancalaGame, MoveOutcome, Player, best_move};

/// Pause before an AI move, so AI-versus-AI games stay watchable.
const AI_MOVE_DELAY: f32 = 0.6;
/// Seconds a move message ("captured 6!") stays on screen.
const MESSAGE_DURATION: f32 = 3.0;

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

struct MancalaApp {
    app_state: AppState,
    south_type: PlayerType,
    north_type: PlayerType,
    game: MancalaGame,
    /// Pit under the mouse cursor (highlight only).
    hover_pit: Option<usize>,
    /// Pit the last sown seed landed in on the most recent move.
    last_pit: Option<usize>,
    /// Transient feedback text (capture / free turn) and its timer.
    message: Option<String>,
    message_timer: f32,
    /// Time accumulated towards the next AI move.
    ai_timer: f32,
}

impl MancalaApp {
    fn new() -> MancalaApp {
        MancalaApp {
            app_state: AppState::StartMenu,
            south_type: PlayerType::Human,
            north_type: PlayerType::Human,
            game: MancalaGame::new(),
            hover_pit: None,
            last_pit: None,
            message: None,
            message_timer: 0.0,
            ai_timer: 0.0,
        }
    }

    fn south_is_ai(&self) -> bool {
        self.south_type == PlayerType::Ai
    }

    fn north_is_ai(&self) -> bool {
        self.north_type == PlayerType::Ai
    }

    /// Whether the side to move is computer-controlled.
    fn current_is_ai(&self) -> bool {
        match self.game.current_player {
            Player::South => self.south_is_ai(),
            Player::North => self.north_is_ai(),
        }
    }

    fn start_game(&mut self) {
        self.game = MancalaGame::new();
        self.hover_pit = None;
        self.last_pit = None;
        self.message = None;
        self.message_timer = 0.0;
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
    }

    /// Apply a (checked legal) move and update the feedback state:
    /// last-pit marker, capture/free-turn message, and the jump to
    /// the summary screen when the game ends.
    fn apply_move(&mut self, pit: usize) {
        let mover = self.game.current_player;
        let outcome = match self.game.make_move(pit) {
            Ok(outcome) => outcome,
            Err(_) => return,
        };
        self.last_pit = Some(outcome.last_pit);
        self.hover_pit = None;
        self.ai_timer = 0.0;
        self.message = outcome_message(mover, outcome);
        self.message_timer = if self.message.is_some() {
            MESSAGE_DURATION
        } else {
            0.0
        };
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
        }
    }

    fn take_ai_turn(&mut self) {
        if let Some(pit) = best_move(&self.game, self.game.current_player) {
            self.apply_move(pit);
        }
    }

    fn undo(&mut self) {
        if self.game.undo() {
            self.last_pit = None;
            self.message = None;
            self.message_timer = 0.0;
            self.ai_timer = 0.0;
            if self.app_state == AppState::GameOverSummary {
                self.app_state = AppState::Playing;
            }
        }
    }

    fn toggle_south(&mut self) {
        self.south_type = match self.south_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    fn toggle_north(&mut self) {
        self.north_type = match self.north_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }
}

/// Short feedback line for a move, if there is anything to report.
fn outcome_message(mover: Player, outcome: MoveOutcome) -> Option<String> {
    if outcome.captured > 0 {
        let noun = if outcome.captured == 1 {
            "seed"
        } else {
            "seeds"
        };
        Some(format!(
            "{} captured {} {}!",
            mover.name(),
            outcome.captured,
            noun
        ))
    } else if outcome.extra_turn {
        Some(format!("{} gets another turn!", mover.name()))
    } else {
        None
    }
}

impl EventHandler for MancalaApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();

        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }

        if self.app_state == AppState::Playing && !self.game.is_game_over() && self.current_is_ai()
        {
            self.ai_timer += dt;
            if self.ai_timer >= AI_MOVE_DELAY {
                self.ai_timer = 0.0;
                self.take_ai_turn();
            }
        }
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, render::window_bg());
        match self.app_state {
            AppState::StartMenu => {
                render::draw_menu(ctx, &mut canvas, self.south_is_ai(), self.north_is_ai())?;
            }
            AppState::Playing => {
                let view = render::GameView {
                    hover_pit: self.hover_pit,
                    last_pit: self.last_pit,
                    south_ai: self.south_is_ai(),
                    north_ai: self.north_is_ai(),
                    message: self.message.as_deref(),
                };
                render::draw_game(ctx, &mut canvas, &self.game, &view)?;
            }
            AppState::GameOverSummary => {
                render::draw_game_over(ctx, &mut canvas, &self.game)?;
            }
        }
        canvas.finish(ctx)?;
        Ok(())
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match self.app_state {
            AppState::StartMenu => match input.event.logical_key {
                Key::Character(ref s) if s == "1" => self.toggle_south(),
                Key::Character(ref s) if s == "2" => self.toggle_north(),
                Key::Named(NamedKey::Enter) => self.start_game(),
                Key::Named(NamedKey::Escape) => ctx.request_quit(),
                Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
                _ => {}
            },
            AppState::Playing => match input.event.logical_key {
                Key::Named(NamedKey::Escape) => self.app_state = AppState::StartMenu,
                Key::Character(ref s) if s == "q" || s == "Q" => {
                    self.app_state = AppState::StartMenu
                }
                Key::Character(ref s) if s == " " => self.start_game(),
                Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
                _ => {}
            },
            AppState::GameOverSummary => match input.event.logical_key {
                Key::Character(ref s) if s == "r" || s == "R" || s == " " => self.start_game(),
                Key::Character(ref s) if s == "m" || s == "M" => {
                    self.app_state = AppState::StartMenu
                }
                Key::Named(NamedKey::Escape) => self.app_state = AppState::StartMenu,
                Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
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
        if self.app_state != AppState::Playing || self.current_is_ai() {
            return Ok(());
        }
        if button == MouseButton::Left
            && let Some(pit) = layout::hit_test((x, y))
            && self.game.is_legal_move(pit)
        {
            self.apply_move(pit);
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
        self.hover_pit = if self.app_state == AppState::Playing {
            layout::hit_test((x, y))
        } else {
            None
        };
        Ok(())
    }
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("mancala", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Mancala"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    event::run(ctx, event_loop, MancalaApp::new())
}
