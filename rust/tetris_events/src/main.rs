mod core;

use std::sync::mpsc::{self, Receiver};

use ggez::{
    event::{self, EventHandler},
    graphics::{self, Canvas, Color, DrawMode, DrawParam, Mesh, Rect},
    input::keyboard::{KeyCode, KeyInput},
    Context, ContextBuilder, GameResult,
};

use crate::core::{Game, GameEvent, GameSnapshot, BOARD_HEIGHT, BOARD_WIDTH};

const CELL_SIZE: f32 = 32.0;
const FALL_INTERVAL: f32 = 0.5;

struct App {
    game: Game,
    events: Receiver<GameEvent>,
    displayed_state: GameSnapshot,
    fall_timer: f32,
}

impl App {
    fn new() -> Self {
        let (sender, events) = mpsc::channel();
        let game = Game::new(sender);

        // Game::new sends its initial snapshot. Drain it so the display
        // begins in sync with the core state.
        let displayed_state = match events.try_recv() {
            Ok(GameEvent::StateChanged(snapshot)) => snapshot,
            Err(_) => game.snapshot(),
        };

        Self {
            game,
            events,
            displayed_state,
            fall_timer: 0.0,
        }
    }

    fn receive_events(&mut self) {
        while let Ok(GameEvent::StateChanged(snapshot)) = self.events.try_recv() {
            self.displayed_state = snapshot;
        }
    }
}

impl EventHandler for App {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.fall_timer += ctx.time.delta().as_secs_f32();

        if self.fall_timer >= FALL_INTERVAL {
            self.fall_timer = 0.0;
            self.game.move_by(0, 1);
        }

        self.receive_events();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::from_rgb(18, 18, 24));

        for &(x, y, is_falling) in &self.displayed_state.cells {
            let color = if is_falling {
                Color::from_rgb(70, 200, 230)
            } else {
                Color::from_rgb(230, 170, 60)
            };

            let block = Mesh::new_rectangle(
                ctx,
                DrawMode::fill(),
                Rect::new(0.0, 0.0, CELL_SIZE - 1.0, CELL_SIZE - 1.0),
                color,
            )?;

            canvas.draw(
                &block,
                DrawParam::default().dest([
                    x as f32 * CELL_SIZE,
                    y as f32 * CELL_SIZE,
                ]),
            );
        }

        canvas.finish(ctx)
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> GameResult {
        match input.keycode {
            Some(KeyCode::Left) => self.game.move_by(-1, 0),
            Some(KeyCode::Right) => self.game.move_by(1, 0),
            Some(KeyCode::Down) => self.game.move_by(0, 1),
            _ => {}
        }

        self.receive_events();
        Ok(())
    }
}

fn main() -> GameResult {
    let window_width = BOARD_WIDTH as f32 * CELL_SIZE;
    let window_height = BOARD_HEIGHT as f32 * CELL_SIZE;

    let (ctx, event_loop) = ContextBuilder::new("tetris_events", "example")
        .window_setup(
            ggez::conf::WindowSetup::default().title("Tetris events"),
        )
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(window_width, window_height),
        )
        .build()?;

    event::run(ctx, event_loop, App::new())
}
