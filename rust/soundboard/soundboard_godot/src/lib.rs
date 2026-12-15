// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]
// SAFETY: `unsafe impl ExtensionLibrary` is required by godot-rust boilerplate.
// This is Tier C Godot glue per docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#![allow(unsafe_code)]

use godot::classes::{INode, Node};
use godot::prelude::*;
use soundboard::Soundboard;

struct SoundboardGodot;

#[gdextension]
unsafe impl ExtensionLibrary for SoundboardGodot {}

#[derive(GodotClass)]
#[class(base=Node)]
pub struct SoundboardNode {
    base: Base<Node>,
    board: Option<Soundboard>,
}

#[godot_api]
impl INode for SoundboardNode {
    fn init(base: Base<Node>) -> Self {
        let board = Soundboard::new().ok();
        Self { base, board }
    }

    fn ready(&mut self) {
        godot_print!("SoundboardNode ready");
    }
}

#[godot_api]
impl SoundboardNode {
    #[func]
    pub fn play_twinkle_twinkle(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_twinkle_twinkle();
        }
    }

    #[func]
    pub fn play_all_star(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_all_star();
        }
    }

    #[func]
    pub fn play_mary_had_a_little_lamb(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_mary_had_a_little_lamb();
        }
    }

    #[func]
    pub fn play_ode_to_joy(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_ode_to_joy();
        }
    }

    #[func]
    pub fn play_freak_on_a_leash(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_freak_on_a_leash();
        }
    }

    #[func]
    pub fn play_funkytown(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_funkytown();
        }
    }

    #[func]
    pub fn play_you_win_jingle(&mut self) {
        if let Some(ref board) = self.board {
            let _ = board.play_you_win_jingle();
        }
    }
}
