//! Minimal egui backend for ggez 0.10, just enough to show the
//! online-play popup (`online_popup`) over the start menu.
//!
//! The painter half is ported from the vendored `ggegui` crate in
//! `rust/openrouter_chat/ggegui` (ggez 0.9, egui 0.26): tessellate
//! egui's shapes into ggez meshes textured by egui's font/atlas
//! images. Those graphics calls (`Mesh::from_data`,
//! `Image::from_pixels`, `Canvas::draw_textured_mesh` and the
//! scissor/blend-mode setters) all still exist in ggez 0.10.
//!
//! The input half had to be rewritten: ggegui 0.9 polls
//! `ctx.keyboard`/`ctx.mouse` and a separate `text_input_event`,
//! neither of which exists in ggez 0.10 (its `EventHandler` is
//! purely event-driven, text arrives as `Key::Character` in
//! `key_down_event`). So this backend is fed from our own event
//! handlers (`on_key`, `on_pointer_button`, …) instead.
//!
//! Frame flow (the same shape as ggegui's `Gui`):
//! `begin_frame` → build egui UI → `end_frame` (tessellates) →
//! `bake` (uploads textures/meshes, needs a `&Context`) in
//! `update`, then `draw_painter` onto the frame's canvas in
//! `draw`. Clipboard output from egui is not wired back to the
//! OS (no paste into the popup's text fields — typing still
//! works), matching what the old inline menu fields offered.

use std::collections::{HashMap, LinkedList};
use std::time::Instant;

use egui::{Key, PointerButton, Pos2, RawInput, pos2, vec2};
use ggez::Context;
use ggez::graphics::{self, BlendComponent, BlendFactor, BlendMode, BlendOperation, Canvas};
use ggez::input::keyboard::KeyInput;
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};

/// egui backend state: the egui context, the raw input accumulated
/// from ggez events since the last frame, and the baked painter
/// (textures + meshes) ready to draw.
pub struct GuiBackend {
    context: egui::Context,
    raw: RawInput,
    /// Window size in egui points (this backend runs at a 1.0
    /// scale factor, so points == pixels). Re-applied to `raw`
    /// every frame because `RawInput::take` consumes the previous
    /// `screen_rect`.
    screen_size: egui::Vec2,
    /// Last modifiers reported by a key/button event, attached to
    /// `MouseWheel` events (egui reads Ctrl+scroll as zoom).
    modifiers: egui::Modifiers,
    last_frame: Instant,
    painter: Painter,
}

impl GuiBackend {
    pub fn new(ctx: &Context) -> GuiBackend {
        let (w, h) = ctx.gfx.size();
        GuiBackend {
            context: egui::Context::default(),
            raw: RawInput::default(),
            screen_size: vec2(w, h),
            modifiers: egui::Modifiers::NONE,
            last_frame: Instant::now(),
            painter: Painter::default(),
        }
    }

    /// Start an egui frame, consuming the input accumulated since
    /// the last one. The returned context is a clone of the inner
    /// one (the usual egui pattern): build the UI with it, then
    /// call [`Self::end_frame`].
    pub fn begin_frame(&mut self) -> egui::Context {
        self.raw.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, self.screen_size));
        self.raw.predicted_dt = self.last_frame.elapsed().as_secs_f32();
        self.last_frame = Instant::now();
        self.context.begin_pass(self.raw.take());
        self.context.clone()
    }

    /// Finish the frame begun by [`Self::begin_frame`]: tessellate
    /// the shapes it produced and queue the texture deltas for
    /// [`Self::bake`].
    pub fn end_frame(&mut self) {
        let egui::FullOutput {
            textures_delta,
            shapes,
            pixels_per_point,
            ..
        } = self.context.end_pass();
        self.painter.shapes = self.context.tessellate(shapes, pixels_per_point);
        self.painter.textures_delta.push_front(textures_delta);
    }

    /// Upload the queued textures and build the meshes for the
    /// shapes from the last [`Self::end_frame`].
    pub fn bake(&mut self, ctx: &Context) {
        self.painter.bake(ctx);
    }

    /// Draw the baked egui shapes onto `canvas` (on top of
    /// whatever the game already drew there).
    pub fn draw_painter(&mut self, canvas: &mut Canvas) {
        self.painter.draw(canvas);
    }

    // -- input, fed from the ggez EventHandler callbacks ---------

    pub fn on_pointer_moved(&mut self, x: f32, y: f32) {
        self.raw.events.push(egui::Event::PointerMoved(pos2(x, y)));
    }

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
        // egui wants the pointer position carried by the button
        // event itself, not just by the preceding motion event.
        let pos = pos2(x, y);
        self.raw.events.push(egui::Event::PointerMoved(pos));
        self.raw.events.push(egui::Event::PointerButton {
            button,
            pos,
            pressed,
            modifiers: self.modifiers,
        });
    }

    pub fn on_mouse_wheel(&mut self, x: f32, y: f32) {
        self.raw.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(x, y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: self.modifiers,
        });
    }

    pub fn on_resize(&mut self, width: f32, height: f32) {
        self.screen_size = vec2(width, height);
    }

    /// A key press/release. Named keys (Enter, Backspace, arrows,
    /// Escape, …) become egui `Event::Key`s; character-producing
    /// keys (including Space, which winit reports as
    /// `NamedKey::Space` with no `Character`) additionally become
    /// `Event::Text` so text fields receive the typed character —
    /// egui's `TextEdit` inserts on `Event::Text`, not on the
    /// Space key event. Ctrl/Alt/Super chords produce no text, so
    /// e.g. Ctrl+C is a shortcut, never typed into a field.
    pub fn on_key(&mut self, input: &KeyInput, pressed: bool, repeat: bool) {
        let modifiers = translate_modifiers(input.mods);
        self.modifiers = modifiers;
        if let WinitKey::Named(named) = &input.event.logical_key
            && let Some(key) = translate_named_key(named)
        {
            self.raw.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat,
                modifiers,
            });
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

/// Map a winit named (non-character) key to its egui equivalent,
/// for the keys a form can care about. Modifier keys themselves
/// and everything else return `None` (egui tracks modifiers from
/// the modifier state carried by each event).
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

fn translate_mouse_button(button: MouseButton) -> Option<PointerButton> {
    Some(match button {
        MouseButton::Left => PointerButton::Primary,
        MouseButton::Middle => PointerButton::Middle,
        MouseButton::Right => PointerButton::Secondary,
        _ => return None,
    })
}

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

/// Baked egui rendering: atlas textures plus one mesh per painted
/// primitive, rebuilt every frame. Ported from ggegui's
/// `Painter` (see module docs), with two guards added: clipped
/// primitives whose (rounded) clip rect is empty or off-canvas
/// are skipped instead of panicking in `set_scissor_rect`, and a
/// primitive whose texture was already freed is skipped instead
/// of indexing a missing texture.
#[derive(Default)]
struct Painter {
    shapes: Vec<egui::ClippedPrimitive>,
    textures_delta: LinkedList<egui::TexturesDelta>,
    paint_jobs: Vec<(egui::TextureId, graphics::Mesh, graphics::Rect)>,
    textures: HashMap<egui::TextureId, graphics::Image>,
}

impl Painter {
    fn bake(&mut self, ctx: &Context) {
        while let Some(textures_delta) = self.textures_delta.pop_front() {
            self.update_textures(ctx, textures_delta);
        }
        for egui::ClippedPrimitive {
            primitive,
            clip_rect,
        } in self.shapes.iter()
        {
            // egui custom callback primitives (e.g. glow) are not
            // used by this popup; skip rather than panic.
            let egui::epaint::Primitive::Mesh(mesh) = primitive else {
                continue;
            };
            if mesh.vertices.len() < 3 {
                continue;
            }
            let vertices = mesh
                .vertices
                .iter()
                .map(|v| graphics::Vertex {
                    position: [v.pos.x, v.pos.y],
                    uv: [v.uv.x, v.uv.y],
                    color: egui::Rgba::from(v.color).to_array(),
                })
                .collect::<Vec<_>>();
            self.paint_jobs.push((
                mesh.texture_id,
                graphics::Mesh::from_data(
                    ctx,
                    graphics::MeshData {
                        vertices: vertices.as_slice(),
                        indices: mesh.indices.as_slice(),
                    },
                ),
                // egui clip rect (points) → ggez scissor rect
                // (pixels; this backend runs at scale factor 1.0).
                graphics::Rect::new(
                    clip_rect.min.x,
                    clip_rect.min.y,
                    clip_rect.max.x - clip_rect.min.x,
                    clip_rect.max.y - clip_rect.min.y,
                ),
            ));
        }
        self.shapes.clear();
    }

    fn draw(&mut self, canvas: &mut Canvas) {
        let prev_blend = canvas.blend_mode();
        // egui vertices are premultiplied-alpha; this is the blend
        // state ggegui used for them.
        canvas.set_blend_mode(BlendMode {
            color: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::OneMinusDstAlpha,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            },
        });
        let jobs = std::mem::take(&mut self.paint_jobs);
        for (id, mesh, clip) in &jobs {
            if clip.w <= 0.0 || clip.h <= 0.0 {
                continue;
            }
            let Some(texture) = self.textures.get(id) else {
                continue;
            };
            if canvas.set_scissor_rect(*clip).is_err() {
                continue;
            }
            canvas.draw_textured_mesh(
                mesh.clone(),
                texture.clone(),
                graphics::DrawParam::default(),
            );
        }
        canvas.set_default_scissor_rect();
        canvas.set_blend_mode(prev_blend);
    }

    fn update_textures(&mut self, ctx: &Context, textures_delta: egui::TexturesDelta) {
        for (id, deltas) in &textures_delta.set {
            for delta in deltas {
                if delta.pos.is_some() {
                    eprintln!("Error: Non-zero offset texture updates are not implemented yet");
                    continue;
                }
                // egui uploads the font atlas as a `ColorImage` like any
                // other texture — `ImageData` has no other variants.
                let egui::ImageData::Color(image) = &delta.image;
                let image = color_to_image(image.as_ref(), ctx);
                self.textures.insert(*id, image);
            }
        }
        for id in &textures_delta.free {
            self.textures.remove(id);
        }
    }
}

fn color_to_image(color: &egui::ColorImage, ctx: &Context) -> graphics::Image {
    assert_eq!(
        color.width() * color.height(),
        color.pixels().len(),
        "Mismatch between texture size and texel count"
    );
    let mut pixels: Vec<u8> = Vec::with_capacity(color.pixels().len() * 4);
    for pixel in color.pixels() {
        pixels.extend(pixel.to_array());
    }
    graphics::Image::from_pixels(
        ctx,
        pixels.as_slice(),
        graphics::ImageFormat::Rgba8UnormSrgb,
        color.width() as u32,
        color.height() as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_keys_translate_to_the_expected_egui_keys() {
        assert_eq!(translate_named_key(&NamedKey::Enter), Some(Key::Enter));
        assert_eq!(translate_named_key(&NamedKey::Escape), Some(Key::Escape));
        assert_eq!(
            translate_named_key(&NamedKey::Backspace),
            Some(Key::Backspace)
        );
        assert_eq!(translate_named_key(&NamedKey::Tab), Some(Key::Tab));
        assert_eq!(translate_named_key(&NamedKey::Space), Some(Key::Space));
        assert_eq!(
            translate_named_key(&NamedKey::ArrowLeft),
            Some(Key::ArrowLeft)
        );
        assert_eq!(translate_named_key(&NamedKey::Home), Some(Key::Home));
        // Modifier keys themselves are not egui keys.
        assert_eq!(translate_named_key(&NamedKey::Shift), None);
        assert_eq!(translate_named_key(&NamedKey::Control), None);
    }

    #[test]
    fn typed_text_covers_characters_and_the_space_bar_only() {
        assert_eq!(
            typed_text(&WinitKey::Character("a".into())),
            "a".to_string()
        );
        assert_eq!(
            typed_text(&WinitKey::Named(NamedKey::Space)),
            " ".to_string()
        );
        assert_eq!(typed_text(&WinitKey::Named(NamedKey::Enter)), "");
        assert_eq!(typed_text(&WinitKey::Named(NamedKey::Backspace)), "");
    }

    #[test]
    fn mouse_buttons_map_to_egui_pointer_buttons() {
        assert_eq!(
            translate_mouse_button(MouseButton::Left),
            Some(PointerButton::Primary)
        );
        assert_eq!(
            translate_mouse_button(MouseButton::Right),
            Some(PointerButton::Secondary)
        );
        assert_eq!(
            translate_mouse_button(MouseButton::Middle),
            Some(PointerButton::Middle)
        );
        assert_eq!(translate_mouse_button(MouseButton::Back), None);
    }

    #[test]
    fn modifiers_carry_shift_and_ctrl_through() {
        let mods = translate_modifiers(ModifiersState::SHIFT | ModifiersState::CONTROL);
        assert!(mods.shift);
        assert!(mods.ctrl);
        assert!(!mods.alt);
    }
}
