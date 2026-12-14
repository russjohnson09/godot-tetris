extends Control
## Game-over summary (scenes/game_over.tscn): dim backdrop, a
## styled panel with the result headline and remaining-piece
## score, and Play again / Menu buttons. R/Space play again
## (local games) and M/Esc return to the menu (quit when
## networked), matching the previous Rust input handling. The
## panel's StyleBoxFlat lives in the scene, so the summary can
## be restyled without code.

var core: Node = null

@onready var headline_label: Label = $Center/Panel/VBox/HeadlineLabel
@onready var score_label: Label = $Center/Panel/VBox/ScoreLabel
@onready var play_again_button: Button = $Center/Panel/VBox/PlayAgainButton
@onready var menu_button: Button = $Center/Panel/VBox/MenuButton


func _ready() -> void:
	play_again_button.pressed.connect(_on_play_again_pressed)
	menu_button.pressed.connect(request_menu)


func bind_core(new_core: Node) -> void:
	core = new_core
	core.state_changed.connect(_on_state_changed)
	core.game_over.connect(_on_game_over)
	refresh()


func _on_state_changed(_state: String) -> void:
	refresh()


func _on_game_over(_winner: String) -> void:
	refresh()


func refresh() -> void:
	if core == null:
		return
	var winner := String(core.get_winner())
	headline_label.text = "It's a Draw!" if winner.is_empty() else "%s Wins!" % winner.capitalize()
	var red_count: int = core.get_piece_count("red")
	var black_count: int = core.get_piece_count("black")
	score_label.text = "Remaining — Red: %d   Black: %d" % [red_count, black_count]


func _on_play_again_pressed() -> void:
	if not bool(core.is_network_game()):
		core.start_local_game()


## Return to the menu (local games) or quit (networked games
## strand their peer if left behind, matching Esc/Q in-game).
## Called by the Menu button and by main.gd for the Android
## back button / ui_cancel action.
func request_menu() -> void:
	if core == null:
		return
	if bool(core.is_network_game()):
		core.quit_game()
	else:
		core.return_to_menu()


func _unhandled_input(event: InputEvent) -> void:
	if core == null or not visible:
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.keycode:
		KEY_R, KEY_SPACE:
			_on_play_again_pressed()
		KEY_M, KEY_ESCAPE:
			request_menu()
