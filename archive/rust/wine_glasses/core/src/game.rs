//! Wine glasses puzzle state, rules, and move handling.
//!
//! Four glasses sit in a row. Each is either upside down (`false`,
//! mouth toward the table) or right-side up (`true`). A turn selects
//! exactly three glasses and inverts all of them. The puzzle is solved
//! when every glass is right-side up.

use std::fmt;

/// Number of glasses on the table.
pub const GLASS_COUNT: usize = 4;

/// Number of glasses that must be selected (and inverted) per turn.
pub const GLASSES_PER_TURN: usize = 3;

/// Minimum number of turns needed to solve the puzzle.
///
/// Each glass must end up flipped an odd number of times. A turn flips
/// every glass except one, so after `n` turns glass `i` has been flipped
/// `n - s_i` times where `s_i` is how often it was the untouched glass.
/// Requiring every flip count to be odd forces `n` even and every `s_i`
/// odd; with 4 glasses the smallest feasible total is `1+1+1+1 = 4`.
pub const OPTIMAL_MOVES: u32 = 4;

/// Whether the puzzle is in progress or solved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Solved,
}

/// Outcome of a selection toggle, for front-ends to react to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlippedEvent {
    /// Selection changed but no flip happened yet.
    Selected,
    /// Three glasses were selected and have been flipped. The payload
    /// lists the flipped glass indices (sorted ascending).
    Flipped([usize; GLASSES_PER_TURN]),
    /// The game was already solved; the toggle was ignored.
    Ignored,
}

/// Wine glasses puzzle state.
#[derive(Clone, Debug)]
pub struct WineGlassGame {
    /// Orientation of each glass: `true` = right-side up, `false` = upside down.
    pub glasses: [bool; GLASS_COUNT],
    /// Currently selected glasses (pending flip). At most
    /// [`GLASSES_PER_TURN`] entries; reaching 3 flips immediately.
    pub selected: Vec<usize>,
    /// Current game state.
    pub state: GameState,
    /// Number of completed turns (each turn = one triple flip).
    pub moves_made: u32,
    /// History of glass orientations before each completed turn, for undo.
    history: Vec<[bool; GLASS_COUNT]>,
}

impl Default for WineGlassGame {
    fn default() -> Self {
        Self::new()
    }
}

impl WineGlassGame {
    /// Creates a new game: all four glasses upside down.
    pub fn new() -> Self {
        WineGlassGame {
            glasses: [false; GLASS_COUNT],
            selected: Vec::new(),
            state: GameState::Playing,
            moves_made: 0,
            history: Vec::new(),
        }
    }

    /// Creates a game from a custom orientation (for tests/front-ends).
    pub fn from_glasses(glasses: [bool; GLASS_COUNT]) -> Self {
        let mut game = WineGlassGame {
            glasses,
            selected: Vec::new(),
            state: GameState::Playing,
            moves_made: 0,
            history: Vec::new(),
        };
        game.check_solved();
        game
    }

    /// Whether glass `index` is currently selected for the next flip.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.contains(&index)
    }

    /// Number of glasses currently right-side up.
    pub fn upright_count(&self) -> usize {
        self.glasses.iter().filter(|&&up| up).count()
    }

    /// Toggles the selection of glass `index`.
    ///
    /// Selecting a third glass immediately flips all three selected
    /// glasses, clears the selection, counts one move, and returns
    /// [`FlippedEvent::Flipped`]. Clicking an already-selected glass
    /// deselects it. Out-of-range indices and clicks after the puzzle
    /// is solved are ignored.
    pub fn toggle(&mut self, index: usize) -> FlippedEvent {
        if index >= GLASS_COUNT || self.state == GameState::Solved {
            return FlippedEvent::Ignored;
        }

        if let Some(pos) = self.selected.iter().position(|&i| i == index) {
            self.selected.remove(pos);
            return FlippedEvent::Selected;
        }

        self.selected.push(index);
        if self.selected.len() < GLASSES_PER_TURN {
            return FlippedEvent::Selected;
        }

        // Three selected: flip them all.
        let mut flipped = [0usize; GLASSES_PER_TURN];
        flipped.copy_from_slice(&self.selected);
        flipped.sort_unstable();

        self.history.push(self.glasses);
        for &i in &flipped {
            self.glasses[i] = !self.glasses[i];
        }
        self.selected.clear();
        self.moves_made += 1;
        self.check_solved();

        FlippedEvent::Flipped(flipped)
    }

    /// Clears any pending selection without flipping.
    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    /// Undoes the last completed turn: restores the orientations from
    /// before it, clears the selection, and decrements the move count.
    /// Returns `true` if a turn was undone.
    pub fn undo(&mut self) -> bool {
        if let Some(previous) = self.history.pop() {
            self.glasses = previous;
            self.selected.clear();
            self.moves_made = self.moves_made.saturating_sub(1);
            self.state = GameState::Playing;
            true
        } else {
            false
        }
    }

    /// Returns true if all four glasses are right-side up.
    pub fn is_solved(&self) -> bool {
        self.state == GameState::Solved
    }

    /// Updates state after a flip.
    fn check_solved(&mut self) {
        if self.glasses.iter().all(|&up| up) {
            self.state = GameState::Solved;
        }
    }
}

/// Type alias kept for API symmetry with other games in the repo.
pub type GlassCount = usize;

impl fmt::Display for WineGlassGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let picture: Vec<&str> = self
            .glasses
            .iter()
            .map(|&up| if up { "up" } else { "down" })
            .collect();
        write!(
            f,
            "Wine glasses [{}] after {} moves ({} upright)",
            picture.join(", "),
            self.moves_made,
            self.upright_count()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_game_all_down() {
        let game = WineGlassGame::new();
        assert_eq!(game.glasses, [false; 4]);
        assert_eq!(game.state, GameState::Playing);
        assert_eq!(game.moves_made, 0);
        assert_eq!(game.upright_count(), 0);
        assert!(game.selected.is_empty());
    }

    #[test]
    fn optimal_solution_is_four_moves() {
        // Skip each glass exactly once: flip "all but i" four times.
        let mut game = WineGlassGame::new();
        for skip in 0..GLASS_COUNT {
            for i in 0..GLASS_COUNT {
                if i != skip {
                    game.toggle(i);
                }
            }
        }
        assert_eq!(game.state, GameState::Solved);
        assert_eq!(game.moves_made, OPTIMAL_MOVES);
    }
}
