extends Control

const CARD_ASPECT := 1.4
const SafeArea := preload("res://scenes/safe_area.gd")
## Smallest card width that stays tappable on a phone; the layout
## never shrinks below this (cards smaller than a fingertip are
## unplayable, so overflow is the better failure mode).
const MIN_CARD_W := 44.0

## Minimum gap between two handled back presses, in msec (guards
## platforms that deliver one Android back press as both a ui_cancel
## key event and a NOTIFICATION_WM_GO_BACK_REQUEST window event).
const BACK_DEBOUNCE_MSEC := 500

var core: Node = null
var last_back_msec: int = -1000000
## Set once _apply_touch_ui() has grown the menu controls so a
## second call doesn't compound the font scale.
var _touch_ui_scaled := false

@onready var board_area: Control = $VBox/BoardArea
@onready var tableau: Control = $VBox/BoardArea/Tableau
@onready var stock: Node = $VBox/BoardArea/Stock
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
		var own_core: Node = get_node_or_null("SpiderCore")
		if own_core == null:
			push_error("SpiderCore node missing - board.tscn should include it (see rust/spider/spider_godot).")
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
	if tableau != null:
		tableau.card_input.connect(_on_tableau_card_input)
		tableau.slot_input.connect(_on_tableau_slot_input)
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
	_compute_layout()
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
	var piles: Array = []
	for pile in 10:
		var pile_len: int = core.tableau_len(pile)
		var infos: Array = []
		for i in pile_len:
			var info: Dictionary = core.tableau_card(pile, i)
			if not info.is_empty():
				infos.append(info)
		piles.append(infos)
	if tableau != null:
		tableau.set_card_size(Vector2(card_w, card_h))
		tableau.set_state(piles)
		_apply_selection_highlight()
	if stock != null:
		stock.position = Vector2(16.0, 10.0)
		stock.size = Vector2(card_w, card_h)
		stock.set_state(core.can_draw_stock(), core.stock_count())


func _apply_selection_highlight() -> void:
	var sel: Dictionary = core.get_selection()
	if sel.get("kind", "") != "tableau":
		return
	var pile: int = sel.get("pile", -1)
	var start: int = sel.get("start", -1)
	var cards: Array = tableau.pile_cards(pile)
	for i in range(maxi(start, 0), cards.size()):
		cards[i].set_highlighted(true)


## Fit the cards to the board area: ten columns of card + gap plus
## the side margins (tableau.gd owns the exact column metrics).
## Cards never shrink below MIN_CARD_W so they stay tappable on
## phones; on narrow windows the columns overflow instead.
func _compute_layout() -> void:
	var host: Control = board_area if board_area != null else self
	if tableau != null:
		card_w = maxf(tableau.fit_card_width(host.size.x), MIN_CARD_W)
	else:
		card_w = maxf(card_w, MIN_CARD_W)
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


func _is_click(event: InputEvent) -> bool:
	if not (event is InputEventMouseButton):
		return false
	var mb := event as InputEventMouseButton
	return mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT and not mb.double_click


func _on_tableau_card_input(event: InputEvent, pile: int, index: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()
		return
	core.pick_tableau(pile, index)


func _on_tableau_slot_input(event: InputEvent, pile: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.has_selection() and core.drop_on_tableau(pile):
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
