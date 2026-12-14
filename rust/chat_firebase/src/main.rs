//! Command-line front end for the Firestore chat client.
//!
//! Mirrors `rust/sqlite_chat`'s CLI shape (`send` / `list`, `--room`
//! defaulting to `general`) with Firebase Auth sign-in commands
//! added. See `README.MD` in this directory for setup, security
//! rules, and the full command reference.

use anyhow::Result;
use chat_firebase::{AuthSession, FirebaseConfig, FirestoreClient, DEFAULT_ROOM};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "chat_firebase")]
#[command(about = "Chat backed by Cloud Firestore (REST API) with Firebase Auth sign-in", long_about = None)]
struct Cli {
    /// Firebase project id (default: from the config in IMPLEMENT.MD,
    /// or $FIREBASE_PROJECT_ID)
    #[arg(long)]
    project_id: Option<String>,

    /// Firebase apiKey (public identifier, not a secret; or $FIREBASE_API_KEY)
    #[arg(long)]
    api_key: Option<String>,

    /// Firestore database id (default `(default)`, or $FIREBASE_DATABASE_ID)
    #[arg(long)]
    database: Option<String>,

    /// Existing Firebase ID token to authorize Firestore calls
    /// (or $FIREBASE_ID_TOKEN; ~1 hour lifetime — see `sign-in`)
    #[arg(long, env = "FIREBASE_ID_TOKEN")]
    id_token: Option<String>,

    /// Email to sign in with before running a data command
    /// (or $FIREBASE_EMAIL). Prefer the env vars over argv in scripts.
    #[arg(long, env = "FIREBASE_EMAIL")]
    email: Option<String>,

    /// Password for `--email` (or $FIREBASE_PASSWORD)
    #[arg(long, env = "FIREBASE_PASSWORD")]
    password: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print the resolved Firebase config (apiKey shown only as …last4)
    ShowConfig,
    /// Sign in to an existing email/password account
    SignIn {
        /// Account email (or $FIREBASE_EMAIL)
        #[arg(long, env = "FIREBASE_EMAIL")]
        email: String,
        /// Account password (or $FIREBASE_PASSWORD)
        #[arg(long, env = "FIREBASE_PASSWORD")]
        password: String,
        /// Print only the ID token (for `export FIREBASE_ID_TOKEN=$(...)`)
        #[arg(long)]
        token_only: bool,
    },
    /// Create a new email/password account and sign in as it
    SignUp {
        /// Account email (or $FIREBASE_EMAIL)
        #[arg(long, env = "FIREBASE_EMAIL")]
        email: String,
        /// Account password (or $FIREBASE_PASSWORD)
        #[arg(long, env = "FIREBASE_PASSWORD")]
        password: String,
        /// Print only the ID token (for `export FIREBASE_ID_TOKEN=$(...)`)
        #[arg(long)]
        token_only: bool,
    },
    /// Sign in anonymously (Anonymous provider must be enabled)
    SignInAnonymous {
        /// Print only the ID token (for `export FIREBASE_ID_TOKEN=$(...)`)
        #[arg(long)]
        token_only: bool,
    },
    /// Exchange a refresh token for a fresh ID token
    Refresh {
        /// Refresh token printed by an earlier sign-in
        #[arg(long, env = "FIREBASE_REFRESH_TOKEN")]
        refresh_token: String,
        /// Print only the ID token (for `export FIREBASE_ID_TOKEN=$(...)`)
        #[arg(long)]
        token_only: bool,
    },
    /// Create a room if it does not exist yet
    CreateRoom {
        /// Chat room (created if it does not exist)
        #[arg(short, long, default_value = DEFAULT_ROOM)]
        room: String,
    },
    /// Send a chat message
    Send {
        /// Sender (display) name
        #[arg(short, long)]
        sender: String,
        /// Message text
        #[arg(short, long)]
        message: String,
        /// Chat room (created if it does not exist)
        #[arg(short, long, default_value = DEFAULT_ROOM)]
        room: String,
    },
    /// List recent chat messages, oldest first
    List {
        /// Number of messages to show
        #[arg(short, long, default_value = "20")]
        limit: i64,
        /// Chat room
        #[arg(short, long, default_value = DEFAULT_ROOM)]
        room: String,
    },
    /// List rooms (first page, up to 100)
    ListRooms,
}

fn print_session(session: &AuthSession, token_only: bool) {
    if token_only {
        println!("{}", session.id_token);
        return;
    }
    if let Some(email) = &session.email {
        println!("email: {email}");
    }
    println!("localId (uid): {}", session.local_id);
    println!("expiresIn (seconds): {}", session.expires_in_secs);
    println!("idToken: {}", session.id_token);
    if let Some(refresh_token) = &session.refresh_token {
        println!("refreshToken: {refresh_token}");
    }
    // Tokens are credentials; this reminder keeps the output honest
    // when it lands in a terminal scrollback or a log file.
    eprintln!("note: treat the tokens above as secrets; the idToken expires in ~1h");
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mut config = FirebaseConfig::from_env();
    if let Some(project_id) = &cli.project_id {
        config.project_id = project_id.clone();
    }
    if let Some(api_key) = &cli.api_key {
        config.api_key = api_key.clone();
    }
    if let Some(database) = &cli.database {
        config.database_id = database.clone();
    }

    if matches!(cli.command, Commands::ShowConfig) {
        let key_tail: String = config
            .api_key
            .chars()
            .rev()
            .take(4)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        println!("projectId: {}", config.project_id);
        println!("databaseId: {}", config.database_id);
        println!("authDomain: {}", config.auth_domain);
        println!("storageBucket: {}", config.storage_bucket);
        println!("messagingSenderId: {}", config.messaging_sender_id);
        println!("appId: {}", config.app_id);
        println!("apiKey: …{key_tail}");
        return Ok(());
    }

    let mut client = FirestoreClient::new(config)?;
    if let Some(token) = &cli.id_token {
        client = client.with_id_token(token.clone());
    }
    // One-shot convenience: sign in first (in this process only) when
    // both --email and --password are supplied.
    if let (Some(email), Some(password)) = (&cli.email, &cli.password) {
        if !matches!(
            cli.command,
            Commands::SignIn { .. } | Commands::SignUp { .. } | Commands::Refresh { .. }
        ) {
            client.sign_in_with_email(email, password)?;
        }
    }

    match cli.command {
        Commands::ShowConfig => unreachable!("handled above"),
        Commands::SignIn {
            email,
            password,
            token_only,
        } => {
            let session = client.sign_in_with_email(&email, &password)?;
            print_session(&session, token_only);
        }
        Commands::SignUp {
            email,
            password,
            token_only,
        } => {
            let session = client.sign_up_with_email(&email, &password)?;
            print_session(&session, token_only);
        }
        Commands::SignInAnonymous { token_only } => {
            let session = client.sign_in_anonymously()?;
            print_session(&session, token_only);
        }
        Commands::Refresh {
            refresh_token,
            token_only,
        } => {
            let session = client.refresh_session(&refresh_token)?;
            print_session(&session, token_only);
        }
        Commands::CreateRoom { room } => {
            let created = client.ensure_room(&room)?;
            println!("Entered #{room} (room id: {})", created.id);
        }
        Commands::Send {
            sender,
            message,
            room,
        } => {
            let sent = client.send_message(&room, &sender, &message)?;
            println!("Message sent successfully!");
            println!("[{}] {}: {}", sent.created_at, sent.sender, sent.message);
            if !sent.id.is_empty() {
                println!("document id: {}", sent.id);
            }
        }
        Commands::List { limit, room } => {
            let messages = client.list_messages(&room, limit)?;
            println!("--- Recent Chat Messages in #{room} ---");
            for m in &messages {
                println!("[{}] {}: {}", m.created_at, m.sender, m.message);
            }
        }
        Commands::ListRooms => {
            let rooms = client.list_rooms()?;
            if rooms.is_empty() {
                println!("(no rooms yet)");
            }
            for room in &rooms {
                println!("#{}", room.name);
            }
        }
    }

    Ok(())
}
