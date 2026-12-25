//! `TriPeaksCore` Godot node: the headless logic half of the Godot
//! TriPeaks Solitaire front-end in `godot/board_games`.
//!
//! All rules live in `tripeaks_core` (see `rust/tripeaks/core` and
//! `docs/SOLITAIRE.MD`); this node owns a [`TriPeaksGame`] and
//! end-of-game detection, and exposes them to GDScript through
//! `#[func]`s and `#[signal]`s. Every piece of presentation — card
//! textures, the peak/base-row layout, highlights, the win/lose
//! overlay — lives in the Godot scenes
//! (`godot/board_games/tripeaks/`), so restyling never touches Rust.
//!
//! Interaction model: click an exposed tableau card whose rank is
//! one away from the waste top to move it to the waste (Ace/King
//! wrap-around counts). Clicking the stock turns the next card to
//! the waste; when the stock is empty the waste may be redealt as
//! a new stock if the config allows. Undo reverses the last action.
//!
//! Signals emitted: `board_changed` (positions changed — scenes
//! rebuild from the query funcs) and `game_over(won)` (the deal
//! ended, exactly once per end state).

// The `#[godot_api]` macro generates registration closures returning `Result<_, godot::meta::error::CallError>`; that error type is large (176 bytes) but is generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use std::time::{SystemTime, UNIX_EPOCH};

use godot::builtin::{StringName, VarDictionary, Variant};
use godot::classes::{INode, Node};
use godot::prelude::*;

use tripeaks_core::{BASE_CARDS, Card, Location, PEAK_CARDS, Suit, TriPeaksConfig, TriPeaksGame};

struct TriPeaksGodotExtension;

#[gdextension]
unsafe impl ExtensionLibrary for TriPeaksGodotExtension {}

#[derive(GodotClass)]
#[class(base = Node)]
pub struct TriPeaksCore {
    base: Base<Node>,
    game: TriPeaksGame,
    /// Seed the current deal was shuffled with; `None` while the
    /// game still holds the empty init state.
    seed: Option<u64>,
    /// True while the current position is won or lost, so `game_over`
    /// fires once per end state (undo back into play re-arms it).
    ended: bool,
}

#[godot_api]
impl INode for TriPeaksCore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            game: TriPeaksGame::empty(TriPeaksConfig::default()),
            seed: None,
            ended: false,
        }
    }
}

impl TriPeaksCore {
    fn emit(&mut self, signal_name: &str, args: &[Variant]) {
        let name = StringName::from(signal_name);
        self.base_mut().emit_signal(&name, args);
    }

    fn emit_board_changed(&mut self) {
        self.emit("board_changed", &[]);
    }

    /// Emit `game_over` on the transition into a won/lost position.
    fn check_end(&mut self) {
        let over = self.game.is_won() || self.game.is_lost();
        if over && !self.ended {
            self.ended = true;
            let won = self.game.is_won().to_variant();
            self.emit("game_over", &[won]);
        } else if !over {
            self.ended = false;
        }
    }

    /// Emit `board_changed` + end check after any state mutation.
    fn after_change(&mut self) {
        self.emit_board_changed();
        self.check_end();
    }

    /// Move the tableau card at `loc` to the waste when legal and
    /// report the change.
    fn move_to_waste(&mut self, loc: Location) -> bool {
        if self.game.move_to_waste(loc) {
            self.after_change();
            true
        } else {
            false
        }
    }

    /// A Dictionary describing one card for GDScript: rank, suit
    /// index/name, face state, the shared SVG file name under
    /// `res://assets/cards/`, a compact label, and colour.
    fn card_dict(card: &Card, face_up: bool) -> VarDictionary {
        let mut dict = VarDictionary::new();
        dict.set("rank", card.rank as i64);
        dict.set("suit", card.suit.index() as i64);
        dict.set("suit_name", card.suit.name());
        dict.set("face_up", face_up);
        dict.set("svg", card.svg_filename());
        dict.set("label", card.label());
        dict.set("is_red", matches!(card.suit, Suit::Hearts | Suit::Diamonds));
        dict
    }
}

#[godot_api]
impl TriPeaksCore {
    /// GDScript signal: positions changed; board scenes rebuild
    /// from the query funcs.
    #[signal]
    fn board_changed();

    /// GDScript signal: the deal ended; `won` is true on a win,
    /// false when no move, draw, or redeal remains.
    #[signal]
    fn game_over(won: bool);

    // -- Game lifecycle ------------------------------------------

    /// Start a fresh shuffled game with the default config (no
    /// redeals, Ace/King wrap-around on). `seed` 0 picks a seed
    /// from the system clock; any other value deals
    /// deterministically.
    #[func]
    fn new_game(&mut self, seed: i64) {
        let seed = if seed == 0 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15)
        } else {
            seed as u64
        };
        self.game = TriPeaksGame::new_game(TriPeaksConfig::default(), seed);
        self.seed = Some(seed);
        self.ended = false;
        self.after_change();
    }

    /// Turn the next stock card onto the waste; redeals the waste
    /// as a new stock instead when the stock is empty and redeals
    /// remain. Returns whether an action happened.
    #[func]
    fn click_stock(&mut self) -> bool {
        if self.game.draw_from_stock() {
            self.after_change();
            true
        } else {
            false
        }
    }

    /// Reverse the last successful action. Returns whether there
    /// was anything to undo.
    #[func]
    fn undo(&mut self) -> bool {
        if self.game.undo() {
            self.after_change();
            true
        } else {
            false
        }
    }

    // -- Moves ----------------------------------------------------

    /// Move the peak card `index` (`peak * 6 + local`, see
    /// `tripeaks_core::Location::Peak`) to the waste when it is
    /// exposed and rank-adjacent to the waste top. Returns whether
    /// the move happened.
    #[func]
    fn click_peak(&mut self, index: i64) -> bool {
        if index < 0 || index >= PEAK_CARDS as i64 {
            return false;
        }
        self.move_to_waste(Location::Peak(index as usize))
    }

    /// Move base-row card `index` (`0..BASE_CARDS`) to the waste
    /// when it is rank-adjacent to the waste top. Returns whether
    /// the move happened.
    #[func]
    fn click_base(&mut self, index: i64) -> bool {
        if index < 0 || index >= BASE_CARDS as i64 {
            return false;
        }
        self.move_to_waste(Location::Base(index as usize))
    }

    // -- State queries -------------------------------------------

    #[func]
    fn is_won(&self) -> bool {
        self.game.is_won()
    }

    #[func]
    fn is_lost(&self) -> bool {
        self.game.is_lost()
    }

    #[func]
    fn get_moves_made(&self) -> i64 {
        self.game.moves_made as i64
    }

    /// The seed the current deal was shuffled with, or -1 when the
    /// position didn't come from a seeded shuffle.
    #[func]
    fn get_seed(&self) -> i64 {
        self.seed.and_then(|s| i64::try_from(s).ok()).unwrap_or(-1)
    }

    /// Tableau cards still on the board (peaks + base row).
    #[func]
    fn remaining(&self) -> i64 {
        self.game.remaining() as i64
    }

    /// Whether clicking the stock would turn a card right now.
    #[func]
    fn can_draw_stock(&self) -> bool {
        !self.game.stock.is_empty()
    }

    /// Whether the waste may be turned over into a new stock now
    /// (stock empty, redeals remaining under the config).
    #[func]
    fn can_redeal(&self) -> bool {
        self.game.can_redeal()
    }

    /// Whether [`Self::undo`] would currently succeed.
    #[func]
    fn can_undo(&self) -> bool {
        self.game.moves_made > 0
    }

    /// Number of cards in the stock.
    #[func]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    /// Number of cards turned to the waste pile.
    #[func]
    fn waste_len(&self) -> i64 {
        self.game.waste.len() as i64
    }

    /// Card at waste position `index` (0 = first turned; the top
    /// card is `waste_len() - 1`). Empty Dictionary when out of
    /// range.
    #[func]
    fn waste_card(&self, index: i64) -> VarDictionary {
        self.game
            .waste
            .get(index as usize)
            .map(|card| Self::card_dict(card, true))
            .unwrap_or_default()
    }

    /// The waste top card (the only playable waste card). Empty
    /// Dictionary when the waste is empty.
    #[func]
    fn waste_top(&self) -> VarDictionary {
        self.game
            .waste_top()
            .map(|card| Self::card_dict(&card, true))
            .unwrap_or_default()
    }

    /// Card at peak position `index` (`peak * 6 + local`), or an
    /// empty Dictionary once removed. `face_up` reports the exposed
    /// state: a peak card renders its back until every card
    /// covering it is gone.
    #[func]
    fn peak_card(&self, index: i64) -> VarDictionary {
        if index < 0 || index >= PEAK_CARDS as i64 {
            return VarDictionary::new();
        }
        let index = index as usize;
        self.game
            .card_at(Location::Peak(index))
            .map(|card| Self::card_dict(&card, self.game.is_peak_exposed(index)))
            .unwrap_or_default()
    }

    /// Card at base-row position `index` (`0..BASE_CARDS`), always
    /// face-up while present; empty Dictionary once removed.
    #[func]
    fn base_card(&self, index: i64) -> VarDictionary {
        self.game
            .card_at(Location::Base(index as usize))
            .map(|card| Self::card_dict(&card, true))
            .unwrap_or_default()
    }

    /// Whether peak card `index` is uncovered (every covering card
    /// removed) and so renders face-up.
    #[func]
    fn peak_exposed(&self, index: i64) -> bool {
        index >= 0 && (index as usize) < PEAK_CARDS && self.game.is_peak_exposed(index as usize)
    }

    /// Whether [`Self::click_peak`] would move this card now:
    /// present, exposed, and rank-adjacent to the waste top. The
    /// board uses this to highlight playable cards.
    #[func]
    fn peak_playable(&self, index: i64) -> bool {
        index >= 0
            && (index as usize) < PEAK_CARDS
            && self.game.can_move_to_waste(Location::Peak(index as usize))
    }

    /// Whether [`Self::click_base`] would move this card now.
    #[func]
    fn base_playable(&self, index: i64) -> bool {
        index >= 0
            && (index as usize) < BASE_CARDS
            && self.game.can_move_to_waste(Location::Base(index as usize))
    }
}
