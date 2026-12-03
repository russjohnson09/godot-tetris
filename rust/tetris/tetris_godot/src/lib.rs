use godot::prelude::*;
use std::sync::mpsc::{self, Receiver};

use tetris_core::{Game, GameEvent};


struct TetrisGodot;

#[gdextension]
unsafe impl ExtensionLibrary for TetrisGodot {}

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

    fn process(&mut self, delta: f64) {
        if let Some(game) = &mut self.game {
            game.tick(delta as f32);
        }

        let pending_events: Vec<GameEvent> = self.events
            .as_ref()
            .map(|events| events.try_iter().collect())
            .unwrap_or_default();

        for event in pending_events {
            match event {
                GameEvent::Moved { dx, dy } => {
                    let signal_name = StringName::from("on_moved");
                    self.base_mut().emit_signal(
                        &signal_name,
                        &[dx.to_variant(), dy.to_variant()],
                    );
                }
                GameEvent::Held => {
                    let signal_name = StringName::from("on_held");
                    self.base_mut().emit_signal(&signal_name, &[]);
                }
                _ => {}
            }
        }
    }
}


#[godot_api]
impl TetrisCore {
    #[signal]
    fn on_held();

    #[signal]
    fn on_moved(x: i32, y: i32);

    #[func]
    fn snapshot(&self) -> Dictionary {
        let mut result = Dictionary::new();

        let Some(game) = &self.game else {
            return result;
        };

        let snapshot = game.snapshot();

        let mut cells = Array::<Dictionary>::new();
        for (x, y, is_falling) in snapshot.cells {
            let mut cell = Dictionary::new();
            cell.set("x", x as i64);
            cell.set("y", y as i64);
            cell.set("is_falling", is_falling);
            cells.push(&cell);
        }

        let mut held_cells = Array::<Dictionary>::new();
        if let Some(preview) = snapshot.held_cells {
            for (x, y) in preview {
                let mut cell = Dictionary::new();
                cell.set("x", x as i64);
                cell.set("y", y as i64);
                held_cells.push(&cell);
            }
        }

        result.set("cells", cells);
        result.set("score", snapshot.score as i64);
        result.set("held_cells", held_cells);

        result
    }
}