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
/// selected and the sign-up confirmation password. The
/// confirmation is deliberately not stored on `MenuState` — it
/// is single-use form state, cleared on mode switch and on a
/// successful sign-up, and must never pre-fill from anything.
#[derive(Clone, Debug, Default)]
pub struct OnlinePopupState {
    pub mode: AuthMode,
    pub confirm_password: String,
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
                    .hint_text("Alice (blank = Red / Black)")
                    .desired_width(320.0),
            );

            ui.label("Session to join (the host's code):");
            let session_response = ui.add(
                egui::TextEdit::singleline(&mut menu.session)
                    .hint_text("checkers_XXXXXX")
                    .desired_width(320.0),
            );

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
                    .add_enabled(!signing_in, egui::Button::new("Host game — you are Red"))
                    .clicked()
                {
                    action = PopupAction::Host;
                }
                if ui
                    .add_enabled(!signing_in, egui::Button::new("Join game — you are Black"))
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

            // Enter moves through the form: name → email → submit;
            // in the session field it joins straight away. (egui
            // reports Enter as the field losing focus.)
            let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter_pressed {
                if name_response.lost_focus() {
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
    }
}
