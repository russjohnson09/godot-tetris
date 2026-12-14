//! Simple Rust chat application using a local SQLite database file for message passing.
//!
//! Designed with architectural compatibility for Supabase (PostgreSQL) via ORMs like Diesel or SeaORM.
//! The egui GUI (`sqlite_chat_gui`) uses the same `sqlite_chat` library storage.

use anyhow::Result;
use clap::{Parser, Subcommand};
use sqlite_chat::{ChatStore, DEFAULT_ROOM};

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
        /// Chat room (created if it does not exist)
        #[arg(short, long, default_value = DEFAULT_ROOM)]
        room: String,
    },
    /// List recent chat messages
    List {
        /// Number of messages to show
        #[arg(short, long, default_value = "20")]
        limit: i64,
        /// Chat room to list (created if it does not exist)
        #[arg(short, long, default_value = DEFAULT_ROOM)]
        room: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let store = ChatStore::open(&cli.db)?;

    match cli.command {
        Commands::Init => {
            println!("Initialized SQLite database at {}", cli.db);
        }
        Commands::Send {
            sender,
            message,
            room,
        } => {
            store.send_message(&room, &sender, &message)?;
            println!("Message sent successfully!");
        }
        Commands::List { limit, room } => {
            let messages = store.list_messages(&room, limit)?;
            println!("--- Recent Chat Messages in #{room} ---");
            // The library returns display order (oldest first); the CLI
            // historically printed newest first.
            for m in messages.iter().rev() {
                println!("[{}] {}: {}", m.created_at, m.sender, m.message);
            }
        }
    }

    Ok(())
}
