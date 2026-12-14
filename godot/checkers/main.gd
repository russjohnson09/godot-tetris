extends Node2D
## Coordinator for the scene-based checkers front-end.
##
## Presentation now lives in separate, configurable scenes under
## scenes/ (board + piece, HUD, start menu, game-over summary,
## online popup, sound player); the Rust CheckersCore node is a
## headless logic/network node that exposes board queries and
## click/auth/host/join funcs and emits state/board/step/message
## signals (see rust/checkers/checkers_godot/src/lib.rs). This
## script only wires the scenes to the core and switches their
## visibility with the core's app state, plus paints the window
## background colour the old Rust renderer filled every frame.

@export var background_color: Color = Color(0.082, 0.235, 0.157)

var core: Node = null

@onready var board: Node2D = $Board
@onready var hud: Control = $UiLayer/Hud
@onready var start_menu: Control = $UiLayer/StartMenu
@onready var game_over: Control = $UiLayer/GameOver
@onready var online_popup: CanvasLayer = $OnlinePopup
@onready var sound_player: Node = $SoundPlayer


func _ready() -> void:
	core = $CheckersCore as Node
	if core == null or not ClassDB.class_exists("CheckersCore"):
		push_error("CheckersCore extension node missing - build rust/checkers/checkers_godot first (see README.md).")
		return
	board.bind_core(core)
	hud.bind_core(core)
	start_menu.bind_core(core)
	game_over.bind_core(core)
	online_popup.bind_core(core)
	sound_player.bind_core(core)
	core.state_changed.connect(_on_state_changed)
	_on_state_changed(String(core.get_app_state()))


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, get_viewport_rect().size), background_color)


func _on_state_changed(state: String) -> void:
	start_menu.visible = state == "menu"
	board.visible = state != "menu"
	hud.visible = state == "playing"
	game_over.visible = state == "game_over"
	if state == "menu":
		start_menu.refresh()
	elif state == "playing":
		board.refresh()
		hud.refresh()
	elif state == "game_over":
		board.refresh()
		game_over.refresh()
