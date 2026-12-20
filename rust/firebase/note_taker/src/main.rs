//! CLI wrapper for note_taker.

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|a| *a == "--help" || *a == "-h") {
        println!("note_taker - Firestore notes client");
        println!("Run with 'cargo run' to execute.\n");
        println!("Usage: note_taker <subcommand> [options]");
        println!();
        println!("Commands:");
        println!("  show-config          Print resolved config values");
        println!("  create --note TITLE --content TEXT   Create a note");
        println!("  list --limit N       List notes (newest first)");
        println!("  get --note-id ID     Get a note by ID");
        println!("  refresh --token T    Refresh ID token");
        process::exit(0);
    }

    match args.get(1).map(|s| s.as_str()) {
        Some("show-config") => {
            let cfg = note_taker::FirebaseConfig::from_env();
            println!("=== Config ===");
            println!("apiKey: {}", cfg.api_key);
            println!("projectId: {}", cfg.project_id);
            println!("databaseId: {}", cfg.database_id);
            println!("authDomain: {}", cfg.auth_domain);
            println!("storageBucket: {}", cfg.storage_bucket);
            println!("messagingSenderId: {}", cfg.messaging_sender_id);
            println!("appId: {}", cfg.app_id);
        }
        Some("create") => {
            eprintln!("Create subcommand not yet implemented in CLI");
            eprintln!("Use the library API: note_taker::create_note()");
        }
        Some("list") => {
            eprintln!("List subcommand not yet implemented in CLI");
            eprintln!("Use the library API: note_taker::list_notes()");
        }
        Some("get") => {
            eprintln!("Get subcommand not yet implemented in CLI");
            eprintln!("Use the library API: note_taker::get_note()");
        }
        Some("refresh") => {
            eprintln!("Refresh subcommand not yet implemented in CLI");
            eprintln!("Use: cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- refresh --token <id_token>");
        }
        _ => {
            eprintln!("Unknown command: {}", args.get(1).map(|s| s.as_str()).unwrap_or(""));
            eprintln!("Run 'note_taker --help' for usage information.");
            process::exit(1);
        }
    }
}