use std::time::{SystemTime, UNIX_EPOCH};

use gdnative::prelude::*;
use tripeaks_core::{Card, Location, Suit, TriPeaksConfig, TriPeaksGame, BASE_CARDS, PEAK_CARDS};

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct TriPeaksCore {
    game: TriPeaksGame,
    seed: Option<u64>,
    ended: bool,
}

impl TriPeaksCore {
    fn emit_board_changed(owner: &Node) {
        owner.emit_signal("board_changed", &[]);
    }

    fn check_end(&mut self, owner: &Node) {
        let over = self.game.is_won() || self.game.is_lost();
        if over && !self.ended {
            self.ended = true;
            owner.emit_signal("game_over", &[Variant::new(self.game.is_won())]);
        } else if !over {
            self.ended = false;
        }
    }

    fn after_change(&mut self, owner: &Node) {
        Self::emit_board_changed(owner);
        self.check_end(owner);
    }

    fn move_to_waste(&mut self, owner: &Node, loc: Location) -> bool {
        if self.game.move_to_waste(loc) {
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    fn card_dict(card: &Card, face_up: bool) -> Dictionary {
        let dict = Dictionary::new();
        dict.insert("rank", i64::from(card.rank));
        dict.insert("suit", card.suit.index() as i64);
        dict.insert("suit_name", card.suit.name());
        dict.insert("face_up", face_up);
        dict.insert("svg", card.svg_filename());
        dict.insert("label", card.label());
        dict.insert(
            "is_red",
            matches!(card.suit, Suit::Hearts | Suit::Diamonds),
        );
        dict.into_shared()
    }

    fn empty_dict() -> Dictionary {
        Dictionary::new().into_shared()
    }
}

#[methods]
impl TriPeaksCore {
    fn register_signals(builder: &ClassBuilder<Self>) {
        builder.signal("board_changed").done();
        builder
            .signal("game_over")
            .with_param_default("won", Variant::new(false))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        Self {
            game: TriPeaksGame::empty(TriPeaksConfig::default()),
            seed: None,
            ended: false,
        }
    }

    #[method]
    fn new_game(&mut self, #[base] owner: &Node, seed: i64) {
        let seed = if seed == 0 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15)
        } else {
            seed as u64
        };
        self.game = TriPeaksGame::new_game(TriPeaksConfig::default(), seed);
        self.seed = Some(seed);
        self.ended = false;
        self.after_change(owner);
    }

    #[method]
    fn click_stock(&mut self, #[base] owner: &Node) -> bool {
        if self.game.draw_from_stock() {
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    #[method]
    fn undo(&mut self, #[base] owner: &Node) -> bool {
        if self.game.undo() {
            self.after_change(owner);
            true
        } else {
            false
        }
    }

    #[method]
    fn click_peak(&mut self, #[base] owner: &Node, index: i64) -> bool {
        if index < 0 || index >= PEAK_CARDS as i64 {
            return false;
        }
        self.move_to_waste(owner, Location::Peak(index as usize))
    }

    #[method]
    fn click_base(&mut self, #[base] owner: &Node, index: i64) -> bool {
        if index < 0 || index >= BASE_CARDS as i64 {
            return false;
        }
        self.move_to_waste(owner, Location::Base(index as usize))
    }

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

    #[method]
    fn get_seed(&self) -> i64 {
        self.seed
            .and_then(|seed| i64::try_from(seed).ok())
            .unwrap_or(-1)
    }

    #[method]
    fn remaining(&self) -> i64 {
        self.game.remaining() as i64
    }

    #[method]
    fn can_draw_stock(&self) -> bool {
        !self.game.stock.is_empty()
    }

    #[method]
    fn can_redeal(&self) -> bool {
        self.game.can_redeal()
    }

    #[method]
    fn can_undo(&self) -> bool {
        self.game.moves_made > 0
    }

    #[method]
    fn stock_count(&self) -> i64 {
        self.game.stock.len() as i64
    }

    #[method]
    fn waste_len(&self) -> i64 {
        self.game.waste.len() as i64
    }

    #[method]
    fn waste_card(&self, index: i64) -> Dictionary {
        if index < 0 {
            return Self::empty_dict();
        }
        self.game
            .waste
            .get(index as usize)
            .map(|card| Self::card_dict(card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    #[method]
    fn waste_top(&self) -> Dictionary {
        self.game
            .waste_top()
            .map(|card| Self::card_dict(&card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    #[method]
    fn peak_card(&self, index: i64) -> Dictionary {
        if index < 0 || index >= PEAK_CARDS as i64 {
            return Self::empty_dict();
        }
        let index = index as usize;
        self.game
            .card_at(Location::Peak(index))
            .map(|card| Self::card_dict(&card, self.game.is_peak_exposed(index)))
            .unwrap_or_else(Self::empty_dict)
    }

    #[method]
    fn base_card(&self, index: i64) -> Dictionary {
        if index < 0 || index >= BASE_CARDS as i64 {
            return Self::empty_dict();
        }
        self.game
            .card_at(Location::Base(index as usize))
            .map(|card| Self::card_dict(&card, true))
            .unwrap_or_else(Self::empty_dict)
    }

    #[method]
    fn peak_exposed(&self, index: i64) -> bool {
        index >= 0 && (index as usize) < PEAK_CARDS && self.game.is_peak_exposed(index as usize)
    }

    #[method]
    fn peak_playable(&self, index: i64) -> bool {
        index >= 0
            && (index as usize) < PEAK_CARDS
            && self
                .game
                .can_move_to_waste(Location::Peak(index as usize))
    }

    #[method]
    fn base_playable(&self, index: i64) -> bool {
        index >= 0
            && (index as usize) < BASE_CARDS
            && self
                .game
                .can_move_to_waste(Location::Base(index as usize))
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<TriPeaksCore>();
}

godot_init!(init);
