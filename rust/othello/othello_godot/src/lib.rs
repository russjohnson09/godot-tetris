// The godot macros (`GodotClass` derive / `#[godot_api]`) generate
// registration closures returning `Result<_, godot::meta::error::CallError>`;
// that error type is large but generated code we cannot shrink, so allow it.
#![allow(clippy::result_large_err)]
// SAFETY: `unsafe impl ExtensionLibrary` is required by godot-rust boilerplate.
// This is Tier C Godot glue per docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#![allow(unsafe_code)]

use godot::classes::{INode2D, InputEvent, InputEventKey, InputEventMouseButton, Node2D, ThemeDb};
use godot::global::{HorizontalAlignment, Key, MouseButton};
use godot::prelude::*;
use othello_game::ai::Ai;
use othello_game::game::{Board, Cell, GameState, Player};
use soundboard::Soundboard;

struct OthelloGodot;

#[gdextension]
unsafe impl ExtensionLibrary for OthelloGodot {}

#[derive(Copy, Clone, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum PlayerType {
    Human = 0,
    Ai = 1,
}

#[derive(GodotClass)]
#[class(base=Node2D)]
struct OthelloCore {
    base: Base<Node2D>,
    board: Board,
    app_state: AppState,
    black_type: PlayerType,
    white_type: PlayerType,
    ai_timer: f64,
    soundboard: Option<Soundboard>,
    /// If true, quit the program immediately on first game completion.
    /// Can be set via the `OTHELLO_EXIT_ON_GAME_COMPLETION` environment
    /// variable or configured in the Godot editor inspector.
    #[export]
    exit_on_game_completion: bool,
}

#[godot_api]
impl INode2D for OthelloCore {
    fn init(base: Base<Node2D>) -> Self {
        let soundboard = Soundboard::new().ok();
        if let Some(ref sb) = soundboard {
            let _ = sb.play_twinkle_twinkle();
        }
        Self {
            base,
            board: Board::new(),
            app_state: AppState::StartMenu,
            black_type: PlayerType::Human,
            white_type: PlayerType::Human,
            ai_timer: 0.0,
            soundboard,
            exit_on_game_completion: std::env::var("OTHELLO_EXIT_ON_GAME_COMPLETION")
                .ok()
                .map(|v| v == "true")
                .unwrap_or(false),
        }
    }

    fn ready(&mut self) {
        godot_print!("Othello Godot ready");
        self.base_mut().set_process(true);
        self.base_mut().set_process_input(true);
    }

    fn process(&mut self, delta: f64) {
        if self.app_state == AppState::Playing {
            let game_over = match self.board.state {
                GameState::Playing => false,
                GameState::GameOver { .. } => true,
            };
            if game_over {
                self.app_state = AppState::GameOverSummary;
                if self.exit_on_game_completion
                    && let Some(mut tree) = self.base().get_tree()
                {
                    tree.quit();
                }
                self.base_mut().queue_redraw();
                return;
            }

            let current_player = self.board.current_player;
            let cur_type = match current_player {
                Player::Black => self.black_type,
                Player::White => self.white_type,
            };

            if cur_type == PlayerType::Ai && !game_over {
                self.ai_timer += delta;
                if self.ai_timer >= 0.5 {
                    self.ai_timer = 0.0;
                    if let Some((r, c)) = Ai::get_best_move(&self.board, self.board.current_player)
                    {
                        self.board.make_move(r, c);
                    }
                    self.base_mut().queue_redraw();
                }
            } else {
                self.ai_timer = 0.0;
            }
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(key_event) = event.clone().try_cast::<InputEventKey>() {
            if key_event.is_pressed() && !key_event.is_echo() {
                let keycode = key_event.get_keycode();
                match self.app_state {
                    AppState::StartMenu => {
                        if keycode == Key::KEY_1 {
                            self.black_type = match self.black_type {
                                PlayerType::Human => PlayerType::Ai,
                                PlayerType::Ai => PlayerType::Human,
                            };
                            self.base_mut().queue_redraw();
                        } else if keycode == Key::KEY_2 {
                            self.white_type = match self.white_type {
                                PlayerType::Human => PlayerType::Ai,
                                PlayerType::Ai => PlayerType::Human,
                            };
                            self.base_mut().queue_redraw();
                        } else if keycode == Key::ENTER || keycode == Key::KP_ENTER {
                            self.board = Board::new();
                            self.app_state = AppState::Playing;
                            self.ai_timer = 0.0;
                            if let Some(ref sb) = self.soundboard {
                                let _ = sb.play_twinkle_twinkle();
                            }
                            self.base_mut().queue_redraw();
                        }
                    }
                    AppState::Playing => {
                        let game_over = match self.board.state {
                            GameState::Playing => false,
                            GameState::GameOver { .. } => true,
                        };
                        if game_over {
                            self.app_state = AppState::GameOverSummary;
                            self.base_mut().queue_redraw();
                        } else {
                            if keycode == Key::R {
                                let valid_moves =
                                    self.board.get_valid_moves(self.board.current_player);
                                if !valid_moves.is_empty() {
                                    let idx = (std::time::Instant::now().elapsed().subsec_nanos()
                                        as usize)
                                        % valid_moves.len();
                                    let (r, c) = valid_moves[idx];
                                    self.board.make_move(r, c);
                                    self.base_mut().queue_redraw();
                                }
                            } else if keycode == Key::SPACE {
                                self.board = Board::new();
                                self.ai_timer = 0.0;
                                if let Some(ref sb) = self.soundboard {
                                    let _ = sb.play_twinkle_twinkle();
                                }
                                self.base_mut().queue_redraw();
                            } else if keycode == Key::ESCAPE || keycode == Key::Q {
                                self.app_state = AppState::StartMenu;
                                self.base_mut().queue_redraw();
                            }
                        }
                    }
                    AppState::GameOverSummary => {
                        if keycode == Key::R {
                            self.board = Board::new();
                            self.app_state = AppState::Playing;
                            self.ai_timer = 0.0;
                            if let Some(ref sb) = self.soundboard {
                                let _ = sb.play_twinkle_twinkle();
                            }
                            self.base_mut().queue_redraw();
                        } else if keycode == Key::M {
                            self.app_state = AppState::StartMenu;
                            self.base_mut().queue_redraw();
                        }
                    }
                }
            }
        } else if let Ok(mouse_event) = event.try_cast::<InputEventMouseButton>()
            && mouse_event.is_pressed()
            && mouse_event.get_button_index() == MouseButton::LEFT
            && self.app_state == AppState::Playing
        {
            let game_over = match self.board.state {
                GameState::Playing => false,
                GameState::GameOver { .. } => true,
            };
            if game_over {
                self.app_state = AppState::GameOverSummary;
                self.base_mut().queue_redraw();
                return;
            }

            let current_player = self.board.current_player;
            let cur_type = match current_player {
                Player::Black => self.black_type,
                Player::White => self.white_type,
            };

            if cur_type == PlayerType::Human {
                let viewport_size = self.base().get_viewport_rect().size;
                let board_size = 480.0;
                let cell_size = 60.0;
                let start_x = (viewport_size.x - board_size) / 2.0;
                let start_y = 65.0;
                let pos = mouse_event.get_position();

                if pos.x >= start_x
                    && pos.x < start_x + board_size
                    && pos.y >= start_y
                    && pos.y < start_y + board_size
                {
                    let c = ((pos.x - start_x) / cell_size).floor() as i32;
                    let r = ((pos.y - start_y) / cell_size).floor() as i32;
                    if (0..8).contains(&r)
                        && (0..8).contains(&c)
                        && self.board.make_move(r as usize, c as usize)
                    {
                        self.base_mut().queue_redraw();
                    }
                }
            }
        }
    }

    fn draw(&mut self) {
        let viewport_size = self.base().get_viewport_rect().size;
        // Background
        self.base_mut().draw_rect(
            Rect2::new(Vector2::ZERO, viewport_size),
            Color::from_rgb(0.08, 0.35, 0.2),
        );

        let board_size = 480.0;
        let cell_size = 60.0;
        let start_x = (viewport_size.x - board_size) / 2.0;
        let start_y = 65.0;

        match self.app_state {
            AppState::StartMenu => {
                let font = ThemeDb::singleton().get_fallback_font();
                if let Some(font) = font {
                    self.base_mut()
                        .draw_string_ex(
                            &font,
                            Vector2::new(viewport_size.x / 2.0 - 100.0, 150.0),
                            "OTHELLO",
                        )
                        .alignment(HorizontalAlignment::LEFT)
                        .font_size(48)
                        .modulate(Color::WHITE)
                        .done();

                    let b_str = if self.black_type == PlayerType::Human {
                        "Black: Human [1]"
                    } else {
                        "Black: AI [1]"
                    };
                    let w_str = if self.white_type == PlayerType::Human {
                        "White: Human [2]"
                    } else {
                        "White: AI [2]"
                    };

                    self.base_mut()
                        .draw_string_ex(
                            &font,
                            Vector2::new(viewport_size.x / 2.0 - 140.0, 240.0),
                            b_str,
                        )
                        .alignment(HorizontalAlignment::LEFT)
                        .font_size(24)
                        .modulate(Color::WHITE)
                        .done();
                    self.base_mut()
                        .draw_string_ex(
                            &font,
                            Vector2::new(viewport_size.x / 2.0 - 140.0, 300.0),
                            w_str,
                        )
                        .alignment(HorizontalAlignment::LEFT)
                        .font_size(24)
                        .modulate(Color::WHITE)
                        .done();
                    self.base_mut()
                        .draw_string_ex(
                            &font,
                            Vector2::new(viewport_size.x / 2.0 - 170.0, 400.0),
                            "Press ENTER to Start Game",
                        )
                        .alignment(HorizontalAlignment::LEFT)
                        .font_size(24)
                        .modulate(Color::WHITE)
                        .done();
                }
            }
            AppState::Playing | AppState::GameOverSummary => {
                // Board background rect
                self.base_mut().draw_rect(
                    Rect2::new(
                        Vector2::new(start_x, start_y),
                        Vector2::new(board_size, board_size),
                    ),
                    Color::from_rgb(0.1, 0.45, 0.25),
                );

                // Grid lines
                for i in 0..=8 {
                    let pos = i as f32 * cell_size;
                    self.base_mut().draw_line(
                        Vector2::new(start_x + pos, start_y),
                        Vector2::new(start_x + pos, start_y + board_size),
                        Color::BLACK,
                    );
                    self.base_mut().draw_line(
                        Vector2::new(start_x, start_y + pos),
                        Vector2::new(start_x + board_size, start_y + pos),
                        Color::BLACK,
                    );
                }

                let game_over = match self.board.state {
                    GameState::Playing => false,
                    GameState::GameOver { .. } => true,
                };

                // Valid move indicators
                if !game_over {
                    let valid_moves = self.board.get_valid_moves(self.board.current_player);
                    for (r, c) in valid_moves {
                        let cx = start_x + c as f32 * cell_size + cell_size / 2.0;
                        let cy = start_y + r as f32 * cell_size + cell_size / 2.0;
                        self.base_mut().draw_circle(
                            Vector2::new(cx, cy),
                            cell_size * 0.15,
                            Color::from_rgba(0.0, 0.0, 0.0, 0.3),
                        );
                    }
                }

                // Draw pieces
                for r in 0..8 {
                    for c in 0..8 {
                        let cell_val = match self.board.grid[r][c] {
                            Cell::Empty => 0,
                            Cell::Piece(Player::Black) => 1,
                            Cell::Piece(Player::White) => 2,
                        };
                        if cell_val != 0 {
                            let cx = start_x + c as f32 * cell_size + cell_size / 2.0;
                            let cy = start_y + r as f32 * cell_size + cell_size / 2.0;
                            let piece_color = if cell_val == 1 {
                                Color::BLACK
                            } else {
                                Color::WHITE
                            };
                            let border_color = if cell_val == 1 {
                                Color::WHITE
                            } else {
                                Color::BLACK
                            };
                            self.base_mut().draw_circle(
                                Vector2::new(cx, cy),
                                cell_size * 0.38,
                                border_color,
                            );
                            self.base_mut().draw_circle(
                                Vector2::new(cx, cy),
                                cell_size * 0.35,
                                piece_color,
                            );
                        }
                    }
                }

                // Status string
                let (b_count, w_count) = self.board.count_pieces();
                let cur_p_str = match self.board.current_player {
                    Player::Black => "Black",
                    Player::White => "White",
                };

                let status_str = match self.board.state {
                    GameState::Playing => {
                        format!(
                            "Turn: {} | Black: {}  White: {} | [R]andom, [Space] Reset",
                            cur_p_str, b_count, w_count
                        )
                    }
                    GameState::GameOver { winner } => match winner {
                        Some(Player::Black) => {
                            format!("Game Over! Black Wins! (B: {} - W: {})", b_count, w_count)
                        }
                        Some(Player::White) => {
                            format!("Game Over! White Wins! (B: {} - W: {})", b_count, w_count)
                        }
                        None => {
                            format!("Game Over! It's a Draw! (B: {} - W: {})", b_count, w_count)
                        }
                    },
                };

                let font = ThemeDb::singleton().get_fallback_font();
                if let Some(font) = font {
                    self.base_mut()
                        .draw_string_ex(&font, Vector2::new(start_x, 35.0), &status_str)
                        .alignment(HorizontalAlignment::LEFT)
                        .font_size(20)
                        .modulate(Color::WHITE)
                        .done();

                    if self.app_state == AppState::GameOverSummary {
                        // Dark overlay
                        self.base_mut().draw_rect(
                            Rect2::new(
                                Vector2::new(start_x, start_y),
                                Vector2::new(board_size, board_size),
                            ),
                            Color::from_rgba(0.0, 0.0, 0.0, 0.6),
                        );
                        // Summary box panel
                        let box_rect = Rect2::new(
                            Vector2::new(start_x + 40.0, start_y + 120.0),
                            Vector2::new(board_size - 80.0, 220.0),
                        );
                        self.base_mut()
                            .draw_rect(box_rect, Color::from_rgba(0.2, 0.2, 0.2, 0.9));

                        let win_msg = match self.board.state {
                            GameState::GameOver {
                                winner: Some(Player::Black),
                            } => "Black Wins!",
                            GameState::GameOver {
                                winner: Some(Player::White),
                            } => "White Wins!",
                            _ => "It's a Draw!",
                        };
                        let score_msg =
                            format!("Final Score - Black: {} | White: {}", b_count, w_count);
                        let opt_msg_r = "Press [R] to Restart";
                        let opt_msg_m = "Press [M] to Return to Menu";

                        self.base_mut()
                            .draw_string_ex(
                                &font,
                                Vector2::new(start_x + 70.0, start_y + 160.0),
                                "GAME OVER",
                            )
                            .alignment(HorizontalAlignment::LEFT)
                            .font_size(28)
                            .modulate(Color::WHITE)
                            .done();
                        self.base_mut()
                            .draw_string_ex(
                                &font,
                                Vector2::new(start_x + 70.0, start_y + 195.0),
                                win_msg,
                            )
                            .alignment(HorizontalAlignment::LEFT)
                            .font_size(24)
                            .modulate(Color::YELLOW)
                            .done();
                        self.base_mut()
                            .draw_string_ex(
                                &font,
                                Vector2::new(start_x + 70.0, start_y + 230.0),
                                &score_msg,
                            )
                            .alignment(HorizontalAlignment::LEFT)
                            .font_size(18)
                            .modulate(Color::WHITE)
                            .done();
                        self.base_mut()
                            .draw_string_ex(
                                &font,
                                Vector2::new(start_x + 70.0, start_y + 280.0),
                                opt_msg_r,
                            )
                            .alignment(HorizontalAlignment::LEFT)
                            .font_size(18)
                            .modulate(Color::LIGHT_GRAY)
                            .done();
                        self.base_mut()
                            .draw_string_ex(
                                &font,
                                Vector2::new(start_x + 70.0, start_y + 305.0),
                                opt_msg_m,
                            )
                            .alignment(HorizontalAlignment::LEFT)
                            .font_size(18)
                            .modulate(Color::LIGHT_GRAY)
                            .done();
                    }
                }
            }
        }
    }
}

#[godot_api]
impl OthelloCore {
    #[func]
    fn reset(&mut self) {
        self.board = Board::new();
        self.app_state = AppState::Playing;
        self.ai_timer = 0.0;
        if let Some(ref sb) = self.soundboard {
            let _ = sb.play_twinkle_twinkle();
        }
        self.base_mut().queue_redraw();
    }

    #[func]
    fn make_move(&mut self, r: i32, c: i32) -> bool {
        if !(0..8).contains(&r) || !(0..8).contains(&c) {
            return false;
        }
        let res = self.board.make_move(r as usize, c as usize);
        if res {
            self.base_mut().queue_redraw();
        }
        res
    }

    #[func]
    fn ai_move(&mut self) -> bool {
        if let Some((r, c)) = Ai::get_best_move(&self.board, self.board.current_player) {
            let res = self.board.make_move(r, c);
            if res {
                self.base_mut().queue_redraw();
            }
            res
        } else {
            false
        }
    }

    #[func]
    fn get_valid_moves(&self) -> Array<Vector2i> {
        let mut arr = Array::new();
        let moves = self.board.get_valid_moves(self.board.current_player);
        for (r, c) in moves {
            arr.push(Vector2i::new(c as i32, r as i32));
        }
        arr
    }

    #[func]
    fn snapshot(&self) -> Dictionary {
        let mut result = Dictionary::new();

        let mut grid = PackedInt32Array::new();
        for row in self.board.grid.iter() {
            for cell in row.iter() {
                let val = match cell {
                    Cell::Empty => 0,
                    Cell::Piece(Player::Black) => 1,
                    Cell::Piece(Player::White) => 2,
                };
                grid.push(val);
            }
        }
        result.set("grid", grid);

        let current_player_val = match self.board.current_player {
            Player::Black => 1,
            Player::White => 2,
        };
        result.set("current_player", current_player_val);

        let (black_count, white_count) = self.board.count_pieces();
        result.set("black_count", black_count as i64);
        result.set("white_count", white_count as i64);

        let mut game_over = false;
        let mut winner = 0;
        match self.board.state {
            GameState::Playing => {}
            GameState::GameOver { winner: w } => {
                game_over = true;
                winner = match w {
                    Some(Player::Black) => 1,
                    Some(Player::White) => 2,
                    None => 0,
                };
            }
        }
        result.set("game_over", game_over);
        result.set("winner", winner);

        result
    }
}
