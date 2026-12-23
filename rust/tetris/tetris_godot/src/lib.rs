// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]
// SAFETY: `unsafe impl ExtensionLibrary` is required by godot-rust boilerplate.
// This is Tier C Godot glue per docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#![allow(unsafe_code)]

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
        godot_print!("ready called");
        let (sender, receiver) = mpsc::channel();
        self.game = Some(Game::new(sender));
        self.events = Some(receiver);

        //  is this required?
        self.base_mut().set_process(true);
    }

    fn process(&mut self, delta: f64) {
        // godot_print!("process called");
        if let Some(game) = &mut self.game {
            game.tick(delta as f32);
        }

        let pending_events: Vec<GameEvent> = self
            .events
            .as_ref()
            .map(|events| events.try_iter().collect())
            .unwrap_or_default();

        for event in pending_events {
            match event {
                GameEvent::Moved { dx, dy } => {
                    let signal_name = StringName::from("on_moved");
                    self.base_mut()
                        .emit_signal(&signal_name, &[dx.to_variant(), dy.to_variant()]);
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
    fn snapshot(&self) -> VarDictionary {
        let mut result = VarDictionary::new();

        let Some(game) = &self.game else {
            return result;
        };

        let snapshot = game.snapshot();

        let mut cells = Array::<VarDictionary>::new();
        for (x, y, is_falling, shape_idx) in snapshot.cells {
            let mut cell = VarDictionary::new();
            cell.set("x", x as i64);
            cell.set("y", y as i64);
            cell.set("is_falling", is_falling);
            cell.set("shape_index", shape_idx as i64);
            cells.push(&cell);
        }

        let mut held_cells = Array::<VarDictionary>::new();
        if let Some((_, preview)) = snapshot.held_cells {
            for (x, y) in preview {
                let mut cell = VarDictionary::new();
                cell.set("x", x as i64);
                cell.set("y", y as i64);
                held_cells.push(&cell);
            }
        }

        result.set("cells", &cells.to_variant());
        result.set("score", snapshot.score as i64);
        result.set("high_score", snapshot.high_score as i64);
        result.set("held_cells", &held_cells.to_variant());

        result
    }

    #[func]
    fn move_by(&mut self, dx: i32, dy: i32) {
        if let Some(game) = &mut self.game {
            game.move_by(dx, dy);
        }
    }

    #[func]
    fn rotate_clockwise(&mut self) {
        if let Some(game) = &mut self.game {
            game.rotate_clockwise();
        }
    }

    #[func]
    fn rotate_counterclockwise(&mut self) {
        if let Some(game) = &mut self.game {
            game.rotate_counterclockwise();
        }
    }

    #[func]
    fn hold_piece(&mut self) {
        if let Some(game) = &mut self.game {
            game.hold_piece();
        }
    }
}
