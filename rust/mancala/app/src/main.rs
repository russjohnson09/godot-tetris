//! Mancala (Kalah) ggez front-end.
//!
//! All rules decisions live in `mancala_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state. Each side can be human or the greedy AI
//! (toggled from the start menu), so a game can be played, watched,
//! or demoed AI-versus-AI.

mod hand;
mod layout;
mod render;
mod sound;

use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use mancala_core::{MancalaGame, MoveOutcome, Player, best_move};

/// Pause before an AI move, so AI-versus-AI games stay watchable.
const AI_MOVE_DELAY: f32 = 0.6;
/// Seconds the sowing hand takes to glide from one pit to the next
/// — one seed per 1/2 second. A seed drops (and clacks) only when
/// the hand arrives over its pit; after the last seed the hand
/// rests over the final pit for one more interval before the move
/// resolves. See `hand` and `step_sowing`/`finish_sowing`.
const SOW_INTERVAL: f32 = 0.5;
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
    /// The sowing hand gliding from pit to pit (`None` unless a move
    /// is being sowed); each leg takes [`SOW_INTERVAL`] seconds.
    hand: Option<hand::HandAnimation>,
    /// Synthesized clack played as each seed drops into a pit.
    seed_sound: sound::SeedSound,
}

impl MancalaApp {
    fn new(ctx: &Context) -> MancalaApp {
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
            hand: None,
            seed_sound: sound::SeedSound::new(ctx),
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
        self.hand = None;
        self.app_state = AppState::Playing;
    }

    /// Start sowing `pit` for the current player: pick the seeds up
    /// and send the hand gliding from that pit towards the next one.
    /// Each seed drops when the hand arrives over its pit, and the
    /// move resolves after a short rest over the final pit — see
    /// `update_hand`/`step_sowing`/`finish_sowing`.
    fn apply_move(&mut self, pit: usize) {
        if self.game.begin_move(pit).is_err() {
            return;
        }
        self.hover_pit = None;
        self.ai_timer = 0.0;
        self.start_hand();
    }

    /// Spawn the hand over the source pit, aimed at the pit the
    /// first seed will drop into.
    fn start_hand(&mut self) {
        let (Some(source), Some(target)) = (self.game.sow_position(), self.game.next_sowing_pit())
        else {
            self.hand = None;
            return;
        };
        let glide = hand::HandAnimation::new(
            layout::index_center(source),
            layout::index_center(target),
            SOW_INTERVAL,
        );
        self.hand = Some(glide);
    }

    /// Advance the hand glide; on arrival drop the seed there.
    fn update_hand(&mut self, dt: f32) {
        let arrived = self.hand.as_mut().is_some_and(|hand| hand.update(dt));
        if arrived {
            self.on_hand_arrived();
        }
    }

    /// The hand reached its pit: drop/resolve that step, then aim
    /// the hand at the following pit (or rest it where it is once
    /// the hand is empty, so the resolution lands a beat later).
    fn on_hand_arrived(&mut self) {
        self.step_sowing();
        self.aim_hand_at_next_pit();
    }

    fn aim_hand_at_next_pit(&mut self) {
        if !self.game.is_sowing() {
            self.hand = None;
            return;
        }
        let target = self
            .game
            .next_sowing_pit()
            .or_else(|| self.game.sow_position());
        if let (Some(hand), Some(target)) = (&mut self.hand, target) {
            hand.start_leg(layout::index_center(target));
        }
    }

    /// Hand position for rendering, while a move is being sowed.
    fn hand_view(&self) -> Option<render::HandView> {
        self.hand.as_ref().map(|hand| render::HandView {
            position: hand.position(),
            seeds: self.game.seeds_in_hand(),
            player: self.game.current_player,
        })
    }

    /// One sowing step, called when the hand arrives over a pit:
    /// drop the next seed into the following pit (moving the
    /// last-pit marker with it and playing the seed-drop clack), or
    /// resolve the move once the hand is empty.
    fn step_sowing(&mut self) {
        match self.game.sow_next_seed() {
            Some(landed) => {
                self.last_pit = Some(landed);
                self.seed_sound.play();
            }
            None => self.finish_sowing(),
        }
    }

    /// Resolve a fully sown move and update the feedback state:
    /// capture/free-turn message, and the jump to the summary screen
    /// when the game ends.
    fn finish_sowing(&mut self) {
        let mover = self.game.current_player;
        let Some(outcome) = self.game.finish_move() else {
            return;
        };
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
            self.hand = None;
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

        if self.game.is_sowing() {
            // The hand glides pit to pit; a seed drops on arrival.
            self.update_hand(dt);
        } else if self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.current_is_ai()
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
                    hand: self.hand_view(),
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
        if self.app_state != AppState::Playing || self.current_is_ai() || self.game.is_sowing() {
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
    let app = MancalaApp::new(&ctx);
    event::run(ctx, event_loop, app)
}
