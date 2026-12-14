class_name MarbleBody
extends RigidBody2D
## One marble in flight: a RigidBody2D driven by Godot's built-in 2D
## physics, plus the simulation state the Rust original tracks per
## marble (type, sensitivity, shocked timer, settle timers).
##
## Visuals are drawn by main.gd from body positions (so faces stay
## upright regardless of body rotation); this node is physics-only
## apart from its collision shape.

## Marble diameter in pixels (16x16 cells in the original).
const CELL := 16.0
## Marble radius (half of CELL).
const RADIUS := CELL / 2.0

## Number of marble types (0-7 colours, 8 is the sensitive smiley).
const NUM_TYPES := 9
## Index of the "sensitive" smiley marble.
const SMILEY := 8
## Display index of the "shocked" face (smiley after a knock).
const SHOCKED := 9
## Seconds a sensitive marble stays shocked after a knock.
const OH_DURATION := 0.4

## Marble type 0-8 (0-7 colours, 8 = smiley).
var marble_type: int = 0
## True for the sensitive (smiley) marble.
var sensitive: bool = false
## Seconds remaining in the shocked state.
var oh_timer: float = 0.0
## Consecutive time spent slow/resting (settle detection).
var slow_time: float = 0.0
## Age of this flight in seconds.
var age: float = 0.0


## Configure the body: type, physics material, and its collision shape.
## Call before adding to the tree (or right after); position/velocity
## are set by the caller.
func setup(p_type: int, material: PhysicsMaterial) -> void:
	marble_type = p_type
	sensitive = p_type == SMILEY
	add_to_group("marble")
	contact_monitor = true
	max_contacts_reported = 8
	can_sleep = false
	# Faces are drawn upright by main.gd; locking rotation also stops
	# tumbling from making the physics unpredictable.
	lock_rotation = true
	physics_material_override = material
	var shape := CollisionShape2D.new()
	var circle := CircleShape2D.new()
	circle.radius = RADIUS
	shape.shape = circle
	add_child(shape)


## Current display type (shocked face while the oh-timer runs).
func display_type() -> int:
	if sensitive and oh_timer > 0.0:
		return SHOCKED
	return marble_type
