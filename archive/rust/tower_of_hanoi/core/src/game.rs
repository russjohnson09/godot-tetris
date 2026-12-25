//! Tower of Hanoi game state, rules, and move handling.
//!
//! The three pegs are indexed 0, 1, 2 (left to right). Disks are numbered
//! 1..=n where 1 is the smallest and n is the largest. Each peg holds a
//! stack of disks (bottom to top).

use std::fmt;

/// Number of pegs in the Tower of Hanoi.
pub const PEG_COUNT: usize = 3;

/// Game state: whether the puzzle is in progress or solved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Solved,
}

/// Error returned when an illegal move is attempted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    /// Source peg is empty.
    EmptySource,
    /// A larger disk cannot be placed on a smaller disk.
    LargerOnSmaller,
    /// Source and destination are the same peg.
    SamePeg,
    /// Peg index is out of bounds.
    InvalidPeg,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoveError::EmptySource => write!(f, "Source peg is empty"),
            MoveError::LargerOnSmaller => write!(f, "Cannot place a larger disk on a smaller disk"),
            MoveError::SamePeg => write!(f, "Source and destination are the same peg"),
            MoveError::InvalidPeg => write!(f, "Invalid peg index"),
        }
    }
}

/// Tower of Hanoi game state.
#[derive(Clone, Debug)]
pub struct HanoiGame {
    /// Stacks of disks on each peg, bottom to top. Disk sizes are 1..=n.
    pub pegs: [Vec<u8>; PEG_COUNT],
    /// Number of disks in the puzzle.
    pub num_disks: u8,
    /// Current game state.
    pub state: GameState,
    /// Number of moves made so far.
    pub moves_made: u32,
    /// History of (from, to, disk) moves for undo functionality.
    history: Vec<(usize, usize, u8)>,
    /// Selected peg (for UI interaction), if any.
    pub selected_peg: Option<usize>,
}

impl HanoiGame {
    /// Creates a new game with the specified number of disks.
    ///
    /// All disks start on peg 0 (leftmost), largest at bottom.
    pub fn new(num_disks: u8) -> Self {
        assert!(
            (1..=10).contains(&num_disks),
            "Number of disks must be 1..=10"
        );
        let mut peg0 = Vec::with_capacity(num_disks as usize);
        // Largest disk (n) at bottom, smallest (1) at top
        for disk in (1..=num_disks).rev() {
            peg0.push(disk);
        }
        HanoiGame {
            pegs: [peg0, Vec::new(), Vec::new()],
            num_disks,
            state: GameState::Playing,
            moves_made: 0,
            history: Vec::new(),
            selected_peg: None,
        }
    }

    /// Creates a game from custom peg configurations (for tests).
    pub fn from_pegs(pegs: [Vec<u8>; PEG_COUNT]) -> Self {
        let num_disks = pegs.iter().map(|p| p.len()).sum::<usize>() as u8;
        let mut game = HanoiGame {
            pegs,
            num_disks,
            state: GameState::Playing,
            moves_made: 0,
            history: Vec::new(),
            selected_peg: None,
        };
        game.check_solved();
        game
    }

    /// Returns the minimum number of moves required to solve the puzzle.
    /// For n disks, this is 2^n - 1.
    pub fn optimal_moves(&self) -> u32 {
        (1u32 << self.num_disks) - 1
    }

    /// Attempts to move the top disk from `from` peg to `to` peg.
    ///
    /// Returns `Ok(())` on success, or a `MoveError` if the move is illegal.
    /// On success, the move is recorded in history for undo.
    pub fn make_move(&mut self, from: usize, to: usize) -> Result<(), MoveError> {
        // Validate peg indices
        if from >= PEG_COUNT || to >= PEG_COUNT {
            return Err(MoveError::InvalidPeg);
        }
        if from == to {
            return Err(MoveError::SamePeg);
        }
        if self.state != GameState::Playing {
            return Err(MoveError::SamePeg); // Game already solved
        }

        // Check source has a disk
        let disk = self.pegs[from]
            .last()
            .copied()
            .ok_or(MoveError::EmptySource)?;

        // Check destination rule: cannot place larger on smaller
        if let Some(&top) = self.pegs[to].last() {
            if disk > top {
                return Err(MoveError::LargerOnSmaller);
            }
        }

        // Execute the move
        self.pegs[from].pop();
        self.pegs[to].push(disk);
        self.history.push((from, to, disk));
        self.moves_made += 1;
        self.selected_peg = None;

        self.check_solved();
        Ok(())
    }

    /// Undoes the last move. Returns `true` if a move was undone.
    pub fn undo(&mut self) -> bool {
        if let Some((from, to, moved)) = self.history.pop() {
            let Some(disk) = self.pegs[to].pop() else {
                self.history.push((from, to, moved));
                return false;
            };
            self.pegs[from].push(disk);
            self.moves_made = self.moves_made.saturating_sub(1);
            self.state = GameState::Playing;
            self.selected_peg = None;
            true
        } else {
            false
        }
    }

    /// Selects a peg for moving (UI interaction helper).
    /// If no peg is selected, selects this peg. If this peg is already
    /// selected, deselects it. If another peg is selected, attempts to
    /// move from the selected peg to this peg.
    ///
    /// Returns the result of the move attempt if a move was made,
    /// or `None` if selection state changed without a move.
    pub fn select_peg(&mut self, peg: usize) -> Option<Result<(), MoveError>> {
        if peg >= PEG_COUNT {
            return Some(Err(MoveError::InvalidPeg));
        }

        match self.selected_peg {
            None => {
                // No peg selected: select this one if it has a disk
                if !self.pegs[peg].is_empty() {
                    self.selected_peg = Some(peg);
                }
                None
            }
            Some(selected) if selected == peg => {
                // Clicking selected peg again: deselect
                self.selected_peg = None;
                None
            }
            Some(selected) => {
                // A peg is selected and we clicked another: try to move
                let result = self.make_move(selected, peg);
                if result.is_err() {
                    // On error, keep selection or clear? Clear for simplicity
                    self.selected_peg = None;
                }
                Some(result)
            }
        }
    }

    /// Clears the current selection.
    pub fn clear_selection(&mut self) {
        self.selected_peg = None;
    }

    /// Checks if the puzzle is solved and updates state.
    fn check_solved(&mut self) {
        // Solved when all disks are on peg 2 (rightmost)
        if self.pegs[2].len() == self.num_disks as usize
            && self.pegs[0].is_empty()
            && self.pegs[1].is_empty()
        {
            self.state = GameState::Solved;
        }
    }

    /// Returns true if the puzzle is solved.
    pub fn is_solved(&self) -> bool {
        self.state == GameState::Solved
    }

    /// Returns the top disk size on a peg, if any.
    pub fn top_disk(&self, peg: usize) -> Option<u8> {
        self.pegs.get(peg).and_then(|p| p.last().copied())
    }

    /// Returns true if peg `dest` is a valid destination for the top disk
    /// of peg `src`.
    pub fn is_valid_move(&self, src: usize, dest: usize) -> bool {
        if src >= PEG_COUNT || dest >= PEG_COUNT || src == dest {
            return false;
        }
        let Some(disk) = self.top_disk(src) else {
            return false;
        };
        match self.top_disk(dest) {
            None => true,
            Some(top) => disk < top,
        }
    }
}

impl fmt::Display for HanoiGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Tower of Hanoi ({} disks, {} moves):",
            self.num_disks, self.moves_made
        )?;
        for (i, peg) in self.pegs.iter().enumerate() {
            let label = match i {
                0 => "Left  ",
                1 => "Middle",
                _ => "Right ",
            };
            let disks: Vec<String> = peg.iter().map(|d| d.to_string()).collect();
            writeln!(f, "  {}: [{}]", label, disks.join(", "))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_game_initial_state() {
        let game = HanoiGame::new(3);
        assert_eq!(game.num_disks, 3);
        assert_eq!(game.state, GameState::Playing);
        assert_eq!(game.moves_made, 0);
        assert_eq!(game.pegs[0], vec![3, 2, 1]);
        assert!(game.pegs[1].is_empty());
        assert!(game.pegs[2].is_empty());
    }

    #[test]
    fn optimal_moves_calculation() {
        assert_eq!(HanoiGame::new(1).optimal_moves(), 1);
        assert_eq!(HanoiGame::new(2).optimal_moves(), 3);
        assert_eq!(HanoiGame::new(3).optimal_moves(), 7);
        assert_eq!(HanoiGame::new(4).optimal_moves(), 15);
    }
}
