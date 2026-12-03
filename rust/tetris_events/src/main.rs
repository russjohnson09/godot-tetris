mod core;

use std::sync::mpsc::{self, Receiver};

use ggez::{
    event::{self, EventHandler},
    graphics::{self, Canvas, Color, DrawMode, DrawParam, Mesh, Rect},
    input::keyboard::{KeyCode, KeyInput},
    Context, ContextBuilder, GameResult,
};

use crate::core::{Game, GameEvent, PiecePosition};

const CELL_SIZE: f32 = 32.0;

struct App {
    game: Game,
    events: Receiver<GameEvent>,
    displayed_piece: PiecePosition,
    fall_timer: f32,
}

impl App {
    fn new() -> Self {
        let (sender, events) = mpsc::channel();
        let game = Game::new(sender);
        let displayed_piece = game.position();

        Self {
            game,
            events,
            displayed_piece,
            fall_timer: 0.0,
        }
    }

    fn receive_events(&mut self) {
        // Drain every pending event, so quick movements aren't lost.
        while let Ok(event) = self.events.try_recv() {
            match event {
                GameEvent::PieceMoved(position) => {
                    self.displayed_piece = position;
                }
            }
        }
    }
}

impl EventHandler for App {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.fall_timer += ctx.time.delta().as_secs_f32();

        if self.fall_timer >= 0.5 {
            self.fall_timer = 0.0;
            self.game.move_by(0, 1);
        }

        // The display state changes only in response to core events.
        self.receive_events();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::from_rgb(18, 18, 24));

        let block = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            Rect::new(0.0, 0.0, CELL_SIZE - 1.0, CELL_SIZE - 1.0),
            Color::from_rgb(70, 200, 230),
        )?;

        for &(x, y) in &self.displayed_piece.blocks {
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
    let (ctx, event_loop) = ContextBuilder::new("tetris_events", "example")
        .window_setup(ggez::conf::WindowSetup::default().title("Tetris events"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(10.0 * CELL_SIZE, 20.0 * CELL_SIZE))
        .build()?;

    event::run(ctx, event_loop, App::new())
}
