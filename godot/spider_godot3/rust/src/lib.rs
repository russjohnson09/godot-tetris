//! `SpiderCore` Godot 3 GDNative node: the headless logic half of the
//! Godot Spider Solitaire front-end in `godot/board_games`, ported
//! from `rust/spider_godot` (the Godot 4 GDExtension) so the project
//! can run on GLES2.
//!
//! All rules live in `spider_solitaire_core` (see
//! `rust/spider_solitaire/core` and `docs/SOLITAIRE.MD`); this node
//! owns a [`SpiderGame`], a click-selection model, and end-of-game
//! detection, and exposes them to GDScript through `#[method]`s and
//! signals. Every piece of presentation — card textures, pile
//! layout, highlights, win/lose overlay — lives in the Godot scenes
//! (`godot/board_games/spider/`), so restyling never touches Rust.
//!
//! Interaction model: click a movable tableau run to pick it up (a
//! valid descending same-suit-group run), then click a destination
//! column to drop it. Clicking the stock deals one card to each
//! tableau column (legal only when the stock has enough cards and no
//! column is empty). Undo reverses the last move.
//!
//! Signals emitted: `board_changed` (positions or selection changed —
//! scenes rebuild from the query methods) and `game_over(won)` (the
//! deal ended, exactly once per end state).

use std::time::{SystemTime, UNIX_EPOCH};

use gdnative::prelude::*;

use spider_solitaire_core::{Card, SpiderConfig, SpiderGame, SpiderMove, SuitGrouping};

/// The run currently picked up, waiting for a destination click.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    /// Face-up run of tableau column `pile` starting at card `start`.
    Tableau { pile: usize, start: usize },
}

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct SpiderCore {
    game: SpiderGame,
    selection: Option<Selection>,
    /// True while the current position is won or lost, so `game_over`
    /// fires once per end state (undo back into play re-arms it).
    ended: bool,
}

impl SpiderCore {
    fn emit_board_changed(owner: &Node) {
        owner.emit_signal("board_changed", &[]);
    }

    /// Emit `game_over` on the transition into a won/lost position.
    fn check_end(&mut self, owner: &Node) {
        let over = self.game.is_won() || self.game.is_lost();
        if over && !self.ended {
            self.ended = true;
            owner.emit_signal("game_over", &[Variant::new(self.game.is_won())]);
        } else if !over {
            self.ended = false;
        }
    }

    /// Emit `board_changed` + end check after any state mutation.
    fn after_change(&mut self, owner: &Node) {
        Self::emit_board_changed(owner);
        self.check_end(owner);
    }

    /// Clear the pickup selection (new game, undo, or successful drop).
    fn clear_pickup(&mut self, owner: &Node) {
        if self.selection.take().is_some() {
            Self::emit_board_changed(owner);
        }
    }

    /// Whether `start..` of tableau column `pile` is a movable run:
    /// non-empty, face-up, same suit group, strictly descending.
    fn tableau_run_movable(&self, pile: usize, start: usize) -> bool {
        self.game.is_valid_run(pile, start)
    }

    /// Attempt `move_run` with the current selection on destination
    /// `dest`; on success clears the selection and reports the change.
    /// Returns whether it happened.
    fn drop_with_selection(&mut self, owner: &Node, dest: usize) -> bool {
        let selection = match self.selection {
            Some(selection) => selection,
            None => return false,
        };
        let Selection::Tableau { pile, start } = selection;
        if self.game.apply_move(SpiderMove::MoveRun {
            src: pile,
            start,
            dest,
        }) {
            self.selection = None;
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    /// A Dictionary describing one card for GDScript: rank, suit
    /// index/name, face state, the shared SVG file name under
    /// `res://assets/cards/`, a compact label, and colour.
    fn card_dict(card: &Card) -> Dictionary {
        let dict = Dictionary::new();
        dict.insert("rank", i64::from(card.rank));
        dict.insert("suit", card.suit.index() as i64);
        dict.insert("suit_name", card.suit.name());
        dict.insert("face_up", card.face_up);
        dict.insert("svg", card.svg_filename());
        dict.insert("label", card.label());
        dict.insert("is_red", card.is_red());
        dict.into_shared()
    }

    fn empty_dict() -> Dictionary {
        Dictionary::new().into_shared()
    }
}

#[methods]
impl SpiderCore {
    fn register_signals(builder: &ClassBuilder<Self>) {
        // Positions or selection changed; board scenes rebuild from
        // the query methods.
        builder.signal("board_changed").done();
        // The deal ended; `won` is true on a win, false on a dead
        // board (no legal moves).
        builder
            .signal("game_over")
            .with_param_default("won", Variant::new(false))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        Self {
            game: SpiderGame::empty(SpiderConfig {
                suit_grouping: SuitGrouping::Four,
            }),
            selection: None,
            ended: false,
        }
    }

    // -- Game lifecycle ------------------------------------------

    /// Start a fresh shuffled game. `seed` 0 picks a seed from the
    /// system clock; any other value deals deterministically.
    #[method]
    fn new_game(&mut self, #[base] owner: &Node, seed: i64) {
        let seed = if seed == 0 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15)
        } else {
            seed as u64
        };
        self.game = SpiderGame::new_game(
            SpiderConfig {
                suit_grouping: SuitGrouping::Four,
            },
            seed,
        );
        self.selection = None;
        self.ended = false;
        self.after_change(owner);
    }

    /// Deal one card from the stock to each tableau column (legal
    /// only when the stock has enough cards and no column is empty).
    /// Returns whether a deal happened.
    #[method]
    fn click_stock(&mut self, #[base] owner: &Node) -> bool {
        if self.game.deal_stock() {
            self.clear_pickup(owner);
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    /// Reverse the last successful move. Returns whether there was
    /// anything to undo.
    #[method]
    fn undo(&mut self, #[base] owner: &Node) -> bool {
        if self.game.undo() {
            self.selection = None;
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    // -- Picking up cards ----------------------------------------

    /// Pick up the run of tableau column `pile` starting at card
    /// `index`, when it is a valid movable sequence (face-up, same
    /// suit group, descending). Returns whether the selection
    /// changed.
    #[method]
    fn pick_tableau(&mut self, #[base] owner: &Node, pile: i64, index: i64) -> bool {
        let (pile, index) = (pile as usize, index as usize);
        if !self.tableau_run_movable(pile, index) {
            return false;
        }
        self.pick(owner, Selection::Tableau { pile, start: index })
    }

    /// Shared pick logic: same source toggles the selection off,
    /// a different source replaces it.
    fn pick(&mut self, owner: &Node, selection: Selection) -> bool {
        if self.selection == Some(selection) {
            self.selection = None;
        } else {
            self.selection = Some(selection);
        }
        Self::emit_board_changed(owner);
        true
    }

    #[method]
    fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    /// The current pickup as {"kind", "pile", "start"}: kind is
    /// "tableau" ("" when nothing picked); pile/start are the
    /// tableau column and the first card index of the picked run.
    #[method]
    fn get_selection(&self) -> Dictionary {
        let dict = Dictionary::new();
        match self.selection {
            Some(Selection::Tableau { pile, start }) => {
                dict.insert("kind", "tableau");
                dict.insert("pile", pile as i64);
                dict.insert("start", start as i64);
            }
            None => {
                dict.insert("kind", "");
                dict.insert("pile", -1);
                dict.insert("start", -1);
            }
        }
        dict.into_shared()
    }

    /// Drop the picked-up run onto tableau column `dest`. Returns
    /// whether the move happened (selection kept on failure so the
    /// player can try another destination).
    #[method]
    fn drop_on_tableau(&mut self, #[base] owner: &Node, dest: i64) -> bool {
        if matches!(self.selection, Some(Selection::Tableau { pile, .. })
            if pile == dest as usize)
        {
            return false;
        }
        self.drop_with_selection(owner, dest as usize)
    }

    /// Cancel the current pickup without moving anything.
    #[method]
    fn clear_selection(&mut self, #[base] owner: &Node) {
        self.selection = None;
        Self::emit_board_changed(owner);
    }

    // -- State queries -------------------------------------------

    #[method]
    fn is_won(&self) -> bool {
        self.game.is_won()
    }

    #[method]
    fn is_lost(&self) -> bool {
        self.game.is_lost()
    }

    #[method]
    fn get_moves_made(&self) -> i64 {
        self.game.moves_made as i64
    }

    /// The seed the current deal was shuffled with, or -1 when the
    /// position didn't come from a seeded shuffle.
    #[method]
    fn get_seed(&self) -> i64 {
        self.game
            .seed
            .and_then(|s| i64::try_from(s).ok())
            .unwrap_or(-1)
    }

    /// Whether clicking the stock would deal a card to each column
    /// right now: enough stock cards remain and no tableau column is
    /// empty.
    #[method]
    fn can_draw_stock(&self) -> bool {
        self.game.can_deal_stock()
    }

    /// Number of cards in the stock.
    #[method]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    /// Number of cards in tableau column `pile`.
    #[method]
    fn tableau_len(&self, pile: i64) -> i64 {
        self.game.tableau.get(pile as usize).map_or(0, Vec::len) as i64
    }

    /// Card at tableau column `pile`, card index `index` (0 =
    /// bottom). Empty Dictionary when out of range.
    #[method]
    fn tableau_card(&self, pile: i64, index: i64) -> Dictionary {
        self.game
            .tableau
            .get(pile as usize)
            .and_then(|cards| cards.get(index as usize))
            .map(Self::card_dict)
            .unwrap_or_else(Self::empty_dict)
    }

    /// Whether [Self::undo] would currently succeed.
    #[method]
    fn can_undo(&self) -> bool {
        self.game.moves_made > 0
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<SpiderCore>();
}

godot_init!(init);
