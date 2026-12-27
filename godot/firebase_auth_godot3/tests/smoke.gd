extends Node

# Asset-free smoke test for the FirebaseAuth GDNative class; runs on
# the headless ("Server") Godot 3.6 binary without imported assets.
# Only exercises offline behaviour — real sign-in needs network and
# credentials, so the checks cover validation, gating and getters.

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _ready():
	yield(get_tree(), "idle_frame")
	var auth = $FirebaseAuth
	_check(auth != null, "FirebaseAuth node present")
	if auth == null:
		get_tree().quit(1)
		return

	_check(auth.get_id_token() == "", "no ID token at startup")
	_check(auth.get_signed_in_email() == "", "no signed-in email at startup")
	_check(auth.get_user_id() == "", "no user id at startup")
	_check(not auth.is_signing_in(), "not signing in at startup")
	_check(not auth.is_busy(), "not busy at startup")
	_check(not auth.has_session(), "no session at startup")
	_check(not auth.is_anonymous(), "not anonymous at startup")

	# Form validation is synchronous: bad input returns false and
	# lands on the status line without spawning a request.
	_check(not auth.sign_in("", "password"), "empty email sign-in rejected")
	_check(auth.get_status() != "", "rejected sign-in sets a status")
	_check(not auth.is_busy(), "rejected sign-in spawns no request")

	_check(not auth.sign_up("a@b.c", "x", "x"), "short sign-up password rejected")
	_check(not auth.sign_up("a@b.c", "password", "different"), "mismatched confirm rejected")

	# Signalling gate: no session -> ok with an empty token.
	var gate = auth.prepare_for_signalling("host a game")
	_check(gate["ok"], "signalling gate passes signed-out")
	_check(gate["token"] == "", "signalling gate token empty signed-out")

	# Linking requires an anonymous session: rejected up front.
	_check(not auth.link_account("a@b.c", "password", "password"), "link rejected without session")

	auth.sign_out()
	_check(auth.get_status() != "", "sign-out sets a status")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
