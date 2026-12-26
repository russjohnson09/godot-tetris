extends Control
## TriPeaks board: renders the three peaks, the ten-card base row,
## the stock and the waste from `TriPeaksCore` board queries, and
## translates clicks into click_peak/click_base/click_stock calls.
##
## All rules live in the Rust `TriPeaksCore` node
## (rust/tripeaks/tripeaks_godot); this script only does layout and
## input. The scene is self-contained: board.tscn carries its own
## TriPeaksCore child, which _ready binds and deals automatically,
## so the board is playable when instanced standalone. A wrapper
## scene may still call bind_core() with a different core before
## ready if it needs shared state (e.g. a fixed seed).
## Card art comes from the shared set at `res://assets/cards/`;
## face-down peak cards use Back01.svg.
##
## Layout follows docs/game_docs/mockups/tripeaks.drawio: each peak
## is one top card, two middle cards, three lower cards, overlapping
## the row above by about half a card height; ten base cards sit in
## front of the peaks; the stock and waste sit centred below.
## Clicking an exposed tableau card whose rank is one away from the
## waste top (Ace/King wrap-around counts) moves it to the waste;
## playable cards are highlighted. Clicking the stock turns the
## next card.

const CARD_ASPECT := 1.5 ## card height / width (mockup cards are 90x135)
## Horizontal gap between columns as a fraction of card width: the
## mockup's 10px gap per 90px card. Ten base cards with nine gaps
## span exactly 11 card widths.
const COLUMN_GAP_RATIO := 1.0 / 9.0
## Vertical overlap step between peak rows as a fraction of card
## height: the mockup's 68px step per 135px card.
const ROW_STEP_RATIO := 68.0 / 135.0
## Gap between the base row and the stock/waste row, as a fraction
## of card height: the mockup's 36px.
const STOCK_GAP_RATIO := 36.0 / 135.0
const MARGIN := 16.0
const TOP_MARGIN := 10.0
## Total board width in card widths: 10 pitches (card + gap) minus
## the trailing gap = 10 * (1 + 1/9) - 1/9.
const BOARD_WIDTH_IN_CARDS := 11.0
## Tableau slot counts, mirroring tripeaks_core's PEAK_CARDS /
## BASE_CARDS (also the counts the mockup draws).
const PEAK_CARDS := 18
const BASE_CARDS := 10
const CARD_BACK := "Back01.svg"

const SafeArea := preload("res://scenes/safe_area.gd")
## Smallest card width that stays tappable on a phone; the layout
## never shrinks below this (cards smaller than a fingertip are
## unplayable, so overflow is the better failure mode).
const MIN_CARD_W := 44.0
## Minimum gap between two handled back presses, in msec (guards
## platforms that deliver one Android back press as both a ui_cancel
## key event and a NOTIFICATION_WM_GO_BACK_REQUEST window event).
const BACK_DEBOUNCE_MSEC := 500

const CARD_SCENE := preload("res://tripeaks/card.tscn")

var core: Node = null
var last_back_msec: int = -1000000
## Set once _apply_touch_ui() has grown the menu controls so a
## second call doesn't compound the font scale.
var _touch_ui_scaled := false

@onready var board_area: Control = $VBox/BoardArea
@onready var tableau: Control = $VBox/BoardArea/Tableau
@onready var stock: Node = $VBox/BoardArea/Stock
@onready var waste_card: TextureRect = $VBox/BoardArea/Waste
@onready var new_game_button: Button = $VBox/TopBar/NewGameButton
@onready var undo_button: Button = $VBox/TopBar/UndoButton
@onready var seed_button: Button = $VBox/TopBar/SeedButton
@onready var top_menu_button: Button = $VBox/TopBar/TopMenuButton
@onready var seed_panel: Control = $SeedPanel
@onready var seed_input: LineEdit = $SeedPanel/Center/VBox/SeedInput
@onready var moves_label: Label = $VBox/TopBar/MovesLabel
@onready var stock_label: Label = $VBox/TopBar/StockLabel
@onready var seed_label: Label = $SeedLabel
@onready var game_over_panel: ColorRect = $GameOver
@onready var sound_player: Node = $SoundPlayer
@onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
@onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
@onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton

var card_w := 72.0
var card_h := card_w * CARD_ASPECT


func _ready() -> void:
	resized.connect(refresh)
	resized.connect(_apply_safe_area)
	_apply_safe_area()
	if board_area != null:
		board_area.resized.connect(refresh)
	if core == null:
		var own_core: Node = get_node_or_null("TriPeaksCore")
		if own_core == null:
			push_error("TriPeaksCore node missing - board.tscn should include it (see rust/tripeaks/tripeaks_godot).")
		else:
			bind_core(own_core)
			own_core.new_game(0)
	connect_ui()
	refresh()


func connect_ui() -> void:
	new_game_button.pressed.connect(_on_new_game)
	undo_button.pressed.connect(_on_undo)
	seed_button.pressed.connect(_on_seed_button)
	top_menu_button.pressed.connect(_on_menu)
	again_button.pressed.connect(_on_new_game)
	menu_button.pressed.connect(_on_menu)
	if seed_input != null:
		var deal_button: Button = $SeedPanel/Center/VBox/Buttons/DealButton
		var cancel_button: Button = $SeedPanel/Center/VBox/Buttons/CancelButton
		deal_button.pressed.connect(_on_deal_seed)
		cancel_button.pressed.connect(_on_cancel_seed)
	if stock != null:
		stock.input_event.connect(_on_stock_input)
	if SafeArea.is_touch_ui():
		_apply_touch_ui()


func bind_core(new_core: Node) -> void:
	if core == new_core:
		return
	core = new_core
	core.board_changed.connect(refresh)
	core.game_over.connect(_on_game_over)
	refresh()


func refresh() -> void:
	if core == null:
		return
	if undo_button != null:
		undo_button.disabled = not core.can_undo()
	if moves_label != null:
		moves_label.text = "Moves: %d" % core.get_moves_made()
	if stock_label != null:
		stock_label.text = "Stock: %d" % core.stock_count()
	if seed_label != null:
		var s: int = core.get_seed()
		seed_label.visible = s >= 0
		if s >= 0:
			seed_label.text = "Seed: %d" % s
	_compute_layout()
	_rebuild_tableau()
	_sync_stock_waste()


## Fit the cards to the board area: width needs 11 card widths
## (ten base cards + gaps), height needs the three peak overlap
## steps plus two full cards and the stock gap. Cards never shrink
## below MIN_CARD_W so they stay tappable on phones.
func _compute_layout() -> void:
	var host: Control = board_area if board_area != null else self
	var fit_w := (host.size.x - MARGIN * 2.0) / BOARD_WIDTH_IN_CARDS
	# Height in card widths: three row steps plus the base row and
	# the stock row (two full cards) plus the gap between them.
	var height_in_cards := CARD_ASPECT * (3.0 * ROW_STEP_RATIO + STOCK_GAP_RATIO + 2.0)
	fit_w = minf(fit_w, (host.size.y - TOP_MARGIN - MARGIN) / height_in_cards)
	card_w = maxf(fit_w, MIN_CARD_W)
	card_h = card_w * CARD_ASPECT


## Mobile safe area (notch / gesture bar / rounded corners): inset
## the main column so nothing interactive sits under system UI.
## Recomputed on resize so rotation re-insets correctly. No-op on
## desktop — get_display_safe_area's usable-rect fallback doesn't
## map to windowed clients.
func _apply_safe_area() -> void:
	var insets := SafeArea.insets(self)
	var vbox := get_node_or_null("VBox") as Control
	if vbox != null:
		vbox.offset_left = insets.x
		vbox.offset_top = insets.y
		vbox.offset_right = -insets.z
		vbox.offset_bottom = -insets.w
	if seed_label != null:
		# Keep the watermark above the bottom gesture area and clear
		# of the right-side cutout in landscape too.
		seed_label.offset_left = -160.0 - insets.z
		seed_label.offset_right = -12.0 - insets.z
		seed_label.offset_top = -32.0 - insets.w
		seed_label.offset_bottom = -10.0 - insets.w


## Grow the menu controls — the top bar and every overlay panel —
## for finger-sized taps: fonts get TOUCH_FONT_SCALE bigger and
## buttons/toggles/fields get a TOUCH_TAP_MIN-tall target. The top
## bar is an HFlowContainer, so controls that outgrow the row wrap
## onto a second row instead of clipping. Idempotent; connect_ui()
## calls it once on touch devices.
func _apply_touch_ui() -> void:
	if _touch_ui_scaled:
		return
	_touch_ui_scaled = true
	var ui_roots: Array[Control] = [
		get_node_or_null("VBox/TopBar") as Control,
		game_over_panel,
		seed_panel,
	]
	for ui_root in ui_roots:
		if ui_root == null:
			continue
		for control in ui_root.find_children("*", "Control", true, false):
			_grow_touch_control(control)


func _grow_touch_control(control: Control) -> void:
	var font_size := control.get_theme_font_size("font_size")
	if font_size > 0:
		control.add_theme_font_size_override(
			"font_size", roundi(font_size * SafeArea.TOUCH_FONT_SCALE)
		)
	if control is BaseButton or control is LineEdit:
		control.custom_minimum_size.y = maxf(
			control.custom_minimum_size.y, SafeArea.TOUCH_TAP_MIN
		)


## Position of peak card `index` (`peak * 6 + local`; local 0 = top,
## 1-2 = middle, 3-5 = lower) in board-area coordinates, matching
## the mockup: the top sits 1.5 pitches from the peak's left base
## edge, middles step one pitch each way, lowers half a pitch.
func _peak_position(index: int) -> Vector2:
	var peak := index / 6
	var local := index % 6
	var pitch := card_w * (1.0 + COLUMN_GAP_RATIO)
	var row_step := card_h * ROW_STEP_RATIO
	match local:
		0:
			return Vector2(MARGIN + pitch * (1.5 + 3.0 * peak), TOP_MARGIN)
		1, 2:
			return Vector2(MARGIN + pitch * (local + 3.0 * peak), TOP_MARGIN + row_step)
		_:
			return Vector2(
				MARGIN + pitch * (local - 2.5 + 3.0 * peak),
				TOP_MARGIN + 2.0 * row_step
			)


func _base_position(index: int) -> Vector2:
	var pitch := card_w * (1.0 + COLUMN_GAP_RATIO)
	var row_step := card_h * ROW_STEP_RATIO
	return Vector2(MARGIN + index * pitch, TOP_MARGIN + 3.0 * row_step)


## Rebuild the 28 tableau card nodes in draw order: peak tops first,
## then middles, lowers, and finally the base row on top, so
## overlapping cards read like the mockup. Removed cards leave an
## empty spot (their absence is what uncovers the cards above).
func _rebuild_tableau() -> void:
	if tableau == null:
		return
	for child in tableau.get_children():
		tableau.remove_child(child)
		child.queue_free()
	# Index order already walks each peak top -> middle -> lower,
	# which is also the z order the overlapping rows need.
	for index in PEAK_CARDS:
		_add_tableau_card(core.peak_card(index), _peak_position(index), core.peak_playable(index), _on_peak_card_input.bind(index))
	for index in BASE_CARDS:
		_add_tableau_card(core.base_card(index), _base_position(index), core.base_playable(index), _on_base_card_input.bind(index))


func _add_tableau_card(info: Dictionary, pos: Vector2, playable: bool, handler: Callable) -> void:
	if info.is_empty():
		return
	var card := CARD_SCENE.instantiate()
	card.custom_minimum_size = Vector2.ZERO
	card.set_anchors_preset(Control.PRESET_TOP_LEFT)
	card.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	card.grow_vertical = Control.GROW_DIRECTION_BEGIN
	card.mouse_filter = Control.MOUSE_FILTER_STOP
	card.setup(info, CARD_BACK)
	card.set_highlighted(playable)
	card.gui_input.connect(handler)
	tableau.add_child(card)
	card.size = Vector2(card_w, card_h)
	card.position = pos


func _sync_stock_waste() -> void:
	var row_step := card_h * ROW_STEP_RATIO
	var row_y := TOP_MARGIN + 3.0 * row_step + card_h + card_h * STOCK_GAP_RATIO
	var center_x := MARGIN + BOARD_WIDTH_IN_CARDS * card_w / 2.0
	var gap := card_w * COLUMN_GAP_RATIO
	if stock != null:
		stock.position = Vector2(center_x - card_w - gap / 2.0, row_y)
		stock.size = Vector2(card_w, card_h)
		stock.set_state(core.can_draw_stock(), core.stock_count())
	if waste_card != null:
		var top: Dictionary = core.waste_top()
		waste_card.visible = not top.is_empty()
		if not top.is_empty():
			waste_card.setup(top, CARD_BACK)
		waste_card.position = Vector2(center_x + gap / 2.0, row_y)
		waste_card.size = Vector2(card_w, card_h)


func _is_click(event: InputEvent) -> bool:
	if not (event is InputEventMouseButton):
		return false
	var mb := event as InputEventMouseButton
	return mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT and not mb.double_click


func _on_peak_card_input(event: InputEvent, index: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.click_peak(index):
		sound_player.play_place()


func _on_base_card_input(event: InputEvent, index: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.click_base(index):
		sound_player.play_place()


func _on_stock_input(event: InputEvent) -> void:
	if core == null or not _is_click(event):
		return
	if core.click_stock():
		sound_player.play_place()


func _on_new_game() -> void:
	if core == null:
		return
	if game_over_panel != null:
		game_over_panel.visible = false
	_start_game(0)


func _on_undo() -> void:
	if core == null:
		return
	core.undo()


func _on_seed_button() -> void:
	if seed_panel != null:
		seed_panel.visible = true
		seed_input.grab_focus()
		seed_input.select_all()


func _on_deal_seed() -> void:
	# Empty or non-numeric input parses to 0, which deals randomly.
	_start_game(seed_input.text.to_int())


func _on_cancel_seed() -> void:
	if seed_panel != null:
		seed_panel.visible = false


func _on_menu() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _on_game_over(won: bool) -> void:
	if result_label != null:
		result_label.text = "You win!" if won else "No more moves."
	if game_over_panel != null:
		game_over_panel.visible = true


func _start_game(seed: int) -> void:
	if core == null:
		return
	if game_over_panel != null:
		game_over_panel.visible = false
	if seed_panel != null:
		seed_panel.visible = false
	core.new_game(seed)


func _input(event: InputEvent) -> void:
	if Engine.is_editor_hint() or core == null:
		return
	if event.is_action_pressed("ui_cancel") and _back_press_ready():
		# Claim the press before _handle_back(): a scene change there
		# removes this node from the tree, after which
		# get_viewport() returns null.
		last_back_msec = Time.get_ticks_msec()
		get_viewport().set_input_as_handled()
		_handle_back()


## Android delivers one back press as both a ui_cancel key event
## (handled in _input) and a NOTIFICATION_WM_GO_BACK_REQUEST window
## event; the debounce makes the second delivery a no-op instead of
## skipping an extra screen (e.g. closing the seed panel and then
## leaving the game).
func _notification(what: int) -> void:
	if what != NOTIFICATION_WM_GO_BACK_REQUEST or core == null:
		return
	if _back_press_ready():
		last_back_msec = Time.get_ticks_msec()
		_handle_back()


func _back_press_ready() -> bool:
	return Time.get_ticks_msec() - last_back_msec >= BACK_DEBOUNCE_MSEC


## One step back, matching the old Esc behaviour per screen:
## panel open -> close it; else leave to the game-select page.
func _handle_back() -> void:
	if seed_panel != null and seed_panel.visible:
		seed_panel.visible = false
	elif game_over_panel != null and game_over_panel.visible:
		game_over_panel.visible = false
	else:
		get_tree().change_scene_to_file("res://game_select.tscn")
