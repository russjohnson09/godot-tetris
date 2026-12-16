
# https://docs.godotengine.org/en/stable/tutorials/scripting/gdscript/gdscript_basics.html#registering-named-classes
# I didn't realize you can do this and this is very very useful.
class_name MarbleBody
extends RigidBody2D
## One marble in flight: a RigidBody2D driven by Godot's built-in 2D
## physics, plus the simulation state the Rust original tracks per
## marble (type, sensitivity, shocked timer, settle timers).
##
## The body itself — collision shape, physics material, contact
## monitoring and the "marble" group — is defined in marble.tscn, so
## small edits to a marble's look/collision are scene edits there,
## not code. This script keeps only the per-marble state. Marbles
## must be spawned by instantiating marble.tscn (see main.gd); a
## bare MarbleBody.new() would have no collision shape. (The scene
## also locks rotation, so marbles don't tumble — faces are drawn
## upright by main.gd anyway.)
##
## Visuals are drawn by main.gd from body positions (so faces stay
## upright regardless of body rotation); this node is physics-only
## apart from its collision shape in the scene.

## Marble diameter in pixels (16x16 cells in the original). The
## collision-shape radius in marble.tscn must stay RADIUS.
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


## Configure per-marble state: its type (and sensitivity). Call right
## after instantiating marble.tscn, before adding to the tree;
## position/velocity are set by the caller. Body properties (group,
## contact monitor, material, shape) come from the scene itself.
func setup(p_type: int) -> void:
	marble_type = p_type
	sensitive = p_type == SMILEY


## Current display type (shocked face while the oh-timer runs).
func display_type() -> int:
	if sensitive and oh_timer > 0.0:
		return SHOCKED
	return marble_type
