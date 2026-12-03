use godot::prelude::*;
use std::sync::mpsc::{self, Receiver};

use tetris_core::{Game, GameEvent};

#[derive(GodotClass)]
#[class(base=Node)]
struct TetrisCore {
    base: Base<Node>,
    game: Option<Game>,
    events: Option<Receiver<GameEvent>>,
}

#[godot_api]
impl INode for TetrisCore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            game: None,
            events: None,
        }
    }

    fn ready(&mut self) {
        let (sender, receiver) = mpsc::channel();
        self.game = Some(Game::new(sender));
        self.events = Some(receiver);
    }
}