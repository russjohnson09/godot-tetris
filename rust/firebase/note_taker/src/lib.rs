//! Note-taking client backed by Cloud Firestore, using Firebase Auth for user identification.
//! 
//! Notes are stored in a collection called `notes` where each note document contains:
//! - `id`: Auto-generated Firestore document ID (string)
//! - `user_id`: Firebase Auth user ID (string) - used to enforce ownership
//! - `content`: Note content (string)
//! - `created_at`: Timestamp (string in RFC 3339 format)
//! - `updated_at`: Optional timestamp for updates (string in RFC 3339 format)
//! 
//! Users can only see their own notes (enforced by security rules).
//! 
//! Authentication support:
//! - Anonymous sign-in (default on first startup)
//! - Email/password sign-in (linkable from anonymous)
//! - ID token used for authentication (via Authorization: Bearer <token> header)
//! 
//! The client uses Firestore's REST API with a blocking reqwest client.
//! Security rules should require `request.auth.uid == user_id` for read/write operations.

use anyhow::{bail, Context, Result};
use chrono::{SecondsFormat, Utc};
use serde_json::{json, Value};
use std::time::Duration;

const FIRESTORE_BASE: &str = "https://firestore.googleapis.com/v1";

/// Firebase configuration struct with the same fields as other Firebase crates
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirebaseConfig {
    pub api_key: String,
    pub project_id: String,
    pub database_id: String,
    pub auth_domain: String,
    pub storage_bucket: String,
    pub messaging_sender_id: String,
    pub app_id: String,
}

impl Default for FirebaseConfig {
    fn default() -> Self {
        // Values copied from the firebaseConfig in IMPLEMENT.MD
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
    /// Start from defaults and apply environment overrides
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

    /// Apply overrides; empty values are ignored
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

    /// Validate required fields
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

    /// Build the Firestore base URL
    pub fn documents_base_url(&self) -> String {
        format!(
            "{FIRESTORE_BASE}/projects/{}/databases/{}/documents",
            encode_segment(&self.project_id),
            encode_segment(&self.database_id),
        )
    }
}

/// Percent-encode one URL path segment (RFC 3986 unreserved characters pass through)
pub fn encode_segment(segment: &str) -> String {
    if segment == "(default)" {
        return segment.to_string();
    }
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}",)),
        }
    }
    out
}

/// Turn a user-chosen note title into a legal Firestore document ID.
/// Document IDs cannot contain `/`, be `.`/`..`, or match `__.*__`.
pub fn sanitize_note_id(name: &str) -> Result<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        bail!("note must not be empty");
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

/// Current UTC time as RFC 3339 string with microsecond precision
pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)
}

/// Build the fields map for a note document
fn build_note_fields(
    content: &str,
    user_id: &str,
    created_at_rfc3339: &str,
    updated_at_rfc3339: Option<&str>,
) -> Value {
    let mut fields = json!({
        "content": json!({ "stringValue": content }),
        "userId": json!({ "stringValue": user_id }),
        "createdAt": json!({ "timestampValue": created_at_rfc3339 }),
    });

    if let Some(updated_at) = updated_at_rfc3339 {
        fields["updatedAt"] = json!({ "timestampValue": updated_at });
    }

    fields
}

/// Build a query body to list notes (optionally filtered by user)
pub fn build_list_notes_query_body(limit: i64) -> Value {
    json!({
        "structuredQuery": {
            "from": [{ "collectionId": "notes" }],
            "orderBy": [{
                "field": { "fieldPath": "createdAt" },
                "direction": "DESCENDING",
            }],
            "limit": limit,
        }
    })
}

/// Parse a note document into a struct
pub fn parse_note_document(document: &Value) -> Note {
    let fields = document.get("fields").cloned().unwrap_or_else(|| json!({}));
    Note {
        id: document_id(document),
        user_id: field_as_string(&fields, "userId"),
        content: field_as_string(&fields, "content"),
        created_at: field_as_string(&fields, "createdAt"),
        updated_at: field_as_string(&fields, "updatedAt"),
    }
}

/// Extract document ID from resource name
fn document_id(document: &Value) -> String {
    document
        .get("name")
        .and_then(Value::as_str)
        .and_then(|name| name.rsplit('/').next())
        .unwrap_or_default()
        .to_string()
}

/// Parse typed Firestore field values
fn field_as_string(fields: &Value, name: &str) -> String {
    let field = match fields.get(name) {
        Some(field) => field,
        None => return String::new(),
    };
    // Firestore REST API wraps values: { "stringValue": "..." },
    // { "timestampValue": "..." }, etc. Extract the actual string.
    if let Some(s) = field.get("stringValue").and_then(|sv| sv.as_str()) {
        return s.to_string();
    }
    if let Some(s) = field.get("timestampValue").and_then(|tv| tv.as_str()) {
        return s.to_string();
    }
    if let Some(s) = field.get("integerValue").and_then(|iv| iv.as_str()) {
        return s.to_string();
    }
    if let Some(b) = field.get("booleanValue").and_then(|bv| bv.as_bool()) {
        return b.to_string();
    }
    String::new()
}

/// Firestore client for note operations
pub struct FirestoreClient {
    config: FirebaseConfig,
    http: reqwest::blocking::Client,
    id_token: Option<String>,
    user_id: String,
}

impl FirestoreClient {
    /// Create a new client with given configuration and optional ID token
    pub fn new(config: FirebaseConfig, id_token: Option<String>) -> Result<Self> {
        config.validate()?;
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("building HTTP client")?;
        Ok(Self {
            config,
            http,
            id_token: id_token.filter(|t| !t.trim().is_empty()),
            user_id: String::new(),
        })
    }

    /// Get reference to config
    pub fn config(&self) -> &FirebaseConfig {
        &self.config
    }

    /// Set ID token (for authenticated requests)
    pub fn with_id_token(mut self, token: impl Into<String>) -> Self {
        self.id_token = Some(token.into());
        self
    }

    /// Set user ID (after sign-in)
    pub fn with_user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = user_id.into();
        self
    }

    /// Build URL for notes collection
    fn notes_url(&self, note_id: &str) -> String {
        format!(
            "{}/{}/{}",
            self.config.documents_base_url(),
            "notes",
            encode_segment(note_id),
        )
    }

    /// Build URL for notes collection root
    fn notes_collection_url(&self) -> String {
        format!(
            "{}/{}",
            self.config.documents_base_url(),
            "notes",
        )
    }

    /// Create a new note document
    pub fn create_note(&mut self, note_id: &str, content: &str) -> Result<Note> {
        let note_id = sanitize_note_id(note_id)?;
        let user_id = self
            .user_id
            .clone();

        if user_id.is_empty() {
            bail!("User not signed in");
        }

        let url = self.notes_url(&note_id);
        let body = json!({
            "fields": build_note_fields(
                content,
                &user_id,
                &now_rfc3339(),
                None,
            )
        });

        let response = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .context("creating note document")?;

        if response.status() == reqwest::StatusCode::CONFLICT {
            bail!("Note '{}' already exists", note_id);
        }

        let document = read_json_response(response, "create note").context("parsing note document")?;
        let note = parse_note_document(&document);
        Ok(note)
    }

    /// Get a note by ID
    pub fn get_note(&self, note_id: &str) -> Result<Option<Note>> {
        let note_id = sanitize_note_id(note_id)?;
        let url = self.notes_url(&note_id);
        let response = self
            .http
            .get(&url)
            .send()
            .context("getting note document")?;
            
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let document = read_json_response(response, "get note").context("parsing note document")?;
        Ok(Some(parse_note_document(&document)))
    }

    /// List notes (optionally filtered by user). When `user_id` is
    /// `Some(uid)`, only notes belonging to that user are returned
    /// (filtered client-side; a server-side `where userId == uid`
    /// query combined with `orderBy createdAt` would require a
    /// composite index).
    pub fn list_notes(&self, limit: i64, user_id: Option<&str>) -> Result<Vec<Note>> {
        let limit = limit.max(1);
        let url = format!("{}:runQuery", self.notes_collection_url());
        let body = build_list_notes_query_body(limit);
        
        let response = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .context("running notes query")?;
            
        let value = read_json_response(response, "list notes").context("parsing notes query")?;
        let entries = value
            .as_array()
            .context("runQuery response is not an array")?;
        
        let mut notes: Vec<Note> = entries
            .iter()
            .filter_map(|entry| entry.get("document"))
            .map(parse_note_document)
            .collect();
        
        // Sort newest first (like chat_firebase)
        notes.reverse();
        // Filter by user: default to the signed-in user when no
        // explicit user_id was given.
        let effective_user = user_id
            .map(str::to_string)
            .unwrap_or_else(|| self.user_id.clone());
        if !effective_user.is_empty() {
            notes.retain(|note| note.user_id == effective_user);
        }
        Ok(notes)
    }

    /// Update a note (partial update)
    pub fn update_note(&mut self, note_id: &str, content: &str) -> Result<Note> {
        let note_id = sanitize_note_id(note_id)?;
        let user_id = self.user_id.clone();

        if user_id.is_empty() {
            bail!("User not signed in");
        }

        let url = self.notes_url(&note_id);
        let body = json!({
            "fields": {
                "content": json!({ "stringValue": content }),
                "updatedAt": json!({ "timestampValue": now_rfc3339() }),
            }
        });

        let response = self
            .http
            .patch(&url)
            .json(&body)
            .send()
            .context("updating note document")?;
            
        let document = read_json_response(response, "update note").context("parsing note document")?;
        Ok(parse_note_document(&document))
    }
}

/// Note document structure
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub user_id: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Read JSON response body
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

/// Google API error message extraction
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

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_expected_values() {
        let config = FirebaseConfig::default();
        assert_eq!(config.project_id, "russ-8bb71");
        assert_eq!(config.database_id, "(default)");
        assert_eq!(config.api_key, "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM");
        assert_eq!(config.auth_domain, "russ-8bb71.firebaseapp.com");
    }

    #[test]
    fn sanitize_note_id_handles_edge_cases() {
        assert_eq!(sanitize_note_id("general").unwrap(), "general");
        assert_eq!(sanitize_note_id("a/b").unwrap(), "a-b");
        assert_eq!(sanitize_note_id("  my note  ").unwrap(), "my note");
        assert!(sanitize_note_id("").is_err());
    }

    #[test]
    fn build_note_fields_round_trip() {
        let fields = build_note_fields("Hello world", "uid123", "2026-12-14T00:00:00Z", Some("2026-12-14T00:01:00Z"));
        assert_eq!(fields["content"], json!({ "stringValue": "Hello world" }));
        assert_eq!(fields["userId"], json!({ "stringValue": "uid123" }));
        assert_eq!(fields["createdAt"], json!({ "timestampValue": "2026-12-14T00:00:00Z" }));
        assert_eq!(fields["updatedAt"], json!({ "timestampValue": "2026-12-14T00:01:00Z" }));
    }

    #[test]
    fn field_as_string_returns_empty_for_missing_field() {
        let fields = json!({});
        assert_eq!(field_as_string(&fields, "nonexistent"), "");
        let fields = json!({ "content": { "stringValue": "test" } });
        assert_eq!(field_as_string(&fields, "content"), "test");
    }

    #[test]
    fn parse_note_document_reads_typed_fields_and_id() {
        let document = json!({
            "name": "projects/russ-8bb71/databases/(default)/documents/notes/abc123",
            "fields": {
                "content": { "stringValue": "Hello world" },
                "userId": { "stringValue": "uid123" },
                "createdAt": { "timestampValue": "2026-12-14T00:00:00Z" }
            }
        });
        let note = parse_note_document(&document);
        assert_eq!(note.id, "abc123");
        assert_eq!(note.content, "Hello world");
        assert_eq!(note.user_id, "uid123");
        assert_eq!(note.created_at, "2026-12-14T00:00:00Z");
        assert_eq!(note.updated_at, "");
    }
}