//! `ChessCore` Godot 3 GDNative node: the headless logic half of the
//! Godot chess front-end (`godot/board_games/chess/`), ported from
//! `rust/chess/chess_godot` (the Godot 4 GDExtension) so the project
//! can run on GLES2.
//!
//! Presentation lives in that project's Godot scenes — the board
//! view draws squares/highlights and one piece sprite per
//! occupied square, and separate Control scenes own the start
//! menu, HUD, game-over panel, promotion popup and sound player.
//! This node only owns what is presentation-independent: the
//! `chess_core` rules, selection legality, paced AI playback
//! (human vs AI, or two local humans) and the transient message
//! timer. GDScript drives it through the `#[method]`s below (board
//! queries, `click_square`, `choose_promotion`, `start_game`,
//! `undo_move`, ...) and reacts to the signals
//! (`state_changed`, `board_changed`, `move_applied`,
//! `message_changed`, `promotion_pending`, `game_over`).
//!
//! Coordinates exchanged with GDScript are always logical
//! `(file, rank)` squares (see `chess_core`); display flipping
//! for a human playing Black is a board-scene concern
//! (`is_board_flipped`).
//!
//! Local play only — there is no network half (unlike
//! `checkers_godot3`): `start_game(GAME_MODE_AI, side, difficulty)`
//! plays the human against the `chess_core` AI,
//! `start_game(GAME_MODE_HUMAN, ...)` is two people sharing the
//! keyboard.
//!
//! Note: the Godot 4 version exposes `GAME_MODE_*`/`HUMAN_SIDE_*`
//! as class `#[constant]`s; godot-rust 0.11 has no constant
//! support, so they are the `game_mode_*`/`human_side_*` methods
//! here. `start_game` takes their integer values and validates
//! them (an out-of-range mode or side is rejected).

use gdnative::prelude::*;

use chess_core::{
    best_move_with_difficulty_seeded, ChessGame, Color, Difficulty, GameStatus, Move, PieceKind,
    BOARD_SIZE,
};

/// Pause before each AI move, so AI turns stay watchable (same as
/// the ggez app's `AI_DELAY`).
const AI_DELAY: f32 = 0.6;
/// Seconds a move message ("Black is in check!") stays on screen.
const MESSAGE_DURATION: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppState {
    Menu,
    Playing,
    GameOver,
}

impl AppState {
    fn as_str(self) -> &'static str {
        match self {
            AppState::Menu => "menu",
            AppState::Playing => "playing",
            AppState::GameOver => "game_over",
        }
    }
}

/// Game mode for `start_game`, exchanged with GDScript as an
/// integer discriminant — the `game_mode_*` methods on
/// [`ChessCore`] return the valid values; other values are
/// rejected by [`ChessCore::start_game`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GameMode {
    /// Human vs the `chess_core` AI.
    Ai,
    /// Two local players sharing the keyboard.
    Human,
}

impl GameMode {
    fn from_i64(value: i64) -> Option<Self> {
        match value {
            0 => Some(GameMode::Ai),
            1 => Some(GameMode::Human),
            _ => None,
        }
    }
}

/// The human's colour in an AI game, exchanged with GDScript as an
/// integer discriminant via the `human_side_*` methods; ignored in
/// two-player mode (the board still flips so the human is at the
/// bottom — see `is_board_flipped`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HumanSide {
    White,
    Black,
}

impl HumanSide {
    fn from_i64(value: i64) -> Option<Self> {
        match value {
            0 => Some(HumanSide::White),
            1 => Some(HumanSide::Black),
            _ => None,
        }
    }

    fn color(self) -> Color {
        match self {
            HumanSide::White => Color::White,
            HumanSide::Black => Color::Black,
        }
    }
}

/// Lowercase colour name exchanged with GDScript ("white"/"black").
fn color_name(color: Color) -> &'static str {
    match color {
        Color::White => "white",
        Color::Black => "black",
    }
}

fn piece_kind_name(kind: PieceKind) -> &'static str {
    match kind {
        PieceKind::Pawn => "pawn",
        PieceKind::Knight => "knight",
        PieceKind::Bishop => "bishop",
        PieceKind::Rook => "rook",
        PieceKind::Queen => "queen",
        PieceKind::King => "king",
    }
}

fn kind_from_name(name: &str) -> Option<PieceKind> {
    match name {
        "pawn" => Some(PieceKind::Pawn),
        "knight" => Some(PieceKind::Knight),
        "bishop" => Some(PieceKind::Bishop),
        "rook" => Some(PieceKind::Rook),
        "queen" => Some(PieceKind::Queen),
        "king" => Some(PieceKind::King),
        _ => None,
    }
}

/// Piece name for the texture lookup, e.g. "white_queen"; "" for
/// an empty square.
fn piece_name(piece: Option<chess_core::Piece>) -> String {
    match piece {
        None => String::new(),
        Some(p) => format!("{}_{}", color_name(p.color), piece_kind_name(p.kind)),
    }
}

/// Draw reason as lowercase words for the status line.
fn draw_reason_name(reason: chess_core::DrawReason) -> &'static str {
    match reason {
        chess_core::DrawReason::FiftyMoveRule => "fifty-move rule",
        chess_core::DrawReason::InsufficientMaterial => "insufficient material",
        chess_core::DrawReason::ThreefoldRepetition => "threefold repetition",
    }
}

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct ChessCore {
    game: ChessGame,
    app_state: AppState,
    white_ai: bool,
    black_ai: bool,
    /// The human's colour in an AI game (drives `is_board_flipped`).
    human_color: Color,
    difficulty: Difficulty,
    ai_seed: u64,
    selected: Option<(usize, usize)>,
    /// The most recent move actually applied (local click or AI
    /// move), as `(from, to)` logical squares — the board scene
    /// highlights these two squares so the last move stays visible.
    /// Cleared when a game starts or is undone.
    last_move: Option<((usize, usize), (usize, usize))>,
    /// `(from, to)` of a pawn move awaiting a promotion choice;
    /// while set, board clicks are ignored and GDScript shows the
    /// promotion popup.
    pending_promotion: Option<((usize, usize), (usize, usize))>,
    message: Option<String>,
    message_timer: f32,
    ai_timer: f32,
}

impl ChessCore {
    fn emit_state_changed(&mut self, owner: &Node) {
        owner.emit_signal("state_changed", &[Variant::new(self.app_state.as_str())]);
    }

    fn emit_board_changed(&mut self, owner: &Node) {
        owner.emit_signal("board_changed", &[]);
    }

    fn set_message(&mut self, owner: &Node, message: Option<String>) {
        self.message = message;
        let text = self.message.clone().unwrap_or_default();
        owner.emit_signal("message_changed", &[Variant::new(text)]);
    }

    fn white_is_ai(&self) -> bool {
        self.white_ai
    }

    fn black_is_ai(&self) -> bool {
        self.black_ai
    }

    fn color_is_ai(&self, color: Color) -> bool {
        match color {
            Color::White => self.white_is_ai(),
            Color::Black => self.black_is_ai(),
        }
    }

    /// True when the human side sits at the top of the board:
    /// an AI game where the human plays Black.
    fn board_is_flipped(&self) -> bool {
        self.white_ai && !self.black_ai && self.human_color == Color::Black
    }

    fn ai_to_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.pending_promotion.is_none()
            && self.color_is_ai(self.game.current_player)
    }

    /// Whether a GDScript board click may select/move right now.
    fn player_can_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.pending_promotion.is_none()
            && !self.ai_to_move()
            && !self.color_is_ai(self.game.current_player)
    }

    fn begin_game(&mut self, owner: &Node) {
        self.game = ChessGame::new();
        self.selected = None;
        self.last_move = None;
        self.pending_promotion = None;
        self.message_timer = 0.0;
        self.ai_timer = 0.0;
        self.ai_seed = self.ai_seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        self.app_state = AppState::Playing;
        self.set_message(owner, None);
        self.emit_state_changed(owner);
        self.emit_board_changed(owner);
    }

    fn go_to_menu(&mut self, owner: &Node) {
        self.selected = None;
        self.pending_promotion = None;
        self.ai_timer = 0.0;
        self.app_state = AppState::Menu;
        self.emit_state_changed(owner);
        self.emit_board_changed(owner);
    }

    /// Fresh seed for each AI move so Novice blunders vary from
    /// move to move (other difficulties ignore the seed).
    fn next_ai_seed(&mut self) -> u64 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        self.ai_seed = self
            .ai_seed
            .wrapping_add(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(nanos.rotate_left(17));
        self.ai_seed
    }

    fn update_ai(&mut self, owner: &Node, dt: f32) {
        if !self.ai_to_move() {
            self.ai_timer = 0.0;
            return;
        }
        self.ai_timer += dt;
        if self.ai_timer < AI_DELAY {
            return;
        }
        self.ai_timer = 0.0;
        let seed = self.next_ai_seed();
        if let Some(mv) = best_move_with_difficulty_seeded(
            &self.game,
            self.game.current_player,
            self.difficulty,
            seed,
        ) {
            self.apply_move(owner, mv);
        }
    }

    /// Legal moves of the selected piece, deduplicated by
    /// destination square (promotion choices collapse to one
    /// entry flagged `promotion`).
    fn destinations(&self) -> Vec<Move> {
        let selected = match self.selected {
            Some(selected) => selected,
            None => return Vec::new(),
        };
        let mut dests: Vec<Move> = Vec::new();
        for mv in self.game.legal_moves_from(selected.0, selected.1) {
            if dests.iter().any(|d| d.to == mv.to) {
                continue;
            }
            dests.push(mv);
        }
        dests
    }

    /// Whether `mv` captures something (a piece on the target, or
    /// an en-passant pawn capture onto the empty e.p. square).
    fn is_capture(&self, mv: Move) -> bool {
        if self.game.piece_at(mv.to.0, mv.to.1).is_some() {
            return true;
        }
        self.game.piece_at(mv.from.0, mv.from.1).is_some_and(|p| {
            p.kind == PieceKind::Pawn
                && mv.from.0 != mv.to.0
                && self.game.en_passant_square() == Some(mv.to)
        })
    }

    /// The concrete `Move` for a click on `to` from the selected
    /// piece: prefers the queen promotion when several promotion
    /// moves reach the square (only used for AI-free flows that
    /// skip the popup — human clicks go through `pending_promotion`
    /// instead).
    fn move_for_click(&self, from: (usize, usize), to: (usize, usize)) -> Option<Move> {
        let candidates: Vec<Move> = self
            .game
            .legal_moves_from(from.0, from.1)
            .into_iter()
            .filter(|m| m.to == to)
            .collect();
        candidates
            .iter()
            .find(|m| m.promotion == Some(PieceKind::Queen))
            .copied()
            .or_else(|| candidates.into_iter().next())
    }

    fn try_click_square(&mut self, owner: &Node, square: (usize, usize)) -> bool {
        if let Some(selected) = self.selected {
            if self.destinations().iter().any(|m| m.to == square) {
                // A pawn reaching the last rank needs a promotion
                // choice first; several legal moves share the target.
                let promotes = self
                    .game
                    .legal_moves_from(selected.0, selected.1)
                    .into_iter()
                    .any(|m| m.to == square && m.promotion.is_some());
                if promotes {
                    self.pending_promotion = Some((selected, square));
                    owner.emit_signal("promotion_pending", &[]);
                    self.emit_board_changed(owner);
                    return false;
                }
                if let Some(mv) = self.move_for_click(selected, square) {
                    return self.apply_move(owner, mv);
                }
            }
        }
        self.selected = if self.game.piece_at(square.0, square.1).is_some_and(|p| {
            p.color == self.game.current_player
                && !self.game.legal_moves_from(square.0, square.1).is_empty()
        }) {
            Some(square)
        } else {
            None
        };
        self.emit_board_changed(owner);
        false
    }

    /// Apply one fully-chosen move (human click or AI pick).
    /// Returns `true` when the move was legal and applied.
    fn apply_move(&mut self, owner: &Node, mv: Move) -> bool {
        let mover = self.game.current_player;
        let captured = self.is_capture(mv);
        let castle = self
            .game
            .piece_at(mv.from.0, mv.from.1)
            .is_some_and(|p| {
                p.kind == PieceKind::King && mv.from.0.abs_diff(mv.to.0) == 2
            });
        let applied = match self.game.make_move(mv) {
            Ok(applied) => applied,
            Err(_) => return false,
        };
        self.last_move = Some((applied.from, applied.to));
        self.selected = None;
        self.ai_timer = 0.0;

        let mut notes: Vec<String> = Vec::new();
        if castle {
            notes.push(format!(
                "{} castled {}",
                mover.name(),
                if mv.to.0 == 6 { "kingside" } else { "queenside" }
            ));
        }
        if let Some(kind) = applied.promotion {
            notes.push(format!("{} promoted to {}", mover.name(), piece_kind_name(kind)));
        }
        if self.game.in_check(self.game.current_player) && !self.game.is_game_over() {
            notes.push(format!("{} is in check!", self.game.current_player.name()));
        }
        if !notes.is_empty() {
            self.message_timer = MESSAGE_DURATION;
            self.set_message(owner, Some(notes.join(" — ")));
        }

        let gives_check = self.game.in_check(self.game.current_player);
        owner.emit_signal(
            "move_applied",
            &[
                Variant::new(applied.from.0 as i64),
                Variant::new(applied.from.1 as i64),
                Variant::new(applied.to.0 as i64),
                Variant::new(applied.to.1 as i64),
                Variant::new(captured),
                Variant::new(castle),
                Variant::new(applied.promotion.is_some()),
                Variant::new(gives_check),
                Variant::new(color_name(mover)),
            ],
        );

        if self.game.is_game_over() {
            self.app_state = AppState::GameOver;
            let result = self.status_text();
            owner.emit_signal("game_over", &[Variant::new(result)]);
            self.emit_state_changed(owner);
        }
        self.emit_board_changed(owner);
        true
    }

    /// Undo plies until a human is to move again: one ply in a
    /// two-player game, and in an AI game keep undoing while the
    /// side to move is the AI so the human never hands the AI a
    /// free extra turn off an undo. Returns `false` when nothing
    /// could be undone.
    fn undo(&mut self, owner: &Node) -> bool {
        if self.pending_promotion.is_some()
            || self.app_state == AppState::Menu
            || !self.game.undo()
        {
            return false;
        }
        while (self.white_ai || self.black_ai)
            && self.color_is_ai(self.game.current_player)
            && self.game.undo()
        {}
        self.selected = None;
        self.pending_promotion = None;
        self.last_move = None;
        self.message_timer = 0.0;
        self.set_message(owner, None);
        self.ai_timer = 0.0;
        if self.app_state == AppState::GameOver {
            self.app_state = AppState::Playing;
            self.emit_state_changed(owner);
        }
        self.emit_board_changed(owner);
        true
    }

    /// One-line description of the position for the HUD/status
    /// label: side to move, check, and the result once finished.
    fn status_text(&self) -> String {
        match self.game.status() {
            GameStatus::Checkmate(winner) => format!("Checkmate — {} wins!", winner.name()),
            GameStatus::Stalemate => "Draw — stalemate".to_string(),
            GameStatus::Draw(reason) => format!("Draw — {}", draw_reason_name(reason)),
            GameStatus::Playing => {
                let mut text = format!("{} to move", self.game.current_player.name());
                if self.game.in_check(self.game.current_player) {
                    text.push_str(" — check!");
                }
                text
            }
        }
    }
}

#[methods]
impl ChessCore {
    fn register_signals(builder: &ClassBuilder<Self>) {
        // App state changed ("menu" / "playing" / "game_over").
        builder
            .signal("state_changed")
            .with_param_default("state", Variant::new(""))
            .done();
        // Pieces, selection or last-move highlight changed.
        builder.signal("board_changed").done();
        // One move was applied; the sound player keys its
        // move/capture/check sounds off this.
        builder
            .signal("move_applied")
            .with_param_default("from_file", Variant::new(0i64))
            .with_param_default("from_rank", Variant::new(0i64))
            .with_param_default("to_file", Variant::new(0i64))
            .with_param_default("to_rank", Variant::new(0i64))
            .with_param_default("captured", Variant::new(false))
            .with_param_default("castle", Variant::new(false))
            .with_param_default("promotion", Variant::new(false))
            .with_param_default("gives_check", Variant::new(false))
            .with_param_default("mover", Variant::new(""))
            .done();
        // The game finished; the argument is the result text
        // (e.g. "Checkmate — White wins!").
        builder
            .signal("game_over")
            .with_param_default("result", Variant::new(""))
            .done();
        // A pawn move to the last rank is waiting for a promotion
        // choice; show the promotion popup.
        builder.signal("promotion_pending").done();
        // The transient feedback message changed ("" when it
        // expired or was cleared).
        builder
            .signal("message_changed")
            .with_param_default("text", Variant::new(""))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        Self {
            game: ChessGame::new(),
            app_state: AppState::Menu,
            white_ai: false,
            black_ai: false,
            human_color: Color::White,
            difficulty: Difficulty::default(),
            ai_seed: 0x853c_49e6_748f_ea9b,
            selected: None,
            last_move: None,
            pending_promotion: None,
            message: None,
            message_timer: 0.0,
            ai_timer: 0.0,
        }
    }

    #[method]
    fn _ready(&mut self, #[base] owner: &Node) {
        // No drawing or input handling here: the Godot scenes own
        // both. Process only drives AI pacing and the message
        // timer.
        owner.set_process(true);
        godot_print!("ChessCore ready");
    }

    #[method]
    fn _process(&mut self, #[base] owner: &Node, delta: f64) {
        let dt = delta as f32;
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message_timer = 0.0;
                self.set_message(owner, None);
            }
        }
        if self.app_state == AppState::Playing && !self.game.is_game_over() {
            self.update_ai(owner, dt);
        }
    }

    // -- Former `#[constant]`s (methods; see the crate docs) ------

    /// Value to pass as `mode` to `start_game` for human vs AI.
    #[method]
    fn game_mode_ai(&self) -> i64 {
        GameMode::Ai as i64
    }

    /// Value to pass as `mode` to `start_game` for two local
    /// players.
    #[method]
    fn game_mode_human(&self) -> i64 {
        GameMode::Human as i64
    }

    /// Value to pass as `human_side` to `start_game` so the human
    /// plays White.
    #[method]
    fn human_side_white(&self) -> i64 {
        HumanSide::White as i64
    }

    /// Value to pass as `human_side` to `start_game` so the human
    /// plays Black.
    #[method]
    fn human_side_black(&self) -> i64 {
        HumanSide::Black as i64
    }

    /// Start a game. `mode` is `game_mode_ai()` (human vs the
    /// chess_core AI) or `game_mode_human()` (two local players).
    /// `human_side` is `human_side_white()` or `human_side_black()`
    /// — the human's colour in AI mode (the board flips so the
    /// human is always at the bottom); ignored in two-player mode.
    /// `difficulty` is the AI level 1-5 (Novice..Master), clamped
    /// into range.
    #[method]
    fn start_game(&mut self, #[base] owner: &Node, mode: i64, human_side: i64, difficulty: i64) {
        let (mode, human_side) = match (GameMode::from_i64(mode), HumanSide::from_i64(human_side)) {
            (Some(mode), Some(side)) => (mode, side),
            _ => {
                godot_error!(
                    "ChessCore.start_game: invalid mode ({}) or human_side ({})",
                    mode,
                    human_side
                );
                return;
            }
        };
        let side = human_side.color();
        self.human_color = side;
        match mode {
            GameMode::Ai => {
                self.white_ai = side == Color::Black;
                self.black_ai = side == Color::White;
            }
            GameMode::Human => {
                self.white_ai = false;
                self.black_ai = false;
            }
        }
        self.difficulty = Difficulty::from_level((difficulty.max(1)) as u32).unwrap_or_default();
        self.begin_game(owner);
    }

    /// Restart the current game configuration from the initial
    /// position (the game-over panel's "New game" button).
    #[method]
    fn restart_game(&mut self, #[base] owner: &Node) {
        if self.app_state == AppState::Menu {
            return;
        }
        self.begin_game(owner);
    }

    /// Return to the start menu.
    #[method]
    fn return_to_menu(&mut self, #[base] owner: &Node) {
        self.go_to_menu(owner);
    }

    /// Quit the application.
    #[method]
    fn quit_game(&mut self, #[base] owner: &Node) {
        if let Some(tree) = owner.get_tree() {
            unsafe { tree.assume_safe() }.quit(0);
        }
    }

    // -- Board queries for the Godot board/HUD scenes -----------

    /// Current app state: "menu", "playing" or "game_over".
    #[method]
    fn get_app_state(&self) -> String {
        self.app_state.as_str().to_string()
    }

    /// Piece on a logical square as a name for the texture lookup
    /// ("white_pawn" .. "black_king"); "" for an empty square.
    #[method]
    fn get_piece_name(&self, file: i64, rank: i64) -> String {
        if !(0..BOARD_SIZE as i64).contains(&file) || !(0..BOARD_SIZE as i64).contains(&rank) {
            return String::new();
        }
        piece_name(self.game.piece_at(file as usize, rank as usize))
    }

    /// Colour to move: "white" or "black".
    #[method]
    fn get_current_color(&self) -> String {
        color_name(self.game.current_player).to_string()
    }

    /// True when the human side sits at the top of the board (AI
    /// game with the human playing Black).
    #[method]
    fn is_board_flipped(&self) -> bool {
        self.board_is_flipped()
    }

    #[method]
    fn is_game_over(&self) -> bool {
        self.game.is_game_over()
    }

    /// Result text once the game is over (e.g. "Checkmate — White
    /// wins!"); "" while playing.
    #[method]
    fn get_result_text(&self) -> String {
        if self.game.is_game_over() {
            self.status_text()
        } else {
            String::new()
        }
    }

    /// One-line status for the HUD: side to move (with "check!"
    /// when in check) or the final result.
    #[method]
    fn get_status_text(&self) -> String {
        self.status_text()
    }

    /// Whether the side to move is in check.
    #[method]
    fn is_check(&self) -> bool {
        self.game.in_check(self.game.current_player)
    }

    /// Fullmove number (1 at the start; increments after Black).
    #[method]
    fn get_move_number(&self) -> i64 {
        // halfmove clock is private; expose via FEN's last field
        // would be awkward — track through to_fen instead.
        self.game
            .to_fen()
            .rsplit(' ')
            .next()
            .unwrap_or("1")
            .parse()
            .unwrap_or(1)
    }

    /// Selected square's file, or -1 when nothing is selected.
    #[method]
    fn get_selected_file(&self) -> i64 {
        self.selected.map_or(-1, |(f, _)| f as i64)
    }

    /// Selected square's rank, or -1 when nothing is selected.
    #[method]
    fn get_selected_rank(&self) -> i64 {
        self.selected.map_or(-1, |(_, r)| r as i64)
    }

    /// Whether any move has been applied in the current game.
    #[method]
    fn has_last_move(&self) -> bool {
        self.last_move.is_some()
    }

    /// Last move's source file (logical), or -1 when none.
    #[method]
    fn get_last_move_from_file(&self) -> i64 {
        self.last_move.map_or(-1, |((f, _), _)| f as i64)
    }

    /// Last move's source rank (logical), or -1 when none.
    #[method]
    fn get_last_move_from_rank(&self) -> i64 {
        self.last_move.map_or(-1, |((_, r), _)| r as i64)
    }

    /// Last move's destination file (logical), or -1 when none.
    #[method]
    fn get_last_move_to_file(&self) -> i64 {
        self.last_move.map_or(-1, |(_, (f, _))| f as i64)
    }

    /// Last move's destination rank (logical), or -1 when none.
    #[method]
    fn get_last_move_to_rank(&self) -> i64 {
        self.last_move.map_or(-1, |(_, (_, r))| r as i64)
    }

    /// Number of legal destinations for the selected piece.
    #[method]
    fn get_destination_count(&self) -> i64 {
        self.destinations().len() as i64
    }

    /// Destination `index` for the selected piece as a
    /// Dictionary (`to_file`, `to_rank`, `is_capture`,
    /// `promotion`); empty when out of range. `promotion` is the
    /// promotion piece name ("queen" etc.) or "" — destinations
    /// that need a choice collapse to one entry here.
    #[method]
    fn get_destination(&self, index: i64) -> Dictionary {
        let dict = Dictionary::new();
        if index >= 0 {
            if let Some(mv) = self.destinations().get(index as usize) {
                dict.insert("to_file", mv.to.0 as i64);
                dict.insert("to_rank", mv.to.1 as i64);
                dict.insert("is_capture", self.is_capture(*mv));
                dict.insert(
                    "promotion",
                    mv.promotion.map_or("", |k| piece_kind_name(k)).to_string(),
                );
            }
        }
        dict.into_shared()
    }

    /// Whether a pawn move is waiting for a promotion choice.
    #[method]
    fn is_promotion_pending(&self) -> bool {
        self.pending_promotion.is_some()
    }

    /// Whether a board click may move a piece right now (playing,
    /// human turn, no promotion choice pending).
    #[method]
    fn can_player_move(&self) -> bool {
        self.player_can_move()
    }

    /// Whether the side to move is controlled by the AI.
    #[method]
    fn is_ai_to_move(&self) -> bool {
        self.ai_to_move()
    }

    /// Apply one board click on a logical square (select a piece,
    /// move, or open the promotion choice). Returns `true` when a
    /// move was applied.
    #[method]
    fn click_square(&mut self, #[base] owner: &Node, file: i64, rank: i64) -> bool {
        if !self.player_can_move()
            || !(0..BOARD_SIZE as i64).contains(&file)
            || !(0..BOARD_SIZE as i64).contains(&rank)
        {
            return false;
        }
        self.try_click_square(owner, (file as usize, rank as usize))
    }

    /// Complete a pending promotion with `kind` ("queen", "rook",
    /// "bishop" or "knight"). Returns `true` when a move was
    /// applied; `false` when no promotion is pending or the kind
    /// is unknown.
    #[method]
    fn choose_promotion(&mut self, #[base] owner: &Node, kind: String) -> bool {
        let (from, to) = match self.pending_promotion {
            Some(pending) => pending,
            None => return false,
        };
        let kind = match kind_from_name(&kind) {
            Some(kind) => kind,
            None => return false,
        };
        let mv = Move::promotion(from, to, kind);
        self.pending_promotion = None;
        self.apply_move(owner, mv)
    }

    /// Cancel a pending promotion choice (the popup's cancel
    /// button); the pawn stays selected.
    #[method]
    fn cancel_promotion(&mut self, #[base] owner: &Node) {
        if self.pending_promotion.take().is_some() {
            self.emit_board_changed(owner);
        }
    }

    /// Undo moves until a human is to move again; `false` when
    /// nothing could be undone (menu state or empty history).
    #[method]
    fn undo_move(&mut self, #[base] owner: &Node) -> bool {
        self.undo(owner)
    }

    /// Transient feedback message ("" when none is showing).
    #[method]
    fn get_message(&self) -> String {
        self.message.clone().unwrap_or_default()
    }

    /// AI difficulty name ("Novice" .. "Master") for the HUD.
    #[method]
    fn get_difficulty_name(&self) -> String {
        self.difficulty.name().to_string()
    }

    /// Whether White is played by the AI.
    #[method]
    fn is_white_ai(&self) -> bool {
        self.white_ai
    }

    /// Whether Black is played by the AI.
    #[method]
    fn is_black_ai(&self) -> bool {
        self.black_ai
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<ChessCore>();
}

godot_init!(init);
