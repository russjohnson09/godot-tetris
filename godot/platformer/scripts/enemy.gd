class_name Enemy
extends CharacterBody2D
## Enemy base: four movement kinds selected by `kind` —
##   1 walker       patrols left/right, flips at walls and ledges
##   2 fast walker  same, but quicker and frailer
##   3 flyer        ignores gravity, patrols horizontally around
##                  its spawn point with a gentle vertical bob
##   4 hopper       stands between hops; each hop leaps toward the
##                  player when close, else along patrol_dir
## All kinds damage the player on contact and pop in a 3-frame
## explosion when shot. `kind` selects the sprite
## (enemy1..enemy4.png) and per-kind stat tweaks.

const TEX: Array[Texture2D] = [
	preload("res://assets/enemy/enemy1.png"),
	preload("res://assets/enemy/enemy2.png"),
	preload("res://assets/enemy/enemy3.png"),
	preload("res://assets/enemy/enemy4.png"),
]
const EXPLOSION_SCENE: PackedScene = preload("res://scripts/explosion.tscn")

const GRAVITY: float = 1200.0
const MAX_FALL: float = 400.0

const KIND_FLYER: int = 3
const KIND_HOPPER: int = 4

# Per-kind tuning: kind 1 is the basic crawler, kind 2 is faster
# but frailer, kind 3 flies, kind 4 hops.
const SPEEDS: Array[float] = [0.0, 42.0, 62.0, 55.0, 110.0]
const HPS: Array[int] = [0, 2, 1, 1, 2]

# Flyer: how far from its spawn point it patrols, and how fast the
# vertical bob oscillates.
const FLY_RANGE_PX: float = 48.0
const FLY_BOB_SPEED: float = 4.0
const FLY_BOB_PX_S: float = 30.0

# Hopper: launch velocity and the rest time between hops.
const HOP_VELOCITY: float = -260.0
const HOP_COOLDOWN: float = 0.7
const HOP_SEEK_RANGE_PX: float = 140.0

@onready var sprite: Sprite2D = $Sprite2D

var kind: int = 1
var hp: int = 2
var patrol_dir: int = 1
var dead: bool = false
var hurt_flash_timer: float = 0.0
## Set by the level once the world height is known; below this
## the enemy fell into a pit and is removed.
var kill_y: float = 2000.0

# Flyer/hopper state.
var anchor: Vector2 = Vector2.ZERO
var anchor_set: bool = false
var fly_clock: float = 0.0
var hop_timer: float = 0.5


func setup(enemy_kind: int) -> void:
	kind = clampi(enemy_kind, 1, TEX.size())
	hp = HPS[kind]
	sprite.texture = TEX[kind - 1]
	patrol_dir = 1 if randf() < 0.5 else -1
	sprite.flip_h = patrol_dir < 0


func _physics_process(delta: float) -> void:
	if dead:
		return
	hurt_flash_timer = maxf(hurt_flash_timer - delta, 0.0)
	sprite.modulate = Color(3.0, 3.0, 3.0) if hurt_flash_timer > 0.0 else Color.WHITE

	# setup() runs before the level positions the node, so the
	# spawn point is captured on the first physics frame.
	if not anchor_set:
		anchor = global_position
		anchor_set = true

	match kind:
		KIND_FLYER:
			_fly(delta)
		KIND_HOPPER:
			_hop(delta)
		_:
			_walk(delta)

	if global_position.y > kill_y:
		queue_free()


# ------------------------------------------------------------- walker

func _walk(delta: float) -> void:
	velocity.x = patrol_dir * SPEEDS[kind]
	velocity.y = minf(velocity.y + GRAVITY * delta, MAX_FALL)
	move_and_slide()

	if is_on_wall() or not _has_ground_ahead():
		patrol_dir *= -1
		sprite.flip_h = patrol_dir < 0


## True when the world continues just below the leading edge —
## i.e. the enemy should not walk off this platform.
func _has_ground_ahead() -> bool:
	var space: PhysicsDirectSpaceState2D = get_world_2d().direct_space_state
	var from: Vector2 = global_position + Vector2(patrol_dir * 10.0, -2.0)
	var to: Vector2 = from + Vector2(0.0, 26.0)
	var query: PhysicsRayQueryParameters2D = PhysicsRayQueryParameters2D.create(from, to, 1)
	return not space.intersect_ray(query).is_empty()


# -------------------------------------------------------------- flyer

func _fly(delta: float) -> void:
	fly_clock += delta
	velocity.x = patrol_dir * SPEEDS[kind]
	# Bob around the spawn altitude; the small spring term cancels
	# any vertical drift built up by wall/floor contacts.
	var bob: float = cos(fly_clock * FLY_BOB_SPEED) * FLY_BOB_PX_S
	var drift_correction: float = (anchor.y - global_position.y) * 2.0
	velocity.y = bob + drift_correction
	move_and_slide()

	if is_on_wall() or absf(global_position.x - anchor.x) > FLY_RANGE_PX:
		patrol_dir = -1 if global_position.x > anchor.x else 1
		sprite.flip_h = patrol_dir < 0


# ------------------------------------------------------------- hopper

func _hop(delta: float) -> void:
	velocity.y = minf(velocity.y + GRAVITY * delta, MAX_FALL)

	if is_on_floor():
		hop_timer = maxf(hop_timer - delta, 0.0)
		velocity.x = 0.0
		if is_on_wall():
			patrol_dir *= -1
		if hop_timer <= 0.0:
			_face_player_if_close()
			velocity.y = HOP_VELOCITY
			velocity.x = patrol_dir * SPEEDS[kind]
			hop_timer = HOP_COOLDOWN
			sprite.flip_h = patrol_dir < 0

	move_and_slide()


func _face_player_if_close() -> void:
	var player = get_tree().get_first_node_in_group("player")
	if player == null:
		return
	var dx: float = player.global_position.x - global_position.x
	if absf(dx) <= HOP_SEEK_RANGE_PX and dx != 0.0:
		patrol_dir = int(signf(dx))


# -------------------------------------------------------------- shared

## Called by bullets. `direction` is the bullet's travel vector.
func take_hit(damage: int, _direction: Vector2) -> void:
	if dead:
		return
	hp -= damage
	hurt_flash_timer = 0.08
	if hp <= 0:
		die()


func die() -> void:
	dead = true
	var explosion = EXPLOSION_SCENE.instantiate()
	get_parent().add_child(explosion)
	explosion.global_position = global_position
	queue_free()
