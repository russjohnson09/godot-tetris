extends SceneTree
## Headless tests for the Klondike widget scenes: card face/back
## texture selection, badges and highlights, stock visibility and
## count badge, the waste fan, stock_waste layout and signal
## forwarding, tableau pile rebuilds/row step/click signals, the
## seven-column tableau state push, and foundation card
## swapping. These cover the GDScript view layer that the
## core-driven tests (test_klondike*.gd) don't touch; no Rust
## extension is needed. Run:
##   godot --headless --audio-driver Dummy --path godot/board_games \
##     -s res://tests/test_klondike_widgets.gd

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
	yield(_test_waste(), "completed")
	yield(_test_stock_waste(), "completed")
	yield(_test_tableau_pile(), "completed")
	yield(_test_tableau(), "completed")
	yield(_test_foundation(), "completed")
	yield(_test_foundations(), "completed")

	if failures == 0:
		print("ok - all klondike widget checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)


func _test_card() -> void:
	var card := _instantiate("res://klondike/card.tscn")
	_check(card != null, "card.tscn loads")
	if card == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var badge: Label = card.get_node("Badge")
	card.setup(_card_info("10_of_Spades.svg"))
	_check(card.info.get("svg") == "10_of_Spades.svg", "setup stores card info")
	_check(card.texture != null, "face-up card loads a texture")
	_check(str(card.texture.resource_path).ends_with("10_of_Spades.svg"), "face-up card uses the face svg")

	card.setup(_card_info("10_of_Spades.svg", false), "Back01.svg")
	_check(str(card.texture.resource_path).ends_with("Back01.svg"), "face-down card uses the back svg")

	card.set_badge("7")
	_check(badge.text == "7" and badge.visible, "set_badge shows the count")
	card.set_badge("")
	_check(not badge.visible, "set_badge hides on empty text")

	card.set_highlighted(true)
	_check(card.modulate == card.highlight_color, "set_highlighted tints the card")
	card.set_highlighted(false)
	_check(card.modulate == Color.white, "set_highlighted(false) restores white")
	card.queue_free()


func _test_stock() -> void:
	var stock := _instantiate("res://klondike/stock.tscn")
	_check(stock != null, "stock.tscn loads")
	if stock == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var card: TextureRect = stock.get_node("Card")
	var badge: Label = card.get_node("Badge")
	stock.set_state(true, 24)
	_check(card.visible, "stock card visible when drawable")
	_check(badge.text == "24" and badge.visible, "stock badge shows count 24")
	stock.set_state(true, 0)
	_check(card.visible, "stock card still visible at count 0 (recyclable)")
	_check(not badge.visible, "stock badge hidden at count 0")
	stock.set_state(false, 0)
	_check(not card.visible, "stock card hidden when not drawable")

	# Settings "Card back" option pushes a new back svg into the
	# stock card.
	stock.set_state(true, 5)
	stock.set_card_back("Back02.svg")
	_check(str(card.texture.resource_path).ends_with("Back02.svg"), "stock card uses the selected back")
	stock.queue_free()


func _test_waste() -> void:
	var waste := _instantiate("res://klondike/waste.tscn")
	_check(waste != null, "waste.tscn loads")
	if waste == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	_check(waste.top_card() == null, "empty waste has no top card")
	waste.set_state([_card_info("5_of_Hearts.svg")])
	yield(self, "idle_frame")
	var top = waste.top_card()
	_check(top != null, "waste top_card returns the top card")
	_check(top.mouse_filter == Control.MOUSE_FILTER_STOP, "top waste card is clickable")
	_check(top.position == Vector2.ZERO, "single waste card sits at the origin")

	# WASTE_FAN is 1: only the newest card is shown even with more
	# cards underneath in the pushed state.
	waste.set_state([
		_card_info("5_of_Hearts.svg"),
		_card_info("9_of_Clubs.svg"),
		_card_info("Ace_of_Diamonds.svg"),
	])
	yield(self, "idle_frame")
	_check(waste.get_child_count() == 1, "only the top waste card is shown")
	_check(str(waste.top_card().info.get("svg", "")) == "Ace_of_Diamonds.svg", "top card is the newest waste card")
	waste.queue_free()


func _test_stock_waste() -> void:
	var row := _instantiate("res://klondike/stock_waste.tscn")
	_check(row != null, "stock_waste.tscn loads")
	if row == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	row.set_card_size(Vector2(100.0, 140.0))
	row.set_column_pitch(130.0)
	var stock: Control = row.get_node("Stock")
	var waste: Control = row.get_node("Waste")
	_check(stock.position == Vector2(16.0, 10.0), "stock sits at the left margin")
	_check(stock.size == Vector2(100.0, 140.0), "stock gets the card size")
	_check(waste.position == Vector2(16.0 + 130.0, 10.0), "waste origin is one column pitch right of stock")
	_check(waste.size == Vector2(100.0, 140.0), "waste gets the card size")

	var stock_events := [0]
	var waste_events := [0]
	row.connect("stock_input", self, "_on_stock_input_flag", [stock_events])
	row.connect("waste_input", self, "_on_waste_input_flag", [waste_events])
	stock._gui_input(_left_click())
	_check(stock_events[0] == 1, "stock click forwards as stock_input")

	row.set_waste_state([_card_info("King_of_Spades.svg")])
	yield(self, "idle_frame")
	var top = row.waste_top_card()
	_check(top != null, "stock_waste exposes the waste top card")
	if top != null:
		top.emit_signal("gui_input", _left_click())
		_check(waste_events[0] == 1, "waste top-card click forwards as waste_input")
	row.queue_free()


func _test_tableau_pile() -> void:
	var pile := _instantiate("res://klondike/tableau_pile.tscn")
	_check(pile != null, "tableau_pile.tscn loads")
	if pile == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var slot: ColorRect = pile.get_node("Slot")
	_check(slot.visible, "pile slot visible while empty")

	pile.set_infos([_card_info("Ace_of_Spades.svg"), _card_info("3_of_Hearts.svg", false)])
	yield(self, "idle_frame")
	_check(pile.get_card_nodes().size() == 2, "set_infos builds one node per card")
	_check(not slot.visible, "pile slot hidden once cards exist")

	pile.set_row_step(20.0)
	var cards: Array = pile.get_card_nodes()
	_check(cards[1].position.y == 20.0, "row step spaces card tops")
	_check(cards[0].position == Vector2.ZERO, "bottom card sits at pile origin")

	# Card clicks forward (event, index); slot clicks forward too,
	# but double-clicks are ignored.
	var card_hits := []
	var slot_hits := []
	pile.connect("card_input", self, "_on_card_hits", [card_hits])
	pile.connect("slot_input", self, "_on_slot_hits", [slot_hits])
	cards[1].emit_signal("gui_input", _left_click())
	_check(card_hits == [1], "card click forwards its index")
	pile.get_node("HitArea").emit_signal("gui_input", _left_click())
	_check(slot_hits.size() == 1, "slot click forwards")
	var dbl := _left_click()
	dbl.doubleclick = true
	pile.get_node("HitArea").emit_signal("gui_input", dbl)
	_check(slot_hits.size() == 1, "slot double-click is ignored")

	# Rebuilding with fewer infos frees the old card nodes.
	pile.set_infos([_card_info("Ace_of_Spades.svg")])
	yield(self, "idle_frame")
	_check(pile.get_card_nodes().size() == 1, "set_infos rebuilds the pile")

	# Settings "Card back" option re-renders face-down cards with
	# the selected back.
	pile.set_infos([_card_info("Ace_of_Spades.svg", false)])
	pile.set_card_back("Back03.svg")
	yield(self, "idle_frame")
	var back_card = pile.get_card_nodes()[0]
	_check(str(back_card.texture.resource_path).ends_with("Back03.svg"), "face-down pile card uses the selected back")
	pile.queue_free()


func _test_tableau() -> void:
	var tableau := _instantiate("res://klondike/tableau.tscn")
	_check(tableau != null, "tableau.tscn loads")
	if tableau == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	tableau.rect_size = Vector2(1280.0, 560.0)
	var piles := []
	for i in 7:
		var infos := []
		for j in i + 1:
			infos.append(_card_info("10_of_Spades.svg", j == i))
		piles.append(infos)
	tableau.set_state(piles)
	yield(self, "idle_frame")

	var counts_ok := true
	for i in 7:
		if tableau.pile_cards(i).size() != i + 1:
			counts_ok = false
	_check(counts_ok, "set_state deals 1..7 cards per pile")

	# The shared row step is identical across piles: card 1 tops
	# line up in every column (pile 0 only has one card, so start
	# the reference at pile 1).
	var aligned := true
	var first_y: float = tableau.pile_cards(1)[1].position.y
	for i in range(1, 7):
		var cards: Array = tableau.pile_cards(i)
		if cards[1].position.y != first_y:
			aligned = false
	_check(aligned, "row step is shared so rows align across piles")

	# Signal re-emission order is (event, pile, index).
	var hits := []
	tableau.connect("card_input", self, "_on_tableau_hits", [hits])
	tableau.get_child(3).get_card_nodes()[1].emit_signal("gui_input", _left_click())
	_check(hits.size() == 1 and hits[0] == [3, 1], "card_input re-emits (pile, index) in order")

	# Clearing state empties every pile and re-shows the slots.
	var empty := []
	for i in 7:
		empty.append([])
	tableau.set_state(empty)
	yield(self, "idle_frame")
	var cleared := true
	for i in 7:
		if tableau.pile_cards(i).size() != 0:
			cleared = false
	_check(cleared, "set_state with empty piles clears the tableau")
	tableau.queue_free()


func _test_foundation() -> void:
	var pile := _instantiate("res://klondike/foundation.tscn")
	_check(pile != null, "foundation.tscn loads")
	if pile == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var card: TextureRect = pile.get_node("Card")
	_check(not card.visible, "empty foundation shows no card")

	pile.show_card(_card_info("King_of_Spades.svg"))
	_check(card.visible, "show_card reveals the top card")
	_check(str(card.texture.resource_path).ends_with("King_of_Spades.svg"), "foundation card shows the top card")
	pile.clear_card()
	_check(not card.visible, "clear_card hides the card")

	var clicks := [0]
	pile.connect("card_input", self, "_on_click_count", [clicks])
	pile._gui_input(_left_click())
	_check(clicks[0] == 1, "left click on the pile emits card_input")
	var right := InputEventMouseButton.new()
	right.button_index = BUTTON_RIGHT
	right.pressed = true
	pile._gui_input(right)
	_check(clicks[0] == 1, "non-left click does not emit card_input")
	pile.queue_free()


func _test_foundations() -> void:
	var row := _instantiate("res://klondike/foundations.tscn")
	_check(row != null, "foundations.tscn loads")
	if row == null:
		return
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	row.rect_size = Vector2(800.0, 200.0)
	row.set_card_size(Vector2(100.0, 140.0))
	_check(row.get_child_count() == 4, "foundations has four piles")
	var ordered := true
	for i in range(1, 4):
		if row.get_pile(i).position.x <= row.get_pile(i - 1).position.x:
			ordered = false
	_check(ordered, "foundation piles lay out left to right")
	_check(row.get_pile(0).size == Vector2(100.0, 140.0), "pile gets the card size")

	var piles := []
	row.connect("pile_input", self, "_on_pile_index", [piles])
	row.get_pile(2).emit_signal("card_input", _left_click())
	_check(piles == [2], "pile press re-emits with the pile index")

	row.show_card(1, _card_info("Ace_of_Hearts.svg"))
	var hearts_card: TextureRect = row.get_pile(1).get_node("Card")
	_check(hearts_card.visible, "show_card delegates to the pile")
	row.clear_card(1)
	_check(not hearts_card.visible, "clear_card delegates to the pile")
	row.queue_free()


func _on_stock_input_flag(_e: InputEvent, stock_events: Array):
	stock_events[0] += 1

func _on_waste_input_flag(_e: InputEvent, waste_events: Array):
	waste_events[0] += 1

func _on_card_hits(e: InputEvent, i: int, card_hits: Array):
	card_hits.append(i)

func _on_slot_hits(_e: InputEvent, slot_hits: Array):
	slot_hits.append(1)

func _on_tableau_hits(_e: InputEvent, p: int, i: int, hits: Array):
	hits.append([p, i])

func _on_click_count(_e: InputEvent, clicks: Array):
	clicks[0] += 1

func _on_pile_index(_e: InputEvent, p: int, piles: Array):
	piles.append(p)
