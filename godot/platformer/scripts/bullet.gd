class_name Bullet
extends Area2D
## Projectile fired by the player. `setup(direction, level)` picks
## speed, damage, size, and pierce behaviour from the charge
## level (0 = tap shot, 3 = fully charged). Dies on world/enemy
## contact or after its lifetime expires.

const TEX_SHOT: Texture2D = preload("res://assets/shot.png")

const SPEEDS: Array[float] = [300.0, 340.0, 380.0, 430.0]
const DAMAGES: Array[int] = [1, 1, 2, 3]
const SCALES: Array[float] = [1.0, 1.25, 1.5, 2.0]
const LIFETIME: float = 1.6

@onready var sprite: Sprite2D = $Sprite2D

var direction: Vector2 = Vector2.RIGHT
var damage: int = 1
var pierce: bool = false
var speed: float = SPEEDS[0]
var lifetime: float = LIFETIME


func setup(shot_direction: Vector2, charge_level: int) -> void:
	var level: int = clampi(charge_level, 0, SPEEDS.size() - 1)
	direction = shot_direction.normalized()
	damage = DAMAGES[level]
	pierce = level >= 3
	speed = SPEEDS[level]
	lifetime = LIFETIME
	sprite.scale = Vector2.ONE * SCALES[level]
	if direction.x < 0.0:
		sprite.flip_h = true
	elif direction == Vector2.UP:
		sprite.rotation_degrees = -90.0
	elif direction == Vector2.DOWN:
		sprite.rotation_degrees = 90.0


func _ready() -> void:
	body_entered.connect(_on_body_entered)


func _physics_process(delta: float) -> void:
	position += direction * speed * delta
	lifetime -= delta
	if lifetime <= 0.0:
		queue_free()


func _on_body_entered(body: Node) -> void:
	if body.is_in_group("enemies"):
		body.take_hit(damage, direction)
		if not pierce:
			queue_free()
	else:
		# World geometry or anything else: the shot is spent.
		queue_free()
