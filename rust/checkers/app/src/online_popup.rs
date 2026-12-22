//! The egui popup for online play: an "Online play" window over
//! the start menu holding everything the old inline menu fields
//! did — your display name, the session to join, Firebase
//! email/password sign-in and sign-up — plus the Host/Join
//! actions. It edits the same [`MenuState`] the CLI flags
//! pre-fill, and reports the user's button choice back to the
//! app as a [`PopupAction`] (the app executes it after the egui
//! frame ends, so no `&mut self` borrow is held while egui runs).

use crate::MenuState;

/// Minimum sign-up password length Firebase requires.
pub const MIN_SIGNUP_PASSWORD_CHARS: usize = 6;

/// Whether the popup's account section signs in or signs up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AuthMode {
    /// Sign in to an existing account (`signInWithPassword`).
    #[default]
    SignIn,
    /// Create a new account (`signUp`) and sign in as it.
    SignUp,
}

impl AuthMode {
    /// Button label for submitting this mode.
    pub fn submit_label(self) -> &'static str {
        match self {
            AuthMode::SignIn => "Sign in",
            AuthMode::SignUp => "Sign up",
        }
    }

    /// Past-tense verb for the success status line.
    pub fn done_verb(self) -> &'static str {
        match self {
            AuthMode::SignIn => "Signed in",
            AuthMode::SignUp => "Signed up",
        }
    }

    /// Present-tense verb for the in-flight status line.
    pub fn busy_verb(self) -> &'static str {
        match self {
            AuthMode::SignIn => "Signing in",
            AuthMode::SignUp => "Signing up",
        }
    }
}

/// Popup-only state that is not part of the (CLI-prefilled,
/// host/join-facing) [`MenuState`]: which account mode is
/// selected, the sign-up confirmation password, and the
/// hosted-games list (the last fetched open games, whether a
/// refresh is in flight, and its status/error line). The
/// confirmation is deliberately not stored on `MenuState` — it
/// is single-use form state, cleared on mode switch and on a
/// successful sign-up, and must never pre-fill from anything.
#[derive(Clone, Debug, Default)]
pub struct OnlinePopupState {
    pub mode: AuthMode,
    pub confirm_password: String,
    /// Open hosted games from the last successful listing,
    /// newest first; empty until the first fetch lands.
    pub hosted_games: Vec<crate::network::HostedGame>,
    /// A background listing fetch is in flight.
    pub listing_games: bool,
    /// Listing status line: why the list is empty, or why the
    /// last fetch failed. `None` when the list shows normally.
    pub list_status: Option<String>,
}

/// What the user asked for in the popup this frame. `None` covers
/// "nothing" and "just closed the window" (closing goes through
/// the `open` flag instead).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAction {
    None,
    SignIn,
    SignUp,
    Host,
    Join,
    /// Ask the app to re-fetch the hosted-games list in the
    /// background (the popup keeps showing the previous list).
    RefreshGames,
}

/// Short display form of an RFC 3339 timestamp (`2026-12-14
/// 12:34`): everything after the minutes is noise in a list row.
/// Unparseable-looking values (empty, too short) degrade to
/// "unknown time" / the raw string rather than panicking on a
/// byte boundary — slicing is by char count, not bytes.
pub fn short_timestamp(rfc3339: &str) -> String {
    let trimmed = rfc3339.trim();
    if trimmed.is_empty() {
        return "unknown time".to_string();
    }
    let short: String = trimmed.chars().take(16).collect();
    short.replace('T', " ")
}

/// Validate the account form before any network call. Shared by
/// the popup button, the password field's Enter key and (through
/// the app) the resulting status line, so every path reports the
/// same problem the same way.
pub fn validate_auth(
    mode: AuthMode,
    email: &str,
    password: &str,
    confirm_password: &str,
) -> Result<(), String> {
    if email.trim().is_empty() {
        return Err("Type your email first.".to_string());
    }
    if password.is_empty() {
        return Err("Type your password first.".to_string());
    }
    if mode == AuthMode::SignUp {
        if password.chars().count() < MIN_SIGNUP_PASSWORD_CHARS {
            return Err(format!(
                "Sign-up password must be at least {MIN_SIGNUP_PASSWORD_CHARS} characters (Firebase requirement)."
            ));
        }
        if password != confirm_password {
            return Err("The confirmation password does not match.".to_string());
        }
    }
    Ok(())
}

/// Draw the popup window. `open` is the window's close-button
/// state: egui sets it to `false` when the user clicks the X, and
/// the Close button below does the same; the caller decides what
/// closing means. Returns the action requested this frame.
pub fn show(
    ctx: &egui::Context,
    menu: &mut MenuState,
    popup: &mut OnlinePopupState,
    open: &mut bool,
) -> PopupAction {
    let mut action = PopupAction::None;
    // Set by the Close button inside the window closure (which
    // cannot also borrow `open`, held by `Window::open`).
    let mut close_clicked = false;
    egui::Window::new("Online play")
        .open(open)
        .collapsible(false)
        .resizable(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            if let Some(email) = &menu.signed_in_email {
                ui.label(format!("Signed in as {email}"));
                ui.separator();
            }

            ui.label("Your name (shown to your opponent):");
            let name_response = ui.add(
                egui::TextEdit::singleline(&mut menu.name)
                    .hint_text("Alice (blank = Light / Dark)")
                    .desired_width(320.0),
            );

            ui.label("Game name (shown in the open-games list when you host):");
            // Pre-filled with an autogenerated adjective + noun
            // name; edit it freely, or re-roll with Random. Only
            // used when hosting — joining ignores this field.
            let mut game_name_response_holder = None;
            ui.horizontal(|ui| {
                game_name_response_holder = Some(
                    ui.add(
                        egui::TextEdit::singleline(&mut menu.game_name)
                            .hint_text("Brave Harbor")
                            .desired_width(220.0),
                    ),
                );
                if ui.button("Random").clicked() {
                    menu.game_name = crate::network::generate_game_name();
                }
            });
            let game_name_response = game_name_response_holder;

            ui.label("Session to join (the host's code):");
            let session_response = ui.add(
                egui::TextEdit::singleline(&mut menu.session)
                    .hint_text("checkers_XXXXXX")
                    .desired_width(320.0),
            );

            ui.separator();
            ui.label("Open checkers games (newest first) — pick one, or type a code above:");
            ui.horizontal(|ui| {
                let refresh_label = if popup.listing_games {
                    "Refreshing…"
                } else {
                    "Refresh list"
                };
                if ui
                    .add_enabled(!popup.listing_games, egui::Button::new(refresh_label))
                    .clicked()
                {
                    action = PopupAction::RefreshGames;
                }
                if let Some(status) = &popup.list_status {
                    ui.label(status);
                }
            });
            // Fixed-height scroll area: the window itself is not
            // resizable, and an unbounded list would push the
            // Host/Join buttons off-screen. Clicking a row selects
            // it (fills the session field above); its Join button
            // selects and joins in one step.
            let mut join_clicked = false;
            egui::ScrollArea::vertical()
                .max_height(150.0)
                .show(ui, |ui| {
                    if popup.hosted_games.is_empty() {
                        let text = if popup.listing_games {
                            "Looking for open games…"
                        } else {
                            "No open games found. Host one below, or Refresh \
                             after a friend starts hosting."
                        };
                        ui.label(text);
                    }
                    for game in &popup.hosted_games {
                        let selected = menu.session == game.session;
                        ui.horizontal(|ui| {
                            if ui.button("Join").clicked() {
                                menu.session = game.session.clone();
                                join_clicked = true;
                            }
                            let host = if game.host_name.trim().is_empty() {
                                "unknown host"
                            } else {
                                game.host_name.trim()
                            };
                            let row = format!(
                                "{} · host {} · {}",
                                game.display_name(),
                                host,
                                short_timestamp(&game.created_at)
                            );
                            if ui.selectable_label(selected, row).clicked() {
                                menu.session = game.session.clone();
                            }
                        });
                    }
                });
            if join_clicked {
                action = PopupAction::Join;
            }

            ui.separator();
            ui.label("Firebase account — optional; its ID token authorizes signalling:");
            let mode_before = popup.mode;
            ui.horizontal(|ui| {
                ui.radio_value(&mut popup.mode, AuthMode::SignIn, "Sign in");
                ui.radio_value(&mut popup.mode, AuthMode::SignUp, "Sign up");
            });
            if popup.mode != mode_before {
                // The confirmation only makes sense for the sign-up
                // it was typed for; drop it on every mode switch so
                // a stale value can never be submitted by accident.
                popup.confirm_password.clear();
            }

            ui.label("Email:");
            let email_response = ui.add(
                egui::TextEdit::singleline(&mut menu.email)
                    .hint_text("you@example.com")
                    .desired_width(320.0),
            );
            ui.label("Password:");
            let password_response = ui.add(
                egui::TextEdit::singleline(&mut menu.password)
                    .password(true)
                    .hint_text("••••••••")
                    .desired_width(320.0),
            );
            if popup.mode == AuthMode::SignUp {
                ui.label("Confirm password:");
                ui.add(
                    egui::TextEdit::singleline(&mut popup.confirm_password)
                        .password(true)
                        .desired_width(320.0),
                );
            }

            let signing_in = menu.signing_in;
            let submit_label = if signing_in {
                format!("{}…", popup.mode.busy_verb())
            } else {
                popup.mode.submit_label().to_string()
            };
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!signing_in, egui::Button::new(submit_label))
                    .clicked()
                {
                    action = match popup.mode {
                        AuthMode::SignIn => PopupAction::SignIn,
                        AuthMode::SignUp => PopupAction::SignUp,
                    };
                }
                if ui.button("Close").clicked() {
                    close_clicked = true;
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!signing_in, egui::Button::new("Host game — you are Light"))
                    .clicked()
                {
                    action = PopupAction::Host;
                }
                if ui
                    .add_enabled(!signing_in, egui::Button::new("Join game — you are Dark"))
                    .clicked()
                {
                    action = PopupAction::Join;
                }
            });

            if let Some(status) = &menu.status {
                ui.colored_label(egui::Color32::from_rgb(255, 150, 100), status);
            } else {
                ui.label(
                    "Login is optional: hosting/joining without signing in still works \
                     wherever the Firestore rules allow it.",
                );
            }

            // Enter moves through the form: name → game name →
            // email → submit; in the session field it joins
            // straight away. (egui reports Enter as the field
            // losing focus.)
            let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter_pressed {
                if name_response.lost_focus() {
                    if let Some(response) = &game_name_response {
                        response.request_focus();
                    }
                } else if game_name_response.as_ref().is_some_and(|r| r.lost_focus()) {
                    email_response.request_focus();
                } else if email_response.lost_focus() {
                    password_response.request_focus();
                } else if password_response.lost_focus() {
                    action = match popup.mode {
                        AuthMode::SignIn => PopupAction::SignIn,
                        AuthMode::SignUp => PopupAction::SignUp,
                    };
                } else if session_response.lost_focus() {
                    action = PopupAction::Join;
                }
            }
        });
    if close_clicked {
        *open = false;
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_auth_requires_an_email_then_a_password() {
        assert!(validate_auth(AuthMode::SignIn, "", "secret1", "").is_err());
        assert!(validate_auth(AuthMode::SignIn, "  ", "secret1", "").is_err());
        assert!(validate_auth(AuthMode::SignIn, "a@b.co", "", "").is_err());
        assert!(validate_auth(AuthMode::SignIn, "a@b.co", "secret1", "").is_ok());
        // Sign-in never looks at the confirmation field.
        assert!(validate_auth(AuthMode::SignIn, "a@b.co", "secret1", "other").is_ok());
    }

    #[test]
    fn validate_auth_signup_needs_length_and_a_matching_confirmation() {
        // Too short for Firebase, even when the confirmation matches.
        assert!(validate_auth(AuthMode::SignUp, "a@b.co", "short", "short").is_err());
        // Long enough, but the confirmation disagrees (or is empty).
        assert!(validate_auth(AuthMode::SignUp, "a@b.co", "secret1", "secret2").is_err());
        assert!(validate_auth(AuthMode::SignUp, "a@b.co", "secret1", "").is_err());
        // Matching and long enough passes.
        assert!(validate_auth(AuthMode::SignUp, "a@b.co", "secret1", "secret1").is_ok());
        // Exactly at the minimum passes too.
        let six = "a".repeat(MIN_SIGNUP_PASSWORD_CHARS);
        assert!(validate_auth(AuthMode::SignUp, "a@b.co", &six, &six).is_ok());
    }

    #[test]
    fn auth_mode_labels_distinguish_sign_in_from_sign_up() {
        assert_eq!(AuthMode::SignIn.submit_label(), "Sign in");
        assert_eq!(AuthMode::SignUp.submit_label(), "Sign up");
        assert_eq!(AuthMode::SignIn.done_verb(), "Signed in");
        assert_eq!(AuthMode::SignUp.done_verb(), "Signed up");
        assert_ne!(AuthMode::SignIn.busy_verb(), AuthMode::SignUp.busy_verb());
    }

    #[test]
    fn popup_state_defaults_to_sign_in_with_no_confirmation() {
        let popup = OnlinePopupState::default();
        assert_eq!(popup.mode, AuthMode::SignIn);
        assert_eq!(popup.confirm_password, "");
        assert!(popup.hosted_games.is_empty());
        assert!(!popup.listing_games);
        assert_eq!(popup.list_status, None);
    }

    #[test]
    fn short_timestamp_truncates_to_date_and_minutes() {
        assert_eq!(
            short_timestamp("2026-12-14T12:34:56.123456Z"),
            "2026-12-14 12:34"
        );
        assert_eq!(short_timestamp("2026-12-14T12:34Z"), "2026-12-14 12:34");
        assert_eq!(short_timestamp(""), "unknown time");
        assert_eq!(short_timestamp("  "), "unknown time");
        // Short/odd strings pass through (no panic, no slicing).
        assert_eq!(short_timestamp("soon"), "soon");
        assert_eq!(short_timestamp("2026-12-14"), "2026-12-14");
    }
}
