//! CLI wrapper for note_taker.

use std::env;
use std::process;

use anyhow::{Context, Result};

/// Parse an option from `args` (skipping the binary name and subcommand).
/// Returns `true` if `--opt` was found and consumed, with the following
/// argument as its value.
fn take_flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == flag {
            if let Some(value) = iter.next() {
                return Some(value.clone());
            }
            return None;
        }
        if arg.starts_with("--") {
            // Skip this flag's value (if any) by consuming one more
            // argument unconditionally when the flag is known.
            iter.next();
        }
    }
    None
}

fn main() -> Result<()> {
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
            Ok(())
        }
        Some("create") => {
            let rest: Vec<String> = args[2..].to_vec();
            let note_title = take_flag_value(&rest, "--note");
            let note_content = take_flag_value(&rest, "--content");
            let id_token = take_flag_value(&rest, "--id-token");

            match (note_title, note_content) {
                (Some(title), Some(content)) => {
                    let config = note_taker::FirebaseConfig::from_env();
                    let mut client =
                        note_taker::FirestoreClient::new(config).context("creating client")?;

                    if let Some(token) = id_token {
                        client = client.with_id_token(token.clone());
                    }
                    // Sign in anonymously (creates fresh uid) unless we already have one.
                    if client.user_id().is_empty() {
                        client
                            .sign_in_anonymously()
                            .context("signing in anonymously")?;
                    }
                    client
                        .create_note(&title, &content)
                        .context("creating note")?;
                    Ok(())
                }
                _ => {
                    eprintln!("Error: --note and --content arguments are required");
                    eprintln!("Usage: note_taker create --note TITLE --content TEXT");
                    process::exit(1);
                }
            }
        }
        Some("anon-create") => {
            let rest: Vec<String> = args[2..].to_vec();
            let note_title = take_flag_value(&rest, "--note");
            let note_content = take_flag_value(&rest, "--content");

            match (note_title, note_content) {
                (Some(title), Some(content)) => {
                    let config = note_taker::FirebaseConfig::from_env();
                    let mut client =
                        note_taker::FirestoreClient::new(config).context("creating client")?;
                    // Sign in anonymously, then create the note with the
                    // session's user_id (so the rules match).
                    client
                        .sign_in_anonymously()
                        .context("signing in anonymously")?;
                    client
                        .create_note(&title, &content)
                        .context("creating note")?;
                    Ok(())
                }
                _ => {
                    eprintln!("Error: --note and --content arguments are required");
                    eprintln!("Usage: note_taker anon-create --note TITLE --content TEXT");
                    process::exit(1);
                }
            }
        }
        Some("list") => {
            eprintln!("List subcommand not yet implemented in CLI");
            eprintln!("Use the library API: note_taker::list_notes()");
            Ok(())
        }
        Some("get") => {
            eprintln!("Get subcommand not yet implemented in CLI");
            eprintln!("Use the library API: note_taker::get_note()");
            Ok(())
        }
        Some("refresh") => {
            eprintln!("Refresh subcommand not yet implemented in CLI");
            eprintln!("Use: cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -- refresh --token <id_token>");
            Ok(())
        }
        _ => {
            eprintln!(
                "Unknown command: {}",
                args.get(1).map(|s| s.as_str()).unwrap_or("")
            );
            eprintln!("Run 'note_taker --help' for usage information.");
            process::exit(1);
        }
    }
}
