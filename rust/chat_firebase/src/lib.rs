//! Cloud Firestore chat client (`chat_firebase` library + CLI).
//!
//! Talks to Firestore and Firebase Auth over their plain HTTPS REST
//! APIs with a blocking `reqwest` client — there is no official Rust
//! Firebase SDK comparable to the JavaScript/Android ones, and the
//! REST API needs no service-account key, emulator, or native SDK.
//! See `README.MD` in this directory for the full technical write-up:
//! data model, authentication flow, security rules, and limitations.
//!
//! Data model (mirrors `rust/sqlite_chat`'s rooms + messages tables):
//!
//! ```text
//! rooms/{roomId}                     { name, createdAt }
//! rooms/{roomId}/messages/{autoId}   { room, sender, senderId,
//!                                      message, createdAt, clientCreatedAt }
//! ```
//!
//! Using a subcollection per room (instead of filtering one flat
//! `messages` collection by a `room` field) means listing a room is a
//! single-field `orderBy createdAt` query and needs no composite
//! Firestore index.

use anyhow::{bail, Context, Result};
use chrono::{SecondsFormat, Utc};
use serde_json::{json, Value};
use std::time::Duration;

pub const DEFAULT_ROOM: &str = "general";
pub const ROOMS_COLLECTION: &str = "rooms";
pub const MESSAGES_COLLECTION: &str = "messages";

const FIRESTORE_BASE: &str = "https://firestore.googleapis.com/v1";
const IDENTITY_TOOLKIT_BASE: &str = "https://identitytoolkit.googleapis.com/v1";
const SECURE_TOKEN_URL: &str = "https://securetoken.googleapis.com/v1/token";

/// Firebase web-app configuration for the project in `IMPLEMENT.MD`.
///
/// The `apiKey` in a Firebase web config is a public identifier, not a
/// secret: Google documents it as safe to embed in client apps. What
/// actually authorizes access is the signed-in user's ID token plus
/// the project's Firestore security rules. Every field can be
/// overridden with environment variables (see [`FirebaseConfig::from_env`]).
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
        // Values copied from the `firebaseConfig` object in IMPLEMENT.MD.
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
    /// environment overrides documented in `README.MD`.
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
/// kept literal, matching Google's own REST examples.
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

/// Turn a display room name into a legal Firestore document id.
///
/// Document ids cannot contain `/`, cannot be `.` or `..`, and cannot
/// match `__.*__`. Slashes become `-`; the reserved shapes get `_`
/// substitutions / a-prefixes. The original name is always stored in
/// the document's `name`/`room` field, so nothing is lost except in
/// the rare collision where two names sanitize to the same id
/// (e.g. `a/b` and `a-b`) — see `README.MD`.
pub fn sanitize_room_id(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        bail!("room must not be empty");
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    /// Firestore document id (last segment of the resource name).
    pub id: String,
    pub room: String,
    pub sender: String,
    /// Firebase Auth `localId` of the signed-in sender, or empty when
    /// the message was sent without a session. Informational only —
    /// `sender` is the display name typed by the user.
    pub sender_id: String,
    pub message: String,
    /// RFC 3339 timestamp string (`createdAt` timestampValue).
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatRoom {
    /// Firestore document id (sanitized room name).
    pub id: String,
    /// Display name as entered by users.
    pub name: String,
    pub created_at: String,
}

/// A signed-in Firebase Auth session, as returned by the Identity
/// Toolkit REST API. `id_token` expires after about an hour; use
/// `refresh_token` with [`FirestoreClient::refresh_session`] to get a
/// fresh one. Treat both tokens as secrets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSession {
    pub id_token: String,
    pub refresh_token: Option<String>,
    /// Firebase Auth user id (`localId` / `user_id`).
    pub local_id: String,
    pub email: Option<String>,
    pub expires_in_secs: u64,
}

/// Firestore REST requests carry a typed `Value` wrapper per field:
/// `{"stringValue": "..."}`, `{"timestampValue": "..."}`, …
fn string_field(value: &str) -> Value {
    json!({ "stringValue": value })
}

fn timestamp_field(value: &str) -> Value {
    json!({ "timestampValue": value })
}

/// Build the `fields` map for a new message document.
pub fn build_message_fields(
    room: &str,
    sender: &str,
    sender_id: &str,
    message: &str,
    created_at_rfc3339: &str,
) -> Value {
    json!({
        "room": string_field(room),
        "sender": string_field(sender),
        "senderId": string_field(sender_id),
        "message": string_field(message),
        "createdAt": timestamp_field(created_at_rfc3339),
        // Same instant as a plain string: handy in the Firestore
        // console and as a fallback if the timestamp field is absent.
        "clientCreatedAt": string_field(created_at_rfc3339),
    })
}

/// Build the `structuredQuery` body for `runQuery`: newest `limit`
/// messages of one room. Single-field order, so no composite index.
pub fn build_run_query_body(limit: i64) -> Value {
    json!({
        "structuredQuery": {
            "from": [{ "collectionId": MESSAGES_COLLECTION }],
            "orderBy": [{
                "field": { "fieldPath": "createdAt" },
                "direction": "DESCENDING",
            }],
            "limit": limit,
        }
    })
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

fn document_id(document: &Value) -> String {
    document
        .get("name")
        .and_then(Value::as_str)
        .and_then(|name| name.rsplit('/').next())
        .unwrap_or_default()
        .to_string()
}

/// Parse one Firestore `Document` JSON object into a [`ChatMessage`].
pub fn parse_message_document(document: &Value) -> ChatMessage {
    let fields = document.get("fields").cloned().unwrap_or_else(|| json!({}));
    let created_at = field_as_string(&fields, "createdAt")
        .or_else(|| field_as_string(&fields, "clientCreatedAt"))
        .or_else(|| {
            document
                .get("createTime")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default();
    ChatMessage {
        id: document_id(document),
        room: field_as_string(&fields, "room").unwrap_or_default(),
        sender: field_as_string(&fields, "sender").unwrap_or_default(),
        sender_id: field_as_string(&fields, "senderId").unwrap_or_default(),
        message: field_as_string(&fields, "message").unwrap_or_default(),
        created_at,
    }
}

/// Parse one Firestore `Document` JSON object into a [`ChatRoom`].
pub fn parse_room_document(document: &Value) -> ChatRoom {
    let fields = document.get("fields").cloned().unwrap_or_else(|| json!({}));
    let id = document_id(document);
    ChatRoom {
        name: field_as_string(&fields, "name").unwrap_or_else(|| id.clone()),
        created_at: field_as_string(&fields, "createdAt")
            .or_else(|| {
                document
                    .get("createTime")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or_default(),
        id,
    }
}

/// Parse an Identity Toolkit / Secure Token JSON response.
pub fn parse_auth_response(value: &Value) -> Result<AuthSession> {
    let id_token = value
        .get("idToken")
        .or_else(|| value.get("id_token"))
        .and_then(Value::as_str)
        .context("auth response has no idToken")?
        .to_string();
    let local_id = value
        .get("localId")
        .or_else(|| value.get("user_id"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let expires_in_secs = value
        .get("expiresIn")
        .or_else(|| value.get("expires_in"))
        .and_then(|v| match v {
            Value::String(s) => s.parse::<u64>().ok(),
            Value::Number(n) => n.as_u64(),
            _ => None,
        })
        .unwrap_or(3600);
    Ok(AuthSession {
        id_token,
        refresh_token: value
            .get("refreshToken")
            .or_else(|| value.get("refresh_token"))
            .and_then(Value::as_str)
            .map(str::to_string),
        local_id,
        email: value
            .get("email")
            .and_then(Value::as_str)
            .map(str::to_string),
        expires_in_secs,
    })
}

/// Extract `"PERMISSION_DENIED: Missing or insufficient permissions."`
/// style text from a Google API error body, falling back to a
/// truncated raw body. Never call this on a URL: Identity Toolkit
/// URLs carry `?key=…`.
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

/// Whether a token-refresh failure is *terminal* for the stored
/// refresh token — Firebase will never mint tokens from it again,
/// so the saved copy must be deleted and the user asked to sign
/// in again. These are the Secure Token error codes documented
/// for the refresh exchange (`TOKEN_EXPIRED`,
/// `INVALID_REFRESH_TOKEN` — also what a password-reset-revoked
/// token surfaces as — `USER_DISABLED`, `USER_NOT_FOUND`,
/// `PROJECT_NUMBER_MISMATCH`). Anything else (network errors,
/// 5xx, timeouts) is treated as transient by callers: the stored
/// token is kept and the refresh retried later. The check is a
/// substring match on the error text because
/// [`google_error_message`] renders failures as
/// `"<CODE>: <message>"`.
pub fn refresh_token_error_is_terminal(error: &str) -> bool {
    const TERMINAL_CODES: &[&str] = &[
        "TOKEN_EXPIRED",
        "INVALID_REFRESH_TOKEN",
        "USER_DISABLED",
        "USER_NOT_FOUND",
        "PROJECT_NUMBER_MISMATCH",
    ];
    TERMINAL_CODES.iter().any(|code| error.contains(code))
}

fn read_json_response(response: reqwest::blocking::Response, context: &str) -> Result<Value> {
    let status = response.status();
    let text = response.text().context("reading response body")?;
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

/// Blocking Firestore + Firebase Auth client.
///
/// Calls are made without an `Authorization` header until
/// [`FirestoreClient::with_id_token`] / a sign-in method supplies one;
/// unauthenticated calls then succeed only if the project's security
/// rules allow public access (Firestore test mode). See `README.MD`.
pub struct FirestoreClient {
    config: FirebaseConfig,
    http: reqwest::blocking::Client,
    id_token: Option<String>,
    user_id: String,
}

/// Build the shared blocking HTTP client. Root certificates come
/// from the bundled Mozilla CA set (`webpki-root-certs`), not
/// reqwest's default `rustls-platform-verifier`: its Android backend
/// needs a companion Kotlin component (a Gradle-bundled AAR) plus
/// JVM initialization that a stock Godot export never provides, so
/// every request — sign-in included — failed on the Android APK
/// before it reached Firebase. Bundled roots keep verification
/// pure-Rust and identical on every OS.
fn http_client() -> Result<reqwest::blocking::Client> {
    let mut roots = Vec::with_capacity(webpki_root_certs::TLS_SERVER_ROOT_CERTS.len());
    for cert in webpki_root_certs::TLS_SERVER_ROOT_CERTS {
        roots.push(
            reqwest::Certificate::from_der(cert.as_ref())
                .context("decoding a bundled Mozilla root certificate")?,
        );
    }
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .tls_certs_only(roots)
        .build()
        .context("building HTTP client")
}

impl FirestoreClient {
    pub fn new(config: FirebaseConfig) -> Result<Self> {
        config.validate()?;
        let http = http_client()?;
        Ok(Self {
            config,
            http,
            id_token: None,
            user_id: String::new(),
        })
    }

    pub fn config(&self) -> &FirebaseConfig {
        &self.config
    }

    /// Signed-in user's Firebase Auth uid, or empty if unknown /
    /// not signed in through this client.
    pub fn user_id(&self) -> &str {
        &self.user_id
    }

    /// Attach an already-obtained Firebase ID token (e.g. minted by a
    /// web/app sign-in, including Google sign-in). Tokens expire after
    /// about an hour.
    pub fn with_id_token(mut self, token: impl Into<String>) -> Self {
        self.id_token = Some(token.into());
        self
    }

    /// Adopt a session returned by one of the sign-in methods.
    pub fn with_session(mut self, session: &AuthSession) -> Self {
        self.id_token = Some(session.id_token.clone());
        self.user_id = session.local_id.clone();
        self
    }

    fn account_url(&self, action: &str) -> String {
        format!(
            "{IDENTITY_TOOLKIT_BASE}/accounts:{action}?key={}",
            encode_segment(&self.config.api_key)
        )
    }

    fn authed(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        match &self.id_token {
            Some(token) if !token.trim().is_empty() => request.bearer_auth(token),
            _ => request,
        }
    }

    fn post_auth(&mut self, action: &str, body: Value) -> Result<AuthSession> {
        // Note: the URL contains ?key=<apiKey>; the public apiKey is
        // not a secret, but error messages deliberately use only the
        // action name, never the URL.
        let response = self
            .http
            .post(self.account_url(action))
            .json(&body)
            .send()
            .with_context(|| format!("sending Firebase Auth {action} request"))?;
        let session = parse_auth_response(&read_json_response(
            response,
            &format!("Firebase Auth {action}"),
        )?)?;
        self.id_token = Some(session.id_token.clone());
        self.user_id = session.local_id.clone();
        Ok(session)
    }

    /// Sign in an existing email/password account. The provider must
    /// be enabled in the Firebase console first (see `README.MD`).
    pub fn sign_in_with_email(&mut self, email: &str, password: &str) -> Result<AuthSession> {
        let email = clean_required(email, "email")?;
        let password = clean_required(password, "password")?;
        self.post_auth(
            "signInWithPassword",
            json!({ "email": email, "password": password, "returnSecureToken": true }),
        )
    }

    /// Create a new email/password account and sign in as it.
    pub fn sign_up_with_email(&mut self, email: &str, password: &str) -> Result<AuthSession> {
        let email = clean_required(email, "email")?;
        let password = clean_required(password, "password")?;
        self.post_auth(
            "signUp",
            json!({ "email": email, "password": password, "returnSecureToken": true }),
        )
    }

    /// Sign in anonymously. Requires the Anonymous provider to be
    /// enabled in the console; each call creates a fresh anonymous
    /// user (the new refresh token is the only handle to it — store
    /// it if the identity must survive restarts).
    pub fn sign_in_anonymously(&mut self) -> Result<AuthSession> {
        self.post_auth("signUp", json!({ "returnSecureToken": true }))
    }

    /// Link an email/password credential to the account behind
    /// `id_token` (typically an anonymous session's ID token),
    /// upgrading it in place — the REST equivalent of the client
    /// SDKs' `linkWithCredential`. The account keeps its `localId`,
    /// so hosted games/rooms owned by the anonymous uid carry over.
    /// Fails with `EMAIL_EXISTS` when the address already belongs
    /// to another account; the caller should offer a normal sign-in
    /// instead. The response may omit `refreshToken` — the caller
    /// keeps its existing one in that case.
    pub fn link_email_password(
        &mut self,
        id_token: &str,
        email: &str,
        password: &str,
    ) -> Result<AuthSession> {
        let id_token = clean_required(id_token, "id token")?;
        let email = clean_required(email, "email")?;
        let password = clean_required(password, "password")?;
        self.post_auth(
            "update",
            json!({
                "idToken": id_token,
                "email": email,
                "password": password,
                "returnSecureToken": true,
            }),
        )
    }

    /// Exchange a refresh token for a fresh ID token
    /// (`POST https://securetoken.googleapis.com/v1/token`).
    pub fn refresh_session(&mut self, refresh_token: &str) -> Result<AuthSession> {
        let refresh_token = clean_required(refresh_token, "refresh token")?;
        let url = format!("{SECURE_TOKEN_URL}?key={}", self.config.api_key);
        let response = self
            .http
            .post(url)
            .form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token.as_str()),
            ])
            .send()
            .context("sending token refresh request")?;
        let session = parse_auth_response(&read_json_response(response, "token refresh")?)?;
        self.id_token = Some(session.id_token.clone());
        if !session.local_id.is_empty() {
            self.user_id = session.local_id.clone();
        }
        Ok(session)
    }

    fn room_url(&self, room_id: &str) -> String {
        format!(
            "{}/{}/{room_id}",
            self.config.documents_base_url(),
            ROOMS_COLLECTION,
            room_id = encode_segment(room_id),
        )
    }

    fn messages_url(&self, room_id: &str) -> String {
        format!("{}/{MESSAGES_COLLECTION}", self.room_url(room_id))
    }

    /// Create the room document if it does not exist yet. Returns
    /// `true` when this call created it; an existing room
    /// (`409 ALREADY_EXISTS`) is not an error.
    pub fn ensure_room(&self, room: &str) -> Result<ChatRoom> {
        let name = clean_required(room, "room")?;
        let room_id = sanitize_room_id(&name)?;
        let now = now_rfc3339();
        let url = format!(
            "{}/{}?documentId={}",
            self.config.documents_base_url(),
            ROOMS_COLLECTION,
            encode_segment(&room_id),
        );
        let body = json!({
            "fields": {
                "name": string_field(&name),
                "createdAt": timestamp_field(&now),
            }
        });
        let response = self
            .authed(self.http.post(&url).json(&body))
            .send()
            .context("creating room document")?;
        if response.status().as_u16() == 409 {
            return Ok(ChatRoom {
                id: room_id,
                name,
                created_at: String::new(),
            });
        }
        let document = read_json_response(response, "create room")?;
        let mut parsed = parse_room_document(&document);
        if parsed.name.is_empty() {
            parsed = ChatRoom {
                id: room_id,
                name,
                created_at: now,
            };
        }
        Ok(parsed)
    }

    /// Send `message` as `sender` to `room`, creating the room first
    /// if needed (Firestore assigns the message document id).
    pub fn send_message(&self, room: &str, sender: &str, message: &str) -> Result<ChatMessage> {
        let room_name = clean_required(room, "room")?;
        let sender = clean_required(sender, "username")?;
        let message = clean_required(message, "message")?;
        let room_doc = self.ensure_room(&room_name)?;
        let room_id = sanitize_room_id(&room_name)?;
        let body = json!({
            "fields": build_message_fields(
                &room_name,
                &sender,
                &self.user_id,
                &message,
                &now_rfc3339(),
            )
        });
        let response = self
            .authed(self.http.post(self.messages_url(&room_id)).json(&body))
            .send()
            .context("creating message document")?;
        let document = read_json_response(response, "send message")?;
        let mut parsed = parse_message_document(&document);
        if parsed.room.is_empty() {
            parsed.room = room_name;
        }
        if parsed.id.is_empty() {
            parsed.id = room_doc.id.clone();
        }
        Ok(parsed)
    }

    /// The most recent `limit` messages in `room`, oldest first.
    /// Unlike `sqlite_chat`, listing does not create the room: asking
    /// for a missing room simply returns no messages.
    pub fn list_messages(&self, room: &str, limit: i64) -> Result<Vec<ChatMessage>> {
        let room = clean_required(room, "room")?;
        if limit <= 0 {
            bail!("limit must be positive");
        }
        let room_id = sanitize_room_id(&room)?;
        let url = format!("{}:runQuery", self.room_url(&room_id));
        let response = self
            .authed(self.http.post(&url).json(&build_run_query_body(limit)))
            .send()
            .context("running messages query")?;
        let value = read_json_response(response, "list messages")?;
        let entries = value
            .as_array()
            .context("runQuery response is not an array")?;
        let mut messages: Vec<ChatMessage> = entries
            .iter()
            .filter_map(|entry| entry.get("document"))
            .map(parse_message_document)
            .collect();
        // Queried newest-first (DESCENDING limit = the most recent
        // ones); present oldest-first for display, like sqlite_chat.
        messages.reverse();
        Ok(messages)
    }

    /// Room display names from the `rooms` collection (first page,
    /// up to 100 rooms — see the pagination note in `README.MD`).
    pub fn list_rooms(&self) -> Result<Vec<ChatRoom>> {
        let url = format!(
            "{}/{}?pageSize=100",
            self.config.documents_base_url(),
            ROOMS_COLLECTION,
        );
        let response = self
            .authed(self.http.get(&url))
            .send()
            .context("listing rooms")?;
        let value = read_json_response(response, "list rooms")?;
        let documents = value.get("documents").and_then(Value::as_array);
        Ok(match documents {
            Some(documents) => documents.iter().map(parse_room_document).collect(),
            None => Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_implement_md() {
        let config = FirebaseConfig::default();
        assert_eq!(config.project_id, "russ-8bb71");
        assert_eq!(config.api_key, "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM");
        assert_eq!(config.auth_domain, "russ-8bb71.firebaseapp.com");
        assert_eq!(config.database_id, "(default)");
        assert_eq!(config.storage_bucket, "russ-8bb71.firebasestorage.app");
        assert_eq!(config.messaging_sender_id, "773172484876");
        assert_eq!(config.app_id, "1:773172484876:web:43c6177745ed1d7a784729");
        config.validate().unwrap();
    }

    #[test]
    fn http_client_builds_with_bundled_mozilla_roots() {
        // Exercises the tls_certs_only path (`http_client`): the
        // bundled Mozilla DER roots must all decode and the builder
        // must accept them — the check that would have caught the
        // Android rustls-platform-verifier breakage (its JVM
        // component is absent from a stock Godot APK).
        let client = FirestoreClient::new(FirebaseConfig::default());
        assert!(client.is_ok());
    }

    #[test]
    fn env_overrides_apply_and_ignore_empty_values() {
        let config = FirebaseConfig::default().with_overrides(&[
            (
                "FIREBASE_PROJECT_ID".to_string(),
                "other-project".to_string(),
            ),
            ("FIREBASE_API_KEY".to_string(), "  ".to_string()),
            ("FIRESTORE_DATABASE_ID".to_string(), "chatdb".to_string()),
            ("UNRELATED".to_string(), "x".to_string()),
        ]);
        assert_eq!(config.project_id, "other-project");
        assert_eq!(config.database_id, "chatdb");
        assert_eq!(config.api_key, FirebaseConfig::default().api_key);
    }

    #[test]
    fn documents_base_url_uses_project_and_database() {
        assert_eq!(
            FirebaseConfig::default().documents_base_url(),
            "https://firestore.googleapis.com/v1/projects/russ-8bb71/databases/(default)/documents"
        );
    }

    #[test]
    fn percent_encoding_covers_spaces_and_utf8() {
        assert_eq!(encode_segment("my room"), "my%20room");
        assert_eq!(encode_segment("café"), "caf%C3%A9");
        assert_eq!(encode_segment("(default)"), "(default)");
        assert_eq!(encode_segment("a/b"), "a%2Fb");
    }

    #[test]
    fn sanitize_room_id_handles_reserved_shapes() {
        assert_eq!(sanitize_room_id("general").unwrap(), "general");
        assert_eq!(sanitize_room_id("  my room ").unwrap(), "my room");
        assert_eq!(sanitize_room_id("a/b").unwrap(), "a-b");
        assert_eq!(sanitize_room_id(".").unwrap(), "_");
        assert_eq!(sanitize_room_id("..").unwrap(), "__");
        assert_eq!(sanitize_room_id("__name__").unwrap(), "___name__");
        assert!(sanitize_room_id("   ").is_err());
    }

    #[test]
    fn message_fields_use_typed_firestore_values() {
        let fields =
            build_message_fields("general", "Alice", "uid1", "hello", "2026-12-14T00:00:00Z");
        assert_eq!(fields["room"], json!({ "stringValue": "general" }));
        assert_eq!(fields["sender"], json!({ "stringValue": "Alice" }));
        assert_eq!(
            fields["createdAt"],
            json!({ "timestampValue": "2026-12-14T00:00:00Z" })
        );
    }

    #[test]
    fn parse_message_document_reads_typed_fields_and_id() {
        let document = json!({
            "name": "projects/russ-8bb71/databases/(default)/documents/rooms/general/messages/abc123",
            "fields": {
                "room": { "stringValue": "general" },
                "sender": { "stringValue": "Alice" },
                "senderId": { "stringValue": "uid1" },
                "message": { "stringValue": "hello" },
                "createdAt": { "timestampValue": "2026-12-14T00:00:00Z" }
            },
            "createTime": "2026-12-14T00:00:00Z"
        });
        let message = parse_message_document(&document);
        assert_eq!(message.id, "abc123");
        assert_eq!(message.sender, "Alice");
        assert_eq!(message.sender_id, "uid1");
        assert_eq!(message.message, "hello");
        assert_eq!(message.created_at, "2026-12-14T00:00:00Z");
    }

    #[test]
    fn run_query_body_orders_newest_first_with_limit() {
        let body = build_run_query_body(20);
        let query = &body["structuredQuery"];
        assert_eq!(query["from"][0]["collectionId"], "messages");
        assert_eq!(query["orderBy"][0]["field"]["fieldPath"], "createdAt");
        assert_eq!(query["orderBy"][0]["direction"], "DESCENDING");
        assert_eq!(query["limit"], 20);
    }

    #[test]
    fn parse_auth_response_reads_identity_toolkit_shape() {
        let value = json!({
            "idToken": "tok",
            "refreshToken": "ref",
            "localId": "uid9",
            "email": "a@example.com",
            "expiresIn": "3600"
        });
        let session = parse_auth_response(&value).unwrap();
        assert_eq!(session.id_token, "tok");
        assert_eq!(session.refresh_token.as_deref(), Some("ref"));
        assert_eq!(session.local_id, "uid9");
        assert_eq!(session.expires_in_secs, 3600);
    }

    #[test]
    fn parse_auth_response_reads_secure_token_shape() {
        let value = json!({
            "id_token": "tok2",
            "refresh_token": "ref2",
            "user_id": "uid9",
            "expires_in": "3600"
        });
        let session = parse_auth_response(&value).unwrap();
        assert_eq!(session.id_token, "tok2");
        assert_eq!(session.local_id, "uid9");
    }

    #[test]
    fn google_error_message_extracts_status_and_message() {
        let body = r#"{"error":{"code":403,"message":"Missing or insufficient permissions.","status":"PERMISSION_DENIED"}}"#;
        assert_eq!(
            google_error_message(body),
            "PERMISSION_DENIED: Missing or insufficient permissions."
        );
        assert_eq!(google_error_message("not json"), "not json");
    }
}
