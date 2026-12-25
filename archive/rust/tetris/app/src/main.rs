use ggez::{
    audio::{SoundData, SoundSource, Source},
    event::{self, EventHandler},
    graphics::{
        Canvas, Color, DrawMode, DrawParam, Image, ImageEncodingFormat, ImageFormat, Mesh, Rect,
        ScreenImage, Text,
    },
    input::keyboard::{KeyCode, KeyInput},
    winit::keyboard::PhysicalKey,
    Context, ContextBuilder, GameResult,
};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use tetris_core::{Game, GameEvent, GameSnapshot, BOARD_HEIGHT, BOARD_WIDTH};
mod ai;
use ai::AI;

const CELL_SIZE: f32 = 32.0;
const SIDEBAR_WIDTH: f32 = 180.0;
const PREVIEW_CELL_SIZE: f32 = 20.0;

const LOGICAL_WIDTH: f32 = BOARD_WIDTH as f32 * CELL_SIZE + SIDEBAR_WIDTH;
const LOGICAL_HEIGHT: f32 = BOARD_HEIGHT as f32 * CELL_SIZE;

/// Environment variable that turns a run into a screenshot capture:
/// when set to an output PNG path, the app seeds a few demo moves,
/// draws a few frames, renders one frame off-screen, saves it to
/// that path, and quits. See `capture_screenshot`.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// text are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;
/// Pieces settled instantly in screenshot mode, spread across the
/// bottom of the board, so the capture shows a populated game.
const SCREENSHOT_PIECES: usize = 8;

const SHAPE_COLORS: [(u8, u8, u8); 7] = [
    (70, 200, 230), // I - Cyan
    (240, 220, 50), // O - Yellow
    (175, 90, 220), // T - Purple
    (80, 220, 100), // S - Green
    (235, 70, 70),  // Z - Red
    (60, 100, 240), // J - Blue
    (240, 150, 50), // L - Orange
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
    is_demo_mode: bool,
    demo_accumulator: f32,
    /// Destination PNG when [`SCREENSHOT_ENV_VAR`] requested a
    /// screenshot at startup; `None` in normal play.
    screenshot_path: Option<PathBuf>,
    /// Frames drawn so far, used to time the screenshot capture.
    screenshot_frames: u32,
    /// Off-screen image rendered in the previous frame whose PNG
    /// is read back on the next draw — ggez only submits a frame's
    /// GPU commands when the frame ends, so the pixels cannot be
    /// read in the same frame they were drawn.
    pending_screenshot: Option<(Image, PathBuf)>,
}

impl App {
    fn new(ctx: &Context) -> GameResult<Self> {
        let (sender, events) = mpsc::channel();
        let game = Game::new(sender);

        // Game::new sends the initial state.
        let displayed_state = game.snapshot();

        let sound_1 = Source::from_data(
            ctx,
            SoundData::from_bytes(include_bytes!("../sound_1.wav"))?,
        )?;
        let sound_2 = Source::from_data(
            ctx,
            SoundData::from_bytes(include_bytes!("../sound_2.wav"))?,
        )?;
        let sound_3 = Source::from_data(
            ctx,
            SoundData::from_bytes(include_bytes!("../sound_3.wav"))?,
        )?;
        let sound_4 = Source::from_data(
            ctx,
            SoundData::from_bytes(include_bytes!("../sound_4.wav"))?,
        )?;

        let line_clear_sounds = [sound_1, sound_2, sound_3, sound_4];
        let game_over_sound = Source::from_data(
            ctx,
            SoundData::from_bytes(include_bytes!("../game_over.wav"))?,
        )?;
        let anticipatory_sound = Source::from_data(
            ctx,
            SoundData::from_bytes(include_bytes!("../anticipatory.wav"))?,
        )?;

        let mut app = Self {
            game,
            events,
            displayed_state,
            line_clear_sounds,
            game_over_sound,
            anticipatory_sound,
            is_game_over: false,
            is_demo_mode: true,
            demo_accumulator: 0.0,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        };
        if app.screenshot_path.is_some() {
            app.seed_screenshot_board();
        }
        Ok(app)
    }

    /// Settles [`SCREENSHOT_PIECES`] pieces instantly, spread
    /// across the bottom, so a screenshot shows a populated board
    /// rather than the opening position. Deliberate placement via
    /// core moves only: demo-mode AI steps move the falling piece
    /// one cell at a time and can oscillate without ever locking
    /// it, and a centre tower would end the seeded game.
    fn seed_screenshot_board(&mut self) {
        // Spawn x is always 3; targets spread pieces over the width.
        let targets = [0, 7, 2, 5, 1, 8, 3, 6];
        let rotations = [0, 1, 0, 2, 0, 1, 0, 1];
        for piece in 0..SCREENSHOT_PIECES {
            place_current_piece(&mut self.game, targets[piece], rotations[piece]);
        }
        self.displayed_state = self.game.snapshot();
    }

    /// Renders one frame into an off-screen RGBA image and stashes
    /// it for [`Self::finish_screenshot`] on the next draw. The
    /// read-back must wait a frame: ggez records every canvas of a
    /// frame into one command encoder and submits it as the frame
    /// ends, so reading the image in the same frame would copy
    /// out the still-empty texture. Rendering off-screen (rather
    /// than reading back the window) keeps the capture identical
    /// on windowed and headless (Xvfb) runs.
    fn capture_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some(destination) = self.screenshot_path.take() else {
            return Ok(());
        };
        // `ScreenImage::new` bakes in Bgra8UnormSrgb, which `Image::encode`
        // rejects — `new_raw` keeps the PNG-encodable Rgba8UnormSrgb.
        let mut screen = ScreenImage::new_raw(ctx, ImageFormat::Rgba8UnormSrgb, 1.0, 1.0, 1);
        let image = screen.image(ctx);
        let mut canvas = Canvas::from_screen_image(ctx, &mut screen, Color::from_rgb(18, 18, 24));
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)?;
        self.pending_screenshot = Some((image, destination));
        Ok(())
    }

    /// Encodes the previous frame's off-screen image as PNG,
    /// copies it to the requested destination, and quits.
    fn finish_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some((image, destination)) = self.pending_screenshot.take() else {
            return Ok(());
        };
        image.encode(ctx, ImageEncodingFormat::Png, "/screenshot.png")?;
        copy_screenshot(ctx, &destination)?;
        ctx.request_quit();
        Ok(())
    }

    fn receive_events(&mut self) {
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
                self.game_over_sound.stop();
                self.game_over_sound.play();
            } else {
                if has_anticipatory {
                    self.anticipatory_sound.stop();
                    self.anticipatory_sound.play();
                }
                if max_cleared_count > 0 {
                    let idx = (max_cleared_count - 1).min(3);
                    self.line_clear_sounds[idx].stop();
                    self.line_clear_sounds[idx].play();
                }
            }
            if let Some(ref event) = latest_event {
                println!("{event:?} (drained {count_events} events)");
            }
            self.displayed_state = self.game.snapshot();
        }
    }

    /// Draws the current frame onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot).
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        canvas.set_screen_coordinates(Rect::new(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT));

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
                DrawParam::default().dest([x as f32 * CELL_SIZE, y as f32 * CELL_SIZE]),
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
            canvas,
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
        } else if self.is_demo_mode {
            let demo_text = Text::new("DEMO MODE\nPress Enter to Play");
            canvas.draw(
                &demo_text,
                DrawParam::default()
                    .dest([10.0, 10.0])
                    .color(Color::from_rgba(255, 255, 255, 180)),
            );
        }

        Ok(())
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
    let border = Mesh::new_rectangle(ctx, DrawMode::stroke(2.0), sidebar, Color::WHITE)?;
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
                Rect::new(0.0, 0.0, PREVIEW_CELL_SIZE - 1.0, PREVIEW_CELL_SIZE - 1.0),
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
        if self.is_demo_mode {
            self.demo_accumulator += elapsed_seconds;
            if self.demo_accumulator >= 0.2 {
                self.demo_accumulator = 0.0;
                // Simple AI actions in demo mode using AI heuristic:
                AI::make_move(&mut self.game);
            }
        }
        self.game.tick(elapsed_seconds);
        if self.is_game_over && self.is_demo_mode {
            // If game over in demo mode, restart demo automatically
            let (sender, events) = mpsc::channel();
            self.game = Game::new(sender);
            self.events = events;
            self.displayed_state = self.game.snapshot();
            self.is_game_over = false;
        }
        self.receive_events();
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
        let mut canvas = Canvas::from_frame(ctx, Color::from_rgb(18, 18, 24));
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: KeyInput,
        _repeated: bool,
    ) -> GameResult {
        if self.is_demo_mode {
            if matches!(
                input.event.physical_key,
                PhysicalKey::Code(KeyCode::Enter) | PhysicalKey::Code(KeyCode::Space)
            ) {
                let (sender, events) = mpsc::channel();
                self.game = Game::new(sender);
                self.events = events;
                self.displayed_state = self.game.snapshot();
                self.is_game_over = false;
                self.is_demo_mode = false;
            }
            return Ok(());
        }

        if self.is_game_over {
            if matches!(
                input.event.physical_key,
                PhysicalKey::Code(KeyCode::Enter) | PhysicalKey::Code(KeyCode::Space)
            ) {
                let (sender, events) = mpsc::channel();
                self.game = Game::new(sender);
                self.events = events;
                self.displayed_state = self.game.snapshot();
                self.is_game_over = false;
            }
            return Ok(());
        }

        match input.event.physical_key {
            PhysicalKey::Code(KeyCode::ArrowLeft) => self.game.move_by(-1, 0),
            PhysicalKey::Code(KeyCode::ArrowRight) => self.game.move_by(1, 0),
            PhysicalKey::Code(KeyCode::ArrowDown) => self.game.move_by(0, 1),
            PhysicalKey::Code(KeyCode::ArrowUp) => self.game.rotate_clockwise(),
            PhysicalKey::Code(KeyCode::KeyZ) => self.game.rotate_counterclockwise(),
            PhysicalKey::Code(KeyCode::KeyC) => self.game.hold_piece(),
            PhysicalKey::Code(KeyCode::KeyT) => self.game.toggle_debug_line_blocks(),
            PhysicalKey::Code(KeyCode::KeyL) => self.game.make_next_line_blocks(10),
            _ => {}
        }

        self.receive_events();
        Ok(())
    }
}

/// Number of locked (non-falling) cells in a snapshot of `game`.
fn settled_cells(game: &Game) -> usize {
    game.snapshot().cells.iter().filter(|cell| !cell.2).count()
}

/// Rotates the falling piece, slides it towards `target_x`
/// (bounded, so a blocked move can never spin forever), and drops
/// it until it locks.
fn place_current_piece(game: &mut Game, target_x: i32, rotations: usize) {
    for _ in 0..rotations {
        game.rotate_clockwise();
    }
    for _ in 0..BOARD_WIDTH {
        if game.x >= target_x {
            break;
        }
        game.move_by(1, 0);
    }
    for _ in 0..BOARD_WIDTH {
        if game.x <= target_x {
            break;
        }
        game.move_by(-1, 0);
    }
    drop_current_piece(game);
}

/// Moves the falling piece down until it locks (a blocked downward
/// move locks it in the core, changing the settled cell count).
fn drop_current_piece(game: &mut Game) {
    let settled_before = settled_cells(game);
    for _ in 0..=BOARD_HEIGHT {
        game.move_by(0, 1);
        if settled_cells(game) != settled_before {
            break;
        }
    }
}

/// Output path requested via [`SCREENSHOT_ENV_VAR`], if set non-empty.
fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Writes the PNG that `Image::encode` stored in ggez's filesystem
/// to the requested destination, creating parent directories as
/// needed, so a missing screenshot fails the run instead of
/// exiting cleanly. Reading it back through `ctx.fs` avoids
/// depending on which platform directory ggez writes to.
fn copy_screenshot(ctx: &Context, destination: &Path) -> GameResult {
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let encoded = ctx.fs.read("/screenshot.png")?;
    std::fs::write(destination, encoded)?;
    println!("Screenshot saved to {}", destination.display());
    Ok(())
}

//Run the executable as ./tetris_events 1.5, or use cargo run -- 1.5. The draw loop's existing positions and sizes stay unchanged.
// Tier B front ends allow `expect` in main startup per docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#[allow(clippy::expect_used)]
fn main() -> GameResult {
    let scale: f32 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "1.0".to_string())
        .parse()
        .expect("usage: tetris_events [scale], where scale is a positive number");
    assert!(
        scale.is_finite() && scale > 0.0,
        "scale must be finite and positive"
    );

    let _board_pixel_width = BOARD_WIDTH as f32 * CELL_SIZE;
    let _window_width = _board_pixel_width + SIDEBAR_WIDTH;
    let _window_height = BOARD_HEIGHT as f32 * CELL_SIZE;

    let (ctx, event_loop) = ContextBuilder::new("tetris_events", "example")
        .window_setup(ggez::conf::WindowSetup::default().title("Tetris events"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(LOGICAL_WIDTH * scale, LOGICAL_HEIGHT * scale),
        )
        .build()?;

    let app = App::new(&ctx)?;
    event::run(ctx, event_loop, app)
}
