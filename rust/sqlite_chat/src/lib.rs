//! Shared SQLite storage for `sqlite_chat` (CLI) and
//! `sqlite_chat_gui` (egui front end).
//!
//! Rooms are simple names. A room is created when it is first
//! entered (`create_room`) and also appears in [`ChatStore::list_rooms`]
//! once it has messages. There is deliberately no authentication:
//! anyone who can open the shared SQLite file can pick any username
//! and enter any room.

use anyhow::{bail, Result};
use chrono::Utc;
use rusqlite::{params, Connection};
use std::path::Path;
use uuid::Uuid;

pub const DEFAULT_ROOM: &str = "general";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub id: String,
    pub room: String,
    pub sender: String,
    pub message: String,
    pub created_at: String,
}

pub struct ChatStore {
    conn: Connection,
}

impl ChatStore {
    /// Open (creating if needed) the SQLite file at `path` and make
    /// sure the current schema exists.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.init()?;
        Ok(store)
    }

    /// Open an in-memory database (used by tests).
    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.init()?;
        Ok(store)
    }

    /// Create the current schema, migrating pre-room databases by
    /// adding `messages.room` with the default room for old rows.
    pub fn init(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS rooms (
                 name TEXT PRIMARY KEY,
                 created_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS messages (
                 id TEXT PRIMARY KEY,
                 room TEXT NOT NULL DEFAULT 'general',
                 sender TEXT NOT NULL,
                 message TEXT NOT NULL,
                 created_at TEXT NOT NULL
             );",
        )?;

        let has_room_column = {
            let mut stmt = self.conn.prepare("PRAGMA table_info(messages)")?;
            let columns = stmt
                .query_map([], |row| row.get::<_, String>(1))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            columns.iter().any(|column| column == "room")
        };
        if !has_room_column {
            self.conn.execute(
                "ALTER TABLE messages ADD COLUMN room TEXT NOT NULL DEFAULT 'general'",
                [],
            )?;
        }

        self.conn.execute(
            "INSERT OR IGNORE INTO rooms (name, created_at) VALUES (?1, ?2)",
            params![DEFAULT_ROOM, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    /// All known rooms: explicitly created rooms plus any room that
    /// already has messages, sorted by name.
    pub fn list_rooms(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM rooms
             UNION
             SELECT DISTINCT room FROM messages
             ORDER BY name",
        )?;
        let rooms = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rooms)
    }

    /// Enter a room, creating it first if it does not exist yet.
    /// Returns the trimmed room name.
    pub fn create_room(&self, name: &str) -> Result<String> {
        let room = clean_required(name, "room")?;
        self.conn.execute(
            "INSERT OR IGNORE INTO rooms (name, created_at) VALUES (?1, ?2)",
            params![room, Utc::now().to_rfc3339()],
        )?;
        Ok(room)
    }

    /// Send `message` as `sender` to `room` (creating the room if
    /// needed). Username and room are trusted as typed: this local
    /// demo intentionally has no security around identity.
    pub fn send_message(&self, room: &str, sender: &str, message: &str) -> Result<ChatMessage> {
        let room = self.create_room(room)?;
        let sender = clean_required(sender, "username")?;
        let message = clean_required(message, "message")?;
        let outgoing = ChatMessage {
            id: Uuid::new_v4().to_string(),
            room,
            sender,
            message,
            created_at: Utc::now().to_rfc3339(),
        };
        self.conn.execute(
            "INSERT INTO messages (id, room, sender, message, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                outgoing.id,
                outgoing.room,
                outgoing.sender,
                outgoing.message,
                outgoing.created_at
            ],
        )?;
        Ok(outgoing)
    }

    /// The most recent `limit` messages in `room`, in chronological
    /// order (oldest first) for display. Entering the room through
    /// this call also creates it if missing.
    pub fn list_messages(&self, room: &str, limit: i64) -> Result<Vec<ChatMessage>> {
        let room = self.create_room(room)?;
        let mut stmt = self.conn.prepare(
            "SELECT id, room, sender, message, created_at, rid FROM (
                 SELECT id, room, sender, message, created_at, rowid AS rid
                 FROM messages
                 WHERE room = ?1
                 ORDER BY created_at DESC, rid DESC
                 LIMIT ?2
             )
             ORDER BY created_at ASC, rid ASC",
        )?;
        let messages = stmt
            .query_map(params![room, limit], |row| {
                Ok(ChatMessage {
                    id: row.get(0)?,
                    room: row.get(1)?,
                    sender: row.get(2)?,
                    message: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(messages)
    }
}

fn clean_required(value: &str, what: &str) -> Result<String> {
    let cleaned = value.trim();
    if cleaned.is_empty() {
        bail!("{what} must not be empty");
    }
    Ok(cleaned.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_are_created_on_demand_and_messages_are_isolated_by_room() {
        let store = ChatStore::in_memory().unwrap();
        assert_eq!(store.list_rooms().unwrap(), vec![DEFAULT_ROOM.to_string()]);

        store.send_message("general", "Alice", "hello").unwrap();
        let room = store.create_room("random").unwrap();
        assert_eq!(room, "random");
        store.send_message("random", "Bob", "hi room").unwrap();

        assert_eq!(
            store.list_rooms().unwrap(),
            vec![DEFAULT_ROOM.to_string(), "random".to_string()]
        );
        let general = store.list_messages(DEFAULT_ROOM, 10).unwrap();
        assert_eq!(general.len(), 1);
        assert_eq!(general[0].message, "hello");

        let random = store.list_messages("random", 10).unwrap();
        assert_eq!(random.len(), 1);
        assert_eq!(random[0].sender, "Bob");
    }

    #[test]
    fn list_messages_returns_chronological_recent_messages() {
        let store = ChatStore::in_memory().unwrap();
        for i in 0..3 {
            store
                .send_message(DEFAULT_ROOM, "Alice", &format!("m{i}"))
                .unwrap();
        }
        let messages = store.list_messages(DEFAULT_ROOM, 2).unwrap();
        let texts: Vec<&str> = messages.iter().map(|m| m.message.as_str()).collect();
        assert_eq!(texts, vec!["m1", "m2"]);
    }

    #[test]
    fn rejects_empty_room_username_and_message() {
        let store = ChatStore::in_memory().unwrap();
        assert!(store.create_room(" ").is_err());
        assert!(store.send_message(DEFAULT_ROOM, " ", "hi").is_err());
        assert!(store.send_message(DEFAULT_ROOM, "Alice", " ").is_err());
    }

    #[test]
    fn send_message_trims_fields_and_assigns_unique_ids() {
        let store = ChatStore::in_memory().unwrap();
        let first = store
            .send_message("  general  ", "  Alice  ", "  hi  ")
            .unwrap();
        assert_eq!(first.room, "general");
        assert_eq!(first.sender, "Alice");
        assert_eq!(first.message, "hi");
        assert!(!first.id.is_empty());
        assert!(!first.created_at.is_empty());

        let second = store.send_message("general", "Alice", "again").unwrap();
        assert_ne!(first.id, second.id, "each message gets its own id");

        let messages = store.list_messages(DEFAULT_ROOM, 10).unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].sender, "Alice", "stored fields are trimmed");
        assert_eq!(messages[0].message, "hi");
    }

    #[test]
    fn list_messages_creates_a_missing_room() {
        let store = ChatStore::in_memory().unwrap();
        let messages = store.list_messages("newroom", 10).unwrap();
        assert!(messages.is_empty());
        assert!(store
            .list_rooms()
            .unwrap()
            .contains(&"newroom".to_string()));
    }

    #[test]
    fn create_room_trims_and_is_idempotent() {
        let store = ChatStore::in_memory().unwrap();
        assert_eq!(store.create_room("  padded  ").unwrap(), "padded");
        assert_eq!(store.create_room("padded").unwrap(), "padded");
        assert_eq!(
            store.list_rooms().unwrap(),
            vec![DEFAULT_ROOM.to_string(), "padded".to_string()]
        );
    }

    #[test]
    fn migrates_pre_room_messages_table_to_default_room() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE messages (
                 id TEXT PRIMARY KEY,
                 sender TEXT NOT NULL,
                 message TEXT NOT NULL,
                 created_at TEXT NOT NULL
             );
             INSERT INTO messages VALUES ('old', 'Alice', 'before rooms', '2024-01-01T00:00:00Z');",
        )
        .unwrap();
        let store = ChatStore { conn };
        store.init().unwrap();

        let messages = store.list_messages(DEFAULT_ROOM, 10).unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].id, "old");
        assert_eq!(messages[0].room, DEFAULT_ROOM);
    }
}
