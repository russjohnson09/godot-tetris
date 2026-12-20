@tool
extends Control
## Klondike board: renders the stock/waste, the four foundation
## piles and the seven tableau piles from `KlondikeCore` board
## queries, and translates mouse clicks into pick/drop calls.
##
## All rules live in the Rust `KlondikeCore` node
## (rust/klondike/klondike_godot); this script only does layout and
## input. The scene is self-contained: board.tscn carries its own
## KlondikeCore child, which _ready binds and deals automatically,
## so the board is playable when instanced standalone. A wrapper
## scene may still call bind_core() with a different core before
## ready if it needs shared state (e.g. a fixed seed).
## Card art comes from the shared set at
## `res://assets/cards/`; face-down cards cycle Back01..Back04.svg.
##
## Click model: click a movable card to pick it up (highlighted),
## then click a destination pile/foundation to drop it. Clicking
## the stock draws; double-clicking the waste top or a tableau top
## tries to send that card to its foundation.
##
## The script is @tool: in the editor (no bound core) it renders a
## static sample deal so the layout and card art can be reviewed
## without running the game; all input is inert there.

const CARD_ASPECT := 1.4 ## card height / width
const WASTE_FAN := 3 ## waste cards visible at once
const WASTE_FAN_OFFSET := 24.0 ## horizontal px between fanned waste cards
const PILE_GAP := 12.0
const ROW_GAP := 26.0
const MARGIN := 16.0
const SLOT_COLOR := Color(0.03, 0.12, 0.08, 0.55)

const CARD_SCENE := preload("res://klondike/card.tscn")

var core: Node = null

@onready var sound_player: Node = $SoundPlayer
@onready var board_area: Control = $VBox/BoardArea
@onready var foundations: Control = $VBox/BoardArea/Foundations
@onready var new_game_button: Button = $VBox/TopBar/NewGameButton
@onready var undo_button: Button = $VBox/TopBar/UndoButton
@onready var auto_button: Button = $VBox/TopBar/AutoButton
@onready var autoplay_button: Button = $VBox/TopBar/AutoplayButton
@onready var seed_button: Button = $VBox/TopBar/SeedButton
@onready var autoplay_timer: Timer = $AutoplayTimer
@onready var moves_label: Label = $VBox/TopBar/MovesLabel
@onready var stock_label: Label = $VBox/TopBar/StockLabel
@onready var game_over_panel: ColorRect = $GameOver
@onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
@onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
@onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton
@onready var seed_panel: ColorRect = $SeedPanel
@onready var seed_input: LineEdit = $SeedPanel/Center/VBox/SeedInput
@onready var deal_button: Button = $SeedPanel/Center/VBox/Buttons/DealButton
@onready var cancel_button: Button = $SeedPanel/Center/VBox/Buttons/CancelButton
@onready var seed_label: Label = $SeedLabel

var _autoplaying := false
## True only while autoplay_step() runs, so its board_changed
## emission doesn't count as manual input and stop the run.
var _in_autoplay_step := false

## Exported so card size can be tuned without touching layout code.
@export_range(44.0, 160.0, 1.0) var max_card_width := 72.0 :
	set(value):
		max_card_width = value
		if is_node_ready():
			refresh()
@export var card_aspect := CARD_ASPECT :
	set(value):
		card_aspect = value
		if is_node_ready():
			refresh()

var card_w := 72.0
var card_h := 100.8
var stock_rect := Rect2()
var waste_origin := Vector2()
var pile_rects: Array[Rect2] = []
var pile_steps: Array[float] = []

var _layer: Control
## Minimum size declared by card.tscn (Min Card Width/Height). The
## layout grows piles to fit it so cards never render wider than the
## spacing assumes (Control.size clamps to custom_minimum_size).
var _card_min := Vector2.ZERO
## Every card node created by the last refresh, for highlight reset.
var _all_cards: Array = []
## Keyed card-node lists for selection highlighting:
## "waste_top", "foundation_<suit>", "tableau_<pile>" (bottom-to-top).
var _pick_nodes := {}

## Editor preview deal (see _build_preview_data): populated only
## when running under @tool with no bound core.
var _preview := false
var _pv := {}


func _ready() -> void:
	var probe: Control = CARD_SCENE.instantiate()
	_card_min = probe.custom_minimum_size
	probe.free()
	_layer = Control.new()
	_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	# Cards live inside BoardArea (below the top bar) so pile layout
	# never collides with the HUD; fall back to the root for scenes
	# that don't provide one.
	var host: Control = board_area if board_area != null else self
	host.add_child(_layer)
	_layer.resized.connect(refresh)
	resized.connect(refresh)
	if not Engine.is_editor_hint():
		_setup_ui()
		if foundations != null:
			foundations.pile_clicked.connect(_on_foundation_clicked)
		if core == null:
			var own_core: Node = get_node_or_null("KlondikeCore")
			if own_core == null:
				push_error("KlondikeCore node missing - board.tscn should include it (see rust/klondike/klondike_godot).")
			else:
				bind_core(own_core)
				own_core.new_game(0)
	refresh()


func bind_core(new_core: Node) -> void:
	core = new_core
	_preview = false
	core.board_changed.connect(_on_board_changed)
	core.game_over.connect(_on_game_over)
	refresh()


## Instance a card.tscn, configure its face/back, place it and wire
## its click handler. Returns the card node (a TextureRect subclass).
func _card_node(
	info: Dictionary,
	pos: Vector2,
	face_down_back: String,
	kind: String,
	pile: int,
	index: int,
	clickable: bool
) -> TextureRect:
	var card := CARD_SCENE.instantiate()
	# The board owns card sizing: opt out of the scene's preview
	# minimum so cards can shrink below it on narrow screens, and
	# switch to top-left anchors so position/size below are absolute
	# (pile children keep the scene's full-rect anchors instead).
	card.custom_minimum_size = Vector2.ZERO
	card.set_anchors_preset(Control.PRESET_TOP_LEFT)
	card.setup(info, face_down_back)
	_layer.add_child(card)
	card.position = pos
	card.size = Vector2(card_w, card_h)
	card.mouse_filter = (
		Control.MOUSE_FILTER_STOP if clickable else Control.MOUSE_FILTER_IGNORE
	)
	if clickable:
		card.gui_input.connect(_on_card_input.bind(kind, pile, index))
	_all_cards.append(card)
	return card


## Small non-interactive label inside `parent` (stock count,
## empty-slot suit letter). IGNORE keeps it from swallowing clicks.
func _overlay_label(
	parent: Control,
	text: String,
	font_scale: float,
	h_align: HorizontalAlignment = HORIZONTAL_ALIGNMENT_CENTER,
	v_align: VerticalAlignment = VERTICAL_ALIGNMENT_CENTER,
	color: Color = Color.WHITE
) -> void:
	var label := Label.new()
	label.text = text
	label.horizontal_alignment = h_align
	label.vertical_alignment = v_align
	label.set_anchors_preset(Control.PRESET_FULL_RECT)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_size_override("font_size", int(card_h * font_scale))
	label.add_theme_color_override("font_color", color)
	parent.add_child(label)


func _slot_rect(rect: Rect2, kind: String, pile: int) -> void:
	var hit := ColorRect.new()
	hit.color = Color(0, 0, 0, 0)
	hit.position = rect.position
	hit.size = rect.size
	hit.mouse_filter = Control.MOUSE_FILTER_STOP
	hit.gui_input.connect(_on_card_input.bind(kind, pile, -1))
	_layer.add_child(hit)


func _placeholder(rect: Rect2, text: String) -> void:
	var bg := ColorRect.new()
	bg.color = SLOT_COLOR
	bg.position = rect.position
	bg.size = rect.size
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_layer.add_child(bg)
	_overlay_label(bg, text, 0.4, HORIZONTAL_ALIGNMENT_CENTER, VERTICAL_ALIGNMENT_CENTER, Color(1, 1, 1, 0.3))


func refresh() -> void:
	if _layer == null:
		return
	if core == null and Engine.is_editor_hint():
		_preview = true
		if _pv.is_empty():
			_build_preview_data()
	elif core == null:
		return
	_compute_layout()
	for child in _layer.get_children():
		child.queue_free()
	_all_cards.clear()
	_pick_nodes.clear()
	_build_stock()
	_build_waste()
	_sync_foundations()
	_build_tableau()
	_apply_highlight()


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
		var pile: Array = (_pv["foundations"] as Array)[suit]["cards"]
		return pile[index]
	return core.foundation_card(suit, index)


func _tableau_len(pile: int) -> int:
	return (_pv["tableau"] as Array)[pile].size() if _preview else core.tableau_len(pile)


func _tableau_card(pile: int, index: int) -> Dictionary:
	return (_pv["tableau"] as Array)[pile][index] if _preview else core.tableau_card(pile, index)


const _SUIT_NAMES := ["Spades", "Hearts", "Diamonds", "Clubs"]
const _RANK_NAMES := {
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


func _compute_layout() -> void:
	var w := _layer.size.x
	var h := _layer.size.y
	# Piles must fit the board width; card_w is whatever the window
	# allows (capped by Max Card Width). The card scene's minimum is
	# honored only while it still fits — on phone-sized windows the
	# fit width wins so the seven piles never overlap.
	var fit_w := (w - MARGIN * 2.0 - PILE_GAP * 6.0) / 7.0
	var honor_card_min := _card_min.x > 0.0 and _card_min.x <= fit_w
	card_w = minf(max_card_width, fit_w)
	if honor_card_min:
		card_w = maxf(card_w, _card_min.x)
	card_w = maxf(card_w, 32.0)
	card_h = card_w * card_aspect
	if honor_card_min:
		card_h = maxf(card_h, _card_min.y)
	var top := 10.0
	stock_rect = Rect2(MARGIN, top, card_w, card_h)
	waste_origin = Vector2(MARGIN + card_w + 14.0, top)
	if foundations != null:
		foundations.set_card_size(Vector2(card_w, card_h))
	var pile_top := top + card_h + ROW_GAP
	var avail := maxf(40.0, h - pile_top - card_h - 8.0)
	pile_rects.clear()
	pile_steps.clear()
	for i in 7:
		var x := MARGIN + i * (card_w + PILE_GAP)
		pile_rects.append(Rect2(x, pile_top, card_w, card_h))
		var count: int = _tableau_len(i)
		var step := 34.0
		if count > 1:
			step = minf(34.0, avail / float(count - 1))
		pile_steps.append(maxf(8.0, step))


func _build_stock() -> void:
	if not _can_draw():
		return
	var info := {"face_up": false, "svg": "Back01.svg"}
	var tr := _card_node(info, stock_rect.position, "Back01.svg", "stock", -1, -1, true)
	_pick_nodes["stock"] = tr
	if _stock_count() > 0:
		tr.set_badge(str(_stock_count()))


func _build_waste() -> void:
	var n: int = _waste_len()
	var first := maxi(0, n - WASTE_FAN)
	for j in range(first, n):
		var info: Dictionary = _waste_card(j)
		if info.is_empty():
			continue
		var pos := waste_origin + Vector2((j - (n - 1)) * WASTE_FAN_OFFSET, 0)
		var tr := _card_node(info, pos, "Back01.svg", "waste", -1, j, j == n - 1)
		if j == n - 1:
			_pick_nodes["waste_top"] = tr


## Push the current foundation state into the static Foundations
## scene (board.tscn > BoardArea > Foundations) and register its
## piles for selection highlighting. The piles themselves — slot
## rectangles, suit letters, fitted cards — live in
## foundations.tscn/foundation.tscn.
func _sync_foundations() -> void:
	if foundations == null:
		return
	for suit in 4:
		var count: int = _foundation_len(suit)
		if count > 0:
			foundations.show_card(suit, _foundation_card(suit, count - 1))
		else:
			foundations.clear_card(suit)
		_pick_nodes["foundation_%d" % suit] = foundations.get_pile(suit)


## Foundation piles are self-contained scenes (foundation.tscn via
## foundations.tscn): they emit `clicked` for taps on the slot or
## the top card alike.
func _on_foundation_clicked(suit: int) -> void:
	if _preview or core == null:
		return
	_click_foundation(suit)


func _build_tableau() -> void:
	for pile in 7:
		var rect: Rect2 = pile_rects[pile]
		var count: int = _tableau_len(pile)
		# Tall invisible hit area: catches drops on the pile's empty
		# lower region (cards only cover the top card_h of it).
		var hit := Rect2(rect.position, Vector2(card_w, _layer.size.y - rect.position.y + card_h))
		_slot_rect(hit, "slot", pile)
		var nodes: Array[TextureRect] = []
		for i in count:
			var info: Dictionary = _tableau_card(pile, i)
			if info.is_empty():
				continue
			var pos := Vector2(rect.position.x, rect.position.y + i * pile_steps[pile])
			var back := "Back0%d.svg" % ((pile % 4) + 1)
			var tr := _card_node(info, pos, back, "tableau", pile, i, bool(info.get("face_up", false)))
			nodes.append(tr)
		if count == 0:
			_placeholder(rect, "")
		_pick_nodes["tableau_%d" % pile] = nodes


func _apply_highlight() -> void:
	for card in _all_cards:
		card.set_highlighted(false)
	if foundations != null:
		foundations.reset_highlights()
	if _preview or core == null:
		return
	var sel: Dictionary = core.get_selection()
	var kind := str(sel.get("kind", ""))
	match kind:
		"waste":
			_set_pick_highlight(_pick_nodes.get("waste_top"))
		"foundation":
			_set_pick_highlight(_pick_nodes.get("foundation_%d" % int(sel.get("pile", -1))))
		"tableau":
			var pile := int(sel.get("pile", -1))
			var start := int(sel.get("start", -1))
			var nodes: Array = _pick_nodes.get("tableau_%d" % pile, [])
			for i in range(start, nodes.size()):
				_set_pick_highlight(nodes[i])


func _set_pick_highlight(node) -> void:
	if node != null and node.has_method("set_highlighted"):
		node.set_highlighted(true)


func _on_card_input(event: InputEvent, kind: String, pile: int, index: int) -> void:
	if _preview or core == null:
		return
	if not (event is InputEventMouseButton):
		return
	var mb := event as InputEventMouseButton
	if not mb.pressed:
		return
	if mb.double_click:
		_double_click(kind, pile, index)
	elif mb.button_index == MOUSE_BUTTON_LEFT:
		_activate(kind, pile, index)
	accept_event()


func _activate(kind: String, pile: int, index: int) -> void:
	match kind:
		"stock":
			core.click_stock()
		"waste":
			core.pick_waste()
		"foundation", "foundation_hit":
			_click_foundation(pile)
		"tableau":
			_click_tableau(pile, index)
		"slot":
			_click_slot(pile)


func _click_tableau(pile: int, index: int) -> void:
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()
		return
	core.pick_tableau(pile, index)


func _click_foundation(suit: int) -> void:
	if core.has_selection():
		if core.drop_on_foundation(suit):
			sound_player.play_place()
	else:
		core.pick_foundation(suit)


func _click_slot(pile: int) -> void:
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()


## Double-click sends the waste top or a tableau top card straight
## to its foundation when that is legal.
func _double_click(kind: String, pile: int, _index: int) -> void:
	var suit := -1
	if kind == "waste" and core.waste_len() > 0:
		core.pick_waste()
		var info: Dictionary = core.waste_card(core.waste_len() - 1)
		suit = int(info.get("suit", -1))
	elif kind == "tableau":
		var n: int = core.tableau_len(pile)
		if n > 0:
			var top: Dictionary = core.tableau_card(pile, n - 1)
			if bool(top.get("face_up", false)):
				core.pick_tableau(pile, n - 1)
				suit = int(top.get("suit", -1))
	if suit >= 0 and core.has_selection():
		if core.drop_on_foundation(suit):
			sound_player.play_place()


# -- HUD / game flow -------------------------------------------------
# The top bar, moves/stock labels and game-over overlay live in this
# scene (board.tscn); the handlers below are the coordinator role
# that used to live in klondike/main.gd.


func _setup_ui() -> void:
	new_game_button.pressed.connect(_on_new_game)
	undo_button.pressed.connect(_on_undo)
	auto_button.pressed.connect(_on_auto)
	autoplay_button.pressed.connect(_on_autoplay_toggle)
	seed_button.pressed.connect(_on_seed_button)
	deal_button.pressed.connect(_on_deal_seed)
	cancel_button.pressed.connect(_on_cancel_seed)
	autoplay_timer.timeout.connect(_on_autoplay_timeout)
	again_button.pressed.connect(_on_new_game)
	menu_button.pressed.connect(_on_menu)


func _on_new_game() -> void:
	_start_game(0)


## Deal a fresh game. Seed 0 lets the core pick one from the clock;
## any other value deals deterministically (see KlondikeCore.new_game).
func _start_game(seed: int) -> void:
	if core == null:
		return
	_set_autoplay(false)
	if game_over_panel != null:
		game_over_panel.visible = false
	if seed_panel != null:
		seed_panel.visible = false
	core.new_game(seed)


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


func _on_undo() -> void:
	if core == null:
		return
	_set_autoplay(false)
	core.undo()


func _on_auto() -> void:
	if core == null:
		return
	_set_autoplay(false)
	if core.auto_to_foundations() > 0:
		sound_player.play_place()


func _on_autoplay_toggle() -> void:
	_set_autoplay(not _autoplaying)


func _set_autoplay(on: bool) -> void:
	_autoplaying = on
	if autoplay_timer == null or autoplay_button == null:
		return
	autoplay_timer.stop()
	if on:
		autoplay_button.text = "Stop"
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


func _on_menu() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _on_board_changed() -> void:
	# Any board change that didn't come from autoplay_step() is
	# manual input — stop the run so it doesn't fight the player.
	if _autoplaying and not _in_autoplay_step:
		_set_autoplay(false)
	if undo_button != null:
		undo_button.disabled = not core.can_undo()
		moves_label.text = "Moves: %d" % core.get_moves_made()
		stock_label.text = "Stock: %d" % core.stock_count()
	_update_seed_label()
	refresh()


## Small watermark in the bottom-right corner showing the seed the
## current deal was shuffled with (-1 = not a seeded deal, hidden).
func _update_seed_label() -> void:
	if seed_label == null or core == null:
		return
	var s: int = core.get_seed()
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
	if Engine.is_editor_hint() or core == null:
		return
	if event.is_action_pressed("ui_cancel"):
		if seed_panel != null and seed_panel.visible:
			seed_panel.visible = false
		elif game_over_panel != null and game_over_panel.visible:
			game_over_panel.visible = false
		else:
			get_tree().change_scene_to_file("res://game_select.tscn")
		get_viewport().set_input_as_handled()
