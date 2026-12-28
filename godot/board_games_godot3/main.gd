extends Node2D
## Coordinator for the scene-based checkers front-end.
##
## Presentation now lives in separate, configurable scenes under
## scenes/ (board + piece, HUD, start menu, game-over summary,
## online popup, sound player); the Rust CheckersCore node is a
## headless logic/network node that exposes board queries and
## click/host/join funcs and emits state/board/step/message
## signals (see godot/board_games_godot3/rust/src/checkers.rs); Firebase
## sign-in is the separate FirebaseAuth node (godot/board_games_godot3/rust — the `firebase_auth` module). This
## script only wires the scenes to the core and switches their
## visibility with the core's app state, plus paints the window
## background colour the old Rust renderer filled every frame.
##
## It also centralizes "back" navigation so touch devices get
## the same way out as the desktop Esc key: the ui_cancel action
## (Esc / joypad B / Android back-as-key, handled in _input
## before the scenes' own Esc handlers can also fire) and the
## Android NOTIFICATION_WM_GO_BACK_REQUEST both route through
## _handle_back() -- close the online popup if it is open, else
## leave to the menu from the game/HUD and game-over scenes
## (quitting instead only during a networked game still in
## progress, as Esc always did; a finished networked game
## returns to the menu from the game-over scene), else back
## to the game-select page (res://game_select.tscn) from the
## menu. A short debounce guards
## against platforms that deliver one physical back press as
## both a ui_cancel key event and a WM notification, which
## would otherwise skip a screen (e.g. close the popup and
## then quit).

export var background_color: Color = Color(0.082, 0.235, 0.157)

## Minimum gap between two handled back presses, in msec.
const BACK_DEBOUNCE_MSEC = 500

## Playing-screen layout metrics (canvas units). The board fills
## the full safe-area height and the horizontal space left of the
## right sidebar, which holds everything else (turn details, move
## message, menu buttons, instructions). Touch hosts widen the
## sidebar so its labels and buttons stay finger-sized, mirroring
## klondike's touch UI scaling.
const MARGIN = 16.0
const SIDEBAR_WIDTH_RATIO = 0.22
const SIDEBAR_MIN_WIDTH = 180.0
const SIDEBAR_MAX_WIDTH = 320.0
const TOUCH_SIDEBAR_MIN_WIDTH = 300.0
const TOUCH_SIDEBAR_MAX_WIDTH = 480.0

var core: Node = null
var auth: Node = null
var current_state: String = "menu"
var last_back_msec: int = -1000000

onready var board: Node2D = $Board
onready var hud: Control = $UiLayer/Hud
onready var start_menu: Control = $UiLayer/StartMenu
onready var game_over: Control = $UiLayer/GameOver
onready var online_popup: CanvasLayer = $OnlinePopup
onready var sound_player: Node = $SoundPlayer


func _ready() -> void:
	core = $CheckersCore as Node
	if core == null or core.get_script() == null:
		push_error("CheckersCore extension node missing - build godot/board_games_godot3/rust first (./build.sh).")
		return
	# Firebase sign-in lives in the shared FirebaseAuth extension
	# (godot/board_games_godot3/rust — `firebase_auth` module); the popup/menu read it for the
	# signed-in line and fetch the ID token for host/join/list.
	auth = $FirebaseAuth as Node
	if auth == null or auth.get_script() == null:
		push_error("FirebaseAuth extension node missing - build godot/board_games_godot3/rust first (./build.sh). Online play will run signed-out.")
		auth = null
	board.bind_core(core)
	hud.bind_core(core)
	start_menu.bind_core(core, auth)
	game_over.bind_core(core)
	online_popup.bind_core(core, auth)
	sound_player.bind_core(core)
	core.connect("state_changed", self, "_on_state_changed")
	# _draw captures the viewport size once; re-run it on window
	# resizes so the background rect keeps covering the window,
	# and recompute the board/HUD layout for the new size (which
	# is also how Android rotation and safe-area changes arrive).
	get_viewport().connect("size_changed", self, "update")
	get_viewport().connect("size_changed", self, "_compute_layout")
	_on_state_changed(str(core.get_app_state()))
	_compute_layout()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, get_viewport_rect().size), background_color)


## Lay out the playing screen for the current viewport: the board
## scaled to fill the full height (capped by the width left of the
## sidebar, since it is square) and the HUD's sidebar column on
## the right. Everything is inset by the mobile safe area (notch /
## gesture bar / rounded corners) on Android/iOS so no interactive
## element sits under system UI; on desktop the
## get_display_safe_area fallback doesn't map to windowed clients,
## so no inset is applied there. Runs once on ready and again on
## every viewport resize, which covers rotation.
func _compute_layout() -> void:
	if board == null or hud == null:
		return
	var os_name := OS.get_name()
	var touch: bool = os_name == "Android" or os_name == "iOS" \
		or OS.has_touchscreen_ui_hint()
	var insets := [0.0, 0.0, 0.0, 0.0]
	if os_name == "Android" or os_name == "iOS":
		insets = _safe_area_insets()
	var full := get_viewport().get_visible_rect()
	var region := Rect2(
		full.position + Vector2(insets[0], insets[1]),
		full.size - Vector2(insets[0] + insets[2], insets[1] + insets[3]))

	var sidebar_min := TOUCH_SIDEBAR_MIN_WIDTH if touch else SIDEBAR_MIN_WIDTH
	var sidebar_max := TOUCH_SIDEBAR_MAX_WIDTH if touch else SIDEBAR_MAX_WIDTH
	var sidebar_width: float = clamp(region.size.x * SIDEBAR_WIDTH_RATIO, sidebar_min, sidebar_max)

	# Board area: the full-height column left of the sidebar.
	var area_width := region.size.x - sidebar_width - MARGIN * 3.0
	var area_height := region.size.y - MARGIN * 2.0
	var board_pixels: float = max(0.0, min(area_width, area_height))
	board.cell_size = board_pixels / 8.0
	board.position = Vector2(
		region.position.x + MARGIN + (area_width - board_pixels) / 2.0,
		region.position.y + MARGIN + (area_height - board_pixels) / 2.0)
	# Piece positions and radii derive from cell_size when the
	# pieces are (re)built, so a resize must rebuild them — plain
	# redraws would leave the pieces at the old cell spacing.
	board.refresh()

	var sidebar_rect := Rect2(
		region.end.x - MARGIN - sidebar_width,
		region.position.y + MARGIN,
		sidebar_width,
		area_height)
	hud.apply_layout(sidebar_rect, touch)


## Safe-area margins in canvas units, derived from the display's
## safe rect (screen px) through the viewport's final transform —
## the same conversion klondike's board.gd uses. The returned Array's
## components are left/top/right/bottom insets (Godot 3 has no Vector4).
func _safe_area_insets() -> Array:
	var safe := Rect2(OS.get_window_safe_area())
	if safe.size.x <= 0.0 or safe.size.y <= 0.0:
		return [0.0, 0.0, 0.0, 0.0]
	var viewport_safe: Rect2 = get_viewport().get_final_transform().affine_inverse().xform(safe)
	var full := get_viewport().get_visible_rect()
	return [
		max(0.0, viewport_safe.position.x - full.position.x),
		max(0.0, viewport_safe.position.y - full.position.y),
		max(0.0, full.end.x - viewport_safe.end.x),
		max(0.0, full.end.y - viewport_safe.end.y),
	]


func _input(event: InputEvent) -> void:
	if core == null:
		return
	if event.is_action_pressed("ui_cancel") and _back_press_ready():
		# Claim the press before the per-scene _unhandled_input
		# Esc handlers (board, start menu, game over, popup) see
		# it, so one back press takes exactly one step back. This
		# must happen before _handle_back(): a scene change there
		# removes this node from the tree, after which
		# get_viewport() returns null.
		last_back_msec = OS.get_ticks_msec()
		get_viewport().set_input_as_handled()
		_handle_back()


func _notification(what: int) -> void:
	if what != NOTIFICATION_WM_GO_BACK_REQUEST or core == null:
		return
	if _back_press_ready():
		last_back_msec = OS.get_ticks_msec()
		_handle_back()


func _back_press_ready() -> bool:
	return OS.get_ticks_msec() - last_back_msec >= BACK_DEBOUNCE_MSEC


## One step back, matching the old Esc behaviour per screen:
## popup open -> close it; playing -> HUD's exit button logic
## (menu locally, quit when networked); game over -> its Menu
## button logic; menu -> game-select page.
func _handle_back() -> void:
	if online_popup.visible:
		online_popup.hide_popup()
	elif current_state == "playing":
		if not hud.request_exit_to_menu():
			push_error("Back navigation: failed to return to menu from HUD")
	elif current_state == "game_over":
		if not game_over.request_menu():
			push_error("Back navigation: failed to return to menu from game-over")
	else:
		get_tree().change_scene_to(load("res://game_select.tscn"))


func _on_state_changed(state: String) -> void:
	current_state = state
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
