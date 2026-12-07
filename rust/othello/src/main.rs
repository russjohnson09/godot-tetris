mod game;
mod tests;

use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawParam, Mesh, Rect};
use ggez::{Context, ContextBuilder, GameResult};
use game::{Board, Cell, GameState, Player};

struct OthelloApp {
    board: Board,
}

impl OthelloApp {
    pub fn new(_ctx: &mut Context) -> GameResult<OthelloApp> {
        let board = Board::new();
        Ok(OthelloApp { board })
    }
}

impl EventHandler for OthelloApp {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(20, 90, 50));

        let board_size = 480.0;
        let start_x = (800.0 - board_size) / 2.0;
        let start_y = 60.0;
        let cell_size = board_size / 8.0;

        // Draw Board Background
        let board_rect = Rect::new(start_x, start_y, board_size, board_size);
        let board_mesh = Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            board_rect,
            Color::from_rgb(34, 139, 34),
        )?;
        canvas.draw(&board_mesh, DrawParam::default());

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

                match self.board.grid[r][c] {
                    Cell::Piece(Player::Black) => {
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
                    Cell::Piece(Player::White) => {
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
                format!("Turn: {} | Black: {}  White: {}", player_str, black_score, white_score)
            }
            GameState::GameOver { winner } => {
                match winner {
                    Some(Player::Black) => format!("Game Over! Black Wins! (B: {} - W: {})", black_score, white_score),
                    Some(Player::White) => format!("Game Over! White Wins! (B: {} - W: {})", black_score, white_score),
                    None => format!("Game Over! It's a Draw! (B: {} - W: {})", black_score, white_score),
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

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: ggez::winit::event::MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if button == ggez::winit::event::MouseButton::Left && self.board.state == GameState::Playing {
            let board_size = 480.0;
            let start_x = (800.0 - board_size) / 2.0;
            let start_y = 60.0;
            let cell_size = board_size / 8.0;

            if x >= start_x && x < start_x + board_size && y >= start_y && y < start_y + board_size {
                let c = ((x - start_x) / cell_size).floor() as usize;
                let r = ((y - start_y) / cell_size).floor() as usize;

                if r < 8 && c < 8 {
                    self.board.make_move(r, c);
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
