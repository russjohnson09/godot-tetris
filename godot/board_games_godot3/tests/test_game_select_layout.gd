extends SceneTree
## Headless check for the game-select page's three-column layout:
## a single-player column (Klondike, Spider, TriPeaks, Golf), a
## multiplayer column (Checkers, Chess), and an account column
## (Settings + the sign-in controls) so auth-state changes only
## reflow the account column. Also verifies the Settings popup's
## uid-display toggle flips the page's show_uid flag (uid hidden
## by default). Exits 0/1 for CI gating.

var failures: int = 0


func _expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - %s" % message)
	else:
		failures += 1
		print("FAIL - %s" % message)


func _check_scene(scene_path: String) -> void:
	var packed: PackedScene = load(scene_path)
	if packed == null:
		_expect(false, "%s loads" % scene_path)
		return
	var page: Node = packed.instance()
	root.add_child(page)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var single := page.get_node_or_null("Center/VBox/Columns/SinglePlayerColumn")
	var multi := page.get_node_or_null("Center/VBox/Columns/MultiplayerColumn")
	var account := page.get_node_or_null("Center/VBox/Columns/AccountColumn")
	_expect(single != null, "%s: single-player column exists" % scene_path)
	_expect(multi != null, "%s: multiplayer column exists" % scene_path)
	_expect(account != null, "%s: account column exists" % scene_path)
	if single == null or multi == null or account == null:
		page.queue_free()
		yield(self, "idle_frame")
		return

	for button_name in ["KlondikeButton", "SpiderButton", "TriPeaksButton", "GolfButton"]:
		_expect(single.get_node_or_null(button_name) != null,
				"%s: %s in single-player column" % [scene_path, button_name])
	for button_name in ["CheckersButton", "ChessButton"]:
		_expect(multi.get_node_or_null(button_name) != null,
				"%s: %s in multiplayer column" % [scene_path, button_name])
	for node_name in ["SettingsButton", "SignInTempBtn", "SignInEmailBtn",
			"LinkAccountBtn", "SignOutBtn", "SignedInLabel"]:
		_expect(account.get_node_or_null(node_name) != null,
				"%s: %s in account column" % [scene_path, node_name])

	# The uid stays hidden unless the Settings dialog's toggle is on.
	_expect(page.show_uid == false, "%s: uid display off by default" % scene_path)

	var settings_popup := page.get_node_or_null("SettingsPopup")
	_expect(settings_popup != null, "%s: SettingsPopup present" % scene_path)
	if settings_popup != null:
		settings_popup.open(page.show_uid)
		_expect(settings_popup.visible, "%s: Settings popup opens" % scene_path)
		var show_uid_check: CheckBox = settings_popup.get_node(
				"Center/Panel/Margin/VBox/ShowUidCheck")
		show_uid_check.button_pressed = true
		yield(self, "idle_frame")
		_expect(page.show_uid == true,
				"%s: uid toggle sets show_uid on the page" % scene_path)
		settings_popup.hide_popup()

	page.queue_free()
	yield(self, "idle_frame")


func _init() -> void:
	yield(_check_scene("res://game_select.tscn"), "completed")
	yield(_check_scene("res://game_select_android.tscn"), "completed")
	if failures == 0:
		quit(0)
	else:
		quit(1)
