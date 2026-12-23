class_name MovingPlatform
extends AnimatableBody2D
## Moving platform spawned by `level.gd` from `H`/`V` ASCII markers.
## kind 1 (`H`) travels horizontally, kind 2 (`V`) vertically, each
## oscillating TRAVEL_PX either side of its spawn cell. The body is
## on the world collision layer, so the player, enemies, and bullets
## treat it exactly like terrain; AnimatableBody2D's physics sync
## carries riders without extra code.
##
## TRAVEL_PX must stay in sync with platformer_core's
## PLATFORM_TRAVEL_TILES (= 2): level validation guarantees every
## cell the platform sweeps through is open air.

const TILE_PX: float = 16.0
const KIND_HORIZONTAL: int = 1
const TRAVEL_PX: float = 2.0 * TILE_PX
## Peak speed at the centre of the swing, in px/s.
const SPEED_PX_S: float = 36.0

const COLOR_FACE: Color = Color8(52, 56, 66)
const COLOR_LIGHT: Color = Color8(96, 104, 120)
const COLOR_EDGE: Color = Color8(20, 22, 28)
const COLOR_CAP: Color = Color8(250, 200, 60)

var axis: Vector2 = Vector2.RIGHT
var origin: Vector2 = Vector2.ZERO
var phase: float = 0.0


## Called by level.gd after add_child; `centre` is the marker's
## tile centre in world pixels and the middle of the travel range.
func setup(platform_kind: int, centre: Vector2) -> void:
	axis = Vector2.RIGHT if platform_kind == KIND_HORIZONTAL else Vector2.DOWN
	origin = centre
	position = centre
	queue_redraw()


func _physics_process(delta: float) -> void:
	phase += delta * SPEED_PX_S / TRAVEL_PX
	position = origin + axis * sin(phase) * TRAVEL_PX


func _draw() -> void:
	# Metal slab in the stone-tile palette; the yellow caps sit at
	# the travel-axis ends so the platform reads as "this moves".
	draw_rect(Rect2(-24.0, -6.0, 48.0, 12.0), COLOR_EDGE)
	draw_rect(Rect2(-23.0, -5.0, 46.0, 10.0), COLOR_FACE)
	draw_rect(Rect2(-23.0, -5.0, 46.0, 2.0), COLOR_LIGHT)
	if axis.x != 0.0:
		draw_rect(Rect2(-23.0, -5.0, 5.0, 10.0), COLOR_CAP)
		draw_rect(Rect2(18.0, -5.0, 5.0, 10.0), COLOR_CAP)
	else:
		draw_rect(Rect2(-23.0, -5.0, 46.0, 3.0), COLOR_CAP)
		draw_rect(Rect2(-23.0, 2.0, 46.0, 3.0), COLOR_CAP)
