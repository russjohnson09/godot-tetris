// mod tetris_events;

use std::sync::mpsc::{self, Receiver};

use ggez::{
    event::{self, EventHandler},
    graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text},
    input::keyboard::{KeyCode, KeyInput},
    Context, ContextBuilder, GameResult,
};

use tetris_events::{Game, GameEvent, GameSnapshot, BOARD_HEIGHT, BOARD_WIDTH};

const CELL_SIZE: f32 = 32.0;
const SIDEBAR_WIDTH: f32 = 180.0;
const PREVIEW_CELL_SIZE: f32 = 20.0;

const LOGICAL_WIDTH: f32 = BOARD_WIDTH as f32 * CELL_SIZE + SIDEBAR_WIDTH;
const LOGICAL_HEIGHT: f32 = BOARD_HEIGHT as f32 * CELL_SIZE;
// const SCALE: f32 = 1.5;
// const SCALE: f32 = 2.0;

struct App {
    game: Game,
    events: Receiver<GameEvent>,
    displayed_state: GameSnapshot,
}

impl App {
    fn new() -> Self {
        let (sender, events) = mpsc::channel();
        let game = Game::new(sender);

        // Game::new sends the initial state.
        let displayed_state = game.snapshot();

        Self {
            game,
            events,
            displayed_state,
        }
    }


    fn receive_events(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            println!("{event:?}");
            self.displayed_state = self.game.snapshot();
        }
    }

}

fn draw_sidebar(
    ctx: &mut Context,
    canvas: &mut Canvas,
    sidebar: Rect,
    score: u32,
    held_cells: Option<&[(usize, usize)]>,
) -> GameResult {
    let border = Mesh::new_rectangle(
        ctx,
        DrawMode::stroke(2.0),
        sidebar,
        Color::WHITE,
    )?;
    canvas.draw(&border, DrawParam::default());

    let score_text = Text::new(format!("Score\n{score}"));
    canvas.draw(
        &score_text,
        DrawParam::default()
            .dest([sidebar.x + 20.0, sidebar.y + 24.0])
            .color(Color::WHITE),
    );

    let hold_label = Text::new("Hold");
    canvas.draw(
        &hold_label,
        DrawParam::default()
            .dest([sidebar.x + 20.0, sidebar.y + 90.0])
            .color(Color::WHITE),
    );

    if let Some(cells) = held_cells {
        let preview_x = sidebar.x + 20.0;
        let preview_y = sidebar.y + 120.0;

        for &(x, y) in cells {
            let block = Mesh::new_rectangle(
                ctx,
                DrawMode::fill(),
                Rect::new(
                    0.0,
                    0.0,
                    PREVIEW_CELL_SIZE - 1.0,
                    PREVIEW_CELL_SIZE - 1.0,
                ),
                Color::from_rgb(70, 200, 230),
            )?;

            canvas.draw(
                &block,
                DrawParam::default().dest([
                    preview_x + x as f32 * PREVIEW_CELL_SIZE,
                    preview_y + y as f32 * PREVIEW_CELL_SIZE,
                ]),
            );
        }
    }

    Ok(())
}

impl EventHandler for App {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let elapsed_seconds = ctx.time.delta().as_secs_f32();
        self.game.tick(elapsed_seconds);
        self.receive_events();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::from_rgb(18, 18, 24));
        canvas.set_screen_coordinates(Rect::new(
            0.0,
            0.0,
            LOGICAL_WIDTH,
            LOGICAL_HEIGHT,
        ));

        // Draw the board. Board cell coordinates are independent of the sidebar.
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

        // Draw the sidebar separately from the board.
        let board_pixel_width = BOARD_WIDTH as f32 * CELL_SIZE;
        let sidebar = Rect::new(
            board_pixel_width,
            0.0,
            SIDEBAR_WIDTH,
            BOARD_HEIGHT as f32 * CELL_SIZE,
        );

        draw_sidebar(
            ctx,
            &mut canvas,
            sidebar,
            self.displayed_state.score,
            self.displayed_state.held_cells.as_deref(),
        )?;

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
            Some(KeyCode::Up) => self.game.rotate_clockwise(),
            Some(KeyCode::Z) => self.game.rotate_counterclockwise(),
            Some(KeyCode::C) => self.game.hold_piece(),
            _ => {}
        }

        self.receive_events();
        Ok(())
    }
}

//Run the executable as ./tetris_events 1.5, or use cargo run -- 1.5. The draw loop’s existing positions and sizes stay unchanged.
fn main() -> GameResult {

    let scale: f32 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1.0".to_string())
        .parse()
        .expect("usage: tetris_events [scale], where scale is a positive number");
    assert!(scale.is_finite() && scale > 0.0, "scale must be finite and positive");


    let board_pixel_width = BOARD_WIDTH as f32 * CELL_SIZE;
    let window_width = board_pixel_width + SIDEBAR_WIDTH;
    let window_height = BOARD_HEIGHT as f32 * CELL_SIZE;

    let (ctx, event_loop) = ContextBuilder::new("tetris_events", "example")
        .window_setup(
            ggez::conf::WindowSetup::default().title("Tetris events"),
        )
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(LOGICAL_WIDTH * scale, LOGICAL_HEIGHT * scale),
        )
        .build()?;

    event::run(ctx, event_loop, App::new())
}
