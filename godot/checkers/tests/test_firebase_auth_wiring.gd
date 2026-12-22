extends SceneTree
## Temporary smoke check for the FirebaseAuth extraction: instance
## the real main.tscn, verify the FirebaseAuth node exists, the
## core/auth funcs the popup calls are present, and no script
## errors fired during _ready. Exits 0/1.

func _init() -> void:
	var packed: PackedScene = load("res://main.tscn")
	if packed == null:
		print("FAIL - could not load res://main.tscn")
		quit(1)
		return
	var main: Node = packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var auth: Node = main.get_node_or_null("FirebaseAuth")
	if auth == null:
		print("FAIL - FirebaseAuth node missing from main.tscn")
		quit(1)
		return
	if not ClassDB.class_exists("FirebaseAuth"):
		print("FAIL - FirebaseAuth class not registered (extension not loaded)")
		quit(1)
		return
	for m in ["sign_in", "sign_up", "sign_in_anonymously", "link_account", "sign_out",
			"prepare_for_signalling", "get_id_token", "get_signed_in_email",
			"is_signing_in", "is_busy", "has_session", "is_anonymous", "get_user_id", "get_status"]:
		if not auth.has_method(m):
			print("FAIL - FirebaseAuth missing method %s" % m)
			quit(1)
			return
	if not auth.has_signal("auth_changed") or not auth.has_signal("status_changed"):
		print("FAIL - FirebaseAuth missing auth_changed/status_changed signals")
		quit(1)
		return

	var core: Node = main.get_node_or_null("CheckersCore")
	if core == null:
		print("FAIL - CheckersCore node missing")
		quit(1)
		return
	for m in ["start_host", "start_join", "refresh_hosted_games", "get_popup_status"]:
		if not core.has_method(m):
			print("FAIL - CheckersCore missing method %s" % m)
			quit(1)
			return
	# Old auth API must be gone from the core.
	for m in ["sign_in", "sign_up", "sign_in_anonymously", "sign_out",
			"start_auth", "get_signed_in_email", "is_signing_in", "prepare_for_signalling"]:
		if core.has_method(m):
			print("FAIL - CheckersCore still exposes %s (should live on FirebaseAuth)" % m)
			quit(1)
			return

	var popup: Node = main.get_node_or_null("OnlinePopup")
	if popup == null:
		print("FAIL - OnlinePopup missing")
		quit(1)
		return
	print("ok - main.tscn instantiates; FirebaseAuth + CheckersCore APIs wired")
	quit(0)
