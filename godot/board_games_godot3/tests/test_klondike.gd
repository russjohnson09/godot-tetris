extends SceneTree
## Headless smoke test for the Klondike front-end: instantiates the
## real klondike/board.tscn, drives the KlondikeCore extension through
## a draw/pick/undo cycle plus a foundation-retreat move, and checks
## the board queries the GDScript
## board relies on. Run:
##   godot --headless --path godot/board_games -s res://tests/test_klondike.gd

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _run() -> void:
	var packed := load("res://klondike/board.tscn") as PackedScene
	_check(packed != null, "klondike/board.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("KlondikeCore")
	_check(core != null, "KlondikeCore node present")
	if core == null:
		quit(1)
		return

	# Fresh deal: 7 tableau piles dealt 1..7 cards, stock has 24.
	var dealt := true
	for pile in 7:
		if core.tableau_len(pile) != pile + 1:
			dealt = false
	_check(dealt, "tableau piles dealt 1..7 cards")
	_check(core.stock_count() == 24, "stock has 24 cards")
	_check(core.waste_len() == 0, "waste empty at deal")
	_check(not core.is_won() and not core.is_lost(), "fresh deal is playable")
	_check(core.get_moves_made() == 0, "move counter starts at 0")

	# Tableau card queries return card dictionaries.
	var top0: Dictionary = core.tableau_card(0, 0)
	_check(top0.get("face_up", false) == true, "tableau top card is face up")
	_check(str(top0.get("svg", "")).ends_with(".svg"), "card dict has svg filename")

	# Draw one card, pick it up, then undo the draw.
	_check(core.click_stock(), "click_stock draws")
	_check(core.waste_len() == 1, "waste has 1 card after draw")
	_check(core.pick_waste(), "pick_waste selects waste top")
	_check(core.has_selection(), "selection active after pick")
	_check(core.get_selection().get("kind") == "waste", "selection kind is waste")
	_check(core.undo(), "undo reverses the draw")
	_check(core.waste_len() == 0, "waste empty again after undo")
	_check(not core.has_selection(), "selection cleared by undo")

	# Selection toggles off when picking the same source twice.
	core.click_stock()
	core.pick_waste()
	core.pick_waste()
	_check(not core.has_selection(), "re-picking waste toggles selection off")

	# Auto-foundations on a fresh deal moves 0 (nothing is an ace yet
	# in most deals; just verify it doesn't error and returns >= 0).
	var moved: int = core.auto_to_foundations()
	_check(moved >= 0, "auto_to_foundations returns a count")

	# New game resets the position.
	core.new_game(1)
	_check(core.stock_count() == 24 and core.waste_len() == 0, "new_game redeals")
	_check(core.get_moves_made() == 0, "new_game resets move counter")

	# Win path: the debug position is one foundation move from
	# winning; moving the King of Spades must end the game.
	var won_flag := [false]
	core.connect("game_over", self, "_on_game_over_flag", [won_flag])
	core.debug_one_move_from_win()
	_check(core.is_won() == false, "debug position not yet won")
	_check(core.foundation_len(0) == 12, "spades foundation at 12 cards")
	_check(core.pick_tableau(0, 0), "pick King of Spades from tableau")
	_check(core.drop_on_foundation(0), "King of Spades to spades foundation")
	_check(core.is_won(), "game is won after final move")
	_check(won_flag[0] == true, "game_over signal fired with won=true")

	# Foundation retreat: a foundation top card may move back to the
	# tableau. In the debug position the hearts foundation is full
	# (King on top) and tableau pile 1 is empty — a King fills an
	# empty column.
	core.debug_one_move_from_win()
	_check(core.pick_foundation(1), "pick King of Hearts off its foundation")
	_check(core.get_selection().get("kind") == "foundation", "selection kind is foundation")
	_check(core.drop_on_tableau(1), "retreat King of Hearts onto empty tableau pile")
	_check(not core.has_selection(), "selection cleared after the drop")
	_check(core.foundation_len(1) == 12, "hearts foundation back to 12 cards")
	_check(core.tableau_len(1) == 1, "retreated King sits on tableau pile 1")
	_check(core.undo(), "undo reverses the retreat")
	_check(core.foundation_len(1) == 13, "undo restores the hearts foundation")
	_check(core.tableau_len(1) == 0, "undo clears the retreated card")
	# The board's board_changed handler refreshes on the next frame
	# (deferred, so it doesn't re-enter the Rust core), which is what
	# repopulates the foundation-slot mapping the press uses.
	yield(self, "idle_frame")

	# Board input path in click mode: a press on the foundation slot
	# showing hearts (slot 1) picks its top card, and a press on the
	# empty tableau pile 1 slot drops it there — foundation retreat
	# end-to-end through the scene's signal wiring.
	main._drag_mode = false
	var press := InputEventMouseButton.new()
	press.button_index = BUTTON_LEFT
	press.pressed = true
	main._on_foundation_input(press, 1)
	_check(
		core.get_selection().get("kind") == "foundation" \
			and int(core.get_selection().get("pile", -1)) == 1,
		"press on foundation slot picks its top card"
	)
	main._on_card_input(press, "slot", 1, -1)
	_check(
		core.foundation_len(1) == 12 and core.tableau_len(1) == 1,
		"press on tableau slot drops the retreated card"
	)
	core.undo()
	yield(self, "idle_frame")

	# A click on the picked foundation's own pile can never drop
	# there, so the press falls through to the pick and toggles the
	# selection off — the same click model the tableau uses.
	main._on_foundation_input(press, 1)
	main._on_foundation_input(press, 1)
	_check(not core.has_selection(), "re-clicking the picked foundation clears the pick")

	# A failed drop with a different selection up also falls through:
	# picking the King of Spades then pressing the hearts foundation
	# (wrong suit, drop fails) picks the hearts foundation top.
	main._on_tableau_card_input(press, 0, 0)
	main._on_foundation_input(press, 1)
	_check(
		core.get_selection().get("kind") == "foundation" \
			and int(core.get_selection().get("pile", -1)) == 1,
		"failed foundation drop falls through to the pick"
	)
	core.clear_selection()

	# Autoplay: steps apply legal moves until the AI stops (won or
	# stuck). The debug position is one move from a win, so a fresh
	# deal's autoplay run should at least make progress without
	# erroring; on the debug position it must finish the game.
	core.debug_one_move_from_win()
	won_flag[0] = false
	var steps := 0
	while core.autoplay_step() and steps < 10:
		steps += 1
	_check(steps >= 1, "autoplay_step applies at least one move")
	_check(core.is_won(), "autoplay wins the debug position")
	_check(not core.autoplay_step(), "autoplay_step returns false when done")

	# Auto check: the top-bar button is offered only in the fully
	# open endgame (stock and waste empty, nothing face-down) and
	# finishes the deal by sweeping every card to the foundations.
	var auto_button: Button = main.get_node("VBox/TopBar/AutoCheckButton")
	_check(auto_button != null, "AutoCheckButton present in the top bar")
	if auto_button == null:
		quit(1)
		return
	core.new_game(7)
	yield(self, "idle_frame")
	_check(not core.can_auto_finish(), "fresh deal cannot auto-finish")
	_check(not auto_button.visible, "auto check hidden on a fresh deal")
	won_flag[0] = false
	core.debug_one_move_from_win()
	yield(self, "idle_frame")
	_check(core.can_auto_finish(), "open endgame can auto-finish")
	_check(auto_button.visible, "auto check offered in the open endgame")
	auto_button.emit_signal("pressed")
	_check(core.is_won(), "auto check sweeps the last card to win")
	_check(won_flag[0] == true, "auto check win fires game_over")
	yield(self, "idle_frame")
	_check(not auto_button.visible, "auto check hides again once won")

	# Debug menu: the top bar's Debug button opens a popup holding the
	# moved Autoplay toggle and "Force end game", which installs the
	# fully revealed endgame the auto check test above needs — one
	# waste card still to place on the tableau.
	var debug_button: Button = main.get_node("VBox/TopBar/DebugButton")
	_check(debug_button != null, "DebugButton present in the top bar")
	var debug_panel: Control = main.get_node("DebugPanel")
	_check(debug_panel != null and not debug_panel.visible, "debug popup starts hidden")
	if debug_button == null or debug_panel == null:
		quit(1)
		return
	_check(
		main.get_node_or_null("VBox/TopBar/AutoplayButton") == null,
		"autoplay no longer sits in the top bar"
	)
	var debug_autoplay: Button = debug_panel.get_node("Center/VBox/AutoplayButton")
	_check(debug_autoplay != null, "autoplay moved into the debug popup")
	var endgame_button: Button = debug_panel.get_node("Center/VBox/ForceEndgameButton")
	_check(endgame_button != null, "Force end game present in the debug popup")
	debug_button.emit_signal("pressed")
	_check(debug_panel.visible, "debug popup opens from the top bar")
	won_flag[0] = false
	endgame_button.emit_signal("pressed")
	yield(self, "idle_frame")
	_check(not debug_panel.visible, "forcing the endgame closes the debug popup")
	_check(not core.is_won() and not core.is_lost(), "debug endgame is playable")
	_check(core.waste_len() == 1, "debug endgame leaves one card on the waste")
	_check(not core.can_auto_finish(), "auto check not yet offered")
	_check(not auto_button.visible, "auto check hidden while the waste card waits")
	# The waste 5H lands only on tableau pile 0's 6S; placing it opens
	# the endgame so the auto check sweep can finish the deal.
	core.pick_waste()
	_check(not core.drop_on_tableau(1), "waste card rejected by the wrong-colour pile")
	_check(core.drop_on_tableau(0), "waste card lands on the tableau")
	yield(self, "idle_frame")
	_check(core.can_auto_finish(), "endgame opens once the waste is empty")
	_check(auto_button.visible, "auto check offered after the forced endgame")
	auto_button.emit_signal("pressed")
	_check(core.is_won(), "auto check sweeps the forced endgame to a win")
	_check(won_flag[0] == true, "forced endgame win fires game_over")

	# Touch UI (phone): _apply_touch_ui grows the top-bar and
	# overlay controls — bigger fonts plus a finger-sized minimum
	# height — and the top bar is an HFlowContainer so the grown
	# controls wrap onto a second row instead of clipping. The
	# headless host isn't a touchscreen, so it is applied
	# explicitly here.
	var top_bar: Control = main.get_node("VBox/TopBar")
	_check(top_bar is HFlowContainer, "top bar is an HFlowContainer so it wraps")
	var new_game_btn: Button = main.get_node("VBox/TopBar/NewGameButton")
	var moves_lbl: Label = main.get_node("VBox/TopBar/MovesLabel")
	var deal_btn: Button = main.get_node("SeedPanel/Center/VBox/Buttons/DealButton")
	var seed_edit: LineEdit = main.get_node("SeedPanel/Center/VBox/SeedInput")
	var card_back_picker: OptionButton = main.get_node("SettingsPanel/Center/VBox/CardBackOption")
	var drag_tgl: CheckButton = main.get_node("SettingsPanel/Center/VBox/DragToggle")
	var desktop_font: DynamicFont = new_game_btn.get_font("font") as DynamicFont
	_check(desktop_font != null and desktop_font.size == 20, "desktop top-bar buttons stay small")
	main._apply_touch_ui()
	var tap_min: float = main.TOUCH_TAP_MIN
	var grown_font: int = int(round(20 * main.TOUCH_FONT_SCALE))
	_check(new_game_btn.rect_min_size.y >= tap_min, "touch UI gives the button a finger-sized height")
	var grown_btn_font: DynamicFont = new_game_btn.get_font("font") as DynamicFont
	_check(grown_btn_font != null and grown_btn_font.size == grown_font, "touch UI grows the button font")
	var grown_lbl_font: DynamicFont = moves_lbl.get_font("font") as DynamicFont
	_check(grown_lbl_font != null and grown_lbl_font.size == grown_font, "touch UI grows the top-bar labels")
	_check(deal_btn.rect_min_size.y >= tap_min, "touch UI grows the seed popup buttons")
	_check(card_back_picker.rect_min_size.y >= tap_min, "touch UI grows the settings option picker")
	_check(drag_tgl.rect_min_size.y >= tap_min, "touch UI grows the settings toggles")
	_check(seed_edit.rect_min_size.y >= tap_min, "touch UI grows the seed input")
	_check(seed_edit.rect_min_size.x == 320.0, "seed input keeps its width")
	var grown_size: int = (new_game_btn.get_font("font") as DynamicFont).size
	main._apply_touch_ui()
	_check((new_game_btn.get_font("font") as DynamicFont).size == grown_size, "re-applying the touch UI is a no-op")

	if failures == 0:
		print("ok - all klondike checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)


func _on_game_over_flag(won: bool, won_flag: Array):
	won_flag[0] = won
