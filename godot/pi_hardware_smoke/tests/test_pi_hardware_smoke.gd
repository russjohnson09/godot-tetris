extends SceneTree

var failures: int = 0

func _init() -> void:
	run_checks.call_deferred()

func expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - ", message)
	else:
		failures += 1
		push_error("FAIL - " + message)

func run_checks() -> void:
	var packed: PackedScene = load("res://main.tscn")
	expect(packed != null, "main.tscn loads")
	if packed == null:
		quit(1)
		return
	var main = packed.instantiate()
	root.add_child(main)
	await process_frame
	expect(main is Control, "main scene root is a Control")
	expect(main.has_node("StatusLabel"), "status label exists")
	expect(main.get_node("StatusLabel").text.contains("Godot is running"), "status label is populated")
	main.queue_free()
	await process_frame
	if failures == 0:
		print("PASS: pi hardware smoke checks passed")
		quit(0)
	else:
		push_error("FAIL: %d smoke check(s) failed" % failures)
		quit(1)
