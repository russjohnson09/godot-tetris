extends SceneTree
## Headless tests for the Spider widget scenes: card face/back
## texture selection, badges and highlights, stock visibility and
## count badge, per-pile back patterns, tableau pile rebuilds and
## click signals, and the ten-column tableau state push. Mirrors
## tests/test_klondike_widgets.gd for the shared widget design;
## no Rust extension is needed. Run:
##   godot --headless --audio-driver Dummy --path godot/board_games \
##     -s res://spider/tests/test_spider_widgets.gd

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _instantiate(path: String) -> Node:
	var packed := load(path) as PackedScene
	if packed == null:
		return null
	var node := packed.instance()
	root.add_child(node)
	return node


func _left_click() -> InputEventMouseButton:
	var ev := InputEventMouseButton.new()
	ev.button_index = BUTTON_LEFT
	ev.pressed = true
	return ev


func _card_info(svg: String, face_up: bool = true) -> Dictionary:
	return {"rank": 10, "suit": 0, "face_up": face_up, "svg": svg}


func _run() -> void:
	yield(_test_card(), "completed")
	yield(_test_stock(), "completed")
	yield(_test_tableau_pile(), "completed")
	yield(_test_tableau(), "completed")

	if failures == 0:
		print("ok - all spider widget checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)


func _test_card() -> void:
	var card := _instantiate("res://spider/card.tscn")
	_check(card != null, "spider card.tscn loads")
	if card == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var badge: Label = card.get_node("Badge")
	card.setup(_card_info("10_of_Spades.svg"))
	_check(card.info.get("svg") == "10_of_Spades.svg", "setup stores card info")
	_check(card.texture != null, "face-up card loads a texture")
	_check(str(card.texture.resource_path).ends_with("10_of_Spades.svg"), "face-up card uses the face svg")

	card.setup(_card_info("10_of_Spades.svg", false), "Back03.svg")
	_check(str(card.texture.resource_path).ends_with("Back03.svg"), "face-down card uses the passed back svg")

	card.set_badge("5")
	_check(badge.text == "5" and badge.visible, "set_badge shows the count")
	card.set_badge("")
	_check(not badge.visible, "set_badge hides on empty text")

	card.set_highlighted(true)
	_check(card.modulate == card.highlight_color, "set_highlighted tints the card")
	card.set_highlighted(false)
	_check(card.modulate == Color.white, "set_highlighted(false) restores white")
	card.queue_free()


func _test_stock() -> void:
	var stock := _instantiate("res://spider/stock.tscn")
	_check(stock != null, "spider stock.tscn loads")
	if stock == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var card: TextureRect = stock.get_node("Card")
	var badge: Label = card.get_node("Badge")
	stock.set_state(true, 8)
	_check(card.visible, "stock card visible when drawable")
	_check(badge.text == "8" and badge.visible, "stock badge shows count 8")
	stock.set_state(false, 0)
	_check(not card.visible, "stock card hidden when not drawable")
	stock.queue_free()


func _test_tableau_pile() -> void:
	var pile := _instantiate("res://spider/tableau_pile.tscn")
	_check(pile != null, "spider tableau_pile.tscn loads")
	if pile == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var slot: ColorRect = pile.get_node("Slot")
	_check(slot.visible, "pile slot visible while empty")

	# setup() picks the per-pile back pattern: index 3 -> Back04.
	pile.setup(3)
	pile.set_infos([_card_info("Ace_of_Spades.svg", false)])
	yield(self, "idle_frame")
	_check(pile.get_card_nodes().size() == 1, "set_infos builds one node per card")
	_check(not slot.visible, "pile slot hidden once cards exist")
	var back = pile.get_card_nodes()[0]
	_check(str(back.texture.resource_path).ends_with("Back04.svg"), "pile 3 face-down card uses Back04")

	pile.set_row_step(20.0)
	pile.set_infos([_card_info("Ace_of_Spades.svg"), _card_info("3_of_Hearts.svg", false)])
	yield(self, "idle_frame")
	var cards: Array = pile.get_card_nodes()
	_check(cards.size() == 2, "set_infos rebuilds with the new count")
	_check(cards[1].position.y == 20.0, "row step spaces card tops")
	_check(cards[0].position == Vector2.ZERO, "bottom card sits at pile origin")

	var card_hits := []
	var slot_hits := []
	pile.connect("card_input", self, "_on_card_hits", [card_hits])
	pile.connect("slot_input", self, "_on_slot_hits", [slot_hits])
	cards[1].emit_signal("gui_input", _left_click())
	_check(card_hits == [1], "card click forwards its index")
	pile.get_node("HitArea").emit_signal("gui_input", _left_click())
	_check(slot_hits.size() == 1, "slot click forwards")
	pile.queue_free()


func _test_tableau() -> void:
	var tableau := _instantiate("res://spider/tableau.tscn")
	_check(tableau != null, "spider tableau.tscn loads")
	if tableau == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	tableau.rect_size = Vector2(1280.0, 560.0)
	_check(tableau.get_child_count() == 10, "tableau has ten piles")

	var piles := []
	for i in 10:
		var infos := []
		for j in min(i + 1, 6):
			infos.append(_card_info("10_of_Spades.svg", j == i))
		piles.append(infos)
	tableau.set_state(piles)
	yield(self, "idle_frame")

	var counts_ok := true
	for i in 10:
		if tableau.pile_cards(i).size() != min(i + 1, 6):
			counts_ok = false
	_check(counts_ok, "set_state pushes per-pile card counts")

	# Each pile got its own back pattern from tableau._ready.
	var backs_ok := true
	for i in 10:
		var cards: Array = tableau.pile_cards(i)
		if cards.empty():
			continue
		var expected: String = "Back0%d.svg" % ((i % 4) + 1)
		var face_down := false
		for c in cards:
			if not bool(c.info.get("face_up", true)):
				face_down = true
				break
		if face_down and not str(cards[0].texture.resource_path).ends_with(expected):
			backs_ok = false
	_check(backs_ok, "each pile uses its cycling back pattern")

	var hits := []
	tableau.connect("card_input", self, "_on_tableau_hits", [hits])
	var pile7_cards: Array = tableau.pile_cards(7)
	if pile7_cards.size() > 0:
		pile7_cards[pile7_cards.size() - 1].emit_signal("gui_input", _left_click())
		_check(hits.size() == 1 and hits[0][0] == 7, "card_input re-emits the pile index")
	tableau.queue_free()


func _on_card_hits(e: InputEvent, i: int, card_hits: Array):
	card_hits.append(i)

func _on_slot_hits(_e: InputEvent, slot_hits: Array):
	slot_hits.append(1)

func _on_tableau_hits(_e: InputEvent, p: int, i: int, hits: Array):
	hits.append([p, i])
