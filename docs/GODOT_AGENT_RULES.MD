# Godot Agent Rules: Best Practices for Android-Compatible, Configurable Godot Projects

This document outlines recommended agent rules and architectural patterns for developing Godot 4.x projects that:
- Work reliably on Android devices
- Have easily changeable and configurable UIs
- Use scenes that support palette swaps and sprite sheet changes
- Keep core game logic (legal moves, game rules) primarily in Rust via GDExtension
- Minimize Godot-side game logic to presentation and input handling

---

## 1. Architecture: Rust Core + Godot Presentation

### 1.1 Separation of Concerns

```
┌─────────────────────────────────────────────────────────────────┐
│                        Godot Project                            │
├─────────────────────────────────────────────────────────────────┤
│  Scenes (.tscn)          │  Scripts (.gd)                       │
│  ├── Board.tscn          │  ├── board.gd        ← thin wrapper  │
│  ├── Piece.tscn          │  ├── piece.gd        ← thin wrapper  │
│  ├── UI/                 │  ├── ui/                                │
│  │   ├── Hud.tscn        │  │   ├── hud.gd         ← UI logic   │
│  │   ├── Menu.tscn       │  │   ├── menu.gd        ← UI logic   │
│  │   └── Popup.tscn       │  │   └── popup.gd       ← UI logic   │
│  └── Main.tscn           │  └── main.gd           ← coordination│
├─────────────────────────────────────────────────────────────────┤
│                    GDExtension (Rust)                           │
│  ├── GameCore              │  Core game logic                    │
│  │   ├── GameState         │  - Board representation             │
│  │   ├── MoveGen          │  - Legal move generation            │
│  │   ├── Rules            │  - Win/draw detection               │
│  │   └── AI               │  - AI opponent logic                │
│  └── AssetBridge          │  Asset loading helpers              │
└─────────────────────────────────────────────────────────────────┘
```

### 1.2 Godot-Side Responsibilities (Minimal)

| Responsibility | Godot | Rust (GDExtension) |
|----------------|-------|-------------------|
| Board state representation | ❌ | ✅ |
| Legal move generation | ❌ | ✅ |
| Move validation | ❌ | ✅ |
| Win/draw detection | ❌ | ✅ |
| AI decision making | ❌ | ✅ |
| Input handling (click/touch) | ✅ | ❌ |
| Visual representation | ✅ | ❌ |
| Animation/tweening | ✅ | ❌ |
| Sound triggering (via events) | ✅ | ❌ |
| UI layout/navigation | ✅ | ❌ |
| Scene transitions | ✅ | ❌ |
| Asset configuration (textures, colors) | ✅ | ❌ |
| Persistence (save/load) | ✅* | ✅* |

*Shared: Rust owns canonical state; Godot handles platform-specific storage APIs.

### 1.3 Communication Pattern: Events + Direct Calls

```gdscript
# Godot side - thin wrapper around Rust core
class_name BoardController extends Node

@export var core: GameCore  # GDExtension class

# Direct calls for queries
func get_legal_moves(pos: Vector2i) -> Array[Vector2i]:
    return core.get_legal_moves(pos)

# Events for state changes
signal move_made(from: Vector2i, to: Vector2i, piece_type: int)
signal game_over(winner: int)  # 0=draw, 1=player1, 2=player2

func _on_piece_clicked(pos: Vector2i):
    if core.is_valid_move(selected_pos, pos):
        core.make_move(selected_pos, pos)
        move_made.emit(selected_pos, pos, core.get_piece_at(pos))
        if core.is_game_over():
            game_over.emit(core.get_winner())
```

```rust
// Rust side - GDExtension
#[godot::class]
struct GameCore {
    game: Game,  // Pure Rust game logic (no Godot deps)
}

#[godot::methods]
impl GameCore {
    #[method]
    fn get_legal_moves(&self, pos: Vector2i) -> Array<Vector2i> {
        self.game.legal_moves(pos.into())
            .into_iter()
            .map(|m| Vector2i::new(m.x, m.y))
            .collect()
    }

    #[method]
    fn make_move(&mut self, from: Vector2i, to: Vector2i) {
        self.game.make_move(from.into(), to.into());
    }
}
```

---

## 2. Android Compatibility Rules

### 2.1 Input Handling

```gdscript
# Unified input handling for mouse + touch
func _unhandled_input(event: InputEvent) -> void:
    if event is InputEventScreenTouch:
        _handle_touch(event.position, event.pressed)
    elif event is InputEventMouseButton:
        _handle_click(event.position, event.pressed, event.button_index)

func _handle_touch(pos: Vector2, pressed: bool) -> void:
    if pressed:
        _on_board_touched(pos)

func _handle_click(pos: Vector2, pressed: bool, button: int) -> void:
    if pressed and button == MOUSE_BUTTON_LEFT:
        _on_board_touched(pos)

func _on_board_touched(screen_pos: Vector2) -> void:
    var local_pos = get_viewport().get_canvas_transform().affine_inverse() * screen_pos
    var board_pos = world_to_board_coords(local_pos)
    # Delegate to core
```

### 2.2 Screen Scaling & Safe Areas

```gdscript
# In Project Settings → Display → Window:
#   Mode: fullscreen
#   Stretch Mode: canvas_items
#   Stretch Aspect: keep

# In code - handle notches/cutouts
func _ready() -> void:
    DisplayServer.screen_get_safe_area()  # Returns Rect2 excluding notches
    # Use for UI positioning

# Design for multiple aspect ratios:
#   Base resolution: 1080x1920 (portrait) or 1920x1080 (landscape)
#   Anchor UI to edges, not center
#   Use SizeFlags: EXPAND + FILL for responsive layouts
```

### 2.3 Performance Budgets (Mobile)

| Metric | Target | Notes |
|--------|--------|-------|
| Draw calls | < 50 | Batch sprites, use TextureAtlas |
| Texture memory | < 100 MB | Compress with ETC2/ASTC |
| CPU frame time | < 16 ms | 60 FPS; < 33 ms for 30 FPS |
| GPU frame time | < 16 ms | Avoid complex shaders |
| APK size | < 100 MB | Use `export_presets.cfg` to strip debug |

### 2.4 Android-Specific Project Settings

```ini
# project.godot - Android section
[android]
permissions = ["INTERNET", "ACCESS_NETWORK_STATE", "VIBRATE"]
min_sdk = 24
target_sdk = 34
use_gradle = true
gradle_template = "res://android/gradle.template"  # If custom needed

# Export preset (export_presets.cfg)
[preset.0]
name="Android Debug"
platform="Android"
runnable=true
export_path="build/Game.apk"
export_filter="all_resources"
include_filter=""
exclude_filter="*.gd.uid,*.tscn.uid,*.import,.git*,.github*,docs/*,tests/*"
custom_template_debug=""
custom_template_release=""
```

---

## 3. Configurable UI System

### 3.1 Theme-Based Styling (Godot 4 Theme System)

```gdscript
# themes/default_theme.tres
[gd_resource type="Theme" load_steps=4 format=3]

[sub_resource type="StyleBoxFlat" id="StyleBoxFlat_panel"]
bg_color = Color(0.15, 0.15, 0.18, 1)
border_width_bottom = 2
border_width_top = 2
border_width_left = 2
border_width_right = 2
border_color = Color(0.3, 0.3, 0.35, 1)
corner_radius_top_left = 8
corner_radius_top_right = 8
corner_radius_bottom_left = 8
corner_radius_bottom_right = 8

[sub_resource type="FontFile" id="FontFile_main"]
data = ExtResource("1")

[resource]
name = "DefaultTheme"
default_font = SubResource("FontFile_main")
font_sizes = {
    "font_size": 24,
    "font_size_title": 36,
    "font_size_small": 18
}
colors = {
    "font_color": Color(0.95, 0.95, 0.95, 1),
    "font_color_disabled": Color(0.5, 0.5, 0.5, 1),
    "accent_color": Color(0.2, 0.6, 1.0, 1),
    "danger_color": Color(1.0, 0.3, 0.3, 1),
    "success_color": Color(0.3, 0.8, 0.4, 1)
}
styles = {
    "panel": SubResource("StyleBoxFlat_panel"),
    "button": SubResource("StyleBoxFlat_button"),
    "line_edit": SubResource("StyleBoxFlat_line_edit"),
}
```

```gdscript
# Apply theme globally or per-scene
func _ready() -> void:
    var theme = load("res://themes/default_theme.tres")
    get_tree().root.set_theme(theme)  # Global
    # Or per-control:
    # $Panel.set_theme(theme)
```

### 3.2 Palette Swap System

```gdscript
# palette_manager.gd - Autoload singleton
class_name PaletteManager extends Resource

@export var palettes: Dictionary = {
    "classic": {
        "piece_white": Color(0.95, 0.95, 0.95),
        "piece_black": Color(0.15, 0.15, 0.15),
        "board_light": Color(0.9, 0.8, 0.6),
        "board_dark": Color(0.6, 0.4, 0.2),
        "highlight": Color(1.0, 0.8, 0.2, 0.5),
        "last_move": Color(0.3, 1.0, 0.3, 0.4),
    },
    "high_contrast": {
        "piece_white": Color(1, 1, 1),
        "piece_black": Color(0, 0, 0),
        "board_light": Color(1, 1, 1),
        "board_dark": Color(0, 0, 0),
        "highlight": Color(1, 1, 0, 0.6),
        "last_move": Color(0, 1, 0, 0.5),
    },
    "colorblind_friendly": {
        "piece_white": Color(0.9, 0.9, 0.9),
        "piece_black": Color(0.2, 0.2, 0.2),
        "board_light": Color(0.95, 0.85, 0.4),
        "board_dark": Color(0.3, 0.5, 0.2),
        "highlight": Color(1.0, 0.6, 0.0, 0.5),
        "last_move": Color(0.0, 0.7, 1.0, 0.4),
    }
}

var current_palette: String = "classic"

func get_color(key: String) -> Color:
    return palettes[current_palette][key]

func set_palette(name: String) -> void:
    if palettes.has(name):
        current_palette = name
        emit_changed()
    else:
        push_error("Unknown palette: ", name)

signal changed
```

```gdscript
# In Piece.gd - applies palette
@tool
class_name Piece extends Sprite2D

@export var piece_type: int = 0  # 0=white, 1=black, etc.
@export var palette_manager: PaletteManager

func _ready() -> void:
    if palette_manager:
        palette_manager.changed.connect(_update_color)
    _update_color()

func _update_color() -> void:
    if palette_manager:
        var key = "piece_white" if piece_type == 0 else "piece_black"
        modulate = palette_manager.get_color(key)
```

### 3.3 Sprite Sheet Configuration

```gdscript
# sprite_sheet_config.tres - Resource for sprite sheet metadata
class_name SpriteSheetConfig extends Resource

@export var texture: Texture2D
@export var frame_size: Vector2i = Vector2i(64, 64)
@export var columns: int = 6
@export var rows: int = 2
@export var piece_mapping: Dictionary = {
    # piece_type -> frame_index
    "pawn_white": 0,
    "knight_white": 1,
    "bishop_white": 2,
    "rook_white": 3,
    "queen_white": 4,
    "king_white": 5,
    "pawn_black": 6,
    "knight_black": 7,
    "bishop_black": 8,
    "rook_black": 9,
    "queen_black": 10,
    "king_black": 11,
}

func get_frame_coords(piece_key: String) -> Vector2i:
    var idx = piece_mapping[piece_key]
    var x = idx % columns
    var y = idx / columns
    return Vector2i(x, y)
```

```gdscript
# In Piece.tscn - uses SpriteSheetConfig
@tool
class_name Piece extends AnimatedSprite2D

@export var config: SpriteSheetConfig
@export var piece_key: String = "pawn_white"

func _ready() -> void:
    if config and config.texture:
        sprite_frames = SpriteFrames.new()
        # Build frames from sheet
        for i in range(config.columns * config.rows):
            var coords = Vector2i(i % config.columns, i / config.columns)
            var rect = Rect2(
                coords.x * config.frame_size.x,
                coords.y * config.frame_size.y,
                config.frame_size.x,
                config.frame_size.y
            )
            sprite_frames.add_frame("default", config.texture.get_image().get_rect_region(rect))
        play("default")
        frame = config.piece_mapping[piece_key]
```

---

## 4. Scene Composition for Configurability

### 4.1 Piece Scene Template

```
Piece.tscn (root: CharacterBody2D or RigidBody2D)
├── Sprite2D (or AnimatedSprite2D) - visual
├── CollisionShape2D - interaction bounds
├── AnimationPlayer - local animations (pop, highlight)
├── Timer - auto-cleanup for effects
└── Script: piece.gd
    @export var piece_type: int
    @export var config: SpriteSheetConfig
    @export var palette_manager: PaletteManager
    signal clicked(position: Vector2i)
```

### 4.2 Board Scene Template

```
Board.tscn (root: Node2D)
├── TileMap (or GridContainer of Panel) - board squares
├── Node2D "Pieces" - container for instantiated pieces
├── Line2D / CanvasItem - highlight overlays
├── Script: board.gd
    @export var core: GameCore
    @export var piece_scene: PackedScene
    @export var tile_size: float = 64.0
    @export var palette_manager: PaletteManager
    signal move_made(from: Vector2i, to: Vector2i)
```

### 4.3 UI Scene Templates

```
HUD.tscn (Control)
├── MarginContainer
│   ├── HBoxContainer "TopBar"
│   │   ├── Label "PlayerName"
│   │   ├── TextureProgressBar "Timer"
│   │   └── Button "Menu"
│   └── VBoxContainer "CapturedPieces"
│       ├── HBoxContainer "WhiteCaptured"
│       └── HBoxContainer "BlackCaptured"
└── Script: hud.gd

Menu.tscn (Control - fullscreen popup)
├── PanelContainer
│   ├── VBoxContainer
│   │   ├── Label "Title"
│   │   ├── Button "New Game"
│   │   ├── Button "Online"
│   │   ├── Button "Settings"
│   │   └── Button "Quit"
└── Script: menu.gd

Settings.tscn (Control)
├── PanelContainer
│   ├── VBoxContainer
│   │   ├── OptionButton "Palette"
│   │   ├── OptionButton "PieceSet"
│   │   ├── Slider "SoundVolume"
│   │   ├── CheckButton "ShowCoordinates"
│   │   └── Button "Back"
└── Script: settings.gd
```

---

## 5. GDExtension Best Practices

### 5.1 Pure Rust Core (No Godot Dependencies)

```rust
// game_core/src/lib.rs - Pure Rust, no godot crate
pub mod board;
pub mod pieces;
pub mod rules;
pub mod ai;
pub mod game;

pub use game::Game;
pub use board::{Board, Position, Color};
pub use pieces::{Piece, PieceType};
pub use rules::{Move, GameResult};
```

```rust
// game_core/src/game.rs
pub struct Game {
    board: Board,
    current_player: Color,
    move_history: Vec<Move>,
    // No Godot types here!
}

impl Game {
    pub fn legal_moves(&self, from: Position) -> Vec<Move> { ... }
    pub fn make_move(&mut self, mv: Move) -> GameResult { ... }
    pub fn is_game_over(&self) -> bool { ... }
    pub fn get_winner(&self) -> Option<Color> { ... }
}
```

### 5.2 GDExtension Wrapper (Thin)

```rust
// godot_extension/src/lib.rs
use godot::prelude::*;
use game_core::{Game, Move, Position, Color, PieceType};

#[derive(GodotClass)]
#[class(base=RefCounted)]
struct GameCore {
    game: Game,
}

#[godot_api]
impl GameCore {
    #[func]
    fn new() -> Gd<Self> {
        Gd::from_object(Self { game: Game::new() })
    }

    #[func]
    fn get_legal_moves(&self, from_x: i32, from_y: i32) -> Array<Vector2i> {
        let pos = Position::new(from_x as u8, from_y as u8);
        self.game.legal_moves(pos)
            .into_iter()
            .map(|m| Vector2i::new(m.to.x as i32, m.to.y as i32))
            .collect()
    }

    #[func]
    fn make_move(&mut self, from_x: i32, from_y: i32, to_x: i32, to_y: i32) {
        let mv = Move::new(
            Position::new(from_x as u8, from_y as u8),
            Position::new(to_x as u8, to_y as u8),
        );
        self.game.make_move(mv);
    }

    #[func]
    fn is_game_over(&self) -> bool {
        self.game.is_game_over()
    }

    #[func]
    fn get_winner(&self) -> i32 {
        match self.game.get_winner() {
            Some(Color::White) => 1,
            Some(Color::Black) => 2,
            None => 0,
        }
    }

    // Serialization for save/load
    #[func]
    fn serialize(&self) -> String {
        serde_json::to_string(&self.game).unwrap()
    }

    #[func]
    fn deserialize(&mut self, data: String) {
        self.game = serde_json::from_str(&data).unwrap();
    }
}
```

### 5.3 Build Configuration for Android

```toml
# godot_extension/Cargo.toml
[package]
name = "game_core_godot"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "staticlib"]

[dependencies]
godot = { version = "0.17", features = ["extension"] }
game_core = { path = "../game_core" }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[profile.release]
lto = "fat"
codegen-units = 1
strip = true
opt-level = "z"  # Optimize for size on mobile

[target.aarch64-linux-android]
linker = "aarch64-linux-android21-clang"
```

```toml
# .cargo/config.toml
[target.aarch64-linux-android]
linker = "aarch64-linux-android21-clang"
runner = "cargo ndk run --target=aarch64-linux-android"

[target.armv7-linux-androideabi]
linker = "armv7a-linux-androideabi21-clang"

[target.x86_64-linux-android]
linker = "x86_64-linux-android21-clang"

[target.i686-linux-android]
linker = "i686-linux-android21-clang"
```

---

## 6. Asset Pipeline for Configurability

### 6.1 Import Settings for Mobile

```ini
# .import files for textures
[remap]
importer="texture"
type="StreamTexture2D"
path="res://assets/pieces/classic.png"
metadata={
    "vram_compression": "etc2_astc",
    "compress/mode": 2,
    "compress/lossy_quality": 0.7,
    "mipmaps/mode": 0,
    "size_limit": 2048,
    "detect_3d": false,
    "svg/scale": 1.0
}

# For sprite sheets - disable filter for pixel art
[remap]
importer="texture"
type="StreamTexture2D"
path="res://assets/pieces/pixel_set.png"
metadata={
    "vram_compression": "etc2_astc",
    "flags/filter": false,  # Nearest neighbor
    "flags/mipmaps": false,
}
```

### 6.2 Runtime Asset Swapping

```gdscript
# asset_manager.gd - Autoload
class_name AssetManager extends Node

@export var piece_sets: Array[SpriteSheetConfig] = []
@export var board_textures: Dictionary = {}  # "style_name" -> Texture2D
@export var sound_banks: Dictionary = {}     # "style_name" -> { "move": AudioStream, ... }

var current_piece_set: int = 0
var current_board_style: String = "classic"
var current_sound_bank: String = "classic"

func set_piece_set(index: int) -> void:
    if index < piece_sets.size():
        current_piece_set = index
        emit_signal("piece_set_changed", piece_sets[index])

func set_board_style(name: String) -> void:
    if board_textures.has(name):
        current_board_style = name
        emit_signal("board_style_changed", board_textures[name])

signal piece_set_changed(config: SpriteSheetConfig)
signal board_style_changed(texture: Texture2D)
signal sound_bank_changed(name: String)
```

---

## 7. Project Structure Template

```
godot_project/
├── addons/
│   └── game_core_godot/          # GDExtension
│       ├── game_core_godot.gdextension
│       ├── libgame_core_godot.a  # Built artifacts
│       └── libgame_core_godot.so
├── assets/
│   ├── pieces/
│   │   ├── classic.png           # Sprite sheet
│   │   ├── classic.tres          # SpriteSheetConfig
│   │   ├── pixel.png
│   │   └── pixel.tres
│   ├── boards/
│   │   ├── classic.png
│   │   ├── wood.png
│   │   └── marble.png
│   ├── sounds/
│   │   ├── classic/
│   │   │   ├── move.wav
│   │   │   ├── capture.wav
│   │   │   └── game_end.wav
│   │   └── minimal/
│   └── fonts/
│       └── main_font.ttf
├── scenes/
│   ├── pieces/
│   │   └── Piece.tscn
│   ├── board/
│   │   └── Board.tscn
│   ├── ui/
│   │   ├── HUD.tscn
│   │   ├── MainMenu.tscn
│   │   ├── SettingsMenu.tscn
│   │   ├── OnlinePopup.tscn
│   │   └── GameOverPopup.tscn
│   └── Main.tscn
├── scripts/
│   ├── autoload/
│   │   ├── PaletteManager.gd
│   │   ├── AssetManager.gd
│   │   └── GameSettings.gd
│   ├── core/
│   │   ├── board.gd
│   │   └── piece.gd
│   └── ui/
│       ├── hud.gd
│       ├── main_menu.gd
│       └── settings_menu.gd
├── themes/
│   ├── default_theme.tres
│   └── high_contrast_theme.tres
├── export_presets.cfg
├── project.godot
└── icon.svg
```

---

## 8. Agent Rules Checklist

When working on Godot projects, agents should follow these rules:

### Architecture Rules
- [ ] **Core logic in Rust**: All game rules, move generation, win detection, AI in GDExtension
- [ ] **Godot is presentation only**: Input → Rust call → Event → Visual update
- [ ] **No game state in Godot scripts**: State lives in Rust; Godot only has view state
- [ ] **Events for communication**: Use signals for Rust→Godot; direct calls for Godot→Rust

### Android Rules
- [ ] **Test on device/emulator early**: Don't wait until release
- [ ] **Handle touch + mouse unified**: Single input handler for both
- [ ] **Respect safe areas**: Notches, punch holes, gesture bars
- [ ] **Design for 16:9 to 20:9 aspect ratios**: Anchor-based layouts
- [ ] **Profile on mid-range device**: Snapdragon 7-series equivalent
- [ ] **Keep APK < 100MB**: Strip debug symbols, compress textures

### Configurability Rules
- [ ] **All visuals via @export resources**: Piece sets, board styles, palettes
- [ ] **Theme system for colors/fonts**: Single source of truth for styling
- [ ] **Sprite sheets with config resources**: Frame mapping in .tres, not code
- [ ] **Sound banks swappable**: Dictionary mapping event→AudioStream
- [ ] **Settings persist via ConfigFile**: User preferences survive restart

### Scene Rules
- [ ] **One scene per logical component**: Piece, Board, HUD, Menu, Popup
- [ ] **Scenes compose, don't inherit**: Use child nodes, not class inheritance
- [ ] **PackedScene for instantiation**: `piece_scene.instantiate()`
- [ ] **No hardcoded paths**: Use `@export` for scene references
- [ ] **UIDs committed**: `.uid` files in git for Godot 4.2+

### Code Quality Rules
- [ ] **Type hints everywhere**: `var x: Type = value`
- [ ] **Signals typed**: `signal move_made(from: Vector2i, to: Vector2i)`
- [ ] **No `get_node()` in `_ready`**: Use `@onready` or `@export`
- [ ] **Async for network/IO**: `await` + signals, not blocking calls
- [ ] **Error handling with `push_error`**: Never crash on missing assets

### Testing Rules
- [ ] **Headless tests for Rust core**: `cargo test` in CI
- [ ] **Godot unit tests**: `godot --headless --script test.gd`
- [ ] **Integration test**: Full game flow in headless mode
- [ ] **Screenshot diff for UI**: Capture mobile screenshots in CI

---

## 9. Migration Guide: Existing Projects

For projects like `godot/checkers`, `godot/othello`, `godot/marbles`:

### 9.1 Extract Rust Core
1. Identify pure game logic (no Godot API calls)
2. Move to `rust/<game>/core/`
3. Add unit tests
4. Build as `cdylib`

### 9.2 Create GDExtension Wrapper
1. New crate `rust/<game>/<game>_godot/`
2. Thin FFI layer over core
3. Generate `.gdextension` file

### 9.3 Refactor Godot Scenes
1. Split monolithic `main.gd` into component scenes
2. Replace inline drawing with instantiated scenes
3. Move all `@export` config to resources
4. Add Theme and PaletteManager

### 9.4 Update Export Presets
1. Add Android preset with proper permissions
2. Set `vram_compression` for all textures
3. Configure `export_filter` to exclude dev files

---

## 10. References

- [Godot 4 GDExtension Documentation](https://docs.godotengine.org/en/stable/tutorials/scripting/gdextension/gdextension.html)
- [Godot Android Export Guide](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html)
- [Godot Theme System](https://docs.godotengine.org/en/stable/tutorials/ui/gui_skin.html)
- [Rust GDExtension Book](https://godot-rust.github.io/book/)
- [Mobile Performance Best Practices](https://docs.godotengine.org/en/stable/tutorials/performance/optimization_guidelines.html)

---

*Generated as part of BOT_TASKS.MD Task 123 - Research basic agent rules for developing Godot projects.*