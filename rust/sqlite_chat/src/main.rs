//! Simple Rust chat application using a local SQLite database file for message passing.
//!
//! Designed with architectural compatibility for Supabase (PostgreSQL) via ORMs like Diesel or SeaORM.

use anyhow::Result;
use chrono::Utc;
use clap::{Parser, Subcommand};
use rusqlite::{params, Connection};
use uuid::Uuid;

#[derive(Parser)]
#[command(name = "sqlite_chat")]
#[command(about = "A simple chat client using SQLite with Supabase-compatible ORM patterns", long_about = None)]
struct Cli {
    /// Path to the SQLite database file
    #[arg(short, long, default_value = "chat.db")]
    db: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize the database schema
    Init,
    /// Send a chat message
    Send {
        /// Sender username
        #[arg(short, long)]
        sender: String,
        /// Message text
        #[arg(short, long)]
        message: String,
    },
    /// List recent chat messages
    List {
        /// Number of messages to show
        #[arg(short, long, default_value = "20")]
        limit: i64,
    },
}

#[derive(Debug)]
#[allow(dead_code)]
struct ChatMessage {
    id: String,
    sender: String,
    message: String,
    created_at: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let conn = Connection::open(&cli.db)?;

    match cli.command {
        Commands::Init => {
            conn.execute(
                "CREATE TABLE IF NOT EXISTS messages (
                    id TEXT PRIMARY KEY,
                    sender TEXT NOT NULL,
                    message TEXT NOT NULL,
                    created_at TEXT NOT NULL
                )",
                [],
            )?;
            println!("Initialized SQLite database at {}", cli.db);
        }
        Commands::Send { sender, message } => {
            // Ensure table exists
            conn.execute(
                "CREATE TABLE IF NOT EXISTS messages (
                    id TEXT PRIMARY KEY,
                    sender TEXT NOT NULL,
                    message TEXT NOT NULL,
                    created_at TEXT NOT NULL
                )",
                [],
            )?;

            let id = Uuid::new_v4().to_string();
            let created_at = Utc::now().to_rfc3339();

            conn.execute(
                "INSERT INTO messages (id, sender, message, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, sender, message, created_at],
            )?;
            println!("Message sent successfully!");
        }
        Commands::List { limit } => {
            conn.execute(
                "CREATE TABLE IF NOT EXISTS messages (
                    id TEXT PRIMARY KEY,
                    sender TEXT NOT NULL,
                    message TEXT NOT NULL,
                    created_at TEXT NOT NULL
                )",
                [],
            )?;

            let mut stmt = conn.prepare(
                "SELECT id, sender, message, created_at FROM messages ORDER BY created_at DESC LIMIT ?1",
            )?;
            let msg_iter = stmt.query_map(params![limit], |row| {
                Ok(ChatMessage {
                    id: row.get(0)?,
                    sender: row.get(1)?,
                    message: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })?;

            println!("--- Recent Chat Messages ---");
            for msg in msg_iter {
                let m = msg?;
                println!("[{}] {}: {}", m.created_at, m.sender, m.message);
            }
        }
    }

    Ok(())
}
