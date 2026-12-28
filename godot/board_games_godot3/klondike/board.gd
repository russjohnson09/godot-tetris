tool
extends Control
## Klondike board: renders the stock/waste, the four foundation
## piles and the seven tableau piles from `KlondikeCore` board
## queries, and translates mouse clicks into pick/drop calls.
##
## All rules live in the Rust `KlondikeCore` node
## (godot/board_games_godot3/rust — the `klondike` module); this script only does layout and
## input. The scene is self-contained: board.tscn carries its own
## KlondikeCore child, which _ready binds and deals automatically,
## so the board is playable when instanced standalone. A wrapper
## scene may still call bind_core() with a different core before
## ready if it needs shared state (e.g. a fixed seed).
## Card art comes from the shared set at
## `res://assets/cards/`; face-down cards use the back picked under
## Settings (Back01.svg by default).
##
## Click model: click a movable card to pick it up (highlighted),
## then click a destination pile/foundation to drop it. Clicking
## the stock draws; double-clicking the waste top or a tableau top
## tries to send that card to its foundation. A foundation top card
## is movable too — picking or dragging it back to the tableau is a
## legal move (foundation retreat). Drag mode (the
## default; toggled under Settings) moves cards by
## press-drag-release instead of pick/drop.
##
## The script is @tool: in the editor (no bound core) it renders a
## static sample deal so the layout and card art can be reviewed
## without running the game; all input is inert there.
##
## Phone UI: the top bar is an HFlowContainer, and on Android/iOS
## (or any touchscreen host) _setup_ui() calls _apply_touch_ui() to
## grow the menu fonts and give every tappable control a
## finger-sized minimum height; controls that outgrow the 1280px
## row wrap onto a second row instead of clipping.

const CARD_ASPECT = 1.4 ## card height / width
const DOUBLE_CLICK_MS = 800.0 ## custom double-click window; the engine's own flag is ~500 ms
const DRAG_THRESHOLD = 10.0 ## px of mouse travel before a press becomes a drag
const DRAG_STACK = 0.35 ## ghost fan offset between dragged cards, as a fraction of card height
## Column gap as a fraction of card width: the spec's 30px gap per
## 90px card (docs/game_docs/gdd/klondike/BOARD_SETUP.MD). With pitch
## = card_w + gap = 4/3 card_w, seven columns span 9 card widths.
const COLUMN_GAP_RATIO = 1.0 / 3.0
const MARGIN = 16.0
## Card-back choices offered under Settings, in OptionButton order.
const CARD_BACKS = [
	"Back01.svg", "Back02.svg", "Back03.svg", "Back04.svg",
	"Back05.svg", "Back06.svg", "Back07.svg", "Back08.svg",
]
## Settings persistence: one ConfigFile section holding every
## Settings-panel option so choices survive restarts.
const SETTINGS_PATH = "user://klondike_settings.cfg"
## Touch UI (Android/iOS): _apply_touch_ui() multiplies the top-bar
## and overlay fonts by TOUCH_FONT_SCALE and gives buttons,
## toggles, the option picker and the seed field at least
## TOUCH_TAP_MIN px of height — the compact desktop controls are
## too small to hit with a finger.
const TOUCH_FONT_SCALE = 2.0
const TOUCH_TAP_MIN = 120.0

const CARD_SCENE = preload("res://klondike/card.tscn")

var core: Node = null

onready var sound_player: Node = $SoundPlayer
onready var content_vbox: VBoxContainer = $VBox
onready var board_area: Control = $VBox/BoardArea
onready var foundations: Control = $VBox/BoardArea/Foundations
onready var tableau: Control = $VBox/BoardArea/Tableau
onready var stock_waste: Control = $VBox/BoardArea/StockWaste
onready var top_bar: HFlowContainer = $VBox/TopBar
onready var new_game_button: Button = $VBox/TopBar/NewGameButton
onready var undo_button: Button = $VBox/TopBar/UndoButton
onready var debug_button: Button = $VBox/TopBar/DebugButton
onready var auto_check_button: Button = $VBox/TopBar/AutoCheckButton
onready var seed_button: Button = $VBox/TopBar/SeedButton
onready var settings_button: Button = $VBox/TopBar/SettingsButton
onready var settings_panel: ColorRect = $SettingsPanel
onready var drag_toggle: CheckButton = $SettingsPanel/Center/VBox/DragToggle
onready var auto_reveal_toggle: CheckButton = $SettingsPanel/Center/VBox/AutoRevealToggle
onready var card_back_option: OptionButton = $SettingsPanel/Center/VBox/CardBackOption
onready var close_settings_button: Button = $SettingsPanel/Center/VBox/CloseButton
onready var debug_panel: ColorRect = $DebugPanel
onready var autoplay_button: Button = $DebugPanel/Center/VBox/AutoplayButton
onready var force_endgame_button: Button = $DebugPanel/Center/VBox/ForceEndgameButton
onready var close_debug_button: Button = $DebugPanel/Center/VBox/CloseButton
onready var top_menu_button: Button = $VBox/TopBar/TopMenuButton
onready var autoplay_timer: Timer = $AutoplayTimer
onready var moves_label: Label = $VBox/TopBar/MovesLabel
onready var stock_label: Label = $VBox/TopBar/StockLabel
onready var game_over_panel: ColorRect = $GameOver
onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton
onready var seed_panel: ColorRect = $SeedPanel
onready var seed_input: LineEdit = $SeedPanel/Center/VBox/SeedInput
onready var deal_button: Button = $SeedPanel/Center/VBox/Buttons/DealButton
onready var cancel_button: Button = $SeedPanel/Center/VBox/Buttons/CancelButton
onready var seed_label: Label = $SeedLabel

var _autoplaying := false
## True only while autoplay_step() runs, so its board_changed
## emission doesn't count as manual input and stop the run.
var _in_autoplay_step := false

## Exported so card size can be tuned without touching layout code.
export(float, 44.0, 160.0, 1.0) var max_card_width = 160.0 setget _set_max_card_width
func _set_max_card_width(value):
	max_card_width = value
	if is_node_ready():
		refresh()
export var card_aspect = CARD_ASPECT setget _set_card_aspect
func _set_card_aspect(value):
	card_aspect = value
	if is_node_ready():
		refresh()

var card_w := 72.0
var card_h := 100.8

## Minimum size declared by card.tscn (Min Card Width/Height). The
## layout grows piles to fit it so cards never render wider than the
## spacing assumes (Control.size clamps to rect_min_size).
var _card_min := Vector2.ZERO
## Keyed card-node lists for selection highlighting:
## "waste_top", "foundation_<slot>", "tableau_<pile>" (bottom-to-top).
var _pick_nodes := {}
## Visual slot -> suit mapping for the four foundation piles. The
## core foundations stay per-suit (KlondikeCore.foundation_len takes
## a suit index), but the on-screen piles are interchangeable slots:
## a slot is -1 while empty, and the first card dropped on it claims
## the slot for that card's suit — permanently, until undo empties
## the suit's pile. Foundation moves with no drop target (double-
## click, auto, autoplay) claim the lowest free slot in suit order.
var _foundation_slots := [-1, -1, -1, -1]
## Piles whose newly flipped top card is still rendered face-down
## until clicked: pile index -> card index (always the pile top).
## The core flips exposed cards immediately; this delays the visual
## reveal to a click, Godot-side only. Only populated while the
## Settings "Auto-reveal cards" option is off.
var _pending_reveal := {}
## Last-seen face_up flags per tableau pile, used to detect the
## moment the core flips a newly exposed top card.
var _prev_faceup: Array = []
## Last card clicked and when, for the custom double-click window
## (the engine's double_click flag alone is ~500 ms).
var _last_click_key := ""
var _last_click_msec := 0
## Moves counter seen at the last board_changed; a change means a
## real move happened (selection toggles don't count), which resets
## the double-click window.
var _last_moves := -1
## Press-and-hold drag state. `_press` records a qualifying card
## press (waste/tableau) until release; once the mouse travels past
## DRAG_THRESHOLD `_drag` holds the ghost cards and hidden originals
## while `_drag_layer` renders the fan under the cursor.
var _press := {}
var _drag := {}
var _drag_layer: Control = null
## Input mode from the Settings "Drag cards to move" check button:
## off = click-to-pick/drop, on = press-drag-release. Only one
## scheme is active. Restored from SETTINGS_PATH in _ready;
## defaults to drag when no saved setting exists.
var _drag_mode := true
## Settings "Auto-reveal cards" check button: on = a tableau card
## the core flips face-up renders face-up on the next refresh; off =
## it stays face-down until clicked (_pending_reveal). Restored
## from SETTINGS_PATH in _ready; defaults to on.
var _auto_reveal := true
## Settings "Card back" option: the svg file name every face-down
## card (stock pile, tableau) renders with. Restored from
## SETTINGS_PATH in _ready; defaults to Back01.svg.
var _card_back := "Back01.svg"
## Set once _apply_touch_ui() has grown the menu controls so a
## second call doesn't compound the font scale.
var _touch_ui_scaled := false

## Editor preview deal (see _build_preview_data): populated only
## when running under @tool with no bound core.
var _preview := false
var _pv := {}


func _ready() -> void:
	var probe: Control = CARD_SCENE.instance()
	_card_min = probe.rect_min_size
	probe.free()
	connect("resized", self, "refresh")
	connect("resized", self, "_apply_safe_area")
	_apply_safe_area()
	if board_area != null:
		board_area.connect("resized", self, "refresh")
	if not Engine.editor_hint:
		_load_settings()
		_setup_ui()
		if foundations != null:
			foundations.connect("pile_input", self, "_on_foundation_input")
		if tableau != null:
			tableau.connect("card_input", self, "_on_tableau_card_input")
			tableau.connect("slot_input", self, "_on_tableau_slot_input")
		if stock_waste != null:
			stock_waste.connect("stock_input", self, "_on_stock_input")
			stock_waste.connect("waste_input", self, "_on_waste_input")
		if core == null:
			var own_core: Node = get_node_or_null("KlondikeCore")
			if own_core == null:
				push_error("KlondikeCore node missing - board.tscn should include it (see godot/board_games_godot3/rust).")
			else:
				bind_core(own_core)
				own_core.new_game(0)
	refresh()


func bind_core(new_core: Node) -> void:
	core = new_core
	_preview = false
	core.connect("board_changed", self, "_on_board_changed")
	core.connect("game_over", self, "_on_game_over")
	refresh()


func refresh() -> void:
	if core == null and Engine.editor_hint:
		_preview = true
		if _pv.empty():
			_build_preview_data()
	elif core == null:
		return
	_clear_drag_visuals()
	_compute_layout()
	_pick_nodes.clear()
	_sync_stock_waste()
	_sync_foundations()
	_sync_tableau()
	_apply_highlight()
	_update_auto_check_button()


## Board-state accessors: delegate to KlondikeCore at runtime, or
## to the static `_pv` preview deal in the editor. Keeping the build
## functions on these wrappers is what lets one code path render
## both the live game and the @tool preview.
func _stock_count() -> int:
	return _pv["stock"] if _preview else core.stock_count()


func _can_draw() -> bool:
	return _pv["can_draw"] if _preview else core.can_draw_stock()


func _waste_len() -> int:
	return (_pv["waste"] as Array).size() if _preview else core.waste_len()


func _waste_card(index: int) -> Dictionary:
	return (_pv["waste"] as Array)[index] if _preview else core.waste_card(index)


func _foundation_len(suit: int) -> int:
	return (_pv["foundations"] as Array)[suit]["count"] if _preview else core.foundation_len(suit)


func _foundation_card(suit: int, index: int) -> Dictionary:
	if _preview:
		var cards: Array = (_pv["foundations"] as Array)[suit]["cards"]
		return cards[index]
	return core.foundation_card(suit, index)


func _tableau_len(pile: int) -> int:
	return (_pv["tableau"] as Array)[pile].size() if _preview else core.tableau_len(pile)


func _tableau_card(pile: int, index: int) -> Dictionary:
	return (_pv["tableau"] as Array)[pile][index] if _preview else core.tableau_card(pile, index)


const _SUIT_NAMES = ["Spades", "Hearts", "Diamonds", "Clubs"]
const _RANK_NAMES = {
	1: "Ace", 11: "Jack", 12: "Queen", 13: "King",
}


func _pv_card(suit: int, rank: int, face_up: bool = true) -> Dictionary:
	var rank_name: String = _RANK_NAMES.get(rank, str(rank))
	return {
		"rank": rank, "suit": suit, "suit_name": _SUIT_NAMES[suit],
		"face_up": face_up,
		"svg": "%s_of_%s.svg" % [rank_name, _SUIT_NAMES[suit]],
		"label": "", "is_red": suit == 1 or suit == 2,
	}


## A small hand-picked sample deal for the editor preview: stock
## with a count badge, a three-card waste fan, one foundation in
## progress, and tableau piles mixing face-up runs and face-down
## cards. Purely visual — no rules are exercised.
func _build_preview_data() -> void:
	_pv["stock"] = 18
	_pv["can_draw"] = true
	_pv["waste"] = [
		_pv_card(0, 9), _pv_card(1, 7), _pv_card(2, 5),
	]
	_pv["foundations"] = [
		{"count": 4, "cards": [_pv_card(0, 1), _pv_card(0, 2), _pv_card(0, 3), _pv_card(0, 4)]},
		{"count": 0, "cards": []},
		{"count": 1, "cards": [_pv_card(2, 1)]},
		{"count": 0, "cards": []},
	]
	_pv["tableau"] = [
		[_pv_card(0, 6, false), _pv_card(1, 5)],
		[_pv_card(2, 9, false), _pv_card(3, 8), _pv_card(0, 7)],
		[_pv_card(1, 4, false), _pv_card(2, 3, false), _pv_card(3, 2), _pv_card(0, 1)],
		[_pv_card(3, 12, false), _pv_card(0, 11), _pv_card(1, 10), _pv_card(2, 9)],
		[_pv_card(1, 13, false), _pv_card(2, 12), _pv_card(3, 11), _pv_card(0, 10), _pv_card(1, 9)],
		[_pv_card(2, 7, false), _pv_card(3, 6, false), _pv_card(0, 5), _pv_card(1, 4), _pv_card(2, 3), _pv_card(3, 2)],
		[_pv_card(0, 8, false), _pv_card(1, 7, false), _pv_card(2, 6, false), _pv_card(3, 5), _pv_card(0, 4), _pv_card(1, 3), _pv_card(2, 2)],
	]


## Mobile safe area (notch / gesture bar / rounded corners): inset
## the main column so nothing interactive sits under system UI.
## Recomputed on resize so rotation re-insets correctly. No-op on
## desktop — get_display_safe_area's usable-rect fallback doesn't
## map to windowed clients.
func _apply_safe_area() -> void:
	if content_vbox == null:
		return
	var insets := [0.0, 0.0, 0.0, 0.0]
	var os_name := OS.get_name()
	if os_name == "Android" or os_name == "iOS":
		insets = _safe_area_insets()
	content_vbox.margin_left = insets[0]
	content_vbox.margin_top = insets[1]
	content_vbox.margin_right = -insets[2]
	content_vbox.margin_bottom = -insets[3]
	if seed_label != null:
		# Keep the watermark above the bottom gesture area too.
		seed_label.margin_top = -32.0 - insets[3]
		seed_label.margin_bottom = -10.0 - insets[3]


## Safe-area margins in canvas units, derived from the display's
## safe rect (screen px) through the viewport's final transform.
## Returns [left, top, right, bottom] (Godot 3 has no Vector4).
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


## Touch UI detection: handheld OSes plus any host with a
## touchscreen get the grown menu controls (the OS-name check
## mirrors _apply_safe_area).
func _is_touch_ui() -> bool:
	var os_name := OS.get_name()
	return os_name == "Android" or os_name == "iOS" \
		or OS.has_touchscreen_ui_hint()


## Grow the menu controls — the top bar and every overlay panel —
## for finger-sized taps: fonts get TOUCH_FONT_SCALE bigger and
## buttons/toggles/pickers/fields get a TOUCH_TAP_MIN-tall target.
## The top bar is an HFlowContainer, so controls that outgrow the
## row wrap onto a second row instead of clipping. Idempotent;
## _setup_ui() calls it once on touch devices.
func _apply_touch_ui() -> void:
	if _touch_ui_scaled:
		return
	_touch_ui_scaled = true
	var ui_roots: Array = [
		top_bar, game_over_panel, seed_panel, settings_panel, debug_panel,
	]
	for ui_root in ui_roots:
		if ui_root == null:
			continue
		for control in _collect_controls(ui_root):
			_grow_touch_control(control)


## Godot 3 has no Node.find_children; collect every descendant
## Control recursively (matching the Godot 4 call's "owned=true"
## semantics — everything under the root).
func _collect_controls(root: Node) -> Array:
	var out: Array = []
	for child in root.get_children():
		if child is Control:
			out.append(child)
		out.append_array(_collect_controls(child))
	return out


func _grow_touch_control(control: Control) -> void:
	var current_font: Font = control.get_font("font")
	if current_font is DynamicFont and (current_font as DynamicFont).size > 0:
		var f := DynamicFont.new()
		f.font_data = (current_font as DynamicFont).font_data
		f.size = int(round((current_font as DynamicFont).size * TOUCH_FONT_SCALE))
		control.add_font_override("font", f)
	if control is BaseButton or control is LineEdit:
		control.rect_min_size.y = max(
			control.rect_min_size.y, TOUCH_TAP_MIN
		)


func _compute_layout() -> void:
	var host: Control = board_area if board_area != null else self
	var w: float = host.rect_size.x
	# Seven columns span 9 card widths (7 cards + 6 gaps of card_w/3).
	# The card scene's minimum is honored only while it still fits —
	# on phone-sized windows the fit width wins so the piles never
	# overlap.
	var fit_w := (w - MARGIN * 2.0) / 9.0
	var honor_card_min := _card_min.x > 0.0 and _card_min.x <= fit_w
	card_w = min(max_card_width, fit_w)
	if honor_card_min:
		card_w = max(card_w, _card_min.x)
	card_w = max(card_w, 32.0)
	card_h = card_w * card_aspect
	if honor_card_min:
		card_h = max(card_h, _card_min.y)
	var column_pitch := card_w + card_w * COLUMN_GAP_RATIO
	if foundations != null:
		foundations.set_card_size(Vector2(card_w, card_h))
		foundations.set_column_pitch(column_pitch)
	if tableau != null:
		tableau.set_card_size(Vector2(card_w, card_h))
		tableau.set_column_pitch(column_pitch)
	if stock_waste != null:
		stock_waste.set_card_size(Vector2(card_w, card_h))
		stock_waste.set_column_pitch(column_pitch)


## Push the current stock/waste state into the static StockWaste
## scene (board.tscn > BoardArea > StockWaste). stock_waste.tscn /
## stock.tscn / waste.tscn own the top-row positions, the waste fan
## and the stock badge; this only forwards state and registers the
## clickable waste-top card for selection highlighting.
func _sync_stock_waste() -> void:
	if stock_waste == null:
		return
	stock_waste.set_stock_state(_can_draw(), _stock_count())
	var infos: Array = []
	for j in _waste_len():
		var info: Dictionary = _waste_card(j)
		if not info.empty():
			infos.append(info)
	stock_waste.set_waste_state(infos)
	_pick_nodes["waste_top"] = stock_waste.waste_top_card()


## Stock/waste scenes forward raw input events; route them through
## the same _on_card_input path the tableau uses.
func _on_stock_input(event: InputEvent) -> void:
	_on_card_input(event, "stock", -1, -1)


func _on_waste_input(event: InputEvent) -> void:
	_on_card_input(event, "waste", -1, -1)


## Push the current foundation state into the static Foundations
## scene (board.tscn > BoardArea > Foundations) and register its
## piles for selection highlighting. Core foundations are per-suit;
## `_foundation_slots` decides which suit each on-screen pile
## displays. The piles themselves — slot rectangles, fitted cards —
## live in foundations.tscn/foundation.tscn.
func _sync_foundations() -> void:
	if foundations == null:
		return
	# A slot claim dies with its suit's pile (undo can empty it).
	for i in 4:
		var claimed: int = _foundation_slots[i]
		if claimed >= 0 and _foundation_len(claimed) == 0:
			_foundation_slots[i] = -1
	# Suits with cards but no slot yet (untargeted moves: double-
	# click, auto-foundations, autoplay) take the lowest free slot.
	for suit in 4:
		if _foundation_len(suit) > 0 and not _foundation_slots.has(suit):
			var free: int = _foundation_slots.find(-1)
			if free >= 0:
				_foundation_slots[free] = suit
	for pile in 4:
		var suit: int = _foundation_slots[pile]
		if suit >= 0:
			var count: int = _foundation_len(suit)
			foundations.show_card(pile, _foundation_card(suit, count - 1))
		else:
			foundations.clear_card(pile)
		_pick_nodes["foundation_%d" % pile] = foundations.get_pile(pile)


## Foundation piles are self-contained scenes (foundation.tscn via
## foundations.tscn): they forward raw presses on the slot or the
## top card alike, routed through the shared _on_card_input path.
## `pile` is a visual slot index — the suit it displays lives in
## `_foundation_slots`.
func _on_foundation_input(event: InputEvent, pile: int) -> void:
	_on_card_input(event, "foundation", pile, -1)


## Push the current tableau state into the static Tableau scene
## (board.tscn > BoardArea > Tableau). tableau.tscn/tableau_pile.tscn
## own column positions, the shared row step, slots and hit areas;
## this only compacts the card infos per pile and registers the
## resulting card nodes for selection highlighting.
func _sync_tableau() -> void:
	if tableau == null:
		return
	var piles: Array = []
	for pile in 7:
		var pile_len: int = _tableau_len(pile)
		# A pending reveal is only valid while its card is still the
		# pile top; anything else (cards added, pile emptied, undo)
		# reveals it implicitly.
		var pending_idx: int = _pending_reveal.get(pile, -1)
		if pile_len == 0 or pending_idx != pile_len - 1:
			_pending_reveal.erase(pile)
			pending_idx = -1
		# The core flips a newly exposed top card immediately. Detect
		# that flip (top face-up now, was face-down, and the pile
		# shrank — i.e. cards were taken, not added) and, unless
		# auto-reveal is on, keep rendering it face-down until the
		# user clicks it.
		var prev: Array = _prev_faceup[pile] if pile < _prev_faceup.size() else []
		var top_up := pile_len > 0 and bool(_tableau_card(pile, pile_len - 1).get("face_up", false))
		var was_down: bool = pile_len > 0 and pile_len < prev.size() and not prev[pile_len - 1]
		if top_up and was_down and not _auto_reveal:
			_pending_reveal[pile] = pile_len - 1
			pending_idx = pile_len - 1
		var infos: Array = []
		var flags: Array = []
		for i in pile_len:
			var info: Dictionary = _tableau_card(pile, i)
			flags.append(bool(info.get("face_up", false)))
			if info.empty():
				continue
			if i == pending_idx:
				info["face_up"] = false
			infos.append(info)
		piles.append(infos)
		while _prev_faceup.size() <= pile:
			_prev_faceup.append([])
		_prev_faceup[pile] = flags
	tableau.set_state(piles)
	for pile in 7:
		_pick_nodes["tableau_%d" % pile] = tableau.pile_cards(pile)


## The tableau scenes forward raw card/slot input; route it through
## the same _on_card_input path the stock/waste cards use.
func _on_tableau_card_input(event: InputEvent, pile: int, index: int) -> void:
	_on_card_input(event, "tableau", pile, index)


func _on_tableau_slot_input(event: InputEvent, pile: int) -> void:
	_on_card_input(event, "slot", pile, -1)


func _apply_highlight() -> void:
	if foundations != null:
		foundations.reset_highlights()
	if tableau != null:
		tableau.reset_highlights()
	if stock_waste != null:
		stock_waste.reset_highlights()
	if _preview or core == null or _drag_mode:
		# Drag mode shows the ghost fan instead of a pickup
		# highlight, so selections stay unhighlighted.
		return
	var sel = core.get_selection()
	var kind := str(sel.get("kind", "")) if sel != null else ""
	match kind:
		"waste":
			_set_pick_highlight(_pick_nodes.get("waste_top"))
		"foundation":
			# The selection names a suit; highlight the slot showing it.
			var slot: int = _foundation_slots.find(int(sel.get("pile", -1)))
			_set_pick_highlight(_pick_nodes.get("foundation_%d" % slot))
		"tableau":
			var pile := int(sel.get("pile", -1))
			var start := int(sel.get("start", -1))
			var nodes: Array = _pick_nodes.get("tableau_%d" % pile, [])
			for i in range(start, nodes.size()):
				_set_pick_highlight(nodes[i])


## Clear the custom double-click window so the next click on any
## card starts a fresh DOUBLE_CLICK_MS period.
func _reset_double_click() -> void:
	_last_click_key = ""
	_last_click_msec = 0


func _set_pick_highlight(node) -> void:
	if node != null and node.has_method("set_highlighted"):
		node.set_highlighted(true)


## Drop target under a global position: "foundation:<pile>",
## "tableau:<pile>", or "" when the point hits no pile.
func _drop_target_at(pos: Vector2) -> String:
	if foundations != null:
		for pile in 4:
			var f = foundations.get_pile(pile)
			if f != null and f.get_global_rect().has_point(pos):
				return "foundation:%d" % pile
	if tableau != null:
		for pile in 7:
			var p = tableau.get_child(pile)
			if p != null and p.get_global_rect().has_point(pos):
				return "tableau:%d" % pile
	return ""


## Promote a recorded card press to a drag once the mouse travels
## past DRAG_THRESHOLD. Drag-mode presses don't activate, so the
## pressed card is picked here; the pick's board_changed -> refresh
## clears _press/_drag, which is fine — everything below works from
## locals and the freshly rebuilt _pick_nodes.
func _begin_drag() -> void:
	var kind := str(_press.get("kind", ""))
	var pile := int(_press.get("pile", -1))
	var index := int(_press.get("index", -1))
	# The pick's board_changed -> refresh clears _press/_drag, so
	# capture the press position now for the grab offset.
	var press_pos: Vector2 = _press.get("pos", Vector2.ZERO)
	# pick() toggles the same source off, so clear any stale
	# selection first (e.g. left behind by a failed double-click).
	if core.has_selection():
		core.clear_selection()
	var picked := false
	if kind == "waste":
		picked = core.pick_waste()
	elif kind == "foundation":
		# The press names a visual slot; the pick needs the suit
		# that slot currently shows (unclaimed slots have none).
		var suit: int = _foundation_slots[pile]
		picked = suit >= 0 and core.pick_foundation(suit)
	elif kind == "tableau":
		picked = core.pick_tableau(pile, index)
	if not picked:
		_press = {}
		return
	# The pick's board_changed -> _on_board_changed defers refresh()
	# (Godot 3 can't re-enter the core synchronously from a signal),
	# so the fresh _pick_nodes only exist next idle frame. Defer the
	# fan build to run after that refresh — the deferred queue is
	# FIFO, so _apply_board_changed (refresh) lands first and this
	# reads the rebuilt _pick_nodes, exactly like the Godot 4 flow
	# where refresh ran synchronously inside the pick.
	_press = {}
	call_deferred("_build_drag_fan", kind, pile, index, press_pos)


func _build_drag_fan(kind: String, pile: int, index: int, press_pos: Vector2) -> void:
	if core == null or _preview:
		return
	var sel = core.get_selection()
	var sel_kind := str(sel.get("kind", "")) if sel != null else ""
	var infos: Array = []
	var hidden: Array = []
	var grab_node = null
	# The fan keeps the spacing the run had in its pile (the tableau
	# row step shrinks for tall piles); a lone waste or foundation
	# card has no spacing to preserve.
	var fan_step := card_h * DRAG_STACK
	if sel_kind == "waste":
		var waste_len: int = core.waste_len()
		if waste_len > 0:
			infos.append(core.waste_card(waste_len - 1))
		var node = _pick_nodes.get("waste_top")
		if node != null:
			hidden.append(node)
		grab_node = node
	elif sel_kind == "foundation":
		# The selection names the suit; its visual slot holds the
		# card node to hide while the ghost stands in for it.
		var suit := int(sel.get("pile", -1))
		var count: int = core.foundation_len(suit)
		if count > 0:
			infos.append(core.foundation_card(suit, count - 1))
		var slot := _foundation_slots.find(suit)
		var pile_node = _pick_nodes.get("foundation_%d" % slot) if slot >= 0 else null
		var card_node = pile_node.top_card() if pile_node != null else null
		if card_node != null:
			hidden.append(card_node)
			grab_node = card_node
	elif sel_kind == "tableau" \
			and int(sel.get("pile", -1)) == pile \
			and int(sel.get("start", -1)) == index:
		var nodes: Array = _pick_nodes.get("tableau_%d" % pile, [])
		for i in range(index, _tableau_len(pile)):
			infos.append(_tableau_card(pile, i))
		for i in range(index, nodes.size()):
			hidden.append(nodes[i])
		if index >= 0 and index < nodes.size():
			grab_node = nodes[index]
		if tableau != null:
			fan_step = tableau.current_row_step
	if infos.empty():
		# No ghost cards were collected — the drag is a no-op.
		return
	_drag_layer = Control.new()
	_drag_layer.set_anchors_preset(Control.PRESET_WIDE)
	_drag_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var host: Control = board_area if board_area != null else self
	host.add_child(_drag_layer)
	# Where inside the pressed card the cursor grabbed it, so the fan
	# tracks the mouse without recentering the card under it.
	var grab_offset := Vector2(card_w * 0.5, card_h * 0.5)
	if grab_node != null:
		grab_offset = press_pos - grab_node.rect_global_position
	_drag = {
		"active": true, "cards": [], "hidden": hidden,
		"grab_offset": grab_offset, "step": fan_step,
	}
	for info in infos:
		var card: TextureRect = CARD_SCENE.instance()
		card.rect_min_size = Vector2.ZERO
		card.set_anchors_preset(Control.PRESET_TOP_LEFT)
		card.grow_horizontal = Control.GROW_DIRECTION_BEGIN
		card.grow_vertical = Control.GROW_DIRECTION_BEGIN
		card.setup(info)
		card.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_drag_layer.add_child(card)
		# Size only sticks once the node is in the tree (same order
		# as tableau_pile._make_card/_relayout); position is set by
		# _drag_follow below.
		card.rect_size = Vector2(card_w, card_h)
		_drag.cards.append(card)
	for node in hidden:
		node.visible = false
	_drag_follow(get_global_mouse_position())


## Info of the top card in the active drag ghost fan — the card a
## foundation drop would take ({} when no drag is running).
func _drag_top_card_info() -> Dictionary:
	var cards: Array = _drag.get("cards", [])
	if cards.empty():
		return {}
	return cards[cards.size() - 1].info


func _drag_follow(pos: Vector2) -> void:
	if not _drag.get("active", false) or _drag_layer == null:
		return
	var origin: Vector2 = _drag_layer.rect_global_position
	var grab: Vector2 = _drag.get("grab_offset", Vector2(card_w * 0.5, card_h * 0.5))
	var step: float = _drag.get("step", card_h * DRAG_STACK)
	for i in _drag.cards.size():
		_drag.cards[i].rect_position = pos - grab - origin + Vector2(0, i * step)


## Release handler: drop the dragged run on whatever pile is under
## the cursor, or leave the selection in place when nothing legal
## is hit (same outcome as a failed click-drop).
func _end_drag(pos: Vector2) -> void:
	sound_player.play_place()
	if _drag_layer != null:
		_drag_layer.queue_free()
		_drag_layer = null
	for node in _drag.get("hidden", []):
		if is_instance_valid(node):
			node.visible = true
	var target := _drop_target_at(pos)
	var drag_info := _drag_top_card_info()
	_drag = {}
	_press = {}
	if target.begins_with("foundation:"):
		_drop_on_foundation_slot(int(target.get_slice(":", 1)), drag_info)
	elif target.begins_with("tableau:"):
		core.drop_on_tableau(int(target.get_slice(":", 1)))


## Esc mid-drag: discard the ghost and the selection without moving.
func _cancel_drag() -> void:
	if _drag_layer != null:
		_drag_layer.queue_free()
		_drag_layer = null
	_drag = {}
	_press = {}
	core.clear_selection()


## Free drag visuals without touching selection — used by refresh()
## when the board rebuilds underneath an active drag (new game,
## undo, autoplay).
func _clear_drag_visuals() -> void:
	if _drag_layer != null:
		_drag_layer.queue_free()
		_drag_layer = null
	_drag = {}
	_press = {}


func _on_card_input(event: InputEvent, kind: String, pile: int, index: int) -> void:
	if _preview or core == null:
		return
	if not (event is InputEventMouseButton):
		return
	var mb := event as InputEventMouseButton
	if not mb.pressed:
		return
	# Double-click-to-foundation only applies to waste/tableau
	# cards; other kinds (stock, slots, foundations) must never be
	# swallowed by the double-click window — e.g. rapid stock clicks
	# to draw several cards.
	var is_double := false
	if (kind == "waste" or kind == "tableau") and mb.button_index == BUTTON_LEFT:
		is_double = mb.doubleclick
		# Custom double-click window on top of the engine's flag:
		# two presses on the same card within DOUBLE_CLICK_MS count
		# as a double-click even when the OS timer is tighter.
		var key := "%s:%d:%d" % [kind, pile, index]
		var now := OS.get_ticks_msec()
		if key == _last_click_key and now - _last_click_msec <= DOUBLE_CLICK_MS:
			is_double = true
		_last_click_key = key
		_last_click_msec = now
	if is_double:
		_double_click(kind, pile, index)
	elif mb.button_index == BUTTON_LEFT:
		if _drag_mode:
			# Drag mode: card presses only arm a potential drag
			# (_begin_drag picks once the mouse travels). Drawing
			# from the stock is a board action, not a card move,
			# so it stays clickable in both modes.
			if kind == "waste" or kind == "tableau" or kind == "foundation":
				_press = {
					"kind": kind, "pile": pile, "index": index,
					"pos": get_global_mouse_position(),
				}
			elif kind == "stock":
				_activate(kind, pile, index)
		else:
			_activate(kind, pile, index)
	accept_event()


func _activate(kind: String, pile: int, index: int) -> void:
	match kind:
		"stock":
			core.click_stock()
		"waste":
			core.pick_waste()
		"tableau":
			_click_tableau(pile, index)
		"foundation":
			_click_foundation(pile)
		"slot":
			_click_slot(pile)


func _click_tableau(pile: int, index: int) -> void:
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()
		return
	# Clicking a pending-reveal card flips it face-up (it was already
	# flipped in the core; this only clears the visual delay).
	if _pending_reveal.get(pile, -1) == index:
		_pending_reveal.erase(pile)
		_reset_double_click()
		refresh()
		return
	core.pick_tableau(pile, index)


## Click-mode foundation press: with a selection up the pile is a
## drop target first; a failed drop falls through to the pick below,
## matching _click_tableau — so re-clicking the picked foundation's
## own pile toggles the selection off (the core's pick toggles a
## same-source pick, and a foundation card can never drop back onto
## its own pile). `pile` is the visual slot; the pick needs the
## suit it shows.
func _click_foundation(pile: int) -> void:
	if core.has_selection() and _drop_on_foundation_slot(pile, _selected_card_info()):
		sound_player.play_place()
		return
	# Foundation retreat picks by suit; an unclaimed slot has
	# nothing to pick up.
	var suit: int = _foundation_slots[pile]
	if suit >= 0:
		core.pick_foundation(suit)


## Card info for the current pickup — waste top, the bottom card
## of a picked tableau run, or a picked foundation top — or {} when
## nothing is selected.
func _selected_card_info() -> Dictionary:
	var sel = core.get_selection()
	match str(sel.get("kind", "")):
		"waste":
			var n: int = core.waste_len()
			if n > 0:
				return core.waste_card(n - 1)
		"tableau":
			var pile := int(sel.get("pile", -1))
			var start := int(sel.get("start", -1))
			if pile >= 0 and start >= 0:
				return core.tableau_card(pile, start)
		"foundation":
			var suit := int(sel.get("pile", -1))
			var count: int = core.foundation_len(suit)
			if count > 0:
				return core.foundation_card(suit, count - 1)
	return {}


## Whether `card_info` (suit/rank) may be dropped on visual
## foundation slot `pile`: a claimed slot only takes its own suit
## (the core still validates the rank), while an unclaimed slot
## accepts only an ace whose suit isn't claimed elsewhere — that
## first card locks the slot to the suit.
func _foundation_accepts(pile: int, card_info: Dictionary) -> bool:
	var suit := int(card_info.get("suit", -1))
	if suit < 0:
		return false
	var claimed: int = _foundation_slots[pile]
	if claimed >= 0:
		return claimed == suit
	return int(card_info.get("rank", 0)) == 1 and not _foundation_slots.has(suit)


## Shared drop path for click and drag: `card_info` is the picked
## or dragged card. The core move always targets the card's own
## suit foundation. An unclaimed slot is claimed for that suit
## *before* the move so the synchronous board_changed refresh
## already shows the pile in the dropped-on slot (rolled back if
## the core rejects the move). Returns whether the card moved
## (drag drops already played the place sound).
func _drop_on_foundation_slot(pile: int, card_info: Dictionary) -> bool:
	if not _foundation_accepts(pile, card_info):
		return false
	var suit := int(card_info.get("suit", -1))
	var claimed_now: bool = _foundation_slots[pile] == -1
	if claimed_now:
		_foundation_slots[pile] = suit
	if not core.drop_on_foundation(suit):
		if claimed_now:
			_foundation_slots[pile] = -1
		return false
	return true


func _click_slot(pile: int) -> void:
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()


## Double-click sends the waste top or a tableau top card straight
## to its foundation when that is legal.
func _double_click(kind: String, pile: int, _index: int) -> void:
	var suit := -1
	if kind == "waste" and core.waste_len() > 0:
		var info: Dictionary = core.waste_card(core.waste_len() - 1)
		suit = int(info.get("suit", -1))
		# Picking the same source again would toggle the selection
		# off, so only pick when the waste isn't already selected.
		var sel = core.get_selection()
		if str(sel.get("kind", "")) != "waste":
			core.pick_waste()
	elif kind == "tableau":
		# A pending-reveal card must be clicked once before it can be
		# picked up or sent to a foundation.
		if _pending_reveal.has(pile):
			return
		var n: int = core.tableau_len(pile)
		if n > 0:
			var top: Dictionary = core.tableau_card(pile, n - 1)
			if bool(top.get("face_up", false)):
				suit = int(top.get("suit", -1))
				# Same toggle-off hazard as the waste path: skip the
				# pick when this exact top card is already selected.
				var sel = core.get_selection()
				if not (
					str(sel.get("kind", "")) == "tableau"
					and int(sel.get("pile", -1)) == pile
					and int(sel.get("start", -1)) == n - 1
				):
					core.pick_tableau(pile, n - 1)
	if suit >= 0 and core.has_selection():
		# Untargeted drop: the card goes to its own suit foundation
		# and _sync_foundations gives it the lowest free slot.
		if core.drop_on_foundation(suit):
			sound_player.play_place()


# -- HUD / game flow -------------------------------------------------
# The top bar, moves/stock labels and game-over overlay live in this
# scene (board.tscn); the handlers below are the coordinator role
# that used to live in klondike/main.gd.


func _setup_ui() -> void:
	new_game_button.connect("pressed", self, "_on_new_game")
	undo_button.connect("pressed", self, "_on_undo")
	debug_button.connect("pressed", self, "_on_debug_button")
	auto_check_button.connect("pressed", self, "_on_auto_check")
	seed_button.connect("pressed", self, "_on_seed_button")
	settings_button.connect("pressed", self, "_on_settings_button")
	settings_panel.connect("gui_input", self, "_on_settings_panel_input")
	# Restore the saved option states before wiring the signals so
	# programmatic sets can't fire the handlers (and a missing file
	# keeps the board.tscn defaults, which match the var defaults).
	drag_toggle.pressed = _drag_mode
	auto_reveal_toggle.pressed = _auto_reveal
	for back in CARD_BACKS:
		card_back_option.add_item(back)
	card_back_option.select(max(0, CARD_BACKS.find(_card_back)))
	drag_toggle.connect("toggled", self, "_on_drag_toggled")
	auto_reveal_toggle.connect("toggled", self, "_on_auto_reveal_toggled")
	card_back_option.connect("item_selected", self, "_on_card_back_selected")
	_apply_card_back()
	close_settings_button.connect("pressed", self, "_on_close_settings")
	autoplay_button.connect("pressed", self, "_on_autoplay_toggle")
	force_endgame_button.connect("pressed", self, "_on_force_endgame")
	close_debug_button.connect("pressed", self, "_on_close_debug")
	debug_panel.connect("gui_input", self, "_on_debug_panel_input")
	top_menu_button.connect("pressed", self, "_on_menu")
	deal_button.connect("pressed", self, "_on_deal_seed")
	cancel_button.connect("pressed", self, "_on_cancel_seed")
	autoplay_timer.connect("timeout", self, "_on_autoplay_timeout")
	again_button.connect("pressed", self, "_on_new_game")
	menu_button.connect("pressed", self, "_on_menu")
	if _is_touch_ui():
		_apply_touch_ui()


func _on_new_game() -> void:
	_start_game(0)


## Deal a fresh game. Seed 0 lets the core pick one from the clock;
## any other value deals deterministically (see KlondikeCore.new_game).
func _start_game(deal_seed: int) -> void:
	if core == null:
		return
	_set_autoplay(false)
	_reset_deal_view()
	core.new_game(deal_seed)


## Per-deal display reset shared by _start_game and the debug "Force
## end game". The reveal delay and flip detection are per-deal state:
## left over, they could mark a new deal's face-up top cards as
## pending reveals (a stale index that happens to match the new pile
## length, or a stale face-down flag from the old deal). Foundation
## slot claims are per-deal display state too: a fresh deal starts
## with four unclaimed piles.
func _reset_deal_view() -> void:
	if game_over_panel != null:
		game_over_panel.visible = false
	if seed_panel != null:
		seed_panel.visible = false
	_pending_reveal.clear()
	_prev_faceup.clear()
	_foundation_slots = [-1, -1, -1, -1]


func _on_seed_button() -> void:
	if seed_panel == null:
		return
	seed_panel.visible = true
	seed_input.grab_focus()
	seed_input.select_all()


func _on_deal_seed() -> void:
	# Empty or non-numeric input parses to 0, which deals randomly.
	_start_game(seed_input.text.to_int())


func _on_cancel_seed() -> void:
	if seed_panel != null:
		seed_panel.visible = false


func _on_drag_toggled(on: bool) -> void:
	_drag_mode = on
	_save_settings()
	if not on:
		_clear_drag_visuals()
	# Re-apply highlights so a pick made in click mode doesn't stay
	# lit after switching to drag mode (and vice versa).
	refresh()


func _on_settings_button() -> void:
	if settings_panel != null:
		settings_panel.visible = true


func _on_close_settings() -> void:
	if settings_panel != null:
		settings_panel.visible = false


## Clicks on the dim backdrop close the popup; clicks on the
## checkboxes/buttons are consumed by those controls and never
## reach the panel's gui_input.
func _on_settings_panel_input(event: InputEvent) -> void:
	var mb := event as InputEventMouseButton
	if mb != null and mb.pressed and mb.button_index == BUTTON_LEFT:
		_on_close_settings()


## Debug menu: the Autoplay toggle and the forced-endgame setup live
## here instead of the top bar. Opens/closes like the settings panel.
func _on_debug_button() -> void:
	if debug_panel != null:
		debug_panel.visible = true


func _on_close_debug() -> void:
	if debug_panel != null:
		debug_panel.visible = false


func _on_debug_panel_input(event: InputEvent) -> void:
	var mb := event as InputEventMouseButton
	if mb != null and mb.pressed and mb.button_index == BUTTON_LEFT:
		_on_close_debug()


## Debug menu "Force end game": install the core's fully revealed
## endgame — one waste card still has to be placed on the tableau,
## which is what the Auto check button gates on (see
## KlondikeCore.debug_one_move_from_auto_finish).
func _on_force_endgame() -> void:
	if core == null or _preview:
		return
	_set_autoplay(false)
	_reset_deal_view()
	core.debug_one_move_from_auto_finish()
	_on_close_debug()


func _on_auto_reveal_toggled(on: bool) -> void:
	_auto_reveal = on
	_save_settings()
	if on:
		# Flip detection only queues _pending_reveal while the
		# setting is off; drop any held reveals so they show now.
		_pending_reveal.clear()
	refresh()


func _on_card_back_selected(index: int) -> void:
	_card_back = CARD_BACKS[index]
	_save_settings()
	_apply_card_back()


## Read SETTINGS_PATH into the settings vars. A missing or
## unreadable file leaves the defaults; unknown card backs fall
## back to Back01.svg.
func _load_settings() -> void:
	var config := ConfigFile.new()
	if config.load(SETTINGS_PATH) != OK:
		return
	_drag_mode = bool(config.get_value("settings", "drag_mode", _drag_mode))
	_auto_reveal = bool(config.get_value("settings", "auto_reveal", _auto_reveal))
	var saved_back := str(config.get_value("settings", "card_back", _card_back))
	if CARD_BACKS.has(saved_back):
		_card_back = saved_back


## Write every Settings-panel option to SETTINGS_PATH. Called from
## each option's change handler; a failed save only loses the
## preference, not the running game.
func _save_settings() -> void:
	var config := ConfigFile.new()
	config.set_value("settings", "drag_mode", _drag_mode)
	config.set_value("settings", "auto_reveal", _auto_reveal)
	config.set_value("settings", "card_back", _card_back)
	var err := config.save(SETTINGS_PATH)
	if err != OK:
		push_warning("Klondike: could not save settings (%s)" % str(err))


## Push the chosen back into the piles that render face-down cards:
## the stock pile and the tableau columns (foundations and the waste
## fan are face-up only). Each setter rebuilds its cards, so no
## full refresh is needed.
func _apply_card_back() -> void:
	if stock_waste != null:
		stock_waste.set_card_back(_card_back)
	if tableau != null:
		tableau.set_card_back(_card_back)


func _on_undo() -> void:
	if core == null:
		return
	_set_autoplay(false)
	core.undo()


func _on_autoplay_toggle() -> void:
	_set_autoplay(not _autoplaying)


func _set_autoplay(on: bool) -> void:
	_autoplaying = on
	if autoplay_timer == null or autoplay_button == null:
		return
	autoplay_timer.stop()
	if on:
		autoplay_button.text = "Stop autoplay"
		autoplay_timer.start()
	else:
		autoplay_button.text = "Autoplay"


func _on_autoplay_timeout() -> void:
	if core == null or core.is_won() or core.is_lost():
		_set_autoplay(false)
		return
	_in_autoplay_step = true
	var moved: bool = core.autoplay_step()
	_in_autoplay_step = false
	if moved:
		sound_player.play_place()
	else:
		_set_autoplay(false)


## "Auto check" button: only offered once the round is a guaranteed
## win (see _update_auto_check_button); clicking it sweeps every
## remaining card to the foundations in one go.
func _on_auto_check() -> void:
	if core == null or _preview:
		return
	_set_autoplay(false)
	var moved: int = core.auto_to_foundations()
	if moved > 0:
		sound_player.play_place()


## Show the auto-check button only in the fully open endgame — stock
## and waste empty, no tableau card face-down (KlondikeCore's
## can_auto_finish). Pending reveals still render face-down, so the
## board isn't fully visible until the player clicks them: the
## button waits for that too.
func _update_auto_check_button() -> void:
	if auto_check_button == null:
		return
	auto_check_button.visible = (
		core != null
		and not _preview
		and core.can_auto_finish()
		and _pending_reveal.empty()
	)


func _on_menu() -> void:
	get_tree().change_scene_to(load("res://game_select.tscn"))


func _on_board_changed() -> void:
	# Defer the core reads: board_changed fires from inside a Rust
	# core call, and re-entering the core there trips gdnative
	# 0.11's borrow check. The autoplay-stop guard is cheap and
	# frame-safe, so keep it inline.
	if _autoplaying and not _in_autoplay_step:
		_set_autoplay(false)
	call_deferred("_apply_board_changed")


func _apply_board_changed() -> void:
	var moves: int = _core_int(core.get_moves_made())
	if moves != _last_moves:
		_last_moves = moves
		_reset_double_click()
	if undo_button != null:
		undo_button.disabled = not _core_bool(core.can_undo())
		moves_label.text = "Moves: %d" % _core_int(core.get_moves_made())
		stock_label.text = "Stock: %d" % _core_int(core.stock_count())
	_update_seed_label()
	# Deferred equivalent of the call-site refresh the Godot 4 flow
	# did after each core action: rebuild piles/foundation slots.
	refresh()


## Small watermark in the bottom-right corner showing the seed the
## current deal was shuffled with (-1 = not a seeded deal, hidden).
func _update_seed_label() -> void:
	if seed_label == null or core == null:
		return
	var s: int = _core_int(core.get_seed())
	seed_label.visible = s >= 0
	if s >= 0:
		seed_label.text = "Seed: %d" % s


func _on_game_over(won: bool) -> void:
	_set_autoplay(false)
	if result_label != null:
		result_label.text = "You win!" if won else "No more moves."
	if game_over_panel != null:
		game_over_panel.visible = true


func _input(event: InputEvent) -> void:
	if Engine.editor_hint or core == null:
		return
	if event.is_action_pressed("ui_cancel"):
		# Mark handled before any branch: change_scene_to_file
		# removes this node from the tree, after which
		# get_viewport() returns null.
		get_viewport().set_input_as_handled()
		if _drag.get("active", false):
			_cancel_drag()
		elif settings_panel != null and settings_panel.visible:
			settings_panel.visible = false
		elif debug_panel != null and debug_panel.visible:
			debug_panel.visible = false
		elif seed_panel != null and seed_panel.visible:
			seed_panel.visible = false
		elif game_over_panel != null and game_over_panel.visible:
			game_over_panel.visible = false
		else:
			get_tree().change_scene_to(load("res://game_select.tscn"))
	elif event is InputEventMouseMotion:
		var pos := get_global_mouse_position()
		if _drag.get("active", false):
			_drag_follow(pos)
		elif not _press.empty() \
				and (event as InputEventMouseMotion).button_mask & BUTTON_MASK_LEFT \
				and pos.distance_to(_press.pos) > DRAG_THRESHOLD:
			_begin_drag()
	elif event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if not mb.pressed and mb.button_index == BUTTON_LEFT:
			if _drag.get("active", false):
				_end_drag(get_global_mouse_position())
			elif _drag_mode and not _press.empty():
				# Plain release in drag mode moves nothing; the only
				# click-like response left is revealing a pending
				# tableau card.
				var pk := str(_press.get("kind", ""))
				var pp := int(_press.get("pile", -1))
				var pi := int(_press.get("index", -1))
				if pk == "tableau" and _pending_reveal.get(pp, -1) == pi:
					_pending_reveal.erase(pp)
					_reset_double_click()
					refresh()
			_press = {}


## bool()/int() fail on null in Godot 3; a bound core's GDNative script
## may not answer during the parent's _ready or inside a signal handler
## while Rust still holds its borrow, so treat a null as false/0.
func _core_bool(value) -> bool:
	return value != null and bool(value)


func _core_int(value) -> int:
	return 0 if value == null else int(value)
