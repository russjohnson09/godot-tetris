extends SceneTree
## Headless gameplay checks: drives the real main scene with
## synthetic input and verifies the player actually moves, jumps,
## dashes, shoots, and that enemies patrol. Run after --import:
##
##   godot --headless --path godot/platformer -s res://tests/test_gameplay.gd
##
## Exits 0 when every check passes, 1 otherwise.

var _failures: int = 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var main = (load("res://main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	for i in range(10):
		await physics_frame

	var player = main.get_node("Player")
	_expect(player != null, "player exists")
	if player == null:
		_finish()
		return

	await _check_run(player)
	await _check_jump(player)
	await _check_dash(player)
	await _check_shoot(player, main)
	await _check_enemy_patrol(main)
	await _check_platform_moves(main)
	await _check_platform_carries_player(player, main)
	await _check_goal(player, main)

	_finish()


func _finish() -> void:
	if _failures == 0:
		print("PASS: all gameplay checks passed")
		quit(0)
	else:
		push_error("FAIL: %d gameplay check(s) failed" % _failures)
		quit(1)


func _expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - ", message)
	else:
		_failures += 1
		push_error("FAIL - " + message)


func _check_run(player: Node) -> void:
	var start_x: float = player.position.x
	Input.action_press("move_right")
	for i in range(60):
		await physics_frame
	Input.action_release("move_right")
	var moved: float = player.position.x - start_x
	_expect(moved > 30.0, "holding move_right travels right (+%.1fpx)" % moved)
	_expect(absf(player.velocity.x) > 50.0 or is_equal_approx(player.velocity.x, 0.0),
		"run reaches a real speed")


func _check_jump(player: Node) -> void:
	# Land first: hold nothing until grounded.
	for i in range(30):
		await physics_frame
	var ground_y: float = player.position.y
	# Hold jump: releasing early triggers the variable-height cut
	# and only produces a hop.
	Input.action_press("jump")
	for i in range(15):
		await physics_frame
	Input.action_release("jump")
	var min_y: float = ground_y
	for i in range(40):
		await physics_frame
		min_y = minf(min_y, player.position.y)
	_expect(min_y < ground_y - 15.0, "jump rises (%.1fpx)" % (ground_y - min_y))


func _check_dash(player: Node) -> void:
	for i in range(30):
		await physics_frame
	var before: Vector2 = player.position
	Input.action_press("dash")
	await physics_frame
	Input.action_release("dash")
	for i in range(12):
		await physics_frame
	var dash_dist: float = absf(player.position.x - before.x)
	_expect(dash_dist > 15.0, "dash covers ground quickly (+%.1fpx)" % dash_dist)


func _check_shoot(player: Node, main: Node) -> void:
	for i in range(30):
		await physics_frame
	var bullets = main.get_node("Bullets")
	var before_count: int = bullets.get_child_count()
	Input.action_press("shoot")
	await physics_frame
	Input.action_release("shoot")
	# The shot fires on release during the next physics tick.
	for i in range(4):
		await physics_frame
	var after_count: int = bullets.get_child_count()
	_expect(after_count > before_count, "shoot spawns a bullet (%d -> %d)" % [before_count, after_count])


func _check_enemy_patrol(main: Node) -> void:
	var entities = main.get_node("Entities")
	if entities.get_child_count() == 0:
		_expect(false, "enemies exist to patrol")
		return
	var enemy = entities.get_child(0)
	var start_x: float = enemy.position.x
	for i in range(60):
		await physics_frame
	_expect(absf(enemy.position.x - start_x) > 1.0,
		"enemy patrols (%.1fpx)" % absf(enemy.position.x - start_x))


func _check_platform_moves(main: Node) -> void:
	var platforms = main.get_node("Platforms")
	if platforms.get_child_count() == 0:
		_expect(false, "moving platforms exist")
		return
	var platform = platforms.get_child(0)
	var start: Vector2 = platform.position
	for i in range(30):
		await physics_frame
	var moved: float = platform.position.distance_to(start)
	_expect(moved > 1.0, "platform travels (%.1fpx)" % moved)


func _check_platform_carries_player(player: Node, main: Node) -> void:
	# Drop the player onto a horizontal platform; riding it should
	# move the player sideways even with no input.
	var platform: Node = null
	for candidate in main.get_node("Platforms").get_children():
		if candidate.axis.x != 0.0:
			platform = candidate
			break
	if platform == null:
		_expect(false, "a horizontal platform exists to ride")
		return
	player.global_position = platform.global_position + Vector2(0.0, -20.0)
	player.velocity = Vector2.ZERO
	for i in range(30):
		await physics_frame
	if not player.is_on_floor():
		_expect(false, "player landed on the platform")
		return
	var start_x: float = player.global_position.x
	for i in range(90):
		await physics_frame
	var carried: float = absf(player.global_position.x - start_x)
	_expect(carried > 4.0, "platform carries the player (%.1fpx)" % carried)


func _check_goal(player: Node, main: Node) -> void:
	# Teleport onto the goal and let the area detect the body.
	var goal: Area2D = main.get_node("Goal")
	player.global_position = goal.global_position
	for i in range(10):
		await physics_frame
	_expect(main.game_cleared, "reaching the goal clears the level")
