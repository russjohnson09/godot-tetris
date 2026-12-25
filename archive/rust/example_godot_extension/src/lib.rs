//! Bare-minimum Godot 4 GDExtension example, written in Rust with
//! [godot-rust](https://godot-rust.github.io/book/intro/).
//!
//! This single file is the entire extension. It demonstrates the three
//! pieces every Rust GDExtension is built from, and nothing else:
//!
//! 1. the `#[gdextension]` entry point ([`ExtensionLibrary`]),
//! 2. a `#[derive(GodotClass)]` node type with an exported property, and
//! 3. functions/signals callable from GDScript (`#[func]` / `#[signal]`).
//!
//! Use the example from GDScript:
//!
//! ```gdscript
//! var greeter = $ExampleGreeter
//! greeter.greeted.connect(func(count): print("greeted ", count, " time(s)"))
//! print(greeter.greet("Godot"))  # "Hello from Rust, Godot!"
//! print(greeter.get_count())     # 1
//! ```
//!
//! See `README.MD` in this directory for how to build this crate for your
//! editor/OS and for Android, and for the minimal Godot project that uses
//! it (`godot_example_extension/` at the repository root). The real
//! extensions in this repository follow the same shape, plus whatever
//! logic they actually need: `rust/soundboard/soundboard_godot`,
//! `rust/othello/othello_godot`, `rust/tetris/tetris_godot`.

// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use godot::classes::{INode, Node};
use godot::prelude::*;

/// The extension entry point. The `#[gdextension]` attribute generates the
/// `gdext_rust_init` symbol named by `entry_symbol` in the `.gdextension`
/// file (`godot_example_extension/ExampleGodotExtension.gdextension`), which
/// is how Godot finds and loads this library. One per extension; the struct
/// itself is never instantiated.
struct ExampleGodotExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ExampleGodotExtension {}

/// A Godot node exposed to GDScript as `ExampleGreeter`.
///
/// `#[class(base = Node)]` says GDScript sees it as a `Node` subclass, so it
/// can be added to any scene tree like a built-in node.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct ExampleGreeter {
    base: Base<Node>,

    /// Shown in the editor inspector; editable from GDScript as
    /// `greeter.greeting = "..."`. `#[export]` implies a regular
    /// `#[var]` property plus the inspector widget.
    #[export]
    greeting: GString,

    /// Plain Rust state: not visible to GDScript except through the
    /// functions below.
    count: i32,
}

#[godot_api]
impl INode for ExampleGreeter {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            greeting: "Hello from Rust".into(),
            count: 0,
        }
    }

    fn ready(&mut self) {
        godot_print!("ExampleGreeter ready");
    }
}

#[godot_api]
impl ExampleGreeter {
    /// GDScript signal: `greeter.greeted.connect(_on_greeted)`.
    #[signal]
    fn greeted(count: i32);

    /// Builds `"<greeting>, <name>!"`, counts the call, emits `greeted`
    /// with the new count, and returns the message to GDScript.
    #[func]
    fn greet(&mut self, name: GString) -> GString {
        self.count += 1;
        let message = format!("{}, {}!", self.greeting, name);
        godot_print!("{}", message);

        // Hoist the Variant out of the emit call: `base_mut()` mutably
        // borrows `self`, so `self.count` cannot be read inside it.
        let count_variant = self.count.to_variant();
        let signal_name = StringName::from("greeted");
        self.base_mut().emit_signal(&signal_name, &[count_variant]);

        GString::from(&message)
    }

    /// How many times [`Self::greet`] has been called on this node.
    #[func]
    fn get_count(&self) -> i32 {
        self.count
    }

    /// Resets the counter incremented by [`Self::greet`].
    #[func]
    fn reset_count(&mut self) {
        self.count = 0;
    }
}
