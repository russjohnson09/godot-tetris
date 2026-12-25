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

/// Current UTC time as an RFC 3339 string with microsecond
/// precision (`2026-12-14T12:34:56.123456Z`) — the format every
/// `createdAt`/`expiresAt` timestamp in a session document uses,
/// so plain lexicographic order matches chronological order within
/// that format (parsing helpers below exist for the cases where it
/// might not: same-second values with differing fractional digits).
pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)
}

/// Parse an RFC 3339 timestamp back into a UTC instant; `None` for
/// anything that is not a parseable timestamp.
pub fn parse_rfc3339_utc(value: &str) -> Option<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(value.trim())
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn format_rfc3339_utc(dt: &chrono::DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Micros, true)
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
/// `offered` → `answered`. `game_name`/`expires_at` are optional
/// lobby metadata a host may publish alongside the offer (written
/// by `checkers`, read by anyone listing open games to join; empty
/// on documents published without them, e.g. by the plain
/// `webrtc_firebase` CLI or before the fields existed).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    /// Document id (`checkers_XXXXXX` for checkers hosts), taken
    /// from the document's resource `name`; empty when the JSON
    /// carried no usable name (see [`parse_session_document`]).
    pub session_id: String,
    pub offer: String,
    pub answer: String,
    pub caller_name: String,
    pub callee_name: String,
    pub state: String,
    pub created_at: String,
    /// Optional human-readable game name shown in hosted-game
    /// lists (the `gameName` field); empty when unpublished.
    pub game_name: String,
    /// Optional join-by deadline (the `expiresAt` field); empty
    /// when unpublished — see [`session_is_expired`] for how a
    /// caller-supplied TTL substitutes for it on old documents.
    pub expires_at: String,
}

/// Parse one Firestore `Document` JSON object into a [`Session`].
/// Missing fields come back empty; the caller decides what "not yet
/// published" means for each side. The session id is the last path
/// segment of the document's resource `name`
/// (`…/documents/webrtc_sessions/{sessionId}`); a bare name without
/// a slash is used as-is.
pub fn parse_session_document(document: &Value) -> Session {
    let fields = document.get("fields").cloned().unwrap_or_else(|| json!({}));
    let session_id = document
        .get("name")
        .and_then(Value::as_str)
        .map(|name| name.rsplit('/').next().unwrap_or(name).to_string())
        .unwrap_or_default();
    Session {
        session_id,
        offer: field_as_string(&fields, "offer").unwrap_or_default(),
        answer: field_as_string(&fields, "answer").unwrap_or_default(),
        caller_name: field_as_string(&fields, "callerName").unwrap_or_default(),
        callee_name: field_as_string(&fields, "calleeName").unwrap_or_default(),
        state: field_as_string(&fields, "state").unwrap_or_default(),
        created_at: field_as_string(&fields, "createdAt").unwrap_or_default(),
        game_name: field_as_string(&fields, "gameName").unwrap_or_default(),
        expires_at: field_as_string(&fields, "expiresAt").unwrap_or_default(),
    }
}

/// Sort sessions newest first: by parsed `createdAt` instant
/// descending, falling back to the RFC 3339 string itself when a
/// timestamp does not parse (all writers emit one format, so the
/// fallback is only for hand-edited/legacy documents). Ties break
/// on session id descending, keeping the order deterministic.
pub fn sort_sessions_newest_first(sessions: &mut [Session]) {
    sessions.sort_by(|a, b| {
        let by_time = match (
            parse_rfc3339_utc(&a.created_at),
            parse_rfc3339_utc(&b.created_at),
        ) {
            (Some(ta), Some(tb)) => tb.cmp(&ta),
            _ => b.created_at.cmp(&a.created_at),
        };
        by_time.then_with(|| b.session_id.cmp(&a.session_id))
    });
}

/// Whether a session's join-by deadline has passed at `now_rfc3339`.
/// The deadline is the published `expiresAt` when present;
/// otherwise `createdAt + fallback_ttl` — so documents published
/// before `expiresAt` existed still age out after the same window
/// new hosts advertise. A session with no parseable deadline at
/// all is *not* expired (unknown age stays joinable; the handshake
/// timeout on the joining side still bounds a dead offer).
pub fn session_is_expired(session: &Session, now_rfc3339: &str, fallback_ttl: Duration) -> bool {
    let expiry = if !session.expires_at.trim().is_empty() {
        parse_rfc3339_utc(&session.expires_at)
    } else {
        parse_rfc3339_utc(&session.created_at).and_then(|created| {
            created.checked_add_signed(chrono::Duration::from_std(fallback_ttl).ok()?)
        })
    };
    let Some(expiry) = expiry else {
        return false;
    };
    match parse_rfc3339_utc(now_rfc3339) {
        Some(now) => now >= expiry,
        // Unparseable "now" (should not happen with `now_rfc3339`):
        // fall back to comparing the formatted instants as strings.
        None => now_rfc3339 >= format_rfc3339_utc(&expiry).as_str(),
    }
}

/// Build the `fields` map for a fresh session document carrying the
/// caller's offer. `answer`/`calleeName` start empty and are filled
/// in by [`SignalingClient::set_answer`].
pub fn build_offer_fields(
    offer_sdp_json: &str,
    caller_name: &str,
    created_at_rfc3339: &str,
) -> Value {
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

/// Like [`build_offer_fields`], plus optional lobby metadata: a
/// human-readable `gameName` string and an `expiresAt` timestamp
/// (join-by deadline). Empty values are still written for
/// `gameName` (a plain string field), but an empty `expiresAt` is
/// omitted entirely — an empty timestampValue would be invalid.
pub fn build_offer_fields_with_metadata(
    offer_sdp_json: &str,
    caller_name: &str,
    created_at_rfc3339: &str,
    game_name: &str,
    expires_at_rfc3339: &str,
) -> Value {
    let mut fields = build_offer_fields(offer_sdp_json, caller_name, created_at_rfc3339)
        .as_object()
        .cloned()
        .unwrap_or_default();
    fields.insert("gameName".to_string(), string_field(game_name));
    if !expires_at_rfc3339.trim().is_empty() {
        fields.insert("expiresAt".to_string(), timestamp_field(expires_at_rfc3339));
    }
    Value::Object(fields)
}

/// Build the `structuredQuery` body for listing sessions newest
/// first (`runQuery` against the `webrtc_sessions` collection).
/// Deliberately a bare `orderBy createdAt DESCENDING` + `limit`
/// with **no `where` clause**: equality on `state` combined with
/// ordering by a different field would need a composite index
/// created in the console, while a single-field order uses the
/// automatic single-field index. Callers filter the returned page
/// client-side (session-id prefix, still-unanswered, unexpired).
pub fn build_list_sessions_query_body(limit: i64) -> Value {
    json!({
        "structuredQuery": {
            "from": [{ "collectionId": SESSIONS_COLLECTION }],
            "orderBy": [{
                "field": { "fieldPath": "createdAt" },
                "direction": "DESCENDING",
            }],
            "limit": limit,
        }
    })
}

/// Parse a `runQuery` response (an array of `{document: …}`
/// entries, as returned newest-first by
/// [`build_list_sessions_query_body`]) into sessions. Entries
/// without a document are skipped.
pub fn parse_sessions_query_response(value: &Value) -> Vec<Session> {
    let Some(entries) = value.as_array() else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| entry.get("document"))
        .map(parse_session_document)
        .collect()
}

/// Build the `fields` map for the callee's answer update (applied
/// with a `PATCH` + `updateMask`, so the offer fields are untouched).
pub fn build_answer_fields(
    answer_sdp_json: &str,
    callee_name: &str,
    updated_at_rfc3339: &str,
) -> Value {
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

/// Build the shared async HTTP client. Root certificates come from
/// the bundled Mozilla CA set (`webpki-root-certs`), not reqwest's
/// default `rustls-platform-verifier`: its Android backend needs a
/// companion Kotlin component (a Gradle-bundled AAR) plus JVM
/// initialization that a stock Godot export never provides, so every
/// Firestore request failed on the Android APK before it reached
/// Firebase. Same reasoning as `chat_firebase`'s `http_client`.
fn http_client() -> Result<reqwest::Client> {
    let mut roots = Vec::with_capacity(webpki_root_certs::TLS_SERVER_ROOT_CERTS.len());
    for cert in webpki_root_certs::TLS_SERVER_ROOT_CERTS {
        roots.push(
            reqwest::Certificate::from_der(cert.as_ref())
                .context("decoding a bundled Mozilla root certificate")?,
        );
    }
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .tls_certs_only(roots)
        .build()
        .context("building HTTP client")
}

impl SignalingClient {
    pub fn new(config: FirebaseConfig, id_token: Option<String>) -> Result<Self> {
        config.validate()?;
        let http = http_client()?;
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
        self.create_session_with_fields(session_id, offer_sdp_json, caller_name, "", None)
            .await
    }

    /// Publish a fresh offer with lobby metadata: an optional
    /// human-readable `gameName` for hosted-game lists and, when
    /// `ttl` is given, an `expiresAt` deadline of
    /// `createdAt + ttl` (both timestamps taken from one clock
    /// reading, so the pair is always consistent). See
    /// [`build_offer_fields_with_metadata`]; fails on an existing
    /// session id exactly like [`Self::create_session`].
    pub async fn create_session_with_metadata(
        &self,
        session_id: &str,
        offer_sdp_json: &str,
        caller_name: &str,
        game_name: &str,
        ttl: Option<Duration>,
    ) -> Result<()> {
        self.create_session_with_fields(session_id, offer_sdp_json, caller_name, game_name, ttl)
            .await
    }

    async fn create_session_with_fields(
        &self,
        session_id: &str,
        offer_sdp_json: &str,
        caller_name: &str,
        game_name: &str,
        ttl: Option<Duration>,
    ) -> Result<()> {
        let session_id = clean_required(session_id, "session id")?;
        let offer_sdp_json = clean_required(offer_sdp_json, "offer SDP")?;
        let caller_name = clean_required(caller_name, "caller name")?;
        let created_at = now_rfc3339();
        let expires_at = match (ttl, parse_rfc3339_utc(&created_at)) {
            (Some(ttl), Some(created)) => chrono::Duration::from_std(ttl)
                .ok()
                .and_then(|delta| created.checked_add_signed(delta))
                .map(|expiry| format_rfc3339_utc(&expiry))
                .unwrap_or_default(),
            _ => String::new(),
        };
        let url = format!(
            "{}/{SESSIONS_COLLECTION}?documentId={}",
            self.config.documents_base_url(),
            encode_segment(&session_id),
        );
        let body = json!({
            "fields": build_offer_fields_with_metadata(
                &offer_sdp_json,
                &caller_name,
                &created_at,
                game_name,
                &expires_at,
            ),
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

    /// List the newest `limit` sessions in the collection (one
    /// `runQuery` page, `createdAt` descending — see
    /// [`build_list_sessions_query_body`] for why there is no
    /// server-side filter). The returned sessions are re-sorted
    /// newest first client-side as a belt-and-braces measure, so
    /// callers can rely on the order even if a future writer
    /// stamps a non-standard `createdAt`. This is the discovery
    /// half of hosted-game lobbies: filter for the session ids,
    /// unanswered offers and deadlines you care about.
    pub async fn list_sessions_newest_first(&self, limit: i64) -> Result<Vec<Session>> {
        if limit <= 0 {
            bail!("limit must be positive");
        }
        let url = format!("{}:runQuery", self.config.documents_base_url());
        let response = self
            .authed(
                self.http
                    .post(&url)
                    .json(&build_list_sessions_query_body(limit)),
            )
            .send()
            .await
            .context("listing sessions")?;
        let value = read_json_response(response, "list sessions").await?;
        let mut sessions = parse_sessions_query_response(&value);
        sort_sessions_newest_first(&mut sessions);
        Ok(sessions)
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
        assert_eq!(cfg.api_key, "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM");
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
    fn http_client_builds_with_bundled_mozilla_roots() {
        // Exercises the tls_certs_only path (`http_client`): the
        // bundled Mozilla DER roots must all decode and the builder
        // must accept them — the check that would have caught the
        // Android rustls-platform-verifier breakage (its JVM
        // component is absent from a stock Godot APK).
        let client = SignalingClient::new(FirebaseConfig::default(), None);
        assert!(client.is_ok());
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
        let offer_fields =
            build_offer_fields("{\"sdp\":\"v=0...\"}", "Alice", "2026-12-14T00:00:00Z");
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
    fn parse_missing_fields_yield_empty_session_except_the_id() {
        // The id still comes from the resource name.
        let session = parse_session_document(&json!({ "name": "x" }));
        assert_eq!(
            session,
            Session {
                session_id: "x".to_string(),
                ..Session::default()
            }
        );
        assert_eq!(parse_session_document(&json!({})), Session::default());
    }

    #[test]
    fn offer_fields_with_metadata_carry_game_name_and_expiry() {
        let fields = build_offer_fields_with_metadata(
            "{\"sdp\":\"v=0...\"}",
            "Alice",
            "2026-12-14T00:00:00.000000Z",
            "Brave Harbor",
            "2026-12-14T00:30:00.000000Z",
        );
        assert_eq!(fields["gameName"], json!({ "stringValue": "Brave Harbor" }));
        assert_eq!(
            fields["expiresAt"],
            json!({ "timestampValue": "2026-12-14T00:30:00.000000Z" })
        );
        // The plain builder writes neither field (an empty
        // timestampValue would be invalid, and the metadata
        // builder is explicit about what it adds).
        let plain = build_offer_fields("{\"sdp\":\"v=0...\"}", "Alice", "2026-12-14T00:00:00Z");
        assert!(plain.get("gameName").is_none());
        assert!(plain.get("expiresAt").is_none());
    }

    #[test]
    fn list_query_body_orders_newest_first_without_a_where_clause() {
        let body = build_list_sessions_query_body(100);
        let query = &body["structuredQuery"];
        assert_eq!(query["from"][0]["collectionId"], SESSIONS_COLLECTION);
        assert_eq!(query["orderBy"][0]["field"]["fieldPath"], "createdAt");
        assert_eq!(query["orderBy"][0]["direction"], "DESCENDING");
        assert_eq!(query["limit"], 100);
        // No filter: equality + foreign-field order would need a
        // composite index; filtering happens client-side instead.
        assert!(query.get("where").is_none());
    }

    #[test]
    fn parse_query_response_reads_documents_and_session_ids() {
        let value = json!([
            { "document": {
                "name": "projects/p/databases/(default)/documents/webrtc_sessions/checkers_NEW",
                "fields": {
                    "offer": { "stringValue": "o2" },
                    "callerName": { "stringValue": "Alice" },
                    "state": { "stringValue": "offered" },
                    "gameName": { "stringValue": "Brave Harbor" },
                    "createdAt": { "timestampValue": "2026-12-14T00:01:00Z" }
                }
            } },
            { "readTime": "2026-12-14T00:02:00Z" },
            { "document": {
                "name": "projects/p/databases/(default)/documents/webrtc_sessions/checkers_OLD",
                "fields": {
                    "offer": { "stringValue": "o1" },
                    "createdAt": { "timestampValue": "2026-12-14T00:00:00Z" },
                    "expiresAt": { "timestampValue": "2026-12-14T00:30:00Z" }
                }
            } }
        ]);
        let sessions = parse_sessions_query_response(&value);
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].session_id, "checkers_NEW");
        assert_eq!(sessions[0].game_name, "Brave Harbor");
        assert_eq!(sessions[0].caller_name, "Alice");
        assert_eq!(sessions[1].session_id, "checkers_OLD");
        assert_eq!(sessions[1].expires_at, "2026-12-14T00:30:00Z");
        // A non-array response parses to nothing rather than failing.
        assert!(parse_sessions_query_response(&json!({})).is_empty());
    }

    #[test]
    fn sort_newest_first_orders_by_created_at_then_session_id() {
        let mut sessions = vec![
            Session {
                session_id: "checkers_B".into(),
                created_at: "2026-12-14T00:00:00.000000Z".into(),
                ..Session::default()
            },
            Session {
                session_id: "checkers_C".into(),
                created_at: "2026-12-14T00:01:00.000000Z".into(),
                ..Session::default()
            },
            Session {
                session_id: "checkers_A".into(),
                created_at: "2026-12-14T00:00:00.000000Z".into(),
                ..Session::default()
            },
        ];
        sort_sessions_newest_first(&mut sessions);
        let ids: Vec<&str> = sessions.iter().map(|s| s.session_id.as_str()).collect();
        assert_eq!(ids, ["checkers_C", "checkers_B", "checkers_A"]);
    }

    #[test]
    fn expiry_uses_expires_at_then_created_plus_fallback_ttl() {
        let ttl = Duration::from_secs(120);
        let published = Session {
            created_at: "2026-12-14T00:00:00.000000Z".into(),
            expires_at: "2026-12-14T00:30:00.000000Z".into(),
            ..Session::default()
        };
        // Inside the published deadline: open. At/past it: expired,
        // even though created+120s would have expired much earlier.
        assert!(!session_is_expired(
            &published,
            "2026-12-14T00:05:00.000000Z",
            ttl
        ));
        assert!(session_is_expired(
            &published,
            "2026-12-14T00:30:00.000000Z",
            ttl
        ));

        // Legacy document without expiresAt ages out at created+ttl.
        let legacy = Session {
            expires_at: String::new(),
            ..published.clone()
        };
        assert!(!session_is_expired(
            &legacy,
            "2026-12-14T00:01:59.000000Z",
            ttl
        ));
        assert!(session_is_expired(
            &legacy,
            "2026-12-14T00:02:00.000000Z",
            ttl
        ));

        // No parseable deadline at all: never treated as expired.
        let undated = Session::default();
        assert!(!session_is_expired(
            &undated,
            "2026-12-14T00:02:00.000000Z",
            ttl
        ));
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
        let cfg = FirebaseConfig {
            project_id: "  ".into(),
            ..Default::default()
        };
        assert!(cfg.validate().is_err());
    }
}
