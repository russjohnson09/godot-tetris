//! Command-line front end: two terminals, one Firestore session id,
//! one direct WebRTC data-channel chat between them.
//!
//! ```sh
//! # terminal 1 (caller) — publishes an offer, waits for the answer
//! cargo run --manifest-path rust/webrtc_firebase/Cargo.toml -- \
//!   offer --session demo --name Alice
//!
//! # terminal 2 (callee) — picks up the offer, publishes the answer
//! cargo run --manifest-path rust/webrtc_firebase/Cargo.toml -- \
//!   answer --session demo --name Bob
//! ```
//!
//! Signalling (SDP exchange) goes through Firestore — see
//! `src/lib.rs` and `README.MD`. The chat itself never touches
//! Firestore: it flows over the peer-to-peer SCTP data channel.
//! Type a line + Enter to send; Ctrl-D (EOF) or Ctrl-C to hang up.

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::{mpsc, oneshot};
use webrtc::data_channel::{DataChannel, DataChannelEvent};
use webrtc::peer_connection::RTCSessionDescription;
use webrtc::peer_connection::{
    register_default_interceptors, MediaEngine, PeerConnection, PeerConnectionBuilder,
    PeerConnectionEventHandler, RTCConfigurationBuilder, RTCIceGatheringState, RTCIceServer,
    RTCPeerConnectionState, Registry,
};
use webrtc::runtime::{default_runtime, Runtime};
use webrtc_firebase::{sanitize_session_id, FirebaseConfig, SignalingClient};

const DATA_CHANNEL_LABEL: &str = "chat";
const DEFAULT_STUN: &str = "stun:stun.l.google.com:19302";
const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Parser)]
#[command(name = "webrtc_firebase")]
#[command(about = "WebRTC peer-to-peer data channel, signalling via Cloud Firestore", long_about = None)]
struct Cli {
    /// Firebase project id (default: from the config shared with
    /// rust/chat_firebase, or $FIREBASE_PROJECT_ID)
    #[arg(long)]
    project_id: Option<String>,

    /// Firebase apiKey (public identifier, not a secret; or $FIREBASE_API_KEY)
    #[arg(long)]
    api_key: Option<String>,

    /// Firestore database id (default `(default)`, or $FIREBASE_DATABASE_ID)
    #[arg(long)]
    database: Option<String>,

    /// Existing Firebase ID token to authorize Firestore calls
    /// (or $FIREBASE_ID_TOKEN; ~1 hour lifetime — mint one with
    /// `chat_firebase sign-in`). Omit to rely on permissive
    /// test-mode security rules.
    #[arg(long, env = "FIREBASE_ID_TOKEN")]
    id_token: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print the resolved Firebase config (apiKey shown only as …last4)
    ShowConfig,
    /// Caller side: publish an offer for a session and wait for the answer
    Offer {
        /// Session id both sides must agree on (random 6-letter code if omitted)
        #[arg(short, long)]
        session: Option<String>,
        /// Display name shown to the other side
        #[arg(short, long, default_value = "caller")]
        name: String,
        /// STUN server URL(s); repeatable. Default: Google's public STUN
        #[arg(long = "stun")]
        stun_servers: Vec<String>,
        /// Seconds to wait for the other side / ICE gathering before giving up
        #[arg(long, default_value = "120")]
        timeout_secs: u64,
    },
    /// Callee side: pick up a published offer and publish the answer
    Answer {
        /// Session id both sides must agree on
        #[arg(short, long)]
        session: String,
        /// Display name shown to the other side
        #[arg(short, long, default_value = "callee")]
        name: String,
        /// STUN server URL(s); repeatable. Default: Google's public STUN
        #[arg(long = "stun")]
        stun_servers: Vec<String>,
        /// Seconds to wait for the offer / ICE gathering before giving up
        #[arg(long, default_value = "120")]
        timeout_secs: u64,
    },
}

/// One-shot sender slot handing the data channel to `main` (taken once).
type DcSenderSlot = Arc<Mutex<Option<oneshot::Sender<Arc<dyn DataChannel>>>>>;
/// One-shot sender slot signalling the channel opened (taken once).
type OpenSenderSlot = Arc<Mutex<Option<oneshot::Sender<()>>>>;

/// Event handler wiring a peer connection into the rest of the CLI.
///
/// Callbacks run on the webrtc runtime's own reactor threads (see
/// `webrtc::runtime::TokioRuntime`), *not* on this binary's tokio
/// runtime, so nothing here may call `tokio::spawn` or reqwest.
/// Instead: forward plain values over tokio channels (which are
/// runtime-agnostic for send/recv + `try_send`), and spawn the
/// data-channel event loop through the injected webrtc `Runtime`,
/// exactly like the webrtc-rs offer/answer examples do.
struct ChatHandler {
    runtime: Arc<dyn Runtime>,
    gather_tx: mpsc::Sender<()>,
    /// One-shot hand-off of the answer side's data channel to `main`.
    dc_tx: DcSenderSlot,
    /// One-shot "channel open" signal for `main`.
    open_tx: OpenSenderSlot,
    /// Incoming chat text, forwarded to `main` for printing.
    msg_tx: mpsc::Sender<String>,
}

#[async_trait::async_trait]
impl PeerConnectionEventHandler for ChatHandler {
    async fn on_ice_gathering_state_change(&self, state: RTCIceGatheringState) {
        if state == RTCIceGatheringState::Complete {
            // Non-trickle signalling: gathering-complete means the
            // local description now embeds every ICE candidate.
            let _ = self.gather_tx.try_send(());
        }
    }

    async fn on_connection_state_change(&self, state: RTCPeerConnectionState) {
        println!("Peer connection state: {state}");
    }

    async fn on_data_channel(&self, dc: Arc<dyn DataChannel>) {
        // Answer side: hand the channel to `main` (which owns the
        // stdin/stdout chat loop), then run its event loop. Must
        // spawn — blocking here would stall the driver.
        if let Ok(mut slot) = self.dc_tx.lock() {
            if let Some(tx) = slot.take() {
                let _ = tx.send(dc.clone());
            }
        }
        spawn_dc_loop(
            self.runtime.clone(),
            dc,
            self.msg_tx.clone(),
            self.open_tx.clone(),
        );
    }
}

/// Drive one data channel's events on the webrtc runtime: report
/// `OnOpen` once, forward every message's text to `main`, and end
/// (dropping `msg_tx`, which `main` sees as "peer disconnected")
/// on close.
fn spawn_dc_loop(
    runtime: Arc<dyn Runtime>,
    dc: Arc<dyn DataChannel>,
    msg_tx: mpsc::Sender<String>,
    open_tx: Arc<Mutex<Option<oneshot::Sender<()>>>>,
) {
    runtime.spawn(Box::pin(async move {
        loop {
            match dc.poll().await {
                Some(DataChannelEvent::OnOpen) => {
                    if let Ok(mut slot) = open_tx.lock() {
                        if let Some(tx) = slot.take() {
                            let _ = tx.send(());
                        }
                    }
                }
                Some(DataChannelEvent::OnMessage(msg)) => {
                    let text = String::from_utf8_lossy(&msg.data).into_owned();
                    if msg_tx.send(text).await.is_err() {
                        break; // main is gone
                    }
                }
                Some(DataChannelEvent::OnClose) | None => break,
                Some(_) => {}
            }
        }
    }));
}

/// The primary local IP address, for binding the ICE UDP socket.
/// Uses the classic "connect a UDP socket and read back the chosen
/// source address" trick — no packets are actually sent. Falls back
/// to loopback when there is no route (e.g. offline dev machine),
/// which still works for two processes on the same host.
fn local_ip() -> String {
    if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn random_session_code() -> String {
    // Six unambiguous characters from a small LCG seeded with the
    // clock and pid. Collision only means "session exists" on the
    // caller side (create fails loudly), so this need not be strong.
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15);
    let mut seed = nanos ^ ((std::process::id() as u64) << 32) ^ 0xa076_1d64_78bd_642f;
    (0..6)
        .map(|_| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ALPHABET[((seed >> 59) as usize) % ALPHABET.len()] as char
        })
        .collect()
}

/// Build a peer connection the way the webrtc-rs examples do
/// (builder + media engine + interceptors + handler + runtime +
/// explicit UDP bind). Returns the connection plus the runtime so
/// the caller can spawn data-channel loops the same way.
async fn build_peer_connection(
    stun_servers: &[String],
    handler: Arc<ChatHandler>,
    runtime: Arc<dyn Runtime>,
) -> Result<impl PeerConnection> {
    let mut media = MediaEngine::default();
    media.register_default_codecs()?;
    let registry = register_default_interceptors(Registry::new(), &mut media)?;
    let config = RTCConfigurationBuilder::new()
        .with_ice_servers(vec![RTCIceServer {
            urls: stun_servers.to_vec(),
            ..Default::default()
        }])
        .build();
    let bind_addr = format!("{}:0", local_ip());
    println!(
        "Binding ICE/UDP socket on {bind_addr} (STUN: {})",
        stun_servers.join(", ")
    );
    Ok(PeerConnectionBuilder::new()
        .with_configuration(config)
        .with_media_engine(media)
        .with_interceptor_registry(registry)
        .with_handler(handler)
        .with_runtime(runtime)
        .with_udp_addrs(vec![bind_addr])
        .build()
        .await?)
}

/// Wait (bounded) for ICE gathering to complete, then return the
/// local description as JSON — the exact string published to
/// Firestore. Non-trickle: candidates are embedded in the SDP.
async fn gather_local_description(
    pc: &impl PeerConnection,
    gather_rx: &mut mpsc::Receiver<()>,
    timeout: Duration,
) -> Result<String> {
    tokio::time::timeout(timeout, gather_rx.recv())
        .await
        .context("timed out waiting for ICE gathering to complete")?;
    let desc = pc
        .local_description()
        .await
        .ok_or_else(|| anyhow::anyhow!("no local description after ICE gathering"))?;
    serde_json::to_string(&desc).context("serializing local SDP description")
}

/// The shared post-handshake chat loop: stdin lines → data channel,
/// data channel messages → stdout, until EOF / Ctrl-C / peer close.
async fn run_chat(
    dc: Arc<dyn DataChannel>,
    peer_name: &str,
    mut msg_rx: mpsc::Receiver<String>,
    opened_rx: oneshot::Receiver<()>,
    open_timeout: Duration,
) -> Result<()> {
    match tokio::time::timeout(open_timeout, opened_rx).await {
        Ok(Ok(())) => {}
        Ok(Err(_)) => bail!("data channel closed before it opened"),
        Err(_) => bail!("timed out waiting for the data channel to open"),
    }
    println!(
        "Connected to {peer_name}. Type a message and press Enter; Ctrl-D or Ctrl-C to hang up."
    );
    let stdin = BufReader::new(tokio::io::stdin());
    let mut lines = stdin.lines();
    loop {
        tokio::select! {
            line = lines.next_line() => {
                match line {
                    Ok(Some(text)) => {
                        if let Err(e) = dc.send_text(&text).await {
                            println!("Send failed ({e}); hanging up.");
                            break;
                        }
                    }
                    Ok(None) => break, // EOF: hang up cleanly
                    Err(e) => {
                        eprintln!("stdin read error: {e}");
                        break;
                    }
                }
            }
            msg = msg_rx.recv() => {
                match msg {
                    Some(text) => println!("{peer_name}: {text}"),
                    None => {
                        println!("{peer_name} disconnected.");
                        break;
                    }
                }
            }
            _ = tokio::signal::ctrl_c() => {
                println!("\nInterrupted; hanging up.");
                break;
            }
        }
    }
    Ok(())
}

struct ChatParts {
    handler: Arc<ChatHandler>,
    runtime: Arc<dyn Runtime>,
    gather_rx: mpsc::Receiver<()>,
    msg_rx: mpsc::Receiver<String>,
    opened_rx: oneshot::Receiver<()>,
    dc_rx: oneshot::Receiver<Arc<dyn DataChannel>>,
}

/// Create the handler + channels both sides need, before the peer
/// connection exists (the builder consumes the handler).
fn chat_parts() -> ChatParts {
    let runtime = default_runtime().expect("webrtc runtime feature not enabled");
    let (gather_tx, gather_rx) = mpsc::channel::<()>(1);
    let (msg_tx, msg_rx) = mpsc::channel::<String>(64);
    let (open_tx, opened_rx) = oneshot::channel::<()>();
    let (dc_tx, dc_rx) = oneshot::channel::<Arc<dyn DataChannel>>();
    let handler = Arc::new(ChatHandler {
        runtime: runtime.clone(),
        gather_tx,
        dc_tx: Arc::new(Mutex::new(Some(dc_tx))),
        open_tx: Arc::new(Mutex::new(Some(open_tx))),
        msg_tx,
    });
    ChatParts {
        handler,
        runtime,
        gather_rx,
        msg_rx,
        opened_rx,
        dc_rx,
    }
}

async fn run_offer(
    client: &SignalingClient,
    session: Option<String>,
    name: &str,
    stun_servers: Vec<String>,
    timeout: Duration,
) -> Result<()> {
    let session_id = sanitize_session_id(&session.unwrap_or_else(random_session_code))?;
    let mut parts = chat_parts();
    let pc =
        build_peer_connection(&stun_servers, parts.handler.clone(), parts.runtime.clone()).await?;

    // Caller creates the channel locally; it opens once the
    // handshake completes.
    let dc = pc
        .create_data_channel(DATA_CHANNEL_LABEL, None)
        .await
        .context("creating data channel")?;
    spawn_dc_loop(
        parts.runtime.clone(),
        dc.clone(),
        parts.handler.msg_tx.clone(),
        parts.handler.open_tx.clone(),
    );

    let offer = pc.create_offer(None).await.context("creating offer")?;
    pc.set_local_description(offer)
        .await
        .context("setting local description (offer)")?;
    let offer_json = gather_local_description(&pc, &mut parts.gather_rx, timeout).await?;
    println!("ICE gathering complete.");

    client
        .create_session(&session_id, &offer_json, name)
        .await?;
    println!(
        "Offer published to Firestore session '{session_id}'.\n\
         Ask the other side to run:\n\
         \x20   webrtc_firebase answer --session {session_id} --name <their-name>\n\
         Waiting up to {}s for the answer...",
        timeout.as_secs()
    );

    // Poll the session document for the callee's answer.
    let deadline = tokio::time::Instant::now() + timeout;
    let callee_name = loop {
        match client.get_session(&session_id).await {
            Ok(Some(session)) if !session.answer.trim().is_empty() => {
                let answer: RTCSessionDescription = serde_json::from_str(&session.answer)
                    .context("parsing answer SDP from Firestore")?;
                pc.set_remote_description(answer)
                    .await
                    .context("setting remote description (answer)")?;
                println!("Answer received from '{}'.", session.callee_name);
                break if session.callee_name.trim().is_empty() {
                    "peer".to_string()
                } else {
                    session.callee_name
                };
            }
            Ok(_) => {}
            Err(e) => eprintln!("(polling session: {e})"),
        }
        if tokio::time::Instant::now() >= deadline {
            bail!(
                "timed out after {}s waiting for an answer on session '{session_id}' \
                 (is the other side running `answer --session {session_id}`?)",
                timeout.as_secs()
            );
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    };

    run_chat(
        dc,
        &callee_name,
        parts.msg_rx,
        parts.opened_rx,
        Duration::from_secs(30),
    )
    .await?;
    pc.close().await.context("closing peer connection")?;
    println!("Session '{session_id}' closed. The Firestore document remains (delete it in the console to clean up).");
    Ok(())
}

async fn run_answer(
    client: &SignalingClient,
    session: &str,
    name: &str,
    stun_servers: Vec<String>,
    timeout: Duration,
) -> Result<()> {
    let session_id = sanitize_session_id(session)?;

    // Poll for the caller's offer first, so this side can be
    // started before or after the caller.
    println!(
        "Waiting up to {}s for session '{session_id}' to appear in Firestore...",
        timeout.as_secs()
    );
    let deadline = tokio::time::Instant::now() + timeout;
    let (offer_json, caller_name) = loop {
        match client.get_session(&session_id).await {
            Ok(Some(session)) if !session.offer.trim().is_empty() => {
                let caller = if session.caller_name.trim().is_empty() {
                    "peer".to_string()
                } else {
                    session.caller_name
                };
                break (session.offer, caller);
            }
            Ok(_) => {}
            Err(e) => eprintln!("(polling session: {e})"),
        }
        if tokio::time::Instant::now() >= deadline {
            bail!(
                "timed out after {}s waiting for an offer on session '{session_id}' \
                 (is the other side running `offer --session {session_id}`?)",
                timeout.as_secs()
            );
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    };
    println!("Offer received from '{caller_name}'.");

    let mut parts = chat_parts();
    let pc =
        build_peer_connection(&stun_servers, parts.handler.clone(), parts.runtime.clone()).await?;

    let offer: RTCSessionDescription =
        serde_json::from_str(&offer_json).context("parsing offer SDP from Firestore")?;
    pc.set_remote_description(offer)
        .await
        .context("setting remote description (offer)")?;
    let answer = pc.create_answer(None).await.context("creating answer")?;
    pc.set_local_description(answer)
        .await
        .context("setting local description (answer)")?;
    let answer_json = gather_local_description(&pc, &mut parts.gather_rx, timeout).await?;
    println!("ICE gathering complete.");

    client.set_answer(&session_id, &answer_json, name).await?;
    println!("Answer published. Waiting for the data channel to open...");

    let dc = tokio::time::timeout(Duration::from_secs(30), parts.dc_rx)
        .await
        .context("timed out waiting for the caller's data channel")?
        .context("data channel hand-off closed unexpectedly")?;

    run_chat(
        dc,
        &caller_name,
        parts.msg_rx,
        parts.opened_rx,
        Duration::from_secs(1),
    )
    .await?;
    pc.close().await.context("closing peer connection")?;
    println!("Session '{session_id}' closed.");
    Ok(())
}

fn resolved_config(cli: &Cli) -> FirebaseConfig {
    let mut config = FirebaseConfig::from_env();
    if let Some(v) = &cli.project_id {
        config = config.with_overrides(&[("FIREBASE_PROJECT_ID".into(), v.clone())]);
    }
    if let Some(v) = &cli.api_key {
        config = config.with_overrides(&[("FIREBASE_API_KEY".into(), v.clone())]);
    }
    if let Some(v) = &cli.database {
        config = config.with_overrides(&[("FIREBASE_DATABASE_ID".into(), v.clone())]);
    }
    config
}

fn stun_list(provided: Vec<String>) -> Vec<String> {
    if provided.is_empty() {
        vec![DEFAULT_STUN.to_string()]
    } else {
        provided
    }
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = resolved_config(&cli);

    if matches!(cli.command, Commands::ShowConfig) {
        let key = &config.api_key;
        let shown = if key.len() >= 4 {
            format!("…{}", &key[key.len() - 4..])
        } else {
            "…".to_string()
        };
        println!("projectId:        {}", config.project_id);
        println!("databaseId:       {}", config.database_id);
        println!("apiKey:           {shown}");
        println!("authDomain:       {}", config.auth_domain);
        println!("storageBucket:    {}", config.storage_bucket);
        println!("messagingSenderId:{}", config.messaging_sender_id);
        println!("appId:            {}", config.app_id);
        println!(
            "idToken:          {}",
            if cli.id_token.is_some() {
                "set (via flag/env)"
            } else {
                "not set (relying on security rules)"
            }
        );
        return Ok(());
    }

    let client = SignalingClient::new(config, cli.id_token.clone())?;

    match &cli.command {
        Commands::ShowConfig => unreachable!(),
        Commands::Offer {
            session,
            name,
            stun_servers,
            timeout_secs,
        } => {
            run_offer(
                &client,
                session.clone(),
                name,
                stun_list(stun_servers.clone()),
                Duration::from_secs(*timeout_secs),
            )
            .await
        }
        Commands::Answer {
            session,
            name,
            stun_servers,
            timeout_secs,
        } => {
            run_answer(
                &client,
                session,
                name,
                stun_list(stun_servers.clone()),
                Duration::from_secs(*timeout_secs),
            )
            .await
        }
    }
}
