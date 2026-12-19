extends Control
## Klondike board: renders the stock/waste, the four foundation
## piles and the seven tableau piles from `KlondikeCore` board
## queries, and translates mouse clicks into pick/drop calls.
##
## All rules live in the Rust `KlondikeCore` node
## (rust/klondike/klondike_godot); this script only does layout and
## input. Card art comes from the shared set at
## `res://assets/cards/`; face-down cards cycle Back01..Back04.svg.
##
## Click model: click a movable card to pick it up (highlighted),
## then click a destination pile/foundation to drop it. Clicking
## the stock draws; double-clicking the waste top or a tableau top
## tries to send that card to its foundation.

const CARD_ASPECT := 1.4 ## card height / width
const WASTE_FAN := 3 ## waste cards visible at once
const WASTE_FAN_OFFSET := 24.0 ## horizontal px between fanned waste cards
const PILE_GAP := 12.0
const ROW_GAP := 26.0
const MARGIN := 16.0
const SLOT_COLOR := Color(0.03, 0.12, 0.08, 0.55)
const HIGHLIGHT := Color(1.3, 1.22, 0.72)

const SUIT_LETTERS := ["S", "H", "D", "C"]

var core: Node = null

var card_w := 90.0
var card_h := 126.0
var stock_rect := Rect2()
var waste_origin := Vector2()
var foundation_rects: Array[Rect2] = []
var pile_rects: Array[Rect2] = []
var pile_steps: Array[float] = []

var _layer: Control
var _textures := {}
## Every card TextureRect created by the last refresh, for highlight reset.
var _all_cards: Array[TextureRect] = []
## Keyed card-node lists for selection highlighting:
## "waste_top", "foundation_<suit>", "tableau_<pile>" (bottom-to-top).
var _pick_nodes := {}


func _ready() -> void:
	_layer = Control.new()
	_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_layer)
	resized.connect(refresh)


func bind_core(new_core: Node) -> void:
	core = new_core
	core.board_changed.connect(refresh)
	refresh()


func _texture(path: String) -> Texture2D:
	if not _textures.has(path):
		_textures[path] = load(path)
	return _textures[path]


func _card_texture(info: Dictionary, face_down_back: String) -> Texture2D:
	var file_name: String
	if bool(info.get("face_up", true)):
		file_name = str(info.get("svg", "Back01.svg"))
	else:
		file_name = face_down_back
	return _texture("res://assets/cards/" + file_name)


func _card_node(
	info: Dictionary,
	pos: Vector2,
	face_down_back: String,
	kind: String,
	pile: int,
	index: int,
	clickable: bool
) -> TextureRect:
	var tr := TextureRect.new()
	tr.texture = _card_texture(info, face_down_back)
	tr.position = pos
	tr.size = Vector2(card_w, card_h)
	tr.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	tr.stretch_mode = TextureRect.STRETCH_SCALE
	tr.mouse_filter = (
		Control.MOUSE_FILTER_STOP if clickable else Control.MOUSE_FILTER_IGNORE
	)
	if clickable:
		tr.gui_input.connect(_on_card_input.bind(kind, pile, index))
	_layer.add_child(tr)
	_all_cards.append(tr)
	return tr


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
	if core == null or _layer == null:
		return
	_compute_layout()
	for child in _layer.get_children():
		child.queue_free()
	_all_cards.clear()
	_pick_nodes.clear()
	_build_stock()
	_build_waste()
	_build_foundations()
	_build_tableau()
	_apply_highlight()


func _compute_layout() -> void:
	var w := size.x
	var h := size.y
	card_w = minf(96.0, (w - MARGIN * 2.0 - PILE_GAP * 6.0) / 7.0)
	card_w = maxf(card_w, 44.0)
	card_h = card_w * CARD_ASPECT
	var top := 10.0
	stock_rect = Rect2(MARGIN, top, card_w, card_h)
	waste_origin = Vector2(MARGIN + card_w + 14.0, top)
	var fgap := 14.0
	var fx := w - MARGIN - 4.0 * card_w - 3.0 * fgap
	foundation_rects.clear()
	for i in 4:
		foundation_rects.append(Rect2(fx + i * (card_w + fgap), top, card_w, card_h))
	var pile_top := top + card_h + ROW_GAP
	var avail := maxf(40.0, h - pile_top - card_h - 8.0)
	pile_rects.clear()
	pile_steps.clear()
	for i in 7:
		var x := MARGIN + i * (card_w + PILE_GAP)
		pile_rects.append(Rect2(x, pile_top, card_w, card_h))
		var count: int = core.tableau_len(i)
		var step := 34.0
		if count > 1:
			step = minf(34.0, avail / float(count - 1))
		pile_steps.append(maxf(8.0, step))


func _build_stock() -> void:
	if not core.can_draw_stock():
		return
	var info := {"face_up": false, "svg": "Back01.svg"}
	var tr := _card_node(info, stock_rect.position, "Back01.svg", "stock", -1, -1, true)
	_pick_nodes["stock"] = tr
	if core.stock_count() > 0:
		_overlay_label(
			tr,
			str(core.stock_count()),
			0.16,
			HORIZONTAL_ALIGNMENT_RIGHT,
			VERTICAL_ALIGNMENT_BOTTOM
		)


func _build_waste() -> void:
	var n: int = core.waste_len()
	var first := maxi(0, n - WASTE_FAN)
	for j in range(first, n):
		var info: Dictionary = core.waste_card(j)
		if info.is_empty():
			continue
		var pos := waste_origin + Vector2((j - (n - 1)) * WASTE_FAN_OFFSET, 0)
		var tr := _card_node(info, pos, "Back01.svg", "waste", -1, j, j == n - 1)
		if j == n - 1:
			_pick_nodes["waste_top"] = tr


func _build_foundations() -> void:
	for suit in 4:
		var rect: Rect2 = foundation_rects[suit]
		var count: int = core.foundation_len(suit)
		# Empty foundations still need a drop target.
		if count == 0:
			_slot_rect(Rect2(rect.position, Vector2(card_w, card_h)), "foundation_hit", suit)
		if count > 0:
			var info: Dictionary = core.foundation_card(suit, count - 1)
			var tr := _card_node(info, rect.position, "Back01.svg", "foundation", suit, -1, true)
			_pick_nodes["foundation_%d" % suit] = tr
		else:
			_placeholder(rect, SUIT_LETTERS[suit])


func _build_tableau() -> void:
	for pile in 7:
		var rect: Rect2 = pile_rects[pile]
		var count: int = core.tableau_len(pile)
		# Tall invisible hit area: catches drops on the pile's empty
		# lower region (cards only cover the top card_h of it).
		var hit := Rect2(rect.position, Vector2(card_w, size.y - rect.position.y + card_h))
		_slot_rect(hit, "slot", pile)
		var nodes: Array[TextureRect] = []
		for i in count:
			var info: Dictionary = core.tableau_card(pile, i)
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
	for tr in _all_cards:
		tr.modulate = Color.WHITE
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
	if node is TextureRect:
		node.modulate = HIGHLIGHT


func _on_card_input(event: InputEvent, kind: String, pile: int, index: int) -> void:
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
		return
	core.pick_tableau(pile, index)


func _click_foundation(suit: int) -> void:
	if core.has_selection():
		core.drop_on_foundation(suit)
	else:
		core.pick_foundation(suit)


func _click_slot(pile: int) -> void:
	if core.has_selection():
		core.drop_on_tableau(pile)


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
		core.drop_on_foundation(suit)
