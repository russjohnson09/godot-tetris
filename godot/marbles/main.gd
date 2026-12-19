extends Node2D
## After Dark Marbles (1992) re-created with Godot's built-in 2D physics:
## each falling marble is a RigidBody2D bouncing off StaticBody2D pins,
## walls and floor; settled marbles freeze onto the same lattice the Rust
## original (rust/marbles) uses. See README.MD for the feature mapping.

## Marbles are spawned by instantiating marble.tscn (a RigidBody2D
## scene with its collision shape/material) rather than by building
## a body in code, so the marble can be tweaked in the scene editor.

# TODO packed scene + registered named classes are probably redundant?
# No it is not redundant
# Use PackedScene.instantiate() when you need the complete scene,
# including its child nodes and resources;
# class_name does not make the scene itself constructible with .new(). Use MyClass.new() to create only an instance of the script’s class and its base type,
# without the scene’s children—then add the node to the tree with 

const MARBLE_SCENE: PackedScene = preload("res://marble.tscn")
#const MARBLE_SCENE: PackedScene = MarbleBody

const CELL := 16.0
# TODO This can probably be computed from the collision shape and is redundant.
const RADIUS := CELL / 2.0
const ROW_HEIGHT := 14.0

const DROP_SPEED := 300.0
const THROW := 450.0
## Pins are much calmer than the Rust original's 0.85: Godot combines
## the two bodies' materials (max), so 0.85 made marbles bounce off
## pins excessively and creep/balance on pin crowns instead of
## falling, and even the interim 0.6/0.65/0.55 values still read as
## too bouncy. These lower values keep a visible ricochet off pins
## (enough to travel sideways) without marbles pinging around the
## pile. The marble scene (marble.tscn) carries its own material with
## bounce 0.3, so marble-on-marble (pile) collisions are capped by
## that low value too.
const PIN_BOUNCE := 0.35
const WALL_BOUNCE := 0.4
const PILE_BOUNCE := 0.25
const STOP_SPEED := 100.0
## A marble only settles after spending a full second below
## STOP_SPEED (see _physics_process), instead of freezing after
## 0.15s of merely slowing down.
const STOP_TIME := 1.0
const NEXT_DELAY := 0.4
## Marbles allowed in flight at once: at least 1 and at most 50,
## matching the cap rust/marbles applies to its '.' key
## (rust/marbles/app/src/main.rs). The Godot port previously capped
## this at 16 in both the CLI parser and the ,/. keys.
@export var MIN_CONCURRENT := 1
@export var MAX_CONCURRENT := 50
@export var GIVE_UP_TIME := 30.0
@export var max_concurrent: int = 1

const KNOCK_THRESHOLD := 120.0

## Collision "donk": a procedurally generated percussive blip (no audio
## asset needed -- see _make_donk), played through a small pool of
## AudioStreamPlayers so overlapping impacts don't cut each other off.
const DONK_PLAYERS := 6
## Minimum marble speed (px/s) for a contact to make a sound; gentler
## touches (slow pile rolls) stay silent.
const DONK_MIN_SPEED := 90.0
## Shortest gap between donks, so a marble rattling around can't
## machine-gun the track.
const DONK_COOLDOWN := 0.045
const DONK_DURATION := 0.09

const COLORS: Array[Color] = [
	Color(0.85, 0.15, 0.15), Color(0.95, 0.45, 0.10),
	Color(0.90, 0.80, 0.15), Color(0.20, 0.70, 0.25),
	Color(0.15, 0.55, 0.90), Color(0.10, 0.20, 0.80),
	Color(0.60, 0.25, 0.85), Color(0.90, 0.30, 0.70),
	Color(0.98, 0.85, 0.20), # 8: smiley
]

const PIN_COUNT_NAMES := ["None", "Few", "Many", "Lots"]
const PIN_SIZE_NAMES := ["XSmall", "Medium", "Big"]
const PIN_RADII := [8.0, 16.0, 24.0]
## Screen area per pin (px^2, index 0 unused: none), matching
## PinCount::density() in rust/marbles so the settings give roughly
## the same pin counts at a given window size (24/28/48 pins at
## 1024x768). The old 9000/4500/2500 values placed ~5-8x too many
## pins, often wedging marbles between pins high above the floor.
const PIN_AREAS := [0.0, 32800.0, 28000.0, 16400.0]
## Per-pin random offset as a fraction of the grid spacing. The old
## fixed ±4px/±3px jitter on 128-181px spacing left an almost perfect
## lattice; 0.25 gives roughly ±32-45px per pin (plus a smaller
## per-row offset), so layouts no longer look like a regular grid.
const PIN_JITTER_FRACTION := 0.25
## Edge-to-edge clearance kept between randomized pins: at least one
## marble width plus a margin, so a marble can always pass between
## pins instead of wedging between two that jittered together.
const PIN_CLEARANCE := CELL + 4.0
## Max distance (px) a stopped marble may snap to a lattice slot.
const SNAP_RADIUS := 24.0

var pin_count: int = 2 # Many
var pin_size: int = 2 # Big
var drop_delay: float = NEXT_DELAY
var paused: bool = false
var pending_fullscreen: bool = false

var spawn_timer: float = NEXT_DELAY
var in_flight: Array = [] # MarbleBody nodes
var settled: Array = [] # MarbleBody nodes frozen on lattice slots
var occupied: Dictionary = {} # "row,n" -> true

var pin_positions: Array[Vector2] = []
var pin_radius: float = 24.0

var donk_stream: AudioStreamWAV
var donk_players: Array[AudioStreamPlayer] = []
var donk_next := 0
var donk_cooldown := 0.0

var hud_counts: Label
var hud_help: Label
@onready var pins_node: Node2D = $PinNode
var bounds_node: StaticBody2D
@onready var marbles_node: Node2D = $MarblesNode


func _ready() -> void:
	hud_counts = $HudCounts as Label
	hud_help = $HudHelp as Label
	hud_counts.position = Vector2(10, 6)
	hud_help.position = Vector2(10, 30)
	hud_counts.add_theme_color_override("font_color", Color(1, 1, 1, 0.85))
	hud_help.add_theme_color_override("font_color", Color(1, 1, 1, 0.55))
	hud_help.add_theme_font_size_override("font_size", 13)

	_build_bounds()
	_rebuild_pins()
	_init_donk_audio()
	_update_hud()

	get_tree().root.size_changed.connect(_on_size_changed)
	if pending_fullscreen:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)



func _viewport_size() -> Vector2:
	return get_viewport_rect().size


func _build_bounds() -> void:
	# TODO this all better handled by just adding a new static body 2d within the main
	# scene. This doesn't have to be in code. This does show the flexibility of using code in this way
	# though.
	if bounds_node != null:
		bounds_node.queue_free()
	var size := _viewport_size()
	bounds_node = StaticBody2D.new()
	bounds_node.name = "Bounds"
	var mat := PhysicsMaterial.new()
	mat.friction = 0.4
	mat.bounce = WALL_BOUNCE
	bounds_node.physics_material_override = mat
	var t := 64.0
	_add_wall(bounds_node, Rect2(-t, -t, t, size.y + 2.0 * t)) # left
	_add_wall(bounds_node, Rect2(size.x, -t, t, size.y + 2.0 * t)) # right
	_add_wall(bounds_node, Rect2(-t, size.y, size.x + 2.0 * t, t)) # floor
	add_child(bounds_node)


func _add_wall(body: StaticBody2D, rect: Rect2) -> void:
	var shape := CollisionShape2D.new()
	var box := RectangleShape2D.new()
	box.size = rect.size
	shape.shape = box
	shape.position = rect.get_center()
	body.add_child(shape)


func _rebuild_pins() -> void:
	for c in pins_node.get_children():
		pins_node.remove_child(c)
		c.free()
	pin_positions.clear()
	pin_radius = PIN_RADII[pin_size]
	if pin_count == 0:
		return
	var size := _viewport_size()
	var spacing := sqrt(PIN_AREAS[pin_count])
	var mat := PhysicsMaterial.new()
	mat.friction = 0.3
	mat.bounce = PIN_BOUNCE
	var jitter := spacing * PIN_JITTER_FRACTION
	var row := 0
	var y := 70.0
	while y < size.y - 40.0:
		var offset := spacing * 0.5 if row % 2 == 1 else 0.0
		# Each row also gets its own small random vertical shift, on top
		# of the per-pin jitter in _random_pin_position.
		var row_y := y + randf_range(-jitter * 0.5, jitter * 0.5)
		var x := spacing * 0.5 + offset
		while x < size.x - 8.0:
			var pos := _random_pin_position(Vector2(x, row_y), jitter, size)
			var pin := StaticBody2D.new()
			pin.physics_material_override = mat
			var cs := CollisionShape2D.new()
			var circle := CircleShape2D.new()
			circle.radius = pin_radius
			cs.shape = circle
			pin.add_child(cs)
			pin.position = pos
			pins_node.add_child(pin)
			pin_positions.append(pos)
			x += spacing
		y += spacing
		row += 1


## A pin position near `base`, jittered by up to ±jitter on each axis
## and clamped inside the window. Retries a few times when the result
## would sit too close to an already-placed pin (see _pin_spacing_ok);
## after the last attempt the last candidate is used as-is.
func _random_pin_position(base: Vector2, jitter: float, size: Vector2) -> Vector2:
	var pos := base
	for attempt in 8:
		pos = Vector2(
			clampf(base.x + randf_range(-jitter, jitter), pin_radius + 2.0, maxf(pin_radius + 3.0, size.x - pin_radius - 2.0)),
			clampf(base.y + randf_range(-jitter, jitter), pin_radius + 2.0, maxf(pin_radius + 3.0, size.y - pin_radius - 2.0))
		)
		if _pin_spacing_ok(pos):
			break
	return pos


## Whether `pos` keeps at least PIN_CLEARANCE of edge-to-edge gap from
## every pin already placed in this rebuild (pin_positions).
func _pin_spacing_ok(pos: Vector2) -> bool:
	var min_dist := pin_radius * 2.0 + PIN_CLEARANCE
	for other in pin_positions:
		if pos.distance_squared_to(other) < min_dist * min_dist:
			return false
	return true


func _on_size_changed() -> void:
	# TODO so the size of the window is impacting the playing area
	# pins get resized but marbles stay in place which doesn't make a lot of sense.
	_build_bounds()
	_rebuild_pins()
	_update_hud()


func _process(delta: float) -> void:
	if not paused:
		spawn_timer -= delta
		if spawn_timer <= 0.0 and in_flight.size() < max_concurrent:
			_spawn_marble()
			spawn_timer = drop_delay
	# Tick shocked timers (display-only state) and the donk cooldown.
	if donk_cooldown > 0.0:
		donk_cooldown = maxf(0.0, donk_cooldown - delta)
	for m in in_flight:
		if m.oh_timer > 0.0:
			m.oh_timer = maxf(0.0, m.oh_timer - delta)
	queue_redraw()
	_update_hud()


func _physics_process(delta: float) -> void:
	if paused:
		return
	var done: Array = [] # [marble, slot] pairs; empty slot = settle in place
	for m in in_flight:
		m.age += delta
		if m.linear_velocity.length() < STOP_SPEED:
			m.slow_time += delta
		else:
			m.slow_time = 0.0
		if m.slow_time >= STOP_TIME:
			# Only settle onto a supported lattice slot near the pile.
			# A marble that stopped on a pin far from the pile keeps
			# flying: gravity rolls it off the pin so it reaches the
			# bottom instead of freezing mid-air.
			var slot := _find_supported_slot(m.position)
			if not slot.is_empty():
				_queue_settle(done, m, slot)
			else:
				m.slow_time = 0.0
		elif m.age >= GIVE_UP_TIME:
			# Safety valve: settle wherever it ended up.
			_queue_settle(done, m, _find_supported_slot(m.position))
	for pair in done:
		_settle(pair[0], pair[1])


## Queue `marble` to settle onto `slot` this tick, reserving the slot
## immediately. Settling itself happens after the scan (see
## _physics_process), so without the reservation several marbles that
## stop on the same tick — increasingly likely with up to
## MAX_CONCURRENT in flight — would all be handed the same slot by
## _find_supported_slot and frozen on top of each other. Reserving
## also makes a just-settling marble count as support for the slot
## above it in the same tick.
func _queue_settle(done: Array, marble, slot: Dictionary) -> void:
	if not slot.is_empty():
		occupied[slot["key"]] = true
	done.append([marble, slot])


func _spawn_marble() -> void:
	var size := _viewport_size()
	# Instantiate the marble scene: its RigidBody2D already carries the
	# collision shape, physics material (friction 0.25, bounce 0.3 —
	# Godot combines materials by max, so pins/walls raise theirs too,
	# and marble-on-marble pile bounces stay close to the nominal
	# PILE_BOUNCE), contact monitoring and the "marble" group.
	var body = MARBLE_SCENE.instantiate() as MarbleBody
	#var body = MarbleBody.new()
	body.setup(randi() % MarbleBody.NUM_TYPES)
	body.position = Vector2(randf_range(RADIUS, maxf(RADIUS + 1.0, size.x - RADIUS)), -RADIUS - 2.0)
	marbles_node.add_child(body)
	body.linear_velocity = Vector2(randf_range(-THROW, THROW), DROP_SPEED)
	body.body_entered.connect(_on_marble_body_entered.bind(body))
	in_flight.append(body)


func _on_marble_body_entered(other: Node2D, marble) -> void:
	if marble == null or not is_instance_valid(marble):
		return
	var other_vel := Vector2.ZERO
	if other is RigidBody2D:
		other_vel = (other as RigidBody2D).linear_velocity
	var rel = (marble.linear_velocity - other_vel).length()
	# Any solid contact hard enough to hear gets a donk -- pins, walls,
	# floor and other marbles alike (static bodies report zero velocity,
	# so rel is just the marble's own speed there).
	if rel > DONK_MIN_SPEED:
		_play_donk(rel)
	if not other.is_in_group("marble"):
		return
	if rel > KNOCK_THRESHOLD:
		if marble.sensitive:
			marble.oh_timer = MarbleBody.OH_DURATION
		if other.has_method("display_type") and other.get("sensitive") == true:
			other.set("oh_timer", MarbleBody.OH_DURATION)


## Build the donk stream and the player pool. Called once from _ready;
## the players are plain (non-positional) AudioStreamPlayers so the
## sound doesn't pan with marble positions.
func _init_donk_audio() -> void:
	donk_stream = _make_donk()
	for i in DONK_PLAYERS:
		var p := AudioStreamPlayer.new()
		p.stream = donk_stream
		add_child(p)
		donk_players.append(p)


## Synthesize a short "donk": a sine whose pitch drops ~240->80 Hz over
## DONK_DURATION with a fast exponential decay, plus a quieter octave
## partial for a bit of body. 16-bit mono PCM at 22050 Hz -- generated
## at runtime so no binary asset has to be committed (*.wav is
## gitignored anyway).
func _make_donk() -> AudioStreamWAV:
	var rate := 22050
	var n := int(rate * DONK_DURATION)
	var data := PackedByteArray()
	data.resize(n * 2)
	var phase := 0.0
	for i in n:
		var t := float(i) / rate
		var freq := lerpf(240.0, 80.0, minf(1.0, t / DONK_DURATION))
		phase += TAU * freq / rate
		var env := exp(-t * 30.0)
		var s := sin(phase) * env + 0.35 * sin(phase * 2.1) * env * env
		var v := int(clampf(s, -1.0, 1.0) * 29000.0)
		data[i * 2] = v & 0xFF
		data[i * 2 + 1] = (v >> 8) & 0xFF
	var stream := AudioStreamWAV.new()
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate = rate
	stream.stereo = false
	stream.data = data
	return stream


## Play the donk for an impact at `speed` px/s, scaled in loudness.
## Round-robins the player pool and respects DONK_COOLDOWN.
func _play_donk(speed: float) -> void:
	if donk_cooldown > 0.0 or donk_players.is_empty():
		return
	donk_cooldown = DONK_COOLDOWN
	var p := donk_players[donk_next]
	donk_next = (donk_next + 1) % donk_players.size()
	p.volume_db = clampf(-24.0 + speed * 0.055, -24.0, -4.0)
	p.play()


func _settle(marble, slot: Dictionary) -> void:
	in_flight.erase(marble)
	if not slot.is_empty():
		occupied[slot["key"]] = true
		marble.position = slot["pos"]
	marble.linear_velocity = Vector2.ZERO
	marble.angular_velocity = 0.0
	marble.freeze = true
	settled.append(marble)


## Nearest free lattice slot to `p` that is supported from below
## (bottom row, or both marbles below present) within SNAP_RADIUS —
## the same rule rust/marbles uses, so the pile always builds up from
## the floor instead of marbles freezing mid-air. Returns {} when no
## supported slot is near `p`.
func _find_supported_slot(p: Vector2) -> Dictionary:
	var size := _viewport_size()
	var bottom_y := size.y - RADIUS
	var k0 := int(round((bottom_y - p.y) / ROW_HEIGHT))
	var best_pos := p
	var best_key := ""
	var best_dist := SNAP_RADIUS * SNAP_RADIUS
	for row in range(maxi(0, k0 - 1), k0 + 2):
		var y := bottom_y - ROW_HEIGHT * float(row)
		if y < RADIUS:
			continue
		var row_offset := RADIUS if row % 2 == 1 else 0.0
		var i0 := int(round((p.x - RADIUS - row_offset) / CELL))
		for n in range(i0 - 1, i0 + 2):
			var x := float(n) * CELL + RADIUS + row_offset
			if x < RADIUS or x > size.x - RADIUS:
				continue
			var key := "%d,%d" % [row, n]
			if occupied.has(key) or not _slot_supported(row, n):
				continue
			var d := Vector2(x, y).distance_squared_to(p)
			if d < best_dist:
				best_dist = d
				best_pos = Vector2(x, y)
				best_key = key
	if best_key == "":
		return {}
	return {"pos": best_pos, "key": best_key}


## Whether lattice slot (row, n) is supported from below: the bottom
## row always is; higher slots need both marbles in the row below
## that they nestle between (mirrors rust/marbles slot_supported).
func _slot_supported(row: int, n: int) -> bool:
	if row <= 0:
		return true
	var below = [n, n + 1] if row % 2 == 1 else [n - 1, n]
	return occupied.has("%d,%d" % [row - 1, below[0]]) and occupied.has("%d,%d" % [row - 1, below[1]])


func _update_hud() -> void:
	if hud_counts == null:
		return
	hud_counts.text = "Pins: %s (size %s)   Falling: %d   Settled: %d   Max flight: %d   Delay: %.2fs%s" % [
		PIN_COUNT_NAMES[pin_count], PIN_SIZE_NAMES[pin_size],
		in_flight.size(), settled.size(), max_concurrent,
		drop_delay, "   PAUSED" if paused else "",
	]
	hud_help.text = "[1/2/3] pins  [4/5/6] pin size  [,/.] max flight  [[/]] drop delay  [Space] pause  [R] reset  [F] fullscreen  [Esc/Q] quit"


func _unhandled_input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var k := event as InputEventKey
	if not k.pressed or k.echo:
		return
	# F toggles fullscreen; checked by physical key position as well as
	# keycode so it works on non-US layouts too (see _is_fullscreen_toggle).
	if _is_fullscreen_toggle(k):
		_toggle_fullscreen()
		return
	match k.keycode:
		KEY_1:
			pin_count = 1
			_rebuild_pins()
			_update_hud()
		KEY_2:
			pin_count = 2
			_rebuild_pins()
			_update_hud()
		KEY_3:
			pin_count = 3
			_rebuild_pins()
			_update_hud()
		KEY_4:
			pin_size = 0
			_rebuild_pins()
			_update_hud()
		KEY_5:
			pin_size = 1
			_rebuild_pins()
			_update_hud()
		KEY_6:
			pin_size = 2
			_rebuild_pins()
			_update_hud()
		KEY_COMMA:
			max_concurrent = clampi(max_concurrent - 1, MIN_CONCURRENT, MAX_CONCURRENT); _update_hud()
		KEY_PERIOD:
			max_concurrent = clampi(max_concurrent + 1, MIN_CONCURRENT, MAX_CONCURRENT); _update_hud()
		KEY_BRACKETLEFT:
			drop_delay = clampf(drop_delay - 0.1, 0.0, 10.0)
			spawn_timer = drop_delay; _update_hud()
		KEY_BRACKETRIGHT:
			drop_delay = clampf(drop_delay + 0.1, 0.0, 10.0)
			spawn_timer = drop_delay; _update_hud()
		KEY_SPACE:
			paused = not paused
			for m in in_flight:
				m.freeze = paused
			_update_hud()
		KEY_R:
			get_tree().reload_current_scene()
		KEY_ESCAPE:
			if DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN:
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
			else:
				get_tree().quit()
		KEY_Q:
			get_tree().quit()


## True when `k` is the F key, by character (keycode) or by physical
## position on the keyboard, so the fullscreen toggle still fires on
## layouts where the printed character differs (e.g. AZERTY).
func _is_fullscreen_toggle(k: InputEventKey) -> bool:
	return k.keycode == KEY_F or k.physical_keycode == KEY_F


## Pressing F enters fullscreen (or leaves it when already fullscreen).
## Window resize rebuilds the pins/walls via the root size_changed signal.
func _toggle_fullscreen() -> void:
	if DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	else:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)


func _draw() -> void:
	# Background
	var size := _viewport_size()
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.05, 0.05, 0.10))
	# Pins
	for p in pin_positions:
		draw_circle(p, pin_radius, Color(0.75, 0.75, 0.80))
		draw_circle(p - Vector2(pin_radius * 0.3, pin_radius * 0.35), pin_radius * 0.28, Color(1, 1, 1, 0.6))
	# Settled pile (under) then falling marbles
	for m in settled:
		_draw_marble(m)
	for m in in_flight:
		_draw_marble(m)
	# Floor line
	draw_line(Vector2(0, size.y - 1), Vector2(size.x, size.y - 1), Color(0.4, 0.4, 0.45), 2.0)


func _draw_marble(m) -> void:
	var pos: Vector2 = m.position
	var t: int = m.display_type()
	var col: Color = COLORS[clampi(t, 0, 8)]
	draw_circle(pos, RADIUS, col)
	# Highlight
	draw_circle(pos + Vector2(-3.0, -3.5), 2.6, Color(1, 1, 1, 0.55))
	if t == 8: # smiley
		draw_circle(pos + Vector2(-3.0, -2.0), 1.5, Color(0.1, 0.1, 0.1))
		draw_circle(pos + Vector2(3.0, -2.0), 1.5, Color(0.1, 0.1, 0.1))
		draw_arc(pos, 4.2, PI * 0.15, PI * 0.85, 12, Color(0.1, 0.1, 0.1), 1.6)
	elif t == 9: # shocked
		draw_circle(pos + Vector2(-3.0, -2.5), 1.9, Color(1, 1, 1))
		draw_circle(pos + Vector2(3.0, -2.5), 1.9, Color(1, 1, 1))
		draw_circle(pos + Vector2(-3.0, -2.5), 0.9, Color(0.1, 0.1, 0.1))
		draw_circle(pos + Vector2(3.0, -2.5), 0.9, Color(0.1, 0.1, 0.1))
		draw_arc(pos + Vector2(0, 2.0), 2.6, 0.0, TAU, 16, Color(0.1, 0.1, 0.1), 1.5)
