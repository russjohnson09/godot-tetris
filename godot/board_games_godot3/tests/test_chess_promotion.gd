extends SceneTree
## Promotion popup wiring in chess/board_view.tscn: the popup is a
## child of BoardView so it works standalone. There is no way to
## reach a real pending promotion quickly (no FEN/setup func on
## ChessCore), so promotion_pending is emitted directly to exercise
## the show/hide/button wiring; the Esc-to-cancel branch is covered
## by the same _handle_key path as normal play.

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
	var packed := load("res://chess/board_view.tscn") as PackedScene
	var view: Node2D = packed.instance()
	root.add_child(view)
	for i in range(5):
		yield(self, "idle_frame")

	var popup: CanvasLayer = view.get_node_or_null("PromotionPopup")
	_check(popup != null, "PromotionPopup present in board_view")
	if popup == null:
		quit(1)
		return
	var core: Node = view.get_node("ChessCore")
	_check(str(core.get_app_state()) == "playing", "auto-started into playing")
	_check(not popup.visible, "popup hidden initially")

	core.emit_signal("promotion_pending")
	yield(self, "idle_frame")
	_check(popup.visible, "popup shows on promotion_pending")

	var queen: Button = popup.get_node("Center/Panel/VBox/PieceRow/QueenButton")
	queen.emit_signal("pressed")
	yield(self, "idle_frame")
	_check(not popup.visible, "popup hides after piece chosen")

	core.emit_signal("promotion_pending")
	yield(self, "idle_frame")
	_check(popup.visible, "popup shows again")
	var cancel: Button = popup.get_node("Center/Panel/VBox/CancelButton")
	cancel.emit_signal("pressed")
	yield(self, "idle_frame")
	_check(not popup.visible, "popup hides after cancel")

	# Leaving the playing state must hide a shown popup.
	core.emit_signal("promotion_pending")
	yield(self, "idle_frame")
	_check(popup.visible, "popup shown before menu return")
	core.return_to_menu()
	yield(self, "idle_frame")
	_check(not popup.visible, "popup hides on state change")

	if failures == 0:
		print("ok - all promotion checks passed")
		quit(0)
	else:
		quit(1)
