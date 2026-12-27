//! `FirebaseAuth` Godot 3 GDNative node: Firebase email/password
//! sign-in and sign-up, anonymous sign-in, and a persisted session
//! that survives app restarts — ported from
//! `rust/firebase/auth_godot` (the Godot 4 GDExtension) so the
//! board-games project can run on GLES2.
//!
//! What the node owns:
//!
//! - sign-in/sign-up/anonymous calls on a background thread
//!   (`chat_firebase`'s blocking REST client; the Firebase
//!   project/config comes from `FirebaseConfig::from_env`, the
//!   same built-in defaults and `FIREBASE_*` overrides every
//!   other frontend uses);
//! - the long-lived Firebase *refresh token*, persisted in the OS
//!   secure store (`secure_password_store_core` — Windows
//!   Credential Manager / Android Keystore-encrypted
//!   SharedPreferences / Linux Secret Service with keyutils
//!   fallback) under one service name
//!   shared by every game using this node, so signing in
//!   once signs in everywhere. Only the refresh token and the
//!   (non-secret) email are ever written to disk — never the
//!   password, never the ~1h ID token;
//! - background ID-token renewal: on `_ready` a saved refresh
//!   token is exchanged for a fresh ID token, and afterwards the
//!   token is refreshed once it is within `TOKEN_REFRESH_MARGIN`
//!   of expiry (throttled by `REFRESH_RETRY_THROTTLE` on
//!   failures), so a host/join/signalling call started after a
//!   long idle spell does not hit an expired token.
//!
//! What it deliberately does *not* own: what the ID token is
//! *for*. Firestore signalling, hosted-game lists and WebRTC
//! handshakes stay in each game's own node/network crate —
//! those call [`FirebaseAuth::prepare_for_signalling`] (or just
//! read [`FirebaseAuth::get_id_token`]) and pass the token along.
//! See `docs/CHECKERS_FIREBASE_STAY_LOGGED_IN.MD` for the
//! security rationale behind the secure-store choices.

use std::time::{Duration, Instant};

use gdnative::prelude::*;

// Option A: on Android, lazily initialize `ndk-context` from inside
// the extension so the secure store's SharedPreferences backend
// works in a stock Godot export (which never initializes it).
// See src/android_context_init.rs.
#[cfg(target_os = "android")]
mod android_context_init;

/// Minimum sign-up password length Firebase requires (mirrors the
/// ggez popup's `MIN_SIGNUP_PASSWORD_CHARS`).
const MIN_SIGNUP_PASSWORD_CHARS: usize = 6;

/// OS-secure-store location of the saved Firebase session: the
/// service name both entries live under, and the entry names for
/// the long-lived refresh token and (non-secret context) the
/// signed-in email, so popovers/menus can show whose saved
/// session is being restored. The service name is deliberately
/// *not* per-game: one Firebase sign-in is shared by every Godot
/// project that instances this node, so a player signs in once.
/// Only these two values are ever written to disk — never the
/// password, never the ~1h ID token (on startup the refresh token
/// is exchanged for a fresh ID token first). Storage goes through
/// `secure_password_store_core` (Windows Credential Manager /
/// Android Keystore-encrypted SharedPreferences / Linux Secret
/// Service or keyutils), so a stolen app-private file does not by itself
/// yield the token.
const SESSION_SERVICE: &str = "godot_firebase";
const REFRESH_TOKEN_ENTRY: &str = "firebase_refresh_token";
const SESSION_EMAIL_ENTRY: &str = "firebase_email";
/// Refresh the ID token in the background once it is within this
/// many seconds of expiring (mirrors `chat_firebase_gui`'s
/// 15-minutes-remaining rule), so a Firestore/signalling call
/// started after a long idle spell does not hit an expired token.
const TOKEN_REFRESH_MARGIN: Duration = Duration::from_secs(15 * 60);
/// Minimum gap between two background refresh attempts, so a
/// transient network failure retries with a pause instead of
/// hammering the Secure Token endpoint every frame.
const REFRESH_RETRY_THROTTLE: Duration = Duration::from_secs(30);
/// One completed sign-in/refresh, handed from the worker thread
/// to `poll_*`: ID token, refresh token (when the response
/// carried one — it may rotate, and the caller stores the new
/// one), the Firebase user id (`localId`), the email to display
/// (absent for anonymous sessions), and the ID token's lifetime.
struct SessionOutcome {
    id_token: String,
    refresh_token: Option<String>,
    local_id: String,
    email: String,
    expires_in_secs: u64,
}

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct FirebaseAuth {
    id_token: Option<String>,
    /// Long-lived Firebase refresh token from the last successful
    /// sign-in/refresh; persisted in the OS secure store so the
    /// sign-in survives an app restart (see `SESSION_SERVICE`).
    /// Never logged or printed.
    refresh_token: Option<String>,
    /// When the current ID token expires (mint time + its
    /// `expiresIn`); `None` until the first sign-in/refresh.
    /// Across restarts this is meaningless — startup always
    /// refreshes first — so it is kept in memory only.
    token_expires_at: Option<Instant>,
    signed_in_email: Option<String>,
    /// Firebase Auth user id (`localId`) of the current session —
    /// present for anonymous sessions too, which carry no email.
    user_id: Option<String>,
    signing_in: bool,
    status: Option<String>,
    pending_auth_signup: bool,
    /// Whether the in-flight `auth_rx` request is an anonymous
    /// account link (for its status wording).
    pending_auth_link: bool,
    auth_rx: Option<std::sync::mpsc::Receiver<Result<SessionOutcome, String>>>,
    /// In-flight background refresh (startup restore or the
    /// 15-minutes-to-expiry renewal), sharing `signing_in` for UI
    /// disabling but polled separately from `auth_rx`.
    refresh_rx: Option<std::sync::mpsc::Receiver<Result<SessionOutcome, String>>>,
    /// Whether the in-flight `refresh_rx` request is the
    /// startup restore (for its status wording).
    pending_refresh_restore: bool,
    /// When the last background refresh attempt started, for the
    /// `REFRESH_RETRY_THROTTLE` retry pause.
    last_refresh_attempt: Option<Instant>,
}

impl FirebaseAuth {
    fn emit_auth_changed(&mut self, owner: &Node) {
        owner.emit_signal(
            "auth_changed",
            &[
                Variant::new(self.signed_in_email.clone().unwrap_or_default()),
                Variant::new(self.signing_in),
            ],
        );
    }

    fn set_status(&mut self, owner: &Node, status: Option<String>) {
        self.status = status;
        let text = self.status.clone().unwrap_or_default();
        owner.emit_signal("status_changed", &[Variant::new(text)]);
    }

    /// Write the current refresh token (+ email) to the OS
    /// secure store, replacing any previously saved session.
    /// Errors never contain token material (the store crate's
    /// contract); a failure here only means "don't survive a
    /// restart on this device", never a failed sign-in.
    fn persist_saved_session(&self) -> Result<(), String> {
        let token = match &self.refresh_token {
            Some(token) => token,
            None => return Ok(()),
        };
        secure_password_store_core::store_password(SESSION_SERVICE, REFRESH_TOKEN_ENTRY, token)?;
        if let Some(email) = &self.signed_in_email {
            if !email.trim().is_empty() {
                secure_password_store_core::store_password(
                    SESSION_SERVICE,
                    SESSION_EMAIL_ENTRY,
                    email,
                )?;
            }
        }
        Ok(())
    }

    /// Delete the saved session (sign-out, or a terminally
    /// invalid refresh token). Deleting when nothing is stored
    /// is not an error.
    fn delete_saved_session() {
        let _ = secure_password_store_core::delete_password(SESSION_SERVICE, REFRESH_TOKEN_ENTRY);
        let _ = secure_password_store_core::delete_password(SESSION_SERVICE, SESSION_EMAIL_ENTRY);
    }

    /// Load a previously saved `(refresh_token, email)` pair, if
    /// the secure store has one. Any store error (unsupported
    /// platform, missing Android context, locked keyring) reads
    /// as "nothing saved" — the user just signs in fresh.
    fn load_saved_session() -> Option<(String, Option<String>)> {
        let token = secure_password_store_core::load_password(SESSION_SERVICE, REFRESH_TOKEN_ENTRY)
            .ok()
            .flatten()
            .filter(|t| !t.trim().is_empty())?;
        let email = secure_password_store_core::load_password(SESSION_SERVICE, SESSION_EMAIL_ENTRY)
            .ok()
            .flatten()
            .filter(|e| !e.trim().is_empty());
        Some((token, email))
    }

    /// Adopt one freshly minted session (sign-in, sign-up,
    /// startup restore, background renewal): ID token, the
    /// (possibly rotated) refresh token, display email and new
    /// expiry replace the old ones, and the refresh token is
    /// persisted for the next launch. Returns the persistence
    /// result so callers can word their status line honestly;
    /// the in-memory session is adopted either way.
    fn adopt_session(
        &mut self,
        id_token: String,
        refresh_token: Option<String>,
        local_id: String,
        email: String,
        expires_in_secs: u64,
    ) -> Result<(), String> {
        self.id_token = Some(id_token);
        if let Some(token) = refresh_token.filter(|t| !t.trim().is_empty()) {
            self.refresh_token = Some(token);
        }
        if !local_id.trim().is_empty() {
            self.user_id = Some(local_id);
        }
        if !email.trim().is_empty() {
            self.signed_in_email = Some(email);
        }
        self.token_expires_at = Some(Instant::now() + Duration::from_secs(expires_in_secs.max(1)));
        self.signing_in = false;
        self.persist_saved_session()
    }

    /// One-line "who is this" for logs/status: the email when the
    /// account has one, always the Firebase uid (`localId`) when
    /// known — `user@example.com (uid abc123)`, `uid abc123` for
    /// an anonymous session, `unknown user` if the response
    /// carried neither.
    fn describe_user(email: &str, local_id: &str) -> String {
        let email = email.trim();
        let local_id = local_id.trim();
        match (email.is_empty(), local_id.is_empty()) {
            (false, false) => format!("{email} (uid {local_id})"),
            (false, true) => email.to_string(),
            (true, false) => format!("uid {local_id}"),
            (true, true) => "unknown user".to_string(),
        }
    }

    /// What `adopt_session`'s persistence outcome adds to a
    /// status line.
    fn persist_note(result: &Result<(), String>) -> &'static str {
        match result {
            Ok(()) => " — saved on this device for next launch",
            Err(_) => {
                " (could not save this session on this device; you will need to sign in again next launch)"
            }
        }
    }

    /// Start a background refresh-token exchange (startup
    /// restore or expiry renewal). `email_hint` is the address
    /// to display afterwards (the refresh response carries
    /// none). Returns `false` when another auth/refresh request
    /// is already in flight.
    fn start_session_refresh(
        &mut self,
        owner: &Node,
        refresh_token: String,
        email_hint: String,
        is_restore: bool,
    ) -> bool {
        if self.refresh_rx.is_some() || self.auth_rx.is_some() {
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.refresh_rx = Some(rx);
        self.pending_refresh_restore = is_restore;
        self.last_refresh_attempt = Some(Instant::now());
        self.signing_in = true;
        self.emit_auth_changed(owner);
        std::thread::spawn(move || {
            let mapped =
                chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())
                    .and_then(|mut client| client.refresh_session(&refresh_token))
                    .map(|s| SessionOutcome {
                        id_token: s.id_token,
                        refresh_token: s.refresh_token,
                        local_id: s.local_id,
                        email: s.email.unwrap_or(email_hint.clone()),
                        expires_in_secs: s.expires_in_secs,
                    })
                    .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    /// Startup: if a previous run saved a refresh token, put it
    /// to work immediately (and show the saved email as "being
    /// restored" in the UI via `signing_in`).
    fn restore_saved_session(&mut self, owner: &Node) {
        let (token, email) = match Self::load_saved_session() {
            Some(saved) => saved,
            None => return,
        };
        if let Some(email) = &email {
            self.signed_in_email = Some(email.clone());
        }
        self.refresh_token = Some(token.clone());
        godot_print!(
            "FirebaseAuth: restoring saved sign-in{}…",
            email
                .as_deref()
                .map(|e| format!(" as {e}"))
                .unwrap_or_default()
        );
        let started = self.start_session_refresh(owner, token, email.unwrap_or_default(), true);
        if !started {
            // Nothing can be in flight this early; keep the
            // loaded token either way — `check_token_expiry`
            // will retry it once the channel frees up.
            self.signing_in = false;
        }
    }

    /// Poll the background refresh. Success adopts (and
    /// re-persists) the rotated session; a *terminal* failure
    /// (revoked/expired refresh token) clears the in-memory and
    /// stored session; a transient failure keeps the stored
    /// token for the throttled retry in `check_token_expiry`.
    fn poll_refresh(&mut self, owner: &Node) {
        let rx = match self.refresh_rx.take() {
            Some(rx) => rx,
            None => return,
        };
        let is_restore = self.pending_refresh_restore;
        match rx.try_recv() {
            Ok(Ok(outcome)) => {
                let who = Self::describe_user(&outcome.email, &outcome.local_id);
                let persisted = self.adopt_session(
                    outcome.id_token,
                    outcome.refresh_token,
                    outcome.local_id,
                    outcome.email,
                    outcome.expires_in_secs,
                );
                godot_print!(
                    "FirebaseAuth: {} as {who} — token refreshed{}",
                    if is_restore {
                        "Restored saved sign-in"
                    } else {
                        "Session refreshed"
                    },
                    Self::persist_note(&persisted)
                );
                self.set_status(
                    owner,
                    Some(format!(
                        "{} as {who} — token refreshed{}",
                        if is_restore {
                            "Restored saved sign-in"
                        } else {
                            "Session refreshed"
                        },
                        Self::persist_note(&persisted)
                    )),
                );
            }
            Ok(Err(error)) => {
                self.signing_in = false;
                if chat_firebase::refresh_token_error_is_terminal(&error) {
                    self.id_token = None;
                    self.refresh_token = None;
                    self.signed_in_email = None;
                    self.user_id = None;
                    self.token_expires_at = None;
                    Self::delete_saved_session();
                    godot_print!(
                        "FirebaseAuth: saved sign-in no longer valid ({error}) — signed out, please sign in again"
                    );
                    self.set_status(
                        owner,
                        Some(format!(
                            "Saved sign-in is no longer valid ({error}) — please sign in again."
                        )),
                    );
                } else {
                    godot_print!("FirebaseAuth: session refresh failed (will retry): {error}");
                    self.set_status(
                        owner,
                        Some(format!(
                            "Couldn't refresh the saved sign-in yet: {error} — will retry shortly, or sign in again."
                        )),
                    );
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.refresh_rx = Some(rx);
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.signing_in = false;
                godot_print!("FirebaseAuth: refresh thread ended without a result");
                self.set_status(
                    owner,
                    Some(
                        "Session refresh failed: the refresh thread ended without a result"
                            .to_string(),
                    ),
                );
            }
        }
        self.emit_auth_changed(owner);
    }

    /// ID token still comfortably valid? Having no ID token at
    /// all counts as "nothing to refresh" (callers may proceed
    /// signed-out where the project's rules allow it) — unless a
    /// refresh token *is* held (e.g. the startup restore hit a
    /// transient failure before any ID token was minted), in
    /// which case there is something to refresh and the throttled
    /// retry in `check_token_expiry` must keep running.
    fn id_token_usable(&self) -> bool {
        if self.id_token.is_none() {
            return self.refresh_token.is_none();
        }
        match self.token_expires_at {
            Some(expires) => expires > Instant::now() + TOKEN_REFRESH_MARGIN,
            None => true,
        }
    }

    /// Background renewal: once the ID token is within
    /// `TOKEN_REFRESH_MARGIN` of expiry (or past it), refresh it
    /// from the stored refresh token — throttled so failures
    /// retry at most every `REFRESH_RETRY_THROTTLE`. No-ops while
    /// signed out or while any auth request is in flight.
    fn check_token_expiry(&mut self, owner: &Node) {
        if self.signing_in || self.refresh_rx.is_some() || self.auth_rx.is_some() {
            return;
        }
        if self.id_token_usable() {
            return;
        }
        if let Some(attempt) = self.last_refresh_attempt {
            if attempt.elapsed() < REFRESH_RETRY_THROTTLE {
                return;
            }
        }
        let token = match self.refresh_token.clone() {
            Some(token) => token,
            None => return,
        };
        let email = self.signed_in_email.clone().unwrap_or_default();
        // Failure to start only happens if a channel raced us;
        // the next frame retries (subject to the throttle above).
        let _ = self.start_session_refresh(owner, token, email, false);
    }

    /// Validate the sign-up form's confirmation field on top of
    /// the shared credential checks (mirrors the ggez popup's
    /// `validate_auth`); the error text is shown verbatim.
    fn validate_auth(
        email: &str,
        password: &str,
        confirm: &str,
        sign_up: bool,
    ) -> Result<(), String> {
        if email.trim().is_empty() {
            return Err("Type your email first.".to_string());
        }
        if password.is_empty() {
            return Err("Type your password first.".to_string());
        }
        if sign_up && password.chars().count() < MIN_SIGNUP_PASSWORD_CHARS {
            return Err(format!(
                "Sign-up password must be at least {MIN_SIGNUP_PASSWORD_CHARS} characters (Firebase requirement)."
            ));
        }
        if sign_up && password != confirm {
            return Err("The confirmation password does not match.".to_string());
        }
        Ok(())
    }

    /// Shared body of `sign_in`/`sign_up`: spawn the blocking
    /// auth call on a worker thread and hand the result to
    /// `poll_auth`. Returns `false` when a request is already in
    /// flight (the reason is in the status line).
    fn start_email_auth(
        &mut self,
        owner: &Node,
        email: String,
        password: String,
        confirm: String,
        sign_up: bool,
    ) -> bool {
        if self.signing_in || self.auth_rx.is_some() || self.refresh_rx.is_some() {
            self.set_status(
                owner,
                Some("Please wait for the current sign-in/refresh to finish.".to_string()),
            );
            return false;
        }
        let trimmed_email = email.trim().to_string();
        if let Err(error) = Self::validate_auth(&trimmed_email, &password, &confirm, sign_up) {
            godot_print!(
                "FirebaseAuth: {} rejected: {error}",
                if sign_up { "Sign-up" } else { "Sign-in" }
            );
            self.set_status(owner, Some(error));
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.auth_rx = Some(rx);
        self.pending_auth_signup = sign_up;
        self.pending_auth_link = false;
        self.signing_in = true;
        godot_print!(
            "FirebaseAuth: {} as {trimmed_email}…",
            if sign_up { "Signing up" } else { "Signing in" }
        );
        self.set_status(
            owner,
            Some(format!(
                "{} as {trimmed_email}…",
                if sign_up { "Signing up" } else { "Signing in" }
            )),
        );
        self.emit_auth_changed(owner);
        std::thread::spawn(move || {
            let result = if sign_up {
                chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())
                    .and_then(|mut client| client.sign_up_with_email(&trimmed_email, &password))
            } else {
                chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())
                    .and_then(|mut client| client.sign_in_with_email(&trimmed_email, &password))
            };
            let mapped = result
                .map(|s| SessionOutcome {
                    id_token: s.id_token,
                    refresh_token: s.refresh_token,
                    local_id: s.local_id,
                    email: s.email.clone().unwrap_or_else(|| trimmed_email.clone()),
                    expires_in_secs: s.expires_in_secs,
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    fn poll_auth(&mut self, owner: &Node) {
        let rx = match self.auth_rx.take() {
            Some(rx) => rx,
            None => return,
        };
        match rx.try_recv() {
            Ok(Ok(outcome)) => {
                let signup = self.pending_auth_signup;
                let link = self.pending_auth_link;
                let who = Self::describe_user(&outcome.email, &outcome.local_id);
                let expires_in_secs = outcome.expires_in_secs;
                let persisted = self.adopt_session(
                    outcome.id_token,
                    outcome.refresh_token,
                    outcome.local_id,
                    outcome.email,
                    outcome.expires_in_secs,
                );
                let verb = if link {
                    "Linked account"
                } else if signup {
                    "Signed up"
                } else {
                    "Signed in"
                };
                godot_print!(
                    "FirebaseAuth: {} succeeded as {who}{}",
                    if link {
                        "Account link"
                    } else if signup {
                        "Sign-up"
                    } else {
                        "Sign-in"
                    },
                    Self::persist_note(&persisted)
                );
                self.set_status(
                    owner,
                    Some(format!(
                        "{verb} as {who} — token ready (expires in ~{} min){}",
                        expires_in_secs / 60,
                        Self::persist_note(&persisted)
                    )),
                );
            }
            Ok(Err(error)) => {
                let signup = self.pending_auth_signup;
                let link = self.pending_auth_link;
                self.signing_in = false;
                godot_print!(
                    "FirebaseAuth: {} failed: {error}",
                    if link {
                        "Account link"
                    } else if signup {
                        "Sign-up"
                    } else {
                        "Sign-in"
                    }
                );
                self.set_status(
                    owner,
                    Some(format!(
                        "{} failed: {error}",
                        if link {
                            "Account link"
                        } else if signup {
                            "Sign-up"
                        } else {
                            "Sign-in"
                        }
                    )),
                );
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.auth_rx = Some(rx);
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.signing_in = false;
                godot_print!("FirebaseAuth: sign-in thread ended without a result");
                self.set_status(
                    owner,
                    Some("Sign-in failed: the sign-in thread ended without a result".to_string()),
                );
            }
        }
        self.emit_auth_changed(owner);
    }

    /// Whether the current session is an anonymous (temporary)
    /// account: a session exists but carries no email. Such
    /// sessions can be upgraded in place via `link_account`.
    fn anonymous_session(&self) -> bool {
        self.has_any_session() && self.signed_in_email.is_none()
    }

    fn has_any_session(&self) -> bool {
        self.refresh_token.is_some() || self.id_token.is_some()
    }
}

#[methods]
impl FirebaseAuth {
    fn register_signals(builder: &ClassBuilder<Self>) {
        // A sign-in finished/failed or started; `signed_in_email`
        // is "" while signed out.
        builder
            .signal("auth_changed")
            .with_param_default("signed_in_email", Variant::new(""))
            .with_param_default("signing_in", Variant::new(false))
            .done();
        // The status line changed ("" when cleared); UIs poll
        // `get_status` or connect to this.
        builder
            .signal("status_changed")
            .with_param_default("text", Variant::new(""))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        Self {
            id_token: None,
            refresh_token: None,
            token_expires_at: None,
            signed_in_email: None,
            user_id: None,
            signing_in: false,
            status: None,
            pending_auth_signup: false,
            pending_auth_link: false,
            auth_rx: None,
            refresh_rx: None,
            pending_refresh_restore: false,
            last_refresh_attempt: None,
        }
    }

    #[method]
    fn _ready(&mut self, #[base] owner: &Node) {
        // Process only drives the auth/refresh polling.
        owner.set_process(true);
        // On Android the secure store needs an initialized
        // ndk-context first; failure just means the saved session
        // (if any) cannot be restored on this launch — the core
        // crate surfaces that as a normal error, never a panic.
        #[cfg(target_os = "android")]
        if let Err(e) = android_context_init::ensure_android_context() {
            godot_print!("FirebaseAuth: ndk-context init failed: {e}");
        }
        // Reuse a sign-in saved by a previous run (of any game
        // using this node — the secure-store service name is
        // shared): exchange the stored refresh token for a fresh
        // ID token in the background. No-op when nothing was ever
        // saved (or the secure store is unavailable on this
        // platform).
        self.restore_saved_session(owner);
        godot_print!("FirebaseAuth ready");
    }

    #[method]
    fn _process(&mut self, #[base] owner: &Node, _delta: f64) {
        self.poll_auth(owner);
        self.poll_refresh(owner);
        self.check_token_expiry(owner);
    }

    /// Sign in with the given email/password on a background
    /// thread (never blocks the frame). Returns `false` when the
    /// form is invalid or a request is already in flight; the
    /// reason is in `get_status`.
    #[method]
    fn sign_in(&mut self, #[base] owner: &Node, email: String, password: String) -> bool {
        self.start_email_auth(owner, email, password, String::new(), false)
    }

    /// Sign up for a new Firebase Auth email/password account
    /// (and sign in as it), with the confirmation-password check
    /// the sign-up form needs. Same threading/status contract as
    /// `sign_in`.
    #[method]
    fn sign_up(
        &mut self,
        #[base] owner: &Node,
        email: String,
        password: String,
        confirm: String,
    ) -> bool {
        self.start_email_auth(owner, email, password, confirm, true)
    }

    /// Sign in anonymously (Firebase "Anonymous" provider) on a
    /// background thread, so a UI can offer a one-tap session.
    /// Each call creates a fresh anonymous user; the result lands
    /// on the same auth channel as email sign-in, so the token is
    /// picked up and saved exactly the same way. Requires the
    /// Anonymous provider to be enabled in the Firebase Console.
    #[method]
    fn sign_in_anonymously(&mut self, #[base] owner: &Node) -> bool {
        if self.signing_in || self.auth_rx.is_some() || self.refresh_rx.is_some() {
            self.set_status(
                owner,
                Some("Please wait for the current sign-in/refresh to finish.".to_string()),
            );
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.auth_rx = Some(rx);
        self.pending_auth_signup = false;
        self.pending_auth_link = false;
        self.signing_in = true;
        godot_print!("FirebaseAuth: signing in anonymously…");
        self.set_status(owner, Some("Signing in temp…".to_string()));
        self.emit_auth_changed(owner);
        std::thread::spawn(move || {
            let result =
                chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())
                    .and_then(|mut client| client.sign_in_anonymously());
            let mapped = result
                .map(|s| SessionOutcome {
                    id_token: s.id_token,
                    refresh_token: s.refresh_token,
                    local_id: s.local_id,
                    email: s.email.clone().unwrap_or_default(),
                    expires_in_secs: s.expires_in_secs,
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    /// Link an email/password credential to the current
    /// *anonymous* session (see `is_anonymous`), upgrading
    /// the account in place — the uid (and anything keyed to it,
    /// like hosted games) is preserved. Same threading/status
    /// contract as `sign_in`; the password rules match
    /// sign-up (minimum length + confirmation match). Fails
    /// without a request when the session is not anonymous, when
    /// the ID token is expired and cannot be refreshed right now
    /// (retry after the background refresh lands), or when the
    /// email already belongs to another account (`EMAIL_EXISTS` —
    /// the status line says to sign in instead).
    #[method]
    fn link_account(
        &mut self,
        #[base] owner: &Node,
        email: String,
        password: String,
        confirm: String,
    ) -> bool {
        if self.signing_in || self.auth_rx.is_some() || self.refresh_rx.is_some() {
            self.set_status(
                owner,
                Some("Please wait for the current sign-in/refresh to finish.".to_string()),
            );
            return false;
        }
        if !self.anonymous_session() {
            self.set_status(
                owner,
                Some(
                    "Linking is only available for an anonymous session — sign out first to use a different account."
                        .to_string(),
                ),
            );
            return false;
        }
        let trimmed_email = email.trim().to_string();
        if let Err(error) = Self::validate_auth(&trimmed_email, &password, &confirm, true) {
            godot_print!("FirebaseAuth: account link rejected: {error}");
            self.set_status(owner, Some(error));
            return false;
        }
        // `accounts:update` needs the anonymous account's current
        // ID token. If it is expiring, refresh first and ask the
        // user to retry once the fresh token lands.
        let id_token = match self.id_token.clone() {
            Some(id_token) => id_token,
            None => {
                self.set_status(
                    owner,
                    Some("No session to link — sign in anonymously first.".to_string()),
                );
                return false;
            }
        };
        if !self.id_token_usable() {
            if let Some(token) = self.refresh_token.clone() {
                let email_hint = self.signed_in_email.clone().unwrap_or_default();
                if self.start_session_refresh(owner, token, email_hint, false) {
                    self.set_status(
                        owner,
                        Some(
                            "Refreshing your sign-in… — try linking again in a moment.".to_string(),
                        ),
                    );
                }
            }
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.auth_rx = Some(rx);
        self.pending_auth_signup = false;
        self.pending_auth_link = true;
        self.signing_in = true;
        godot_print!("FirebaseAuth: linking {trimmed_email} to the anonymous account…");
        self.set_status(owner, Some(format!("Linking {trimmed_email}…")));
        self.emit_auth_changed(owner);
        std::thread::spawn(move || {
            let result =
                chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())
                    .and_then(|mut client| {
                        client.link_email_password(&id_token, &trimmed_email, &password)
                    });
            let mapped = result
                .map(|s| SessionOutcome {
                    id_token: s.id_token,
                    refresh_token: s.refresh_token,
                    local_id: s.local_id,
                    email: s.email.clone().unwrap_or_else(|| trimmed_email.clone()),
                    expires_in_secs: s.expires_in_secs,
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    /// Sign out on this device: drop the in-memory session,
    /// cancel any in-flight sign-in/refresh (its result is
    /// discarded when the dropped receiver's sender fails), and
    /// delete the saved refresh token from the secure store so
    /// the next launch starts signed-out. Local only — Firebase
    /// refresh-token revocation server-side remains an Admin SDK
    /// action by the project owner.
    #[method]
    fn sign_out(&mut self, #[base] owner: &Node) {
        self.id_token = None;
        self.refresh_token = None;
        self.signed_in_email = None;
        self.user_id = None;
        self.token_expires_at = None;
        self.last_refresh_attempt = None;
        self.auth_rx = None;
        self.refresh_rx = None;
        self.signing_in = false;
        Self::delete_saved_session();
        godot_print!("FirebaseAuth: signed out (saved session deleted)");
        self.set_status(
            owner,
            Some("Signed out — the saved sign-in was removed from this device.".to_string()),
        );
        self.emit_auth_changed(owner);
    }

    /// Gate a token-authorized backend call (Firestore
    /// signalling, hosted-game lists, ...) the way the old
    /// checkers popup did: proceed with the current ID token when
    /// it is fresh; kick a background refresh and refuse (for
    /// now) when it is expiring and a refresh token exists;
    /// proceed signed-out (empty token) when there is no session
    /// at all, where the backend's rules decide. Returns a
    /// Dictionary `{ok: bool, token: String}` — `ok == false`
    /// means a refresh was started and the caller should tell the
    /// user to retry in a moment (the status line already says
    /// so); `token` is what the caller should send as the
    /// `Authorization: Bearer` credential ("" = anonymous).
    #[method]
    fn prepare_for_signalling(&mut self, #[base] owner: &Node, action: String) -> Dictionary {
        let dict = Dictionary::new();
        dict.insert("ok", false);
        dict.insert("token", "");
        if self.refresh_rx.is_some() || self.auth_rx.is_some() {
            self.set_status(
                owner,
                Some(format!(
                    "Refreshing your sign-in… — try to {action} again in a moment."
                )),
            );
            return dict.into_shared();
        }
        if self.id_token_usable() {
            dict.insert("ok", true);
            dict.insert("token", self.id_token.clone().unwrap_or_default());
            return dict.into_shared();
        }
        if let Some(token) = self.refresh_token.clone() {
            let email = self.signed_in_email.clone().unwrap_or_default();
            let throttled = self
                .last_refresh_attempt
                .is_some_and(|at| at.elapsed() < REFRESH_RETRY_THROTTLE);
            if !throttled && self.start_session_refresh(owner, token, email, false) {
                self.set_status(
                    owner,
                    Some(format!(
                        "Refreshing your sign-in… — try to {action} again in a moment."
                    )),
                );
                return dict.into_shared();
            }
        }
        // No refresh token to renew with (or throttled retry):
        // let the call go out with whatever token state exists;
        // the backend will answer UNAUTHENTICATED if it is stale,
        // and the status line already told the user to sign in
        // again.
        dict.insert("ok", true);
        dict.insert("token", self.id_token.clone().unwrap_or_default());
        dict.into_shared()
    }

    /// The current usable ID token ("" when signed out or a
    /// refresh is still minting one), for callers that do not
    /// need `prepare_for_signalling`'s wait-and-retry gating.
    #[method]
    fn get_id_token(&self) -> String {
        if self.id_token_usable() {
            self.id_token.clone().unwrap_or_default()
        } else {
            String::new()
        }
    }

    /// Email of the signed-in account ("" when signed out, or an
    /// anonymous/temp session — check `get_user_id` or
    /// `has_session` for those).
    #[method]
    fn get_signed_in_email(&self) -> String {
        self.signed_in_email.clone().unwrap_or_default()
    }

    /// Firebase Auth user id (`localId`) of the current session
    /// ("" when signed out). Present for anonymous sessions too,
    /// which carry no email.
    #[method]
    fn get_user_id(&self) -> String {
        self.user_id.clone().unwrap_or_default()
    }

    /// Whether an email sign-in/sign-up request is in flight.
    #[method]
    fn is_signing_in(&self) -> bool {
        self.signing_in
    }

    /// Whether *any* auth work is in flight — sign-in, sign-up,
    /// anonymous sign-in, or a background refresh.
    #[method]
    fn is_busy(&self) -> bool {
        self.signing_in || self.auth_rx.is_some() || self.refresh_rx.is_some()
    }

    /// Whether a session exists or is being restored — a held
    /// refresh token or ID token, i.e. "signed in" for UI
    /// purposes even while `get_id_token` is briefly "".
    #[method]
    fn has_session(&self) -> bool {
        self.has_any_session()
    }

    /// Whether the current session is an anonymous (temporary)
    /// account: a session exists but carries no email. Such
    /// sessions can be upgraded in place via `link_account`.
    #[method]
    fn is_anonymous(&self) -> bool {
        self.anonymous_session()
    }

    /// The current status line ("" when none).
    #[method]
    fn get_status(&self) -> String {
        self.status.clone().unwrap_or_default()
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<FirebaseAuth>();
}

godot_init!(init);
