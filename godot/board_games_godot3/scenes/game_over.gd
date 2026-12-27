extends Control
## Game-over summary (scenes/game_over.tscn): dim backdrop, a
## styled panel with the result headline and remaining-piece
## score, and Play again / Menu buttons. R/Space play again
## (local games) and M/Esc return to the menu. The Menu button
## always returns to the menu — in a networked game that ends
## the finished game's connection (the peer sees a disconnect)
## rather than quitting the app, which is reserved for leaving
## a networked game still in progress (HUD button / Esc). The
## panel's StyleBoxFlat lives in the scene, so the summary can
## be restyled without code.
##
## Networked games get Rematch / Decline-rematch buttons instead
## of Play again: the rematch handshake runs over the already
## established peer-to-peer connection (the core's
## request_rematch/decline_rematch funcs and rematch_changed
## signal), so both players reset their boards and play again
## with no new session code and no re-hosting. The same R/Space
## keys drive it (offer when none is pending, accept an incoming
## offer).

var core: Node = null

onready var headline_label: Label = $Center/Panel/VBox/HeadlineLabel
onready var score_label: Label = $Center/Panel/VBox/ScoreLabel
onready var error_label: Label = $Center/Panel/VBox/ErrorLabel
onready var play_again_button: Button = $Center/Panel/VBox/PlayAgainButton
onready var rematch_button: Button = $Center/Panel/VBox/RematchButton
onready var decline_rematch_button: Button = $Center/Panel/VBox/DeclineRematchButton
onready var rematch_hint_label: Label = $Center/Panel/VBox/RematchHintLabel
onready var menu_button: Button = $Center/Panel/VBox/MenuButton


func _ready() -> void:
	play_again_button.connect("pressed", self, "_on_play_again_pressed")
	rematch_button.connect("pressed", self, "_on_play_again_pressed")
	decline_rematch_button.connect("pressed", self, "_on_decline_rematch_pressed")
	menu_button.connect("pressed", self, "request_menu")


func bind_core(new_core: Node) -> void:
	core = new_core
	# Deferred: these fire from inside a Rust core call, and refresh()
	# re-enters the core (gdnative 0.11 rejects re-entrant borrows).
	core.connect("state_changed", self, "_on_refresh_deferred")
	core.connect("game_over", self, "_on_refresh_deferred")
	core.connect("rematch_changed", self, "_on_refresh_deferred")
	refresh()


func _on_refresh_deferred(_unused = null) -> void:
	call_deferred("refresh")


func refresh() -> void:
	if core == null:
		return
	var winner := str(core.get_winner())
	headline_label.text = "It's a Draw!" if winner.empty() else "%s Wins!" % winner.capitalize()
	var light_count = _core_int(core.get_piece_count("light"))
	var dark_count = _core_int(core.get_piece_count("dark"))
	score_label.text = "Remaining — Light: %d   Dark: %d" % [light_count, dark_count]
	_refresh_rematch_controls()


## Local games get Play again; networked games get the rematch
## handshake on the same connection instead. Its button/hint
## follow the core's rematch status ("none"/"requested"/
## "incoming"), and Decline only appears while an offer from the
## opponent is waiting for an answer.
func _refresh_rematch_controls() -> void:
	var networked: bool = _core_bool(core.is_network_game())
	play_again_button.visible = not networked
	rematch_button.visible = networked
	rematch_hint_label.visible = networked
	# The Menu button always goes to the menu; say so plainly
	# when it also ends the online connection (see request_menu).
	menu_button.hint_tooltip = "Return to the main menu (ends the online connection)" if networked else "Return to the main menu"
	if not networked:
		decline_rematch_button.visible = false
		return
	var status := str(core.get_rematch_status())
	var available: bool = _core_bool(core.is_rematch_available())
	decline_rematch_button.visible = status == "incoming"
	match status:
		"incoming":
			rematch_button.text = "[R] Accept rematch"
			rematch_button.disabled = not available
			rematch_hint_label.text = "Your opponent wants a rematch on this connection. Accept to play again, or decline."
		"requested":
			rematch_button.text = "Waiting for opponent…"
			rematch_button.disabled = true
			rematch_hint_label.text = "You offered a rematch — waiting for your opponent to accept."
		_:
			rematch_button.text = "[R] Rematch"
			rematch_button.disabled = not available
			rematch_hint_label.text = "Rematch reuses this connection — no new session code." if available else "Your opponent has disconnected, so a rematch is not available."


func _on_play_again_pressed() -> void:
	if _core_bool(core.is_network_game()):
		# Offer a rematch, or accept the opponent's pending one;
		# the core starts the new game on both sides once the
		# handshake completes.
		core.request_rematch()
		refresh()
	else:
		core.start_local_game()


func _on_decline_rematch_pressed() -> void:
	core.decline_rematch()
	refresh()


## Return to the main menu. The game is over, so this is safe
## even for a networked game: the core tears the connection
## down (the peer sees a disconnect and any pending rematch
## offer dies with it) instead of stranding the player on this
## screen or quitting the app — quitting mid-game is the HUD /
## board Esc behaviour, and stays that way. Called by the Menu
## button and by main.gd for the Android back button /
## ui_cancel action.
## Returns true on success; on failure shows an error in the
## panel and returns false.
func request_menu() -> bool:
	if core == null:
		_show_error("Error: cannot return to menu (core missing)")
		return false
	var ok: bool = _core_bool(core.return_to_menu())
	if not ok or str(core.get_app_state()) != "menu":
		_show_error("Error: failed to return to menu")
		return false
	return true


func _show_error(msg: String) -> void:
	push_error(msg)
	error_label.text = msg
	error_label.visible = true


func _unhandled_input(event: InputEvent) -> void:
	if core == null or not visible:
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.scancode:
		KEY_R, KEY_SPACE:
			_on_play_again_pressed()
		KEY_M, KEY_ESCAPE:
			request_menu()

## bool() fails on null in Godot 3; a bound core's GDNative script may
## not be attached when refresh runs during the parent's _ready, so
## treat an unanswered query as false instead of erroring.
func _core_bool(value) -> bool:
	return value != null and bool(value)

## int() fails on null in Godot 3; a bound core's GDNative script may
## not be attached when refresh runs during the parent's _ready, so
## treat an unanswered query as 0 instead of erroring.
func _core_int(value) -> int:
	return 0 if value == null else int(value)
