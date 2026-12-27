//! `GolfCore` Godot 3 GDNative node: the headless logic half of the
//! Godot Golf Solitaire front-end in `godot/board_games`, ported from
//! `rust/golf/golf_godot` (the Godot 4 GDExtension) so the project can
//! run on GLES2.
//!
//! All rules live in `golf_core` (see `rust/golf/core` and
//! `docs/SOLITAIRE.MD`); this node owns a [`GolfGame`] and
//! end-of-game detection, and exposes them to GDScript through
//! `#[method]`s and signals. Every piece of presentation — card
//! textures, the pile layout, highlights, the win/lose overlay —
//! lives in the Godot scenes (`godot/board_games/golf/`), so
//! restyling never touches Rust.
//!
//! Interaction model: click a tableau pile whose top card's rank is
//! one away from the waste top to move it to the waste (Ace/King
//! wrap-around counts). Clicking the stock turns the next card to
//! the waste; when the stock is empty the waste may be redealt as
//! a new stock if the config allows. Undo reverses the last action.
//!
//! Signals emitted: `board_changed` (positions changed — scenes
//! rebuild from the query methods) and `game_over(won)` (the deal
//! ended, exactly once per end state).
//!
//! Note: the Godot 4 version exposes `NUM_PILES` as a class
//! `#[constant]`; godot-rust 0.11 has no constant support, so it is
//! the `num_piles()` method here.

use std::time::{SystemTime, UNIX_EPOCH};

use gdnative::prelude::*;

use golf_core::{Card, GolfConfig, GolfGame, Suit, NUM_PILES};

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct GolfCore {
    game: GolfGame,
    /// Seed the current deal was shuffled with; `None` while the
    /// game still holds the empty init state.
    seed: Option<u64>,
    /// True while the current position is won or lost, so `game_over`
    /// fires once per end state (undo back into play re-arms it).
    ended: bool,
}

impl GolfCore {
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

    /// A Dictionary describing one card for GDScript: rank, suit
    /// index/name, face state, the shared SVG file name under
    /// `res://assets/cards/`, a compact label, and colour.
    fn card_dict(card: &Card, face_up: bool) -> Dictionary {
        let dict = Dictionary::new();
        dict.insert("rank", i64::from(card.rank));
        dict.insert("suit", card.suit.index() as i64);
        dict.insert("suit_name", card.suit.name());
        dict.insert("face_up", face_up);
        dict.insert("svg", card.svg_filename());
        dict.insert("label", card.label());
        dict.insert("is_red", matches!(card.suit, Suit::Hearts | Suit::Diamonds));
        dict.into_shared()
    }

    fn empty_dict() -> Dictionary {
        Dictionary::new().into_shared()
    }
}

#[methods]
impl GolfCore {
    fn register_signals(builder: &ClassBuilder<Self>) {
        // Positions changed; board scenes rebuild from the query
        // methods.
        builder.signal("board_changed").done();
        // The deal ended; `won` is true on a win, false when no move,
        // draw, or redeal remains.
        builder
            .signal("game_over")
            .with_param_default("won", Variant::new(false))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        Self {
            game: GolfGame::empty(GolfConfig::default()),
            seed: None,
            ended: false,
        }
    }

    /// Number of tableau piles (mirrors `golf_core::NUM_PILES`; a
    /// method because godot-rust 0.11 cannot expose constants).
    #[method]
    fn num_piles(&self) -> i64 {
        NUM_PILES as i64
    }

    // -- Game lifecycle ------------------------------------------

    /// Start a fresh shuffled game with the default config (no
    /// redeals, Ace/King wrap-around on). `seed` 0 picks a seed
    /// from the system clock; any other value deals
    /// deterministically.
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
        self.game = GolfGame::new_game(GolfConfig::default(), seed);
        self.seed = Some(seed);
        self.ended = false;
        self.after_change(owner);
    }

    /// Turn the next stock card onto the waste; redeals the waste
    /// as a new stock instead when the stock is empty and redeals
    /// remain. Returns whether an action happened.
    #[method]
    fn click_stock(&mut self, #[base] owner: &Node) -> bool {
        if self.game.draw_from_stock() {
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    /// Reverse the last successful action. Returns whether there
    /// was anything to undo.
    #[method]
    fn undo(&mut self, #[base] owner: &Node) -> bool {
        if self.game.undo() {
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    // -- Moves ----------------------------------------------------

    /// Move the top card of tableau pile `index` (`0..num_piles()`)
    /// to the waste when it is rank-adjacent to the waste top.
    /// Returns whether the move happened.
    #[method]
    fn click_pile(&mut self, #[base] owner: &Node, index: i64) -> bool {
        if index < 0 || index >= NUM_PILES as i64 {
            return false;
        }
        if self.game.move_to_waste(index as usize) {
            self.after_change(owner);
            true
        } else {
            false
        }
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
        self.seed.and_then(|s| i64::try_from(s).ok()).unwrap_or(-1)
    }

    /// Cards left in the tableau (the Golf score; lower is
    /// better, 0 is a hole-out).
    #[method]
    fn score(&self) -> i64 {
        self.game.score() as i64
    }

    /// Whether clicking the stock would turn a card right now.
    #[method]
    fn can_draw_stock(&self) -> bool {
        !self.game.stock.is_empty()
    }

    /// Whether the waste may be turned over into a new stock now
    /// (stock empty, redeals remaining under the config).
    #[method]
    fn can_redeal(&self) -> bool {
        self.game.can_redeal()
    }

    /// Whether [`Self::undo`] would currently succeed.
    #[method]
    fn can_undo(&self) -> bool {
        self.game.moves_made > 0
    }

    /// Number of cards in the stock.
    #[method]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    /// Number of cards turned to the waste pile.
    #[method]
    fn waste_len(&self) -> i64 {
        self.game.waste.len() as i64
    }

    /// Card at waste position `index` (0 = first turned; the top
    /// card is `waste_len() - 1`). Empty Dictionary when out of
    /// range.
    #[method]
    fn waste_card(&self, index: i64) -> Dictionary {
        self.game
            .waste
            .get(index as usize)
            .map(|card| Self::card_dict(card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    /// The waste top card (the only playable waste card). Empty
    /// Dictionary when the waste is empty.
    #[method]
    fn waste_top(&self) -> Dictionary {
        self.game
            .waste_top()
            .map(|card| Self::card_dict(&card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    /// Number of cards in tableau pile `index`
    /// (`0..num_piles()`); 0 when out of range.
    #[method]
    fn pile_len(&self, index: i64) -> i64 {
        self.game.tableau.get(index as usize).map_or(0, Vec::len) as i64
    }

    /// Card at depth `depth` in tableau pile `index` (0 = bottom
    /// card; the playable top card is `pile_len(index) - 1`),
    /// always face-up while present. Empty Dictionary when out
    /// of range.
    #[method]
    fn pile_card(&self, index: i64, depth: i64) -> Dictionary {
        if index < 0 || index >= NUM_PILES as i64 || depth < 0 {
            return Self::empty_dict();
        }
        self.game
            .tableau
            .get(index as usize)
            .and_then(|pile| pile.get(depth as usize))
            .map(|card| Self::card_dict(card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    /// The playable top card of tableau pile `index`. Empty
    /// Dictionary when the pile is empty or out of range.
    #[method]
    fn pile_top(&self, index: i64) -> Dictionary {
        if index < 0 || index >= NUM_PILES as i64 {
            return Self::empty_dict();
        }
        self.game
            .tableau_top(index as usize)
            .map(|card| Self::card_dict(&card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    /// Whether [`Self::click_pile`] would move this pile's top
    /// card now: present and rank-adjacent to the waste top. The
    /// board uses this to highlight playable piles.
    #[method]
    fn pile_playable(&self, index: i64) -> bool {
        index >= 0 && (index as usize) < NUM_PILES && self.game.can_move_to_waste(index as usize)
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<GolfCore>();
}

godot_init!(init);
