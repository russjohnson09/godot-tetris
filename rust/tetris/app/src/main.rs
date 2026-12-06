use std::sync::mpsc::{self, Receiver};
use std::io::Cursor;
use ggez::{
    audio::{SoundData, SoundSource, Source},
    event::{self, EventHandler},
    graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text},
    input::keyboard::{KeyCode, KeyInput},
    Context, ContextBuilder, GameResult,
};

use tetris_core::{Game, GameEvent, GameSnapshot, BOARD_HEIGHT, BOARD_WIDTH};

const CELL_SIZE: f32 = 32.0;
const SIDEBAR_WIDTH: f32 = 180.0;
const PREVIEW_CELL_SIZE: f32 = 20.0;

const LOGICAL_WIDTH: f32 = BOARD_WIDTH as f32 * CELL_SIZE + SIDEBAR_WIDTH;
const LOGICAL_HEIGHT: f32 = BOARD_HEIGHT as f32 * CELL_SIZE;

const SHAPE_COLORS: [(u8, u8, u8); 7] = [
    (70, 200, 230),  // I - Cyan
    (240, 220, 50),  // O - Yellow
    (175, 90, 220),  // T - Purple
    (80, 220, 100),  // S - Green
    (235, 70, 70),   // Z - Red
    (60, 100, 240),  // J - Blue
    (240, 150, 50),  // L - Orange
];
// const SCALE: f32 = 1.5;
// const SCALE: f32 = 2.0;

struct App {
    game: Game,
    events: Receiver<GameEvent>,
    displayed_state: GameSnapshot,
    line_clear_sounds: [Source; 4],
    game_over_sound: Source,
    anticipatory_sound: Source,
    is_game_over: bool,
}

impl App {
    fn new(ctx: &Context) -> GameResult<Self> {
        let (sender, events) = mpsc::channel();
        let game = Game::new(sender);

        // Game::new sends the initial state.
        let displayed_state = game.snapshot();

        // Generate distinct in-memory WAV sounds for 1, 2, 3, and 4 line clears
        let sample_rate = 44100;
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut make_wav = |freqs: &[f32], note_duration: f32| -> GameResult<Source> {
            let mut cursor = Cursor::new(Vec::new());
            let num_samples_per_note = (sample_rate as f32 * note_duration) as usize;
            {
                let mut writer = hound::WavWriter::new(&mut cursor, spec).unwrap();
                for &frequency in freqs {
                    for i in 0..num_samples_per_note {
                        let t = i as f32 / sample_rate as f32;
                        let envelope = 1.0 - (i as f32 / num_samples_per_note as f32);
                        let sine = (t * frequency * std::f32::consts::TAU).sin();
                        let value = (sine * (i16::MAX as f32 / 4.0) * envelope) as i16;
                        writer.write_sample(value).unwrap();
                    }
                }
                writer.finalize().unwrap();
            }
            let wav_bytes = cursor.into_inner();
            let sound_data = SoundData::from_bytes(&wav_bytes);
            Ok(Source::from_data(ctx, sound_data)?)
        };

        let sound_1 = make_wav(&[523.25, 659.25], 0.08)?;
        let sound_2 = make_wav(&[523.25, 659.25, 783.99], 0.08)?;
        let sound_3 = make_wav(&[523.25, 659.25, 783.99, 1046.50], 0.08)?;
        let sound_4 = make_wav(&[523.25, 659.25, 783.99, 1046.50, 1318.51], 0.1)?;

        let line_clear_sounds = [sound_1, sound_2, sound_3, sound_4];
        // Sad sounding jingle: falling/descending notes with longer duration / lower frequencies
        let game_over_sound = make_wav(&[220.0, 196.0, 164.81, 130.81], 0.35)?;
        // Anticipatory jingle: rising encouraging notes
        let anticipatory_sound = make_wav(&[440.0, 554.37, 659.25, 880.0], 0.1)?;

        Ok(Self {
            game,
            events,
            displayed_state,
            line_clear_sounds,
            game_over_sound,
            anticipatory_sound,
            is_game_over: false,
        })
    }


    fn receive_events(&mut self, ctx: &Context) {
        let mut latest_event = None;
        let mut count_events = 0;
        let mut max_cleared_count = 0;
        let mut has_game_over = false;
        let mut has_anticipatory = false;
        while let Ok(event) = self.events.try_recv() {
            count_events += 1;
            match event {
                GameEvent::RowsCleared(count) => {
                    if count > max_cleared_count {
                        max_cleared_count = count;
                    }
                }
                GameEvent::GameOver => {
                    has_game_over = true;
                }
                GameEvent::AnticipatoryJingle => {
                    has_anticipatory = true;
                }
                _ => {}
            }
            latest_event = Some(event);
        }
        if count_events > 0 {
            if has_game_over {
                self.is_game_over = true;
                let _ = self.game_over_sound.stop(ctx);
                let _ = self.game_over_sound.play(ctx);
            } else {
                if has_anticipatory {
                    let _ = self.anticipatory_sound.stop(ctx);
                    let _ = self.anticipatory_sound.play(ctx);
                }
                if max_cleared_count > 0 {
                    let idx = (max_cleared_count - 1).min(3);
                    let _ = self.line_clear_sounds[idx].stop(ctx);
                    let _ = self.line_clear_sounds[idx].play(ctx);
                }
            }
            if let Some(ref event) = latest_event {
                println!("{event:?} (drained {count_events} events)");
            }
            self.displayed_state = self.game.snapshot();
        }
    }

}

fn draw_sidebar(
    ctx: &mut Context,
    canvas: &mut Canvas,
    sidebar: Rect,
    score: u32,
    high_score: u32,
    held_cells: Option<(usize, Vec<(usize, usize)>)>,
) -> GameResult {
    let border = Mesh::new_rectangle(
        ctx,
        DrawMode::stroke(2.0),
        sidebar,
        Color::WHITE,
    )?;
    canvas.draw(&border, DrawParam::default());

    let score_text = Text::new(format!("Score\n{score}\n\nHigh Score\n{high_score}"));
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
            .dest([sidebar.x + 20.0, sidebar.y + 140.0])
            .color(Color::WHITE),
    );

    if let Some((shape_idx, cells)) = held_cells {
        let preview_x = sidebar.x + 20.0;
        let preview_y = sidebar.y + 170.0;
        let rgb = SHAPE_COLORS[shape_idx % SHAPE_COLORS.len()];
        let color = Color::from_rgb(rgb.0, rgb.1, rgb.2);

        for &(x, y) in &cells {
            let block = Mesh::new_rectangle(
                ctx,
                DrawMode::fill(),
                Rect::new(
                    0.0,
                    0.0,
                    PREVIEW_CELL_SIZE - 1.0,
                    PREVIEW_CELL_SIZE - 1.0,
                ),
                color,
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
        if self.is_game_over {
            return Ok(());
        }
        let elapsed_seconds = ctx.time.delta().as_secs_f32().min(0.1);
        self.game.tick(elapsed_seconds);
        self.receive_events(ctx);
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
        for &(x, y, is_falling, shape_idx) in &self.displayed_state.cells {
            let rgb = SHAPE_COLORS[shape_idx % SHAPE_COLORS.len()];
            let color = if is_falling {
                Color::from_rgb(rgb.0, rgb.1, rgb.2)
            } else {
                // Slightly darker for placed/settled blocks
                Color::from_rgb(
                    (rgb.0 as f32 * 0.6) as u8,
                    (rgb.1 as f32 * 0.6) as u8,
                    (rgb.2 as f32 * 0.6) as u8,
                )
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
            self.displayed_state.high_score,
            self.displayed_state.held_cells.clone(),
        )?;

        if self.is_game_over {
            let overlay = Mesh::new_rectangle(
                ctx,
                DrawMode::fill(),
                Rect::new(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT),
                Color::from_rgba(0, 0, 0, 200),
            )?;
            canvas.draw(&overlay, DrawParam::default());

            let game_over_text = Text::new("GAME OVER\n\nPress Enter to Restart");
            canvas.draw(
                &game_over_text,
                DrawParam::default()
                    .dest([LOGICAL_WIDTH / 2.0 - 80.0, LOGICAL_HEIGHT / 2.0 - 40.0])
                    .color(Color::WHITE),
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
        if self.is_game_over {
            if matches!(input.keycode, Some(KeyCode::Return) | Some(KeyCode::Space)) {
                let (sender, events) = mpsc::channel();
                self.game = Game::new(sender);
                self.events = events;
                self.displayed_state = self.game.snapshot();
                self.is_game_over = false;
            }
            return Ok(());
        }

        match input.keycode {
            Some(KeyCode::Left) => self.game.move_by(-1, 0),
            Some(KeyCode::Right) => self.game.move_by(1, 0),
            Some(KeyCode::Down) => self.game.move_by(0, 1),
            Some(KeyCode::Up) => self.game.rotate_clockwise(),
            Some(KeyCode::Z) => self.game.rotate_counterclockwise(),
            Some(KeyCode::C) => self.game.hold_piece(),
            Some(KeyCode::T) => self.game.toggle_debug_line_blocks(),
            Some(KeyCode::L) => self.game.make_next_line_blocks(10),
            _ => {}
        }

        self.receive_events(_ctx);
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

    let (mut ctx, event_loop) = ContextBuilder::new("tetris_events", "example")
        .window_setup(
            ggez::conf::WindowSetup::default().title("Tetris events"),
        )
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(LOGICAL_WIDTH * scale, LOGICAL_HEIGHT * scale),
        )
        .build()?;

    let app = App::new(&ctx)?;
    event::run(ctx, event_loop, app)
}
