use std::time::Instant;

use egui::{pos2, vec2, Key, PointerButton, Pos2, RawInput};
use ggez::{
	input::keyboard::KeyInput,
	winit::{
		event::MouseButton,
		keyboard::{Key as WinitKey, ModifiersState, NamedKey},
	},
};

/// Contains and manages everything related to the [`egui`] input
///
/// such as the location of the mouse or the pressed keys
pub struct Input {
	dt: Instant,
	pointer_pos: Pos2,
	/// Last modifiers reported by a key/button event, attached to
	/// `MouseWheel` events (egui reads Ctrl+scroll as zoom).
	modifiers: egui::Modifiers,
	/// Window size in egui points — re-applied to `raw` every
	/// frame because `RawInput::take` consumes `screen_rect`.
	screen_size: egui::Vec2,
	pub(crate) raw: RawInput,
	pub(crate) scale_factor: f32,
}

impl Default for Input {
	/// scale_factor: 1.0
	fn default() -> Self {
		Self {
			dt: Instant::now(),
			pointer_pos: Default::default(),
			modifiers: egui::Modifiers::NONE,
			screen_size: Default::default(),
			raw: Default::default(),
			scale_factor: 1.0,
		}
	}
}

impl Input {
	pub(crate) fn take(&mut self) -> RawInput {
		self.raw.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, self.screen_size));
		self.raw.predicted_dt = self.dt.elapsed().as_secs_f32();
		self.dt = Instant::now();
		self.raw.take()
	}

	/// Forwards a ggez `mouse_motion_event` to egui.
	pub fn on_pointer_moved(&mut self, x: f32, y: f32) {
		self.pointer_pos = pos2(x / self.scale_factor, y / self.scale_factor);
		self.raw
			.events
			.push(egui::Event::PointerMoved(self.pointer_pos));
	}

	/// Forwards a ggez `mouse_button_down_event`/`mouse_button_up_event`
	/// to egui. `mods` is `ctx.keyboard.active_modifiers`.
	pub fn on_pointer_button(
		&mut self,
		x: f32,
		y: f32,
		button: MouseButton,
		pressed: bool,
		mods: ModifiersState,
	) {
		let Some(button) = translate_mouse_button(button) else {
			return;
		};
		self.modifiers = translate_modifiers(mods);
		self.on_pointer_moved(x, y);
		self.raw.events.push(egui::Event::PointerButton {
			button,
			pos: self.pointer_pos,
			pressed,
			modifiers: self.modifiers,
		});
	}

	/// Forwards a ggez `mouse_wheel_event` to egui.
	pub fn on_mouse_wheel(&mut self, x: f32, y: f32) {
		self.raw.events.push(egui::Event::MouseWheel {
			unit: egui::MouseWheelUnit::Point,
			delta: vec2(x, y),
			phase: egui::TouchPhase::Move,
			source: egui::MouseWheelSource::Unknown,
			modifiers: self.modifiers,
		});
	}

	/// Forwards a ggez `key_down_event`/`key_up_event` to egui: named
	/// keys become `Event::Key`s and character-producing keys
	/// additionally become `Event::Text` — egui's `TextEdit` inserts
	/// on `Event::Text`, not on key events. Ctrl/Alt/Super chords
	/// produce no text, so e.g. Ctrl+C is a shortcut, never typed
	/// into a field.
	pub fn on_key(&mut self, input: &KeyInput, pressed: bool, repeat: bool) {
		let modifiers = translate_modifiers(input.mods);
		self.modifiers = modifiers;
		if let WinitKey::Named(named) = &input.event.logical_key {
			if let Some(key) = translate_named_key(named) {
				self.raw.events.push(egui::Event::Key {
					key,
					physical_key: None,
					pressed,
					repeat,
					modifiers,
				});
			}
		}
		if pressed {
			let chorded = input
				.mods
				.intersects(ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER);
			if !chorded {
				for c in typed_text(&input.event.logical_key).chars() {
					if !c.is_control() {
						self.raw.events.push(egui::Event::Text(c.to_string()));
					}
				}
			}
		}
	}

	/// Set the scale_factor and update the screen_rect
	pub fn set_scale_factor(&mut self, scale_factor: f32, (w, h): (f32, f32)) {
		self.scale_factor = scale_factor;
		self.resize_event(w, h);
	}

	/// Update the window size used for the screen_rect
	pub fn resize_event(&mut self, w: f32, h: f32) {
		self.screen_size = vec2(w, h) / self.scale_factor;
	}
}

/// The text a logical key produces when typed into a text field:
/// the character itself, or `" "` for the (named) space bar.
fn typed_text(key: &WinitKey) -> String {
	match key {
		WinitKey::Character(s) => s.to_string(),
		WinitKey::Named(NamedKey::Space) => " ".to_string(),
		_ => String::new(),
	}
}

#[inline]
fn translate_mouse_button(button: MouseButton) -> Option<PointerButton> {
	Some(match button {
		MouseButton::Left => PointerButton::Primary,
		MouseButton::Middle => PointerButton::Middle,
		MouseButton::Right => PointerButton::Secondary,
		_ => return None,
	})
}

/// Map a winit named (non-character) key to its egui equivalent,
/// for the keys a form can care about. Modifier keys themselves
/// and everything else return `None` (egui tracks modifiers from
/// the modifier state carried by each event).
#[inline]
fn translate_named_key(key: &NamedKey) -> Option<Key> {
	Some(match key {
		NamedKey::Enter => Key::Enter,
		NamedKey::Escape => Key::Escape,
		NamedKey::Backspace => Key::Backspace,
		NamedKey::Delete => Key::Delete,
		NamedKey::Insert => Key::Insert,
		NamedKey::Tab => Key::Tab,
		NamedKey::Space => Key::Space,
		NamedKey::ArrowUp => Key::ArrowUp,
		NamedKey::ArrowDown => Key::ArrowDown,
		NamedKey::ArrowLeft => Key::ArrowLeft,
		NamedKey::ArrowRight => Key::ArrowRight,
		NamedKey::Home => Key::Home,
		NamedKey::End => Key::End,
		NamedKey::PageUp => Key::PageUp,
		NamedKey::PageDown => Key::PageDown,
		_ => return None,
	})
}

#[inline]
fn translate_modifiers(mods: ModifiersState) -> egui::Modifiers {
	egui::Modifiers {
		alt: mods.contains(ModifiersState::ALT),
		ctrl: mods.contains(ModifiersState::CONTROL),
		shift: mods.contains(ModifiersState::SHIFT),
		#[cfg(not(target_os = "macos"))]
		mac_cmd: false,
		#[cfg(not(target_os = "macos"))]
		command: mods.contains(ModifiersState::CONTROL),
		#[cfg(target_os = "macos")]
		mac_cmd: mods.contains(ModifiersState::SUPER),
		#[cfg(target_os = "macos")]
		command: mods.contains(ModifiersState::SUPER),
	}
}
