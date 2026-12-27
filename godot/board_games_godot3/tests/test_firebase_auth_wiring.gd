extends SceneTree
## Temporary smoke check for the FirebaseAuth extraction in
## board_games: instance the game-select page and the checkers
## main scene, verify the FirebaseAuth node exists on both and
## the core/auth funcs the popup calls are present. Exits 0/1.

func _check_scene(scene_path: String) -> bool:
	var packed: PackedScene = load(scene_path)
	if packed == null:
		print("FAIL - could not load %s" % scene_path)
		return false
	var inst: Node = packed.instance()
	root.add_child(inst)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var auth: Node = inst.get_node_or_null("FirebaseAuth")
	if auth == null:
		print("FAIL - %s: FirebaseAuth node missing" % scene_path)
		return false
	if not ClassDB.class_exists("FirebaseAuth"):
		print("FAIL - %s: FirebaseAuth class not registered" % scene_path)
		return false
	for m in ["sign_in", "sign_up", "sign_in_anonymously", "link_account", "sign_out",
			"prepare_for_signalling", "get_id_token", "get_signed_in_email",
			"is_signing_in", "is_busy", "has_session", "is_anonymous", "get_user_id", "get_status"]:
		if not auth.has_method(m):
			print("FAIL - %s: FirebaseAuth missing method %s" % [scene_path, m])
			return false
	if not auth.has_signal("auth_changed"):
		print("FAIL - %s: FirebaseAuth missing auth_changed signal" % scene_path)
		return false

	var core: Node = inst.get_node_or_null("CheckersCore")
	if core == null:
		print("FAIL - %s: CheckersCore node missing" % scene_path)
		return false
	for m in ["start_host", "start_join", "refresh_hosted_games", "get_popup_status"]:
		if not core.has_method(m):
			print("FAIL - %s: CheckersCore missing method %s" % [scene_path, m])
			return false
	for m in ["sign_in", "sign_up", "sign_in_anonymously", "sign_out",
			"start_auth", "get_signed_in_email", "is_signing_in", "prepare_for_signalling"]:
		if core.has_method(m):
			print("FAIL - %s: CheckersCore still exposes %s" % [scene_path, m])
			return false
	return true


func _init() -> void:
	var ok := true
	if not yield(_check_scene("res://game_select.tscn"), "completed"):
		ok = false
	if not yield(_check_scene("res://game_select_android.tscn"), "completed"):
		ok = false
	if not yield(_check_scene("res://main.tscn"), "completed"):
		ok = false
	if ok:
		print("ok - board_games scenes instantiate; FirebaseAuth + CheckersCore APIs wired")
		quit(0)
	else:
		quit(1)
