class_name Player
extends CharacterBody2D
## Player controller. All movement feel lives here: ground/air
## acceleration, variable jump height, coyote time, jump buffering,
## dash (ground slide-dash / air dash), and the charge shot.
##
## Tuning notes: the view is 480x270 with 16px tiles, so speeds are
## px/s at that scale. JUMP_VELOCITY + GRAVITY_* give ~2.8 tiles of
## jump height; MAX_RUN crosses the screen in ~3.2s.

# -- locomotion ----------------------------------------------------
const MAX_RUN: float = 150.0
const ACCEL_GROUND: float = 1700.0
const ACCEL_AIR: float = 1050.0
const FRICTION: float = 2000.0
const GRAVITY_RISE: float = 980.0
const GRAVITY_FALL: float = 1550.0
const MAX_FALL: float = 430.0
const JUMP_VELOCITY: float = -315.0
const JUMP_CUT: float = 0.45        # vy multiplier on early release
const COYOTE_TIME: float = 0.09
const JUMP_BUFFER: float = 0.12

# -- dash ----------------------------------------------------------
const DASH_SPEED: float = 345.0
const DASH_TIME: float = 0.16
const DASH_COOLDOWN: float = 0.42
const AIR_DASHES: int = 1

# -- shooting ------------------------------------------------------
const FIRE_COOLDOWN: float = 0.24
# Charge level thresholds in seconds of hold time: [unused, lv1, lv2, lv3]
const CHARGE_THRESHOLDS: Array[float] = [0.0, 0.28, 0.68, 1.1]

const TEX_IDLE: Texture2D = preload("res://assets/player/idle.png")
const TEX_JUMP: Texture2D = preload("res://assets/player/jump.png")
const TEX_SHOOT: Texture2D = preload("res://assets/player/shoot.png")
const TEX_RUN: Array[Texture2D] = [
	preload("res://assets/player/run1.png"),
	preload("res://assets/player/run2.png"),
	preload("res://assets/player/run3.png"),
	preload("res://assets/player/run4.png"),
]
const TEX_CHARGE: Array[Texture2D] = [
	preload("res://assets/player/player-shoot1.png"),
	preload("res://assets/player/player-shoot2.png"),
	preload("res://assets/player/player-shoot3.png"),
	preload("res://assets/player/player-shoot4.png"),
]
const BULLET_SCENE: PackedScene = preload("res://scripts/bullet.tscn")

@export var max_hp: int = 5
@export var respawn_position: Vector2 = Vector2.ZERO

@onready var sprite: Sprite2D = $Sprite2D
@onready var stand_shape: CollisionShape2D = $StandShape
@onready var slide_shape: CollisionShape2D = $SlideShape
@onready var camera: Camera2D = $Camera2D
@onready var hurtbox: Area2D = $Hurtbox
@onready var hud = $"../HUD/Draw"

var facing: int = 1
var hp: int = 5
var dead: bool = false

var coyote_timer: float = 0.0
var jump_buffer_timer: float = 0.0
var dash_timer: float = 0.0
var dash_cooldown_timer: float = 0.0
var dash_direction: int = 1
var was_dashing_on_ground: bool = false
var air_dashes_left: int = AIR_DASHES

var charging: bool = false
var charge_time: float = 0.0
var fire_cooldown_timer: float = 0.0
var iframes_timer: float = 0.0

var run_frame_timer: float = 0.0
var run_frame: int = 0

var kill_y: float = 0.0
var bullets_parent: Node = null


func _ready() -> void:
	hp = max_hp
	add_to_group("player")
	hurtbox.body_entered.connect(_on_hurtbox_body_entered)
	# The level sets kill_y once it knows the world height; fall
	# back to a generous default so pits still work pre-level.
	kill_y = respawn_position.y + 400.0


func _physics_process(delta: float) -> void:
	if dead:
		return
	_tick_timers(delta)
	_handle_dash_input()
	_apply_horizontal_movement(delta)
	_apply_gravity_and_jump(delta)
	move_and_slide()
	_update_ground_state()
	_handle_shooting(delta)
	_handle_hazards()
	_update_sprite(delta)
	_update_camera_lookahead(delta)


# ------------------------------------------------------------- timers

func _tick_timers(delta: float) -> void:
	coyote_timer = maxf(coyote_timer - delta, 0.0)
	jump_buffer_timer = maxf(jump_buffer_timer - delta, 0.0)
	dash_cooldown_timer = maxf(dash_cooldown_timer - delta, 0.0)
	fire_cooldown_timer = maxf(fire_cooldown_timer - delta, 0.0)
	iframes_timer = maxf(iframes_timer - delta, 0.0)


# --------------------------------------------------------------- dash

func _handle_dash_input() -> void:
	if not Input.is_action_just_pressed("dash"):
		return
	if dash_cooldown_timer > 0.0 or dash_timer > 0.0:
		return
	if is_on_floor():
		_start_dash(1)
	elif air_dashes_left > 0:
		air_dashes_left -= 1
		_start_dash(0)


## mode 1 = ground slide-dash, mode 0 = air dash.
func _start_dash(mode: int) -> void:
	dash_direction = facing
	dash_timer = DASH_TIME
	dash_cooldown_timer = DASH_COOLDOWN
	was_dashing_on_ground = mode == 1
	if was_dashing_on_ground:
		stand_shape.disabled = true
		slide_shape.disabled = false
		# Small hop keeps the dash from feeling glued to the floor.
		velocity.y = minf(velocity.y, -60.0)
	else:
		# Kill most of the fall so the air dash reads as a float.
		velocity.y *= 0.25


func _end_dash() -> void:
	dash_timer = 0.0
	if was_dashing_on_ground:
		stand_shape.disabled = false
		slide_shape.disabled = true
		was_dashing_on_ground = false


# -------------------------------------------------------- locomotion

func _apply_horizontal_movement(delta: float) -> void:
	var move_dir: float = Input.get_axis("move_left", "move_right")

	if dash_timer > 0.0:
		# Locked-direction burst; steering resumes when it ends.
		velocity.x = dash_direction * DASH_SPEED
		return

	if move_dir != 0.0:
		facing = 1 if move_dir > 0.0 else -1
		var accel: float = ACCEL_GROUND if is_on_floor() else ACCEL_AIR
		velocity.x = move_toward(velocity.x, move_dir * MAX_RUN, accel * delta)
	elif is_on_floor():
		velocity.x = move_toward(velocity.x, 0.0, FRICTION * delta)
	# No ground friction in air: momentum carries until landing.


func _apply_gravity_and_jump(delta: float) -> void:
	# Jump input is buffered so a press just before landing still
	# fires; coyote time forgives jumps just after leaving a ledge.
	if Input.is_action_just_pressed("jump"):
		jump_buffer_timer = JUMP_BUFFER

	var can_jump: bool = is_on_floor() or coyote_timer > 0.0
	if jump_buffer_timer > 0.0 and can_jump:
		velocity.y = JUMP_VELOCITY
		jump_buffer_timer = 0.0
		coyote_timer = 0.0
		_end_dash()

	# Variable jump height: releasing early bleeds off rise speed.
	if Input.is_action_just_released("jump") and velocity.y < 0.0:
		velocity.y *= JUMP_CUT

	if dash_timer > 0.0:
		# Gravity is suspended for the dash's short duration; the
		# ground dash keeps its small hop arc via the floor.
		dash_timer = maxf(dash_timer - delta, 0.0)
		if dash_timer == 0.0:
			_end_dash()
		return

	var gravity: float = GRAVITY_RISE if velocity.y < 0.0 else GRAVITY_FALL
	velocity.y = minf(velocity.y + gravity * delta, MAX_FALL)


func _update_ground_state() -> void:
	if is_on_floor():
		coyote_timer = COYOTE_TIME
		air_dashes_left = AIR_DASHES


# ------------------------------------------------------------- shooting

func _handle_shooting(delta: float) -> void:
	if fire_cooldown_timer > 0.0:
		return
	if not charging and Input.is_action_just_pressed("shoot"):
		charging = true
		charge_time = 0.0
	elif charging:
		charge_time += delta
		if not Input.is_action_pressed("shoot"):
			_fire_shot()


func _charge_level() -> int:
	var level: int = 0
	for i in range(CHARGE_THRESHOLDS.size() - 1, 0, -1):
		if charge_time >= CHARGE_THRESHOLDS[i]:
			level = i
			break
	return level


func _fire_shot() -> void:
	charging = false
	var level: int = _charge_level()
	charge_time = 0.0
	fire_cooldown_timer = FIRE_COOLDOWN

	# Aim: up when holding up, otherwise the facing direction.
	var direction: Vector2
	if Input.is_action_pressed("move_up"):
		direction = Vector2.UP
	else:
		direction = Vector2(facing, 0)

	var bullet = BULLET_SCENE.instantiate()
	if bullets_parent == null:
		# current_scene is unset when the scene is driven by a
		# headless test script; fall back to the player's parent.
		var scene_root: Node = get_tree().current_scene
		if scene_root == null:
			scene_root = get_parent()
		bullets_parent = scene_root.get_node_or_null("Bullets")
	if bullets_parent != null:
		bullets_parent.add_child(bullet)
	else:
		get_parent().add_child(bullet)
	# setup() touches @onready nodes, so it must run after add_child.
	bullet.setup(direction, level)
	bullet.global_position = global_position + direction * 12.0


# ------------------------------------------------------------- hazards

func _handle_hazards() -> void:
	if global_position.y <= kill_y or dead:
		return
	# Pit fall: always costs a heart and resets to the spawn point,
	# even while i-frames would normally absorb a hit.
	hp -= 1
	iframes_timer = 1.0
	if hp <= 0:
		dead = true
		hud.show_game_over()
		return
	global_position = respawn_position
	velocity = Vector2.ZERO


func take_hit(_damage: int, source_position: Vector2) -> void:
	if iframes_timer > 0.0 or dead:
		return
	hp -= _damage
	iframes_timer = 1.0
	if hp <= 0:
		dead = true
		hud.show_game_over()
		return
	# Small knockback away from the source.
	var away: float = signf(global_position.x - source_position.x)
	if away == 0.0:
		away = -facing
	velocity.x = away * 130.0
	velocity.y = -150.0


func _on_hurtbox_body_entered(body: Node) -> void:
	if body.is_in_group("enemies"):
		take_hit(1, body.global_position)


# -------------------------------------------------------------- visuals

func _update_sprite(delta: float) -> void:
	var texture: Texture2D
	if charging:
		var level: int = _charge_level()
		texture = TEX_CHARGE[mini(level, TEX_CHARGE.size() - 1)]
	elif not is_on_floor():
		texture = TEX_JUMP
	elif dash_timer > 0.0 and was_dashing_on_ground:
		texture = TEX_RUN[3]
	elif absf(velocity.x) > 20.0:
		run_frame_timer += delta
		if run_frame_timer > 0.09:
			run_frame_timer = 0.0
			run_frame = (run_frame + 1) % TEX_RUN.size()
		texture = TEX_RUN[run_frame]
	else:
		texture = TEX_IDLE
	sprite.texture = texture
	sprite.flip_h = facing < 0

	# i-frame blink
	if iframes_timer > 0.0:
		sprite.modulate.a = 0.4 if int(iframes_timer * 12.0) % 2 == 0 else 1.0
	else:
		sprite.modulate.a = 1.0


func _update_camera_lookahead(delta: float) -> void:
	# Slight lookahead in the facing direction keeps motion readable.
	camera.offset = camera.offset.move_toward(
		Vector2(facing * 22.0, -12.0), 400.0 * delta
	)
