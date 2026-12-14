//! WebRTC signalling over Cloud Firestore (`webrtc_firebase` library).
//!
//! Two clients establish a WebRTC [`RTCPeerConnection`] data channel
//! directly between themselves; Firestore is used **only** as the
//! rendezvous/handshake database: the caller publishes its SDP offer
//! in a `webrtc_sessions/{sessionId}` document and the callee picks
//! it up (polling — this REST client has no realtime listener, the
//! same trade-off as `rust/chat_firebase`), completes ICE gathering,
//! and publishes its answer in the same document. Once both sides
//! have applied each other's descriptions, all media/data flows over
//! the peer-to-peer connection; Firestore sees no chat traffic.
//!
//! Signalling is **non-trickle**: each side waits for ICE gathering
//! to finish (`RTCIceGatheringState::Complete`) so the exchanged SDP
//! already contains every candidate, exactly like the `webrtc-rs`
//! offer/answer examples. That makes the handshake two document
//! writes plus polling reads. Trickle ICE (writing each candidate as
//! its own document, `on_ice_candidate` → a `candidates`
//! subcollection) is the documented next step — see `README.MD`.
//!
//! The Firebase configuration is deliberately identical to
//! `rust/chat_firebase`'s: same project (`russ-8bb71`), same
//! built-in defaults, same `FIREBASE_*` environment overrides, same
//! optional `FIREBASE_ID_TOKEN` bearer token. Pointing either tool
//! at a different project reconfigures both. `README.MD` documents
//! the security rules the `webrtc_sessions` collection needs.

use anyhow::{bail, Context, Result};
use chrono::{SecondsFormat, Utc};
use serde_json::{json, Value};
use std::time::Duration;

pub const SESSIONS_COLLECTION: &str = "webrtc_sessions";

const FIRESTORE_BASE: &str = "https://firestore.googleapis.com/v1";

/// Firebase web-app configuration — the same values, defaults, and
/// `FIREBASE_*` environment overrides as `chat_firebase`'s
/// `FirebaseConfig` (copied rather than depended on, so this crate
/// stays standalone like the other projects under `rust/`; see
/// `README.MD`). The `apiKey` is a public identifier, not a secret;
/// authorization is the signed-in user's ID token plus the project's
/// Firestore security rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirebaseConfig {
    pub api_key: String,
    pub project_id: String,
    /// Firestore database id. `(default)` unless the project uses a
    /// named database.
    pub database_id: String,
    pub auth_domain: String,
    pub storage_bucket: String,
    pub messaging_sender_id: String,
    pub app_id: String,
}

impl Default for FirebaseConfig {
    fn default() -> Self {
        // Values copied from the `firebaseConfig` object in
        // rust/chat_firebase/IMPLEMENT.MD — the same project this
        // crate uses for signalling.
        Self {
            api_key: "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM".to_string(),
            project_id: "russ-8bb71".to_string(),
            database_id: "(default)".to_string(),
            auth_domain: "russ-8bb71.firebaseapp.com".to_string(),
            storage_bucket: "russ-8bb71.firebasestorage.app".to_string(),
            messaging_sender_id: "773172484876".to_string(),
            app_id: "1:773172484876:web:43c6177745ed1d7a784729".to_string(),
        }
    }
}

impl FirebaseConfig {
    /// Start from the built-in defaults and apply the `FIREBASE_*`
    /// environment overrides (same names as `chat_firebase`).
    pub fn from_env() -> Self {
        let vars: Vec<(String, String)> = [
            "FIREBASE_API_KEY",
            "FIREBASE_PROJECT_ID",
            "FIREBASE_DATABASE_ID",
            "FIRESTORE_DATABASE_ID",
            "FIREBASE_AUTH_DOMAIN",
            "FIREBASE_STORAGE_BUCKET",
            "FIREBASE_MESSAGING_SENDER_ID",
            "FIREBASE_APP_ID",
        ]
        .iter()
        .filter_map(|name| {
            std::env::var(name)
                .ok()
                .map(|value| (name.to_string(), value))
        })
        .collect();
        Self::default().with_overrides(&vars)
    }

    /// Apply `(NAME, value)` overrides; empty values are ignored.
    /// `FIRESTORE_DATABASE_ID` is accepted as an alias for
    /// `FIREBASE_DATABASE_ID`.
    pub fn with_overrides(mut self, vars: &[(String, String)]) -> Self {
        for (name, value) in vars {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match name.as_str() {
                "FIREBASE_API_KEY" => self.api_key = value.to_string(),
                "FIREBASE_PROJECT_ID" => self.project_id = value.to_string(),
                "FIREBASE_DATABASE_ID" | "FIRESTORE_DATABASE_ID" => {
                    self.database_id = value.to_string()
                }
                "FIREBASE_AUTH_DOMAIN" => self.auth_domain = value.to_string(),
                "FIREBASE_STORAGE_BUCKET" => self.storage_bucket = value.to_string(),
                "FIREBASE_MESSAGING_SENDER_ID" => self.messaging_sender_id = value.to_string(),
                "FIREBASE_APP_ID" => self.app_id = value.to_string(),
                _ => {}
            }
        }
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.api_key.trim().is_empty() {
            bail!("Firebase apiKey is empty (set FIREBASE_API_KEY)");
        }
        if self.project_id.trim().is_empty() {
            bail!("Firebase projectId is empty (set FIREBASE_PROJECT_ID)");
        }
        if self.database_id.trim().is_empty() {
            bail!("Firestore database id is empty (set FIREBASE_DATABASE_ID)");
        }
        Ok(())
    }

    /// `https://firestore.googleapis.com/v1/projects/{projectId}/databases/{databaseId}/documents`
    pub fn documents_base_url(&self) -> String {
        format!(
            "{FIRESTORE_BASE}/projects/{}/databases/{}/documents",
            encode_segment(&self.project_id),
            encode_segment(&self.database_id),
        )
    }
}

/// Percent-encode one URL path segment (RFC 3986 unreserved characters
/// pass through). `(default)` — the stock Firestore database id — is
/// kept literal, matching Google's own REST examples. Identical to
/// `chat_firebase`'s helper.
pub fn encode_segment(segment: &str) -> String {
    if segment == "(default)" {
        return segment.to_string();
    }
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Turn a user-chosen session name into a legal Firestore document
/// id. Same sanitization as `chat_firebase::sanitize_room_id`:
/// document ids cannot contain `/`, be `.`/`..`, or match `__.*__`.
pub fn sanitize_session_id(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        bail!("session id must not be empty");
    }
    let mut id: String = trimmed
        .chars()
        .map(|c| if c == '/' { '-' } else { c })
        .collect();
    if id == "." || id == ".." {
        id = id.replace('.', "_");
    }
    if id.len() >= 4 && id.starts_with("__") && id.ends_with("__") {
        id = format!("_{id}");
    }
    Ok(id)
}

fn clean_required(value: &str, what: &str) -> Result<String> {
    let cleaned = value.trim();
    if cleaned.is_empty() {
        bail!("{what} must not be empty");
    }
    Ok(cleaned.to_string())
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)
}

fn string_field(value: &str) -> Value {
    json!({ "stringValue": value })
}

fn timestamp_field(value: &str) -> Value {
    json!({ "timestampValue": value })
}

/// Read one typed Firestore field value back as a plain string.
fn field_as_string(fields: &Value, name: &str) -> Option<String> {
    let field = fields.get(name)?;
    if let Some(s) = field.get("stringValue").and_then(Value::as_str) {
        return Some(s.to_string());
    }
    if let Some(s) = field.get("timestampValue").and_then(Value::as_str) {
        return Some(s.to_string());
    }
    if let Some(s) = field.get("integerValue") {
        return Some(match s {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        });
    }
    if let Some(b) = field.get("booleanValue").and_then(Value::as_bool) {
        return Some(b.to_string());
    }
    None
}

/// Extract `"PERMISSION_DENIED: Missing or insufficient permissions."`
/// style text from a Google API error body, falling back to a
/// truncated raw body. Same helper as `chat_firebase`.
pub fn google_error_message(body: &str) -> String {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if let Some(error) = value.get("error") {
            let message = error.get("message").and_then(Value::as_str);
            let status = error.get("status").and_then(Value::as_str);
            return match (status, message) {
                (Some(s), Some(m)) => format!("{s}: {m}"),
                (None, Some(m)) => m.to_string(),
                (Some(s), None) => s.to_string(),
                (None, None) => body.chars().take(300).collect(),
            };
        }
    }
    body.chars().take(300).collect()
}

async fn read_json_response(response: reqwest::Response, context: &str) -> Result<Value> {
    let status = response.status();
    let text = response.text().await.context("reading response body")?;
    if !status.is_success() {
        bail!(
            "{context} failed ({status}): {}",
            google_error_message(&text)
        );
    }
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(&text).with_context(|| format!("parsing {context} response as JSON"))
}

/// One `webrtc_sessions/{sessionId}` document: the whole signalling
/// state of one handshake. `offer`/`answer` hold serialized
/// `RTCSessionDescription` JSON (SDP with all ICE candidates
/// embedded — non-trickle signalling), `state` walks
/// `offered` → `answered`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub offer: String,
    pub answer: String,
    pub caller_name: String,
    pub callee_name: String,
    pub state: String,
    pub created_at: String,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            offer: String::new(),
            answer: String::new(),
            caller_name: String::new(),
            callee_name: String::new(),
            state: String::new(),
            created_at: String::new(),
        }
    }
}

/// Parse one Firestore `Document` JSON object into a [`Session`].
/// Missing fields come back empty; the caller decides what "not yet
/// published" means for each side.
pub fn parse_session_document(document: &Value) -> Session {
    let fields = document.get("fields").cloned().unwrap_or_else(|| json!({}));
    Session {
        offer: field_as_string(&fields, "offer").unwrap_or_default(),
        answer: field_as_string(&fields, "answer").unwrap_or_default(),
        caller_name: field_as_string(&fields, "callerName").unwrap_or_default(),
        callee_name: field_as_string(&fields, "calleeName").unwrap_or_default(),
        state: field_as_string(&fields, "state").unwrap_or_default(),
        created_at: field_as_string(&fields, "createdAt").unwrap_or_default(),
    }
}

/// Build the `fields` map for a fresh session document carrying the
/// caller's offer. `answer`/`calleeName` start empty and are filled
/// in by [`SignalingClient::set_answer`].
pub fn build_offer_fields(offer_sdp_json: &str, caller_name: &str, created_at_rfc3339: &str) -> Value {
    json!({
        "offer": string_field(offer_sdp_json),
        "answer": string_field(""),
        "callerName": string_field(caller_name),
        "calleeName": string_field(""),
        "state": string_field("offered"),
        "createdAt": timestamp_field(created_at_rfc3339),
        // Same instant as a plain string: handy in the Firestore
        // console and as a fallback if the timestamp field is absent.
        "clientCreatedAt": string_field(created_at_rfc3339),
    })
}

/// Build the `fields` map for the callee's answer update (applied
/// with a `PATCH` + `updateMask`, so the offer fields are untouched).
pub fn build_answer_fields(answer_sdp_json: &str, callee_name: &str, updated_at_rfc3339: &str) -> Value {
    json!({
        "answer": string_field(answer_sdp_json),
        "calleeName": string_field(callee_name),
        "state": string_field("answered"),
        "updatedAt": timestamp_field(updated_at_rfc3339),
        "clientUpdatedAt": string_field(updated_at_rfc3339),
    })
}

/// Async Firestore signalling client for `webrtc_sessions`.
///
/// Requests carry no `Authorization` header unless an ID token was
/// supplied (see `--id-token` / `$FIREBASE_ID_TOKEN`); unauthenticated
/// calls then succeed only if the project's security rules allow
/// public access (Firestore test mode — the current state of the
/// `russ-8bb71` project, and why `README.MD` ships real rules for
/// this collection).
pub struct SignalingClient {
    config: FirebaseConfig,
    http: reqwest::Client,
    id_token: Option<String>,
}

impl SignalingClient {
    pub fn new(config: FirebaseConfig, id_token: Option<String>) -> Result<Self> {
        config.validate()?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("building HTTP client")?;
        Ok(Self {
            config,
            http,
            id_token: id_token.filter(|t| !t.trim().is_empty()),
        })
    }

    pub fn config(&self) -> &FirebaseConfig {
        &self.config
    }

    fn authed(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.id_token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    fn session_url(&self, session_id: &str) -> String {
        format!(
            "{}/{SESSIONS_COLLECTION}/{}",
            self.config.documents_base_url(),
            encode_segment(session_id),
        )
    }

    /// Publish a fresh offer. Fails if a session with this id already
    /// exists (`409 ALREADY_EXISTS`) so two callers can never silently
    /// overwrite each other's handshake — pick another `--session`.
    pub async fn create_session(
        &self,
        session_id: &str,
        offer_sdp_json: &str,
        caller_name: &str,
    ) -> Result<()> {
        let session_id = clean_required(session_id, "session id")?;
        let offer_sdp_json = clean_required(offer_sdp_json, "offer SDP")?;
        let caller_name = clean_required(caller_name, "caller name")?;
        let url = format!(
            "{}/{SESSIONS_COLLECTION}?documentId={}",
            self.config.documents_base_url(),
            encode_segment(&session_id),
        );
        let body = json!({
            "fields": build_offer_fields(&offer_sdp_json, &caller_name, &now_rfc3339()),
        });
        let response = self
            .authed(self.http.post(&url))
            .json(&body)
            .send()
            .await
            .context("sending offer document")?;
        if response.status() == reqwest::StatusCode::CONFLICT {
            bail!(
                "session '{session_id}' already exists (pick a different --session, or delete the old document in the Firebase console)"
            );
        }
        let _ = read_json_response(response, "create offer").await?;
        Ok(())
    }

    /// Fetch the current session document, or `None` when it does not
    /// exist yet (the callee polls this until the caller publishes).
    pub async fn get_session(&self, session_id: &str) -> Result<Option<Session>> {
        let session_id = clean_required(session_id, "session id")?;
        let response = self
            .authed(self.http.get(self.session_url(&session_id)))
            .send()
            .await
            .context("fetching session document")?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let document = read_json_response(response, "get session").await?;
        Ok(Some(parse_session_document(&document)))
    }

    /// Publish the callee's answer into an existing session document
    /// (partial `PATCH` via `updateMask`, leaving the offer intact).
    pub async fn set_answer(
        &self,
        session_id: &str,
        answer_sdp_json: &str,
        callee_name: &str,
    ) -> Result<()> {
        let session_id = clean_required(session_id, "session id")?;
        let answer_sdp_json = clean_required(answer_sdp_json, "answer SDP")?;
        let callee_name = clean_required(callee_name, "callee name")?;
        let url = format!(
            "{}?updateMask.fieldPaths=answer&updateMask.fieldPaths=calleeName&updateMask.fieldPaths=state&updateMask.fieldPaths=updatedAt&updateMask.fieldPaths=clientUpdatedAt",
            self.session_url(&session_id),
        );
        let body = json!({
            "fields": build_answer_fields(&answer_sdp_json, &callee_name, &now_rfc3339()),
        });
        let response = self
            .authed(self.http.patch(&url))
            .json(&body)
            .send()
            .await
            .context("publishing answer")?;
        let _ = read_json_response(response, "publish answer").await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_chat_firebase_project() {
        let cfg = FirebaseConfig::default();
        assert_eq!(cfg.project_id, "russ-8bb71");
        assert_eq!(cfg.database_id, "(default)");
        assert_eq!(
            cfg.api_key,
            "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM"
        );
        assert_eq!(
            cfg.documents_base_url(),
            "https://firestore.googleapis.com/v1/projects/russ-8bb71/databases/(default)/documents"
        );
    }

    #[test]
    fn env_overrides_apply_and_empty_values_are_ignored() {
        let cfg = FirebaseConfig::default().with_overrides(&[
            ("FIREBASE_PROJECT_ID".into(), "other-project".into()),
            ("FIRESTORE_DATABASE_ID".into(), "named-db".into()),
            ("FIREBASE_API_KEY".into(), "  ".into()),
            ("UNRELATED".into(), "x".into()),
        ]);
        assert_eq!(cfg.project_id, "other-project");
        assert_eq!(cfg.database_id, "named-db");
        // Blank override must not clobber the built-in default.
        assert_eq!(cfg.api_key, FirebaseConfig::default().api_key);
    }

    #[test]
    fn encode_segment_keeps_default_db_and_escapes_spaces() {
        assert_eq!(encode_segment("(default)"), "(default)");
        assert_eq!(encode_segment("my room"), "my%20room");
        assert_eq!(encode_segment("plain-id_1.2~x"), "plain-id_1.2~x");
    }

    #[test]
    fn sanitize_session_id_rejects_empty_and_fixes_reserved_shapes() {
        assert!(sanitize_session_id("   ").is_err());
        assert_eq!(sanitize_session_id("a/b").unwrap(), "a-b");
        assert_eq!(sanitize_session_id("..").unwrap(), "__");
        assert_eq!(sanitize_session_id("__x__").unwrap(), "___x__");
        assert_eq!(sanitize_session_id("demo").unwrap(), "demo");
    }

    #[test]
    fn offer_answer_fields_round_trip_through_parser() {
        let offer_fields = build_offer_fields("{\"sdp\":\"v=0...\"}", "Alice", "2026-12-14T00:00:00Z");
        let doc = json!({
            "name": "projects/p/databases/(default)/documents/webrtc_sessions/demo",
            "fields": offer_fields,
        });
        let session = parse_session_document(&doc);
        assert_eq!(session.offer, "{\"sdp\":\"v=0...\"}");
        assert_eq!(session.answer, "");
        assert_eq!(session.caller_name, "Alice");
        assert_eq!(session.state, "offered");

        // Simulate the answer PATCH merging into the same document.
        let mut merged = doc.clone();
        for (k, v) in build_answer_fields("{\"sdp\":\"v=1...\"}", "Bob", "2026-12-14T00:01:00Z")
            .as_object()
            .unwrap()
        {
            merged["fields"][k] = v.clone();
        }
        let answered = parse_session_document(&merged);
        assert_eq!(answered.answer, "{\"sdp\":\"v=1...\"}");
        assert_eq!(answered.callee_name, "Bob");
        assert_eq!(answered.state, "answered");
        // Offer side untouched by the answer update.
        assert_eq!(answered.offer, session.offer);
        assert_eq!(answered.caller_name, "Alice");
    }

    #[test]
    fn parse_missing_fields_yield_empty_session() {
        let session = parse_session_document(&json!({ "name": "x" }));
        assert_eq!(session, Session::default());
    }

    #[test]
    fn google_error_message_extracts_status_and_message() {
        let body = r#"{"error":{"code":403,"message":"Missing or insufficient permissions.","status":"PERMISSION_DENIED"}}"#;
        assert_eq!(
            google_error_message(body),
            "PERMISSION_DENIED: Missing or insufficient permissions."
        );
        assert_eq!(google_error_message("not json at all"), "not json at all");
    }

    #[test]
    fn validate_rejects_blank_project() {
        let mut cfg = FirebaseConfig::default();
        cfg.project_id = "  ".into();
        assert!(cfg.validate().is_err());
    }
}
