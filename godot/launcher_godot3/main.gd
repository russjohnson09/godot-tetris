extends Control

# XMB-style boot launcher (RetroArch / PS3 cross media bar):
# a horizontal row of categories; the focused category drops a
# vertical item list. D-pad / left stick / arrows navigate,
# A / Enter "launches" the mock item, B / Esc quits.

const CategoryTabScene = preload("res://category_tab.tscn")
const ItemColumnScene = preload("res://item_column.tscn")
const MenuItemScene = preload("res://menu_item.tscn")

const TAB_WIDTH = 96.0
const CATEGORY_GAP = 96.0
const CATEGORY_Y = 70.0
const COLUMN_WIDTH = 260.0
const ITEM_HEIGHT = 32.0
const LIST_TOP = 152.0
const LIST_PAD = 4.0
const HELP_HEIGHT = 26.0
const PIN_ROW = 1.0
const ANIM_SECONDS = 0.22
const DIM_ALPHA = 0.4

var categories = [
	{
		"name": "Games", "icon": "game", "color": Color(0.38, 0.64, 1.0),
		"items": [
			{"title": "Tetris", "subtitle": "godot-tetris", "icon": "game"},
			{"title": "Othello", "subtitle": "godot_othello", "icon": "game"},
			{"title": "Checkers", "subtitle": "godot/checkers", "icon": "game"},
			{"title": "Chess", "subtitle": "board_games", "icon": "game"},
			{"title": "TriPeaks", "subtitle": "godot3 demo", "icon": "game"},
			{"title": "Klondike", "subtitle": "board_games", "icon": "game"},
			{"title": "Spider Solitaire", "subtitle": "board_games", "icon": "game"},
			{"title": "Marbles", "subtitle": "rust/marbles", "icon": "game"},
		],
	},
	{
		"name": "RetroArch", "icon": "retro", "color": Color(1.0, 0.42, 0.55),
		"items": [
			{"title": "NES", "subtitle": "nestopia", "icon": "retro"},
			{"title": "SNES", "subtitle": "snes9x", "icon": "retro"},
			{"title": "Game Boy", "subtitle": "gambatte", "icon": "retro"},
			{"title": "Game Boy Advance", "subtitle": "mgba", "icon": "retro"},
			{"title": "Genesis", "subtitle": "genesis plus gx", "icon": "retro"},
			{"title": "PlayStation", "subtitle": "pcsx rearmed", "icon": "retro"},
		],
	},
	{
		"name": "Media", "icon": "media", "color": Color(1.0, 0.76, 0.32),
		"items": [
			{"title": "Music Player", "subtitle": "mock", "icon": "music"},
			{"title": "Photo Viewer", "subtitle": "mock", "icon": "media"},
			{"title": "Video Player", "subtitle": "mock", "icon": "media"},
		],
	},
	{
		"name": "Settings", "icon": "settings", "color": Color(0.66, 0.72, 0.84),
		"items": [
			{"title": "Network", "subtitle": "wlan0", "icon": "settings"},
			{"title": "Display", "subtitle": "480p", "icon": "settings"},
			{"title": "Audio", "subtitle": "hdmi", "icon": "settings"},
			{"title": "Controllers", "subtitle": "gamepad", "icon": "settings"},
			{"title": "System Info", "subtitle": "armv8", "icon": "info"},
		],
	},
	{
		"name": "Power", "icon": "power", "color": Color(0.42, 0.9, 0.6),
		"items": [
			{"title": "Shutdown", "subtitle": "poweroff", "icon": "power"},
			{"title": "Restart", "subtitle": "reboot", "icon": "power"},
			{"title": "Log Out", "subtitle": "exit", "icon": "power"},
		],
	},
]

var category_index = 0
var item_indices = []
var shown_category = 0.0
var shown_item = 0.0
var overlay_open = false
var launched_title = ""

var category_nodes = []
var column_nodes = []

onready var breadcrumb_label = $BreadcrumbLabel
onready var clock_label = $ClockLabel
onready var category_band = $CategoryBand
onready var list_clip = $ListClip
onready var highlight = $ListClip/Highlight
onready var glow = $Glow
onready var overlay = $LaunchOverlay
onready var overlay_title = $LaunchOverlay/Center/Panel/VBox/OverlayTitle
onready var overlay_path = $LaunchOverlay/Center/Panel/VBox/OverlayPath
onready var tween = $Tween
onready var clock_timer = $ClockTimer


func _ready():
	Input.set_mouse_mode(Input.MOUSE_MODE_HIDDEN)
	_build_menu()
	_layout_chrome()
	_update_clock()
	_update_breadcrumb()
	clock_timer.connect("timeout", self, "_update_clock")
	connect("resized", self, "_on_resized")


func _process(_delta):
	_layout_menus()


func _build_menu():
	for category in categories:
		item_indices.append(0)
		var tab = CategoryTabScene.instance()
		category_band.add_child(tab)
		tab.setup(category)
		category_nodes.append(tab)
		var column = ItemColumnScene.instance()
		list_clip.add_child(column)
		var items = column.get_node("Items")
		var rows = category.get("items", [])
		for index in range(rows.size()):
			var row = MenuItemScene.instance()
			items.add_child(row)
			row.setup(rows[index])
			row.rect_position = Vector2(0.0, LIST_PAD + index * ITEM_HEIGHT)
		column_nodes.append(column)
	shown_item = float(item_indices[category_index])


func _layout_chrome():
	var width = rect_size.x
	var height = rect_size.y
	list_clip.rect_position = Vector2(0.0, LIST_TOP)
	list_clip.rect_size = Vector2(width, max(0.0, height - LIST_TOP - HELP_HEIGHT))
	var glow_width = min(width, 560.0)
	glow.rect_position = Vector2((width - glow_width) * 0.5, CATEGORY_Y - 110.0)
	glow.rect_size = Vector2(glow_width, 360.0)


func _column_scroll(index):
	if index == category_index:
		return shown_item
	return float(item_indices[index])


func _layout_menus():
	if category_nodes.empty():
		return
	var center_x = rect_size.x * 0.5
	for index in range(category_nodes.size()):
		var dist = index - shown_category
		var focus = clamp(1.0 - abs(dist), 0.0, 1.0)
		var x = center_x + dist * CATEGORY_GAP
		category_nodes[index].rect_position = Vector2(x - TAB_WIDTH * 0.5, CATEGORY_Y)
		category_nodes[index].modulate = Color(1.0, 1.0, 1.0, lerp(DIM_ALPHA, 1.0, focus))
		var column = column_nodes[index]
		column.rect_position = Vector2(x - COLUMN_WIDTH * 0.5, 0.0)
		column.rect_size = Vector2(COLUMN_WIDTH, list_clip.rect_size.y)
		column.modulate = Color(1.0, 1.0, 1.0, focus * focus)
		var scroll = max(0.0, _column_scroll(index) - PIN_ROW) * ITEM_HEIGHT
		column.get_node("Items").rect_position = Vector2(0.0, -scroll)
	var focused_column = column_nodes[category_index]
	highlight.rect_position = Vector2(
		focused_column.rect_position.x + 2.0,
		LIST_PAD + min(shown_item, PIN_ROW) * ITEM_HEIGHT)
	highlight.rect_size = Vector2(COLUMN_WIDTH - 4.0, ITEM_HEIGHT)


func _on_resized():
	_layout_chrome()


func _input(event):
	if overlay_open:
		if event.is_action_pressed("ui_cancel") or event.is_action_pressed("ui_accept"):
			_dismiss_overlay()
			accept_event()
		return
	if event.is_action_pressed("ui_left"):
		_move_category(-1)
	elif event.is_action_pressed("ui_right"):
		_move_category(1)
	elif event.is_action_pressed("ui_up"):
		_move_item(-1)
	elif event.is_action_pressed("ui_down"):
		_move_item(1)
	elif event.is_action_pressed("ui_accept"):
		_activate_item()
	elif event.is_action_pressed("ui_cancel"):
		get_tree().quit()
	else:
		return
	accept_event()


func _move_category(direction):
	var next = int(clamp(category_index + direction, 0, categories.size() - 1))
	if next == category_index:
		return
	category_index = next
	shown_item = float(item_indices[category_index])
	_tween_to("shown_category", float(category_index))
	_update_breadcrumb()


func _move_item(direction):
	var rows = categories[category_index].get("items", [])
	if rows.empty():
		return
	var next = int(clamp(item_indices[category_index] + direction, 0, rows.size() - 1))
	if next == item_indices[category_index]:
		return
	item_indices[category_index] = next
	_tween_to("shown_item", float(next))
	_update_breadcrumb()


func _tween_to(property, target):
	tween.remove(self, property)
	tween.interpolate_property(
		self, property, get(property), target,
		ANIM_SECONDS, Tween.TRANS_CUBIC, Tween.EASE_OUT)
	tween.start()


func _focused_item():
	var rows = categories[category_index].get("items", [])
	if rows.empty():
		return {}
	return rows[item_indices[category_index]]


func _activate_item():
	var item = _focused_item()
	if item.empty():
		return
	launched_title = str(item.get("title", ""))
	overlay_title.text = launched_title
	overlay_path.text = "%s  ·  %s" % [
		categories[category_index].get("name", ""),
		item.get("subtitle", "mock item")]
	overlay.modulate = Color(1.0, 1.0, 1.0, 0.0)
	overlay.visible = true
	overlay_open = true
	tween.interpolate_property(
		overlay, "modulate", Color(1.0, 1.0, 1.0, 0.0), Color(1.0, 1.0, 1.0, 1.0),
		0.15, Tween.TRANS_LINEAR, Tween.EASE_OUT)
	tween.start()


func _dismiss_overlay():
	overlay_open = false
	overlay.visible = false


func _update_breadcrumb():
	var item = _focused_item()
	var item_title = str(item.get("title", ""))
	breadcrumb_label.text = "%s  /  %s" % [
		categories[category_index].get("name", ""), item_title]


func _update_clock():
	var now = OS.get_datetime()
	var weekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
	var months = [
		"Jan", "Feb", "Mar", "Apr", "May", "Jun",
		"Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
	var weekday = weekdays[int(clamp(now.get("weekday", 0), 0, 6))]
	var month = months[int(clamp(now.get("month", 1), 1, 12)) - 1]
	clock_label.text = "%s %d %s   %02d:%02d" % [
		weekday, now.get("day", 1), month,
		now.get("hour", 0), now.get("minute", 0)]
