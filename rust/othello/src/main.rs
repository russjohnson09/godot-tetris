mod ai;
mod asset_gen;
mod game;
mod tests;

use game::{Board, Cell, GameState, Player};
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawParam, Image, Mesh, Rect};
use ggez::{Context, ContextBuilder, GameResult};
use rodio::{DeviceSinkBuilder, MixerDeviceSink};
use std::collections::VecDeque;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

/// Environment variable that turns a run into a screenshot capture:
/// when set to an output PNG path, the app draws a few frames of a
/// game already in progress, renders one frame off-screen, saves
/// it to that path, and quits. See `capture_screenshot`.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// piece textures are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;

struct FlipAnimation {
    r: usize,
    c: usize,
    from_player: Player,
    player: Player,
    elapsed: f32,
    duration: f32,
    sound_played: bool,
}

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

struct OthelloApp {
    app_state: AppState,
    black_type: PlayerType,
    white_type: PlayerType,
    board: Board,
    board_image: Image,
    black_image: Image,
    white_image: Image,
    flip_queue: VecDeque<FlipAnimation>,
    _stream_handle: Option<MixerDeviceSink>,
    ai_timer: f32,
    game_over_sound_played: bool,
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

impl OthelloApp {
    pub fn new(_ctx: &mut Context) -> GameResult<OthelloApp> {
        // Ensure assets are generated if missing
        if !std::path::Path::new("assets/board.png").exists()
            || !std::path::Path::new("assets/black_piece.png").exists()
            || !std::path::Path::new("assets/white_piece.png").exists()
        {
            asset_gen::generate_assets();
        }
        if !std::path::Path::new("assets/place.wav").exists()
            || !std::path::Path::new("assets/flip.wav").exists()
            || !std::path::Path::new("assets/jingle.wav").exists()
        {
            asset_gen::generate_sounds();
        }

        let board = Board::new();

        let stream_handle = DeviceSinkBuilder::open_default_sink().ok();

        let board_image = Image::from_path(_ctx, "/board.png")?;
        let black_image = Image::from_path(_ctx, "/black_piece.png")?;
        let white_image = Image::from_path(_ctx, "/white_piece.png")?;

        let mut app = OthelloApp {
            app_state: AppState::StartMenu,
            black_type: PlayerType::Human,
            white_type: PlayerType::Human,
            board,
            board_image,
            black_image,
            white_image,
            flip_queue: VecDeque::new(),
            _stream_handle: stream_handle,
            ai_timer: 0.0,
            game_over_sound_played: false,
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
        };
        // A screenshot should show a game in progress, not the menu.
        if app.screenshot_path.is_some() {
            app.app_state = AppState::Playing;
            app.play_screenshot_moves();
        }
        Ok(app)
    }

    /// Applies the first legal move for whoever is to move, a few
    /// times over, so a screenshot shows more than the four-piece
    /// opening position. Board state only — no flip animations are
    /// queued, so the pieces appear in their final cells at once.
    fn play_screenshot_moves(&mut self) {
        for _ in 0..4 {
            let player = self.board.current_player;
            let Some(&(r, c)) = self.board.get_valid_moves(player).first() else {
                break;
            };
            self.board.make_move(r, c);
        }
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
        let mut screen = graphics::ScreenImage::new_raw(
            ctx,
            Some(graphics::ImageFormat::Rgba8UnormSrgb),
            1.0,
            1.0,
            1,
        );
        let image = screen.image(ctx);
        let mut canvas =
            graphics::Canvas::from_screen_image(ctx, &mut screen, Color::from_rgb(20, 90, 50));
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
        image.encode(ctx, graphics::ImageEncodingFormat::Png, "/screenshot.png")?;
        copy_screenshot(ctx, &destination)?;
        ctx.request_quit();
        Ok(())
    }

    fn play_sound(&self, filename: &str) {
        if let Some(handle) = &self._stream_handle
            && let Ok(file) = File::open(filename)
            && let Ok(source) = rodio::Decoder::new(BufReader::new(file))
        {
            handle.mixer().add(source);
        }
    }

    /// Draws the grid lines over the board.
    fn draw_grid_lines(
        &self,
        ctx: &mut Context,
        canvas: &mut graphics::Canvas,
        start_x: f32,
        start_y: f32,
        board_size: f32,
        cell_size: f32,
    ) -> GameResult {
        for i in 0..=8 {
            let pos = i as f32 * cell_size;
            // Vertical
            let v_line = Mesh::new_line(
                ctx,
                &[
                    ggez::glam::Vec2::new(start_x + pos, start_y),
                    ggez::glam::Vec2::new(start_x + pos, start_y + board_size),
                ],
                1.5,
                Color::BLACK,
            )?;
            canvas.draw(&v_line, DrawParam::default());

            // Horizontal
            let h_line = Mesh::new_line(
                ctx,
                &[
                    ggez::glam::Vec2::new(start_x, start_y + pos),
                    ggez::glam::Vec2::new(start_x + board_size, start_y + pos),
                ],
                1.5,
                Color::BLACK,
            )?;
            canvas.draw(&h_line, DrawParam::default());
        }
        Ok(())
    }

    /// Draws all the pieces and their ongoing flip animations onto the board.
    fn draw_pieces(
        &self,
        canvas: &mut graphics::Canvas,
        start_x: f32,
        start_y: f32,
        cell_size: f32,
    ) {
        for r in 0..8 {
            for c in 0..8 {
                let cx = start_x + c as f32 * cell_size + cell_size / 2.0;
                let cy = start_y + r as f32 * cell_size + cell_size / 2.0;

                // Check if this cell is currently animating
                let mut drawing_animated = false;
                for anim in &self.flip_queue {
                    if anim.r == r && anim.c == c {
                        drawing_animated = true;
                        let progress = (anim.elapsed / anim.duration).clamp(0.0, 1.0);
                        // Scale width from 1.0 down to 0.0 then back to 1.0, or flip visual
                        let scale_x = (1.0 - (progress * std::f32::consts::PI).cos())
                            .abs()
                            .max(0.05);
                        let active_player = if progress < 0.5 {
                            anim.from_player
                        } else {
                            anim.player
                        };
                        let img_to_draw = match active_player {
                            Player::Black => &self.black_image,
                            Player::White => &self.white_image,
                        };

                        let w = cell_size * 0.8;
                        let h = cell_size * 0.8;
                        canvas.draw(
                            img_to_draw,
                            DrawParam::default()
                                .dest(ggez::glam::Vec2::new(cx, cy))
                                .offset(ggez::glam::Vec2::new(0.5, 0.5))
                                .scale(ggez::glam::Vec2::new(
                                    w / img_to_draw.width() as f32 * scale_x,
                                    h / img_to_draw.height() as f32,
                                )),
                        );
                    }
                }

                if drawing_animated {
                    continue;
                }

                match self.board.grid[r][c] {
                    Cell::Piece(Player::Black) => {
                        let size = cell_size * 0.8;
                        canvas.draw(
                            &self.black_image,
                            DrawParam::default()
                                .dest(ggez::glam::Vec2::new(cx, cy))
                                .offset(ggez::glam::Vec2::new(0.5, 0.5))
                                .scale(ggez::glam::Vec2::new(
                                    size / self.black_image.width() as f32,
                                    size / self.black_image.height() as f32,
                                )),
                        );
                    }
                    Cell::Piece(Player::White) => {
                        let size = cell_size * 0.8;
                        canvas.draw(
                            &self.white_image,
                            DrawParam::default()
                                .dest(ggez::glam::Vec2::new(cx, cy))
                                .offset(ggez::glam::Vec2::new(0.5, 0.5))
                                .scale(ggez::glam::Vec2::new(
                                    size / self.white_image.width() as f32,
                                    size / self.white_image.height() as f32,
                                )),
                        );
                    }
                    Cell::Empty => {}
                }
            }
        }
    }

    /// Draws the current screen onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot). The caller
    /// owns `canvas.finish`, so the menu and game-over branches
    /// simply return instead of finishing early.
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        if self.app_state == AppState::StartMenu {
            let mut title_text = graphics::Text::new("OTHELLO");
            title_text.set_scale(48.0);
            canvas.draw(
                &title_text,
                DrawParam::default().dest(ggez::glam::Vec2::new(300.0, 100.0)),
            );

            let black_str = match self.black_type {
                PlayerType::Human => "Black: Human [1]",
                PlayerType::Ai => "Black: AI [1]",
            };
            let mut black_text = graphics::Text::new(black_str);
            black_text.set_scale(24.0);
            canvas.draw(
                &black_text,
                DrawParam::default().dest(ggez::glam::Vec2::new(280.0, 220.0)),
            );

            let white_str = match self.white_type {
                PlayerType::Human => "White: Human [2]",
                PlayerType::Ai => "White: AI [2]",
            };
            let mut white_text = graphics::Text::new(white_str);
            white_text.set_scale(24.0);
            canvas.draw(
                &white_text,
                DrawParam::default().dest(ggez::glam::Vec2::new(280.0, 280.0)),
            );

            let mut start_text = graphics::Text::new("Press ENTER to Start Game");
            start_text.set_scale(28.0);
            canvas.draw(
                &start_text,
                DrawParam::default().dest(ggez::glam::Vec2::new(230.0, 380.0)),
            );

            return Ok(());
        }

        if self.app_state == AppState::GameOverSummary {
            let (black_score, white_score) = self.board.count_pieces();
            let board_size = 480.0;
            let start_x = (800.0 - board_size) / 2.0;
            let start_y = 60.0;
            let cell_size = board_size / 8.0;

            // Draw the board background
            let _board_rect = Rect::new(start_x, start_y, board_size, board_size);
            canvas.draw(
                &self.board_image,
                DrawParam::default()
                    .dest(ggez::glam::Vec2::new(start_x, start_y))
                    .scale(ggez::glam::Vec2::new(
                        board_size / self.board_image.width() as f32,
                        board_size / self.board_image.height() as f32,
                    )),
            );

            // Draw grid lines
            self.draw_grid_lines(ctx, canvas, start_x, start_y, board_size, cell_size)?;
            // Draw pieces
            self.draw_pieces(canvas, start_x, start_y, cell_size);

            // Draw a transparent grey overlay box over the board for better legibility
            let overlay = graphics::Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                Rect::new(start_x, start_y, board_size, board_size),
                Color::from_rgba(80, 80, 80, 160),
            )?;
            canvas.draw(&overlay, DrawParam::default());

            // Draw a grey semi-transparent panel behind the summary text for contrast
            let text_panel = graphics::Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                Rect::new(180.0, 140.0, 440.0, 260.0),
                Color::from_rgba(60, 60, 60, 190),
            )?;
            canvas.draw(&text_panel, DrawParam::default());

            // Draw the summary text on top of the overlay with black outline and white fill
            let summary_str = match self.board.state {
                GameState::GameOver { winner } => match winner {
                    Some(Player::Black) => format!(
                        "Game Over! Black Wins!\nFinal Score - Black: {} | White: {}",
                        black_score, white_score
                    ),
                    Some(Player::White) => format!(
                        "Game Over! White Wins!\nFinal Score - Black: {} | White: {}",
                        black_score, white_score
                    ),
                    None => format!(
                        "Game Over! It's a Draw!\nFinal Score - Black: {} | White: {}",
                        black_score, white_score
                    ),
                },
                _ => format!(
                    "Game Over!\nFinal Score - Black: {} | White: {}",
                    black_score, white_score
                ),
            };

            // Define text variables before drawing
            let mut sum_text = graphics::Text::new(summary_str);
            sum_text.set_scale(28.0);

            let mut opt_text = graphics::Text::new(
                "Press [R] to Restart Same Settings\nPress [M] to Return to Start Menu",
            );
            opt_text.set_scale(24.0);

            // Helper to draw text with black outline + white fill
            fn draw_outlined_text(
                canvas: &mut graphics::Canvas,
                text: &graphics::Text,
                dest: ggez::glam::Vec2,
                fill_color: Color,
                outline_width: f32,
            ) {
                // Draw black outline by offsetting in 8 directions
                for dx in [-outline_width, 0.0, outline_width] {
                    for dy in [-outline_width, 0.0, outline_width] {
                        if dx == 0.0 && dy == 0.0 {
                            continue;
                        }
                        canvas.draw(
                            text,
                            DrawParam::default()
                                .dest(ggez::glam::Vec2::new(dest.x + dx, dest.y + dy))
                                .color(Color::BLACK),
                        );
                    }
                }
                // Draw white fill on top at center
                canvas.draw(text, DrawParam::default().dest(dest).color(fill_color));
            }

            draw_outlined_text(
                canvas,
                &sum_text,
                ggez::glam::Vec2::new(220.0, 180.0),
                Color::WHITE,
                1.5,
            );

            draw_outlined_text(
                canvas,
                &opt_text,
                ggez::glam::Vec2::new(220.0, 300.0),
                Color::WHITE,
                1.5,
            );

            return Ok(());
        }

        let board_size = 480.0;
        let start_x = (800.0 - board_size) / 2.0;
        let start_y = 60.0;
        let cell_size = board_size / 8.0;

        // Draw Board Background
        let _board_rect = Rect::new(start_x, start_y, board_size, board_size);
        canvas.draw(
            &self.board_image,
            DrawParam::default()
                .dest(ggez::glam::Vec2::new(start_x, start_y))
                .scale(ggez::glam::Vec2::new(
                    board_size / self.board_image.width() as f32,
                    board_size / self.board_image.height() as f32,
                )),
        );

        // Draw Grid Lines
        self.draw_grid_lines(ctx, canvas, start_x, start_y, board_size, cell_size)?;

        // Draw Valid Move Indicators
        let valid_moves = if self.board.state == GameState::Playing {
            self.board.get_valid_moves(self.board.current_player)
        } else {
            Vec::new()
        };

        for &(r, c) in &valid_moves {
            let cx = start_x + c as f32 * cell_size + cell_size / 2.0;
            let cy = start_y + r as f32 * cell_size + cell_size / 2.0;
            let indicator = Mesh::new_circle(
                ctx,
                graphics::DrawMode::fill(),
                ggez::glam::Vec2::new(cx, cy),
                cell_size * 0.15,
                0.1,
                Color::from_rgba(0, 0, 0, 80),
            )?;
            canvas.draw(&indicator, DrawParam::default());
        }

        // Draw Pieces
        self.draw_pieces(canvas, start_x, start_y, cell_size);

        // Draw UI Status & Scores
        let (black_score, white_score) = self.board.count_pieces();

        let status_text = match self.board.state {
            GameState::Playing => {
                let player_str = match self.board.current_player {
                    Player::Black => "Black",
                    Player::White => "White",
                };
                format!(
                    "Turn: {} | Black: {}  White: {} | [R]andom Move, [Reset]",
                    player_str, black_score, white_score
                )
            }
            GameState::GameOver { winner } => match winner {
                Some(Player::Black) => format!(
                    "Game Over! Black Wins! (B: {} - W: {}) | [Reset]",
                    black_score, white_score
                ),
                Some(Player::White) => format!(
                    "Game Over! White Wins! (B: {} - W: {}) | [Reset]",
                    black_score, white_score
                ),
                None => format!(
                    "Game Over! It's a Draw! (B: {} - W: {}) | [Reset]",
                    black_score, white_score
                ),
            },
        };

        let mut text = graphics::Text::new(status_text);
        text.set_scale(24.0);
        canvas.draw(
            &text,
            DrawParam::default().dest(ggez::glam::Vec2::new(start_x, 15.0)),
        );

        Ok(())
    }
}

impl EventHandler for OthelloApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();

        // Update animations
        if !self.flip_queue.is_empty() {
            let mut keep_animating = VecDeque::new();
            while let Some(mut anim) = self.flip_queue.pop_front() {
                anim.elapsed += dt;
                if !anim.sound_played && anim.elapsed >= 0.0 {
                    anim.sound_played = true;
                    self.play_sound("assets/flip.wav");
                }
                if anim.elapsed < anim.duration {
                    keep_animating.push_back(anim);
                } else {
                    // Apply final state of animation
                    self.board.grid[anim.r][anim.c] = Cell::Piece(anim.player);
                }
            }
            self.flip_queue = keep_animating;
        }

        // Play the finished jingle once when the game is over and all flips are done.
        if !self.game_over_sound_played
            && matches!(self.board.state, GameState::GameOver { .. })
            && self.flip_queue.is_empty()
        {
            self.game_over_sound_played = true;
            self.play_sound("assets/jingle.wav");
        }

        // Handle AI turn if app_state is Playing
        if self.app_state == AppState::Playing
            && self.flip_queue.is_empty()
            && self.board.state == GameState::Playing
        {
            let current_type = match self.board.current_player {
                Player::Black => self.black_type,
                Player::White => self.white_type,
            };

            if current_type == PlayerType::Ai {
                self.ai_timer += dt;
                if self.ai_timer >= 0.5 {
                    self.ai_timer = 0.0;
                    if let Some((r, c)) =
                        ai::Ai::get_best_move(&self.board, self.board.current_player)
                    {
                        let player = self.board.current_player;
                        let flipped = self.board.get_flipped_pieces(r, c, player);
                        if !flipped.is_empty() {
                            let mut sorted_flipped = flipped;
                            sorted_flipped.sort_by(|a, b| {
                                let da = (a.0 as isize - r as isize).abs()
                                    + (a.1 as isize - c as isize).abs();
                                let db = (b.0 as isize - r as isize).abs()
                                    + (b.1 as isize - c as isize).abs();
                                da.cmp(&db)
                            });

                            self.play_sound("assets/place.wav");

                            let mut delay = 0.05;
                            for (fr, fc) in sorted_flipped {
                                let from_player = match self.board.grid[fr][fc] {
                                    Cell::Piece(p) => p,
                                    Cell::Empty => player.opponent(),
                                };
                                self.flip_queue.push_back(FlipAnimation {
                                    r: fr,
                                    c: fc,
                                    from_player,
                                    player,
                                    elapsed: -delay,
                                    duration: 0.2,
                                    sound_played: false,
                                });
                                delay += 0.08;
                            }

                            self.board.make_move(r, c);
                        }
                    }
                }
            } else {
                self.ai_timer = 0.0;
            }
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
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(20, 90, 50));
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: ggez::input::keyboard::KeyInput,
        _repeat: bool,
    ) -> GameResult {
        match self.app_state {
            AppState::StartMenu => match input.event.logical_key {
                ggez::input::keyboard::Key::Character(ref s) if s == "1" => {
                    self.black_type = match self.black_type {
                        PlayerType::Human => PlayerType::Ai,
                        PlayerType::Ai => PlayerType::Human,
                    };
                }
                ggez::input::keyboard::Key::Character(ref s) if s == "2" => {
                    self.white_type = match self.white_type {
                        PlayerType::Human => PlayerType::Ai,
                        PlayerType::Ai => PlayerType::Human,
                    };
                }
                ggez::input::keyboard::Key::Named(ggez::winit::keyboard::NamedKey::Enter) => {
                    self.board = Board::new();
                    self.flip_queue.clear();
                    self.game_over_sound_played = false;
                    self.app_state = AppState::Playing;
                }
                _ => {}
            },
            AppState::Playing => {
                if let GameState::GameOver { .. } = self.board.state {
                    if self.flip_queue.is_empty() {
                        self.app_state = AppState::GameOverSummary;
                    }
                } else {
                    match input.event.logical_key {
                        ggez::input::keyboard::Key::Character(ref s) if s == "r" || s == "R" => {
                            if self.board.state == GameState::Playing && self.flip_queue.is_empty()
                            {
                                let valid_moves =
                                    self.board.get_valid_moves(self.board.current_player);
                                if !valid_moves.is_empty() {
                                    let idx = (std::time::Instant::now().elapsed().subsec_nanos()
                                        as usize)
                                        % valid_moves.len();
                                    let (r, c) = valid_moves[idx];

                                    let player = self.board.current_player;
                                    let flipped = self.board.get_flipped_pieces(r, c, player);
                                    if !flipped.is_empty() {
                                        let mut sorted_flipped = flipped;
                                        sorted_flipped.sort_by(|a, b| {
                                            let da = (a.0 as isize - r as isize).abs()
                                                + (a.1 as isize - c as isize).abs();
                                            let db = (b.0 as isize - r as isize).abs()
                                                + (b.1 as isize - c as isize).abs();
                                            da.cmp(&db)
                                        });

                                        self.play_sound("assets/place.wav");

                                        let mut delay = 0.05;
                                        for (fr, fc) in sorted_flipped {
                                            let from_player = match self.board.grid[fr][fc] {
                                                Cell::Piece(p) => p,
                                                Cell::Empty => player.opponent(),
                                            };
                                            self.flip_queue.push_back(FlipAnimation {
                                                r: fr,
                                                c: fc,
                                                from_player,
                                                player,
                                                elapsed: -delay,
                                                duration: 0.2,
                                                sound_played: false,
                                            });
                                            delay += 0.08;
                                        }

                                        self.board.make_move(r, c);
                                    }
                                }
                            }
                        }
                        ggez::input::keyboard::Key::Named(
                            ggez::winit::keyboard::NamedKey::Escape,
                        ) => {
                            self.app_state = AppState::StartMenu;
                        }
                        ggez::input::keyboard::Key::Character(ref s) if s == "q" || s == "Q" => {
                            self.app_state = AppState::StartMenu;
                        }
                        ggez::input::keyboard::Key::Character(ref s) if s == " " => {
                            self.board = Board::new();
                            self.flip_queue.clear();
                            self.game_over_sound_played = false;
                        }
                        _ => {}
                    }
                }
            }
            AppState::GameOverSummary => match input.event.logical_key {
                ggez::input::keyboard::Key::Character(ref s) if s == "r" || s == "R" => {
                    self.board = Board::new();
                    self.flip_queue.clear();
                    self.game_over_sound_played = false;
                    self.app_state = AppState::Playing;
                }
                ggez::input::keyboard::Key::Character(ref s) if s == "m" || s == "M" => {
                    self.app_state = AppState::StartMenu;
                }
                _ => {}
            },
        }
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: ggez::winit::event::MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if self.app_state != AppState::Playing {
            return Ok(());
        }

        if let GameState::GameOver { .. } = self.board.state {
            if self.flip_queue.is_empty() {
                self.app_state = AppState::GameOverSummary;
            }
            return Ok(());
        }

        let current_type = match self.board.current_player {
            Player::Black => self.black_type,
            Player::White => self.white_type,
        };

        if current_type != PlayerType::Human {
            return Ok(());
        }

        if button == ggez::winit::event::MouseButton::Left
            && self.board.state == GameState::Playing
            && self.flip_queue.is_empty()
        {
            let board_size = 480.0;
            let start_x = (800.0 - board_size) / 2.0;
            let start_y = 60.0;
            let cell_size = board_size / 8.0;

            if x >= start_x && x < start_x + board_size && y >= start_y && y < start_y + board_size
            {
                let c = ((x - start_x) / cell_size).floor() as usize;
                let r = ((y - start_y) / cell_size).floor() as usize;

                if r < 8 && c < 8 {
                    let player = self.board.current_player;
                    let flipped = self.board.get_flipped_pieces(r, c, player);
                    if !flipped.is_empty() {
                        let mut sorted_flipped = flipped;
                        sorted_flipped.sort_by(|a, b| {
                            let da = (a.0 as isize - r as isize).abs()
                                + (a.1 as isize - c as isize).abs();
                            let db = (b.0 as isize - r as isize).abs()
                                + (b.1 as isize - c as isize).abs();
                            da.cmp(&db)
                        });

                        self.play_sound("assets/place.wav");

                        let mut delay = 0.05;
                        for (fr, fc) in sorted_flipped {
                            let from_player = match self.board.grid[fr][fc] {
                                Cell::Piece(p) => p,
                                Cell::Empty => player.opponent(),
                            };
                            self.flip_queue.push_back(FlipAnimation {
                                r: fr,
                                c: fc,
                                from_player,
                                player,
                                elapsed: -delay,
                                duration: 0.2,
                                sound_played: false,
                            });
                            delay += 0.08;
                        }

                        self.board.make_move(r, c);
                    }
                }
            }
        }
        Ok(())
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

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("othello", "ggez")
        .add_resource_path(std::path::Path::new("./assets"))
        .window_setup(ggez::conf::WindowSetup::default().title("Othello"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(800.0, 600.0));
    let (mut ctx, event_loop) = cb.build()?;
    let state = OthelloApp::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
