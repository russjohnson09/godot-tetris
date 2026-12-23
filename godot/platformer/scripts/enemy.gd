class_name Enemy
extends CharacterBody2D
## Walker enemy: patrols left/right, flips at walls and ledges,
## damages the player on contact, and pops in a 3-frame explosion
## when shot. `kind` selects the sprite (enemy1/enemy2.png) and a
## small stat tweak so the two variants feel different.

const TEX: Array[Texture2D] = [
	preload("res://assets/enemy/enemy1.png"),
	preload("res://assets/enemy/enemy2.png"),
]
const EXPLOSION_SCENE: PackedScene = preload("res://scripts/explosion.tscn")

const GRAVITY: float = 1200.0
const MAX_FALL: float = 400.0

# Per-kind tuning: kind 1 is the basic crawler, kind 2 is faster
# but frailer.
const SPEEDS: Array[float] = [0.0, 42.0, 62.0]
const HPS: Array[int] = [0, 2, 1]

@onready var sprite: Sprite2D = $Sprite2D

var kind: int = 1
var hp: int = 2
var patrol_dir: int = 1
var dead: bool = false
var hurt_flash_timer: float = 0.0
## Set by the level once the world height is known; below this
## the enemy fell into a pit and is removed.
var kill_y: float = 2000.0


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

	velocity.x = patrol_dir * SPEEDS[kind]
	velocity.y = minf(velocity.y + GRAVITY * delta, MAX_FALL)
	move_and_slide()

	if is_on_wall() or not _has_ground_ahead():
		patrol_dir *= -1
		sprite.flip_h = patrol_dir < 0

	if global_position.y > kill_y:
		queue_free()


## True when the world continues just below the leading edge —
## i.e. the enemy should not walk off this platform.
func _has_ground_ahead() -> bool:
	var space: PhysicsDirectSpaceState2D = get_world_2d().direct_space_state
	var from: Vector2 = global_position + Vector2(patrol_dir * 10.0, -2.0)
	var to: Vector2 = from + Vector2(0.0, 26.0)
	var query: PhysicsRayQueryParameters2D = PhysicsRayQueryParameters2D.create(from, to, 1)
	return not space.intersect_ray(query).is_empty()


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
