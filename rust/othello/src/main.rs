mod game;
mod ai;
mod tests;

use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawParam, Mesh, Rect, Image};
use ggez::{Context, ContextBuilder, GameResult};
use game::{Board, Cell, GameState, Player};
use std::collections::VecDeque;
use rodio::{DeviceSinkBuilder, MixerDeviceSink};
use std::fs::File;
use std::io::BufReader;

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
    board_image: Option<Image>,
    black_image: Option<Image>,
    white_image: Option<Image>,
    flip_queue: VecDeque<FlipAnimation>,
    _stream_handle: Option<MixerDeviceSink>,
    ai_timer: f32,
}

impl OthelloApp {
    pub fn new(_ctx: &mut Context) -> GameResult<OthelloApp> {
        let board = Board::new();
        
        let stream_handle = DeviceSinkBuilder::open_default_sink().ok();

        let board_image = Image::from_path(_ctx, "/board.png").ok();
        let black_image = Image::from_path(_ctx, "/black_piece.png").ok();
        let white_image = Image::from_path(_ctx, "/white_piece.png").ok();

        Ok(OthelloApp {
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
        })
    }

    fn play_sound(&self, filename: &str) {
        if let Some(handle) = &self._stream_handle {
            if let Ok(file) = File::open(filename) {
                if let Ok(source) = rodio::Decoder::new(BufReader::new(file)) {
                    let _ = handle.mixer().add(source);
                }
            }
        }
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

        // Handle AI turn if app_state is Playing
        if self.app_state == AppState::Playing && self.flip_queue.is_empty() && self.board.state == GameState::Playing {
            let current_type = match self.board.current_player {
                Player::Black => self.black_type,
                Player::White => self.white_type,
            };

            if current_type == PlayerType::Ai {
                self.ai_timer += dt;
                if self.ai_timer >= 0.5 {
                    self.ai_timer = 0.0;
                    if let Some((r, c)) = ai::Ai::get_best_move(&self.board, self.board.current_player) {
                        let player = self.board.current_player;
                        let flipped = self.board.get_flipped_pieces(r, c, player);
                        if !flipped.is_empty() {
                            let mut sorted_flipped = flipped;
                            sorted_flipped.sort_by(|a, b| {
                                let da = (a.0 as isize - r as isize).abs() + (a.1 as isize - c as isize).abs();
                                let db = (b.0 as isize - r as isize).abs() + (b.1 as isize - c as isize).abs();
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
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(20, 90, 50));

        if self.app_state == AppState::StartMenu {
            let mut title_text = graphics::Text::new("OTHELLO");
            title_text.set_scale(48.0);
            canvas.draw(&title_text, DrawParam::default().dest(ggez::glam::Vec2::new(300.0, 100.0)));

            let black_str = match self.black_type {
                PlayerType::Human => "Black: Human [1]",
                PlayerType::Ai => "Black: AI [1]",
            };
            let mut black_text = graphics::Text::new(black_str);
            black_text.set_scale(24.0);
            canvas.draw(&black_text, DrawParam::default().dest(ggez::glam::Vec2::new(280.0, 220.0)));

            let white_str = match self.white_type {
                PlayerType::Human => "White: Human [2]",
                PlayerType::Ai => "White: AI [2]",
            };
            let mut white_text = graphics::Text::new(white_str);
            white_text.set_scale(24.0);
            canvas.draw(&white_text, DrawParam::default().dest(ggez::glam::Vec2::new(280.0, 280.0)));

            let mut start_text = graphics::Text::new("Press ENTER to Start Game");
            start_text.set_scale(28.0);
            canvas.draw(&start_text, DrawParam::default().dest(ggez::glam::Vec2::new(230.0, 380.0)));

            canvas.finish(ctx)?;
            return Ok(());
        }

        if self.app_state == AppState::GameOverSummary {
            let (black_score, white_score) = self.board.count_pieces();
            let summary_str = match self.board.state {
                GameState::GameOver { winner } => match winner {
                    Some(Player::Black) => format!("Game Over! Black Wins!\nFinal Score - Black: {} | White: {}", black_score, white_score),
                    Some(Player::White) => format!("Game Over! White Wins!\nFinal Score - Black: {} | White: {}", black_score, white_score),
                    None => format!("Game Over! It's a Draw!\nFinal Score - Black: {} | White: {}", black_score, white_score),
                },
                _ => format!("Game Over!\nFinal Score - Black: {} | White: {}", black_score, white_score),
            };

            let mut sum_text = graphics::Text::new(summary_str);
            sum_text.set_scale(28.0);
            canvas.draw(&sum_text, DrawParam::default().dest(ggez::glam::Vec2::new(220.0, 180.0)));

            let mut opt_text = graphics::Text::new("Press [R] to Restart Same Settings\nPress [M] to Return to Start Menu");
            opt_text.set_scale(24.0);
            canvas.draw(&opt_text, DrawParam::default().dest(ggez::glam::Vec2::new(220.0, 300.0)));

            canvas.finish(ctx)?;
            return Ok(());
        }

        let board_size = 480.0;
        let start_x = (800.0 - board_size) / 2.0;
        let start_y = 60.0;
        let cell_size = board_size / 8.0;

        // Draw Board Background
        let board_rect = Rect::new(start_x, start_y, board_size, board_size);
        if let Some(img) = &self.board_image {
            canvas.draw(
                img,
                DrawParam::default()
                    .dest(ggez::glam::Vec2::new(start_x, start_y))
                    .scale(ggez::glam::Vec2::new(board_size / img.width() as f32, board_size / img.height() as f32)),
            );
        } else {
            let board_mesh = Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                board_rect,
                Color::from_rgb(34, 139, 34),
            )?;
            canvas.draw(&board_mesh, DrawParam::default());
        }

        // Draw Grid Lines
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
        for r in 0..8 {
            for c in 0..8 {
                let cx = start_x + c as f32 * cell_size + cell_size / 2.0;
                let cy = start_y + r as f32 * cell_size + cell_size / 2.0;
                let radius = cell_size * 0.4;

                // Check if this cell is currently animating
                let mut drawing_animated = false;
                for anim in &self.flip_queue {
                    if anim.r == r && anim.c == c {
                        drawing_animated = true;
                        let progress = (anim.elapsed / anim.duration).clamp(0.0, 1.0);
                        // Scale width from 1.0 down to 0.0 then back to 1.0, or flip visual
                        let scale_x = (1.0 - (progress * std::f32::consts::PI).cos()).abs().max(0.05);
                        let active_player = if progress < 0.5 {
                            anim.from_player
                        } else {
                            anim.player
                        };
                        let img_to_draw = match active_player {
                            Player::Black => self.black_image.as_ref(),
                            Player::White => self.white_image.as_ref(),
                        };
                        
                        if let Some(img) = img_to_draw {
                            let w = cell_size * 0.8;
                            let h = cell_size * 0.8;
                            canvas.draw(
                                img,
                                DrawParam::default()
                                    .dest(ggez::glam::Vec2::new(cx, cy))
                                    .offset(ggez::glam::Vec2::new(0.5, 0.5))
                                    .scale(ggez::glam::Vec2::new(w / img.width() as f32 * scale_x, h / img.height() as f32)),
                            );
                        } else {
                            let color = match active_player {
                                Player::Black => Color::BLACK,
                                Player::White => Color::WHITE,
                            };
                            let piece = Mesh::new_circle(
                                ctx,
                                graphics::DrawMode::fill(),
                                ggez::glam::Vec2::new(cx, cy),
                                radius * scale_x.max(0.1),
                                0.1,
                                color,
                            )?;
                            canvas.draw(&piece, DrawParam::default());
                        }
                    }
                }

                if drawing_animated {
                    continue;
                }

                match self.board.grid[r][c] {
                    Cell::Piece(Player::Black) => {
                        if let Some(img) = &self.black_image {
                            let size = cell_size * 0.8;
                            canvas.draw(
                                img,
                                DrawParam::default()
                                    .dest(ggez::glam::Vec2::new(cx, cy))
                                    .offset(ggez::glam::Vec2::new(0.5, 0.5))
                                    .scale(ggez::glam::Vec2::new(size / img.width() as f32, size / img.height() as f32)),
                            );
                        } else {
                            let piece = Mesh::new_circle(
                                ctx,
                                graphics::DrawMode::fill(),
                                ggez::glam::Vec2::new(cx, cy),
                                radius,
                                0.1,
                                Color::BLACK,
                            )?;
                            canvas.draw(&piece, DrawParam::default());
                        }
                    }
                    Cell::Piece(Player::White) => {
                        if let Some(img) = &self.white_image {
                            let size = cell_size * 0.8;
                            canvas.draw(
                                img,
                                DrawParam::default()
                                    .dest(ggez::glam::Vec2::new(cx, cy))
                                    .offset(ggez::glam::Vec2::new(0.5, 0.5))
                                    .scale(ggez::glam::Vec2::new(size / img.width() as f32, size / img.height() as f32)),
                            );
                        } else {
                            let piece = Mesh::new_circle(
                                ctx,
                                graphics::DrawMode::fill(),
                                ggez::glam::Vec2::new(cx, cy),
                                radius,
                                0.1,
                                Color::WHITE,
                            )?;
                            canvas.draw(&piece, DrawParam::default());
                        }
                    }
                    Cell::Empty => {}
                }
            }
        }

        // Draw UI Status & Scores
        let (black_score, white_score) = self.board.count_pieces();
        
        let status_text = match self.board.state {
            GameState::Playing => {
                let player_str = match self.board.current_player {
                    Player::Black => "Black",
                    Player::White => "White",
                };
                format!("Turn: {} | Black: {}  White: {} | [R]andom Move, [Reset]", player_str, black_score, white_score)
            }
            GameState::GameOver { winner } => {
                match winner {
                    Some(Player::Black) => format!("Game Over! Black Wins! (B: {} - W: {}) | [Reset]", black_score, white_score),
                    Some(Player::White) => format!("Game Over! White Wins! (B: {} - W: {}) | [Reset]", black_score, white_score),
                    None => format!("Game Over! It's a Draw! (B: {} - W: {}) | [Reset]", black_score, white_score),
                }
            }
        };

        let mut text = graphics::Text::new(status_text);
        text.set_scale(24.0);
        canvas.draw(
            &text,
            DrawParam::default().dest(ggez::glam::Vec2::new(start_x, 15.0)),
        );

        canvas.finish(ctx)?;
        Ok(())
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: ggez::input::keyboard::KeyInput,
        _repeat: bool,
    ) -> GameResult {
        match self.app_state {
            AppState::StartMenu => {
                match input.event.logical_key {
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
                        self.app_state = AppState::Playing;
                    }
                    _ => {}
                }
            }
            AppState::Playing => {
                if let GameState::GameOver { .. } = self.board.state {
                    if self.flip_queue.is_empty() {
                        self.app_state = AppState::GameOverSummary;
                    }
                } else {
                    match input.event.logical_key {
                        ggez::input::keyboard::Key::Character(ref s) if s == "r" || s == "R" => {
                            if self.board.state == GameState::Playing && self.flip_queue.is_empty() {
                                let valid_moves = self.board.get_valid_moves(self.board.current_player);
                                if !valid_moves.is_empty() {
                                    let idx = (std::time::Instant::now().elapsed().subsec_nanos() as usize) % valid_moves.len();
                                    let (r, c) = valid_moves[idx];
                                    
                                    let player = self.board.current_player;
                                    let flipped = self.board.get_flipped_pieces(r, c, player);
                                    if !flipped.is_empty() {
                                        let mut sorted_flipped = flipped;
                                        sorted_flipped.sort_by(|a, b| {
                                            let da = (a.0 as isize - r as isize).abs() + (a.1 as isize - c as isize).abs();
                                            let db = (b.0 as isize - r as isize).abs() + (b.1 as isize - c as isize).abs();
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
                        ggez::input::keyboard::Key::Named(ggez::winit::keyboard::NamedKey::Escape) => {
                            self.board = Board::new();
                            self.flip_queue.clear();
                        }
                        ggez::input::keyboard::Key::Character(ref s) if s == " " => {
                            self.board = Board::new();
                            self.flip_queue.clear();
                        }
                        _ => {}
                    }
                }
            }
            AppState::GameOverSummary => {
                match input.event.logical_key {
                    ggez::input::keyboard::Key::Character(ref s) if s == "r" || s == "R" => {
                        self.board = Board::new();
                        self.flip_queue.clear();
                        self.app_state = AppState::Playing;
                    }
                    ggez::input::keyboard::Key::Character(ref s) if s == "m" || s == "M" => {
                        self.app_state = AppState::StartMenu;
                    }
                    _ => {}
                }
            }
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

        if button == ggez::winit::event::MouseButton::Left && self.board.state == GameState::Playing && self.flip_queue.is_empty() {
            let board_size = 480.0;
            let start_x = (800.0 - board_size) / 2.0;
            let start_y = 60.0;
            let cell_size = board_size / 8.0;

            if x >= start_x && x < start_x + board_size && y >= start_y && y < start_y + board_size {
                let c = ((x - start_x) / cell_size).floor() as usize;
                let r = ((y - start_y) / cell_size).floor() as usize;

                if r < 8 && c < 8 {
                    let player = self.board.current_player;
                    let flipped = self.board.get_flipped_pieces(r, c, player);
                    if !flipped.is_empty() {
                        let mut sorted_flipped = flipped;
                        sorted_flipped.sort_by(|a, b| {
                            let da = (a.0 as isize - r as isize).abs() + (a.1 as isize - c as isize).abs();
                            let db = (b.0 as isize - r as isize).abs() + (b.1 as isize - c as isize).abs();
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

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("othello", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Othello"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(800.0, 600.0));
    let (mut ctx, event_loop) = cb.build()?;
    let state = OthelloApp::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
