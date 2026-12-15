extends Control
## HUD overlay example.
##
## Patterns demonstrated:
## - HUD root with mouse_filter = IGNORE so taps pass through to the game,
##   while buttons (mouse_filter = STOP by default) still receive input
## - Corner-anchored clusters: score top-left, buttons top-right,
##   lives/timer bottom-center — they stay in the corners at any aspect
## - Pause overlay that dims the game and centers large touch buttons
## - Esc / P toggles pause on desktop; the ❚❚ button does the same on mobile

@onready var score_label: Label = $HUD/TopLeft/ScoreLabel
@onready var timer_label: Label = $HUD/BottomCenter/TimerLabel
@onready var lives_label: Label = $HUD/BottomCenter/LivesLabel
@onready var pause_button: Button = $HUD/TopRight/PauseButton
@onready var sound_button: Button = $HUD/TopRight/SoundButton
@onready var back_button: Button = $HUD/TopRight/BackButton
@onready var pause_overlay: ColorRect = $PauseOverlay
@onready var resume_button: Button = $PauseOverlay/PauseCenter/PauseVBox/ResumeButton
@onready var restart_button: Button = $PauseOverlay/PauseCenter/PauseVBox/RestartButton
@onready var quit_button: Button = $PauseOverlay/PauseCenter/PauseVBox/QuitButton

var _score: int = 0
var _seconds_left: int = 120
var _lives: int = 3
var _muted: bool = false
var _paused: bool = false
var _timer: Timer


func _ready() -> void:
	pause_button.pressed.connect(_toggle_pause)
	sound_button.pressed.connect(_toggle_sound)
	back_button.pressed.connect(_on_back_pressed)
	resume_button.pressed.connect(_toggle_pause)
	restart_button.pressed.connect(_on_restart_pressed)
	quit_button.pressed.connect(_on_back_pressed)
	_timer = Timer.new()
	_timer.wait_time = 1.0
	_timer.timeout.connect(_on_second_tick)
	add_child(_timer)
	_timer.start()
	_update_hud()


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		if _paused:
			_toggle_pause()
		else:
			_on_back_pressed()
		return
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_P:
			_toggle_pause()
		return
	# Tap/click anywhere on the playfield scores a point (not buttons —
	# those consume the event before it reaches _unhandled_input).
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		_add_score(10)
	elif event is InputEventScreenTouch and event.pressed:
		_add_score(10)


func _on_second_tick() -> void:
	if _paused:
		return
	if _seconds_left > 0:
		_seconds_left -= 1
		_update_hud()


func _add_score(points: int) -> void:
	if _paused:
		return
	_score += points
	_update_hud()


func _update_hud() -> void:
	score_label.text = "SCORE %d" % _score
	timer_label.text = "⏱ %02d:%02d" % [_seconds_left / 60, _seconds_left % 60]
	lives_label.text = "♥".repeat(maxi(_lives, 0)) if _lives > 0 else "—"


func _toggle_pause() -> void:
	_paused = not _paused
	pause_overlay.visible = _paused
	pause_button.text = "▶" if _paused else "❚❚"
	if _paused:
		resume_button.grab_focus()


func _toggle_sound() -> void:
	_muted = not _muted
	sound_button.text = "🔇" if _muted else "🔊"


func _on_restart_pressed() -> void:
	_score = 0
	_seconds_left = 120
	_lives = 3
	_paused = false
	pause_overlay.visible = false
	pause_button.text = "❚❚"
	_update_hud()


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")
