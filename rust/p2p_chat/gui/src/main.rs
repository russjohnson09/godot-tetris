//! `p2p_chat_gui` — an egui GUI built on the `p2p_chat` library.
//!
//! The windowed counterpart of the demo binary in `../src/main.rs`:
//! **Listen** on a TCP port (announcing yourself on the LAN via mDNS
//! unless turned off) and share the shown address out-of-band,
//! **Discover** LAN peers that announced themselves via mDNS and dial
//! one of them, or **Dial** an address a peer shared with you (LAN IP,
//! public IPv4 with port-forward, or global IPv6) — then chat over the
//! one direct TCP connection. There is no server of any kind: no
//! signalling, STUN/TURN, relay or bootstrap node (see
//! `../README.MD` for the NAT limitations that honest trade-off causes).
//!
//! ```sh
//! cargo run -p p2p_chat_gui              # egui window (from rust/p2p_chat)
//! cargo run -p p2p_chat_gui -- --check   # brief mDNS browse once; exit 1 if browsing fails
//! ```
//!
//! All blocking work (binding/accepting, connecting, the ~3 s mDNS
//! browse, receiving lines) runs on background threads whose results
//! the window polls each frame, so the UI never freezes. Unlike the
//! demo binary it needs a display and the system libraries eframe's
//! native backend links against (see `README.MD` in this directory);
//! `--check`/`--help` need neither.
//!
//! The screen state (`P2pGuiApp`) and the pure helpers (bind/port
//! formatting and parsing, log/transcript capping) are kept separate
//! from egui drawing and are covered by unit tests that need no
//! display, including loopback send/receive tests, mirroring the
//! `tts_wrapper_gui` split.

use eframe::egui;
use mdns_sd::ServiceDaemon;
use p2p_chat::{
    advertise, connect, discover, listen, primary_local_ipv4, DiscoveredPeer, LineSender,
    PeerLink, SERVICE_TYPE,
};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

/// How many recent events the window keeps in its event log.
const MAX_LOG_LINES: usize = 6;
/// How many chat lines the transcript keeps (oldest drop off the top).
const MAX_MESSAGES: usize = 500;
/// How long **Discover** browses the LAN (the CLI's default).
const DISCOVER_TIMEOUT: Duration = Duration::from_secs(3);
/// How often the window repaints while connected (so incoming lines
/// appear promptly).
const REPAINT_DELAY: Duration = Duration::from_millis(150);

/// Formats a bind address the way `TcpListener::bind` wants it:
/// `"0.0.0.0:4700"`, `"[::]:4700"` for a bare IPv6 bind.
fn format_bind(bind_ip: &str, port: u16) -> String {
    if bind_ip.contains(':') && !bind_ip.starts_with('[') {
        format!("[{bind_ip}]:{port}")
    } else {
        format!("{bind_ip}:{port}")
    }
}

/// Whether listening on `bind_ip` would be reachable at this host's
/// LAN address `ip` (the CLI's mDNS-announcement guard).
fn bind_ip_would_reach(bind_ip: &str, ip: IpAddr) -> bool {
    bind_ip == "0.0.0.0" || bind_ip == "::" || bind_ip == ip.to_string()
}

/// Parses the port text field: empty means 0 (ephemeral port, the OS
/// picks one — what the address shown afterwards reports).
fn parse_port(text: &str) -> Result<u16, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }
    trimmed
        .parse::<u16>()
        .map_err(|_| format!("port '{trimmed}' is not a number from 0 to 65535"))
}

/// Where the window is in the listen/dial/chat lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Listening,
    Connecting,
    Connected,
}

/// Events from the background listener thread.
enum ListenEvent {
    /// Bound and accepting; `note` explains the mDNS announcement.
    Listening { addr: SocketAddr, note: Option<String> },
    /// A peer connected; the daemon (if announcing) moves to the app
    /// so the announcement stays up for the chat.
    Connected {
        link: PeerLink,
        daemon: Option<ServiceDaemon>,
    },
    /// Bind or accept failed (terminal).
    Failed(String),
    /// **Stop listening** was pressed and the wake-up connection was
    /// accepted and discarded (terminal).
    Cancelled,
}

/// Events from the background receiving thread.
enum ChatEvent {
    Line(String),
    /// The peer sent `/quit`.
    PeerLeft,
    /// The peer closed the connection (clean EOF).
    Disconnected,
    /// Receiving failed (terminal).
    Failed(String),
}

/// State behind the P2P chat window.
///
/// Holds the listen/dial form fields, the discovered LAN peers, the
/// chat transcript and draft input, and — while connected — the
/// sending half of the `PeerLink` plus the mDNS daemon to keep alive.
/// Action methods (`start_listen`, `start_dial`, `send_message`, ...)
/// do not touch egui, which keeps them unit-testable without a
/// display; `eframe::App::ui` only draws this state, forwards widget
/// events to it, and polls the background-thread channels.
struct P2pGuiApp {
    // Listen form.
    name: String,
    bind_ip: String,
    port_text: String,
    announce_on_lan: bool,
    // Dial form.
    dial_address: String,
    // Discovery results.
    discovered: Vec<DiscoveredPeer>,
    discovering: bool,
    // Chat.
    messages: Vec<String>,
    input_text: String,
    // Connection state.
    phase: Phase,
    listening_addr: Option<SocketAddr>,
    /// `"192.168.1.20:4700"`-style LAN address to share, when known.
    lan_hint: Option<String>,
    peer_addr: Option<SocketAddr>,
    sender: Option<LineSender>,
    daemon: Option<ServiceDaemon>,
    listen_cancel: Arc<AtomicBool>,
    // Background-thread result channels (polled in `show`).
    listen_rx: Option<Receiver<ListenEvent>>,
    dial_rx: Option<Receiver<Result<PeerLink, String>>>,
    discover_rx: Option<Receiver<Result<Vec<DiscoveredPeer>, String>>>,
    chat_rx: Option<Receiver<ChatEvent>>,
    log: Vec<String>,
}

impl Default for P2pGuiApp {
    fn default() -> Self {
        Self::empty()
    }
}

impl P2pGuiApp {
    /// A fresh window state: nothing listening, dialing or connected.
    /// Tests start here.
    fn empty() -> Self {
        P2pGuiApp {
            name: String::new(),
            bind_ip: "0.0.0.0".to_string(),
            port_text: String::new(),
            announce_on_lan: true,
            dial_address: String::new(),
            discovered: Vec::new(),
            discovering: false,
            messages: Vec::new(),
            input_text: String::new(),
            phase: Phase::Idle,
            listening_addr: None,
            lan_hint: None,
            peer_addr: None,
            sender: None,
            daemon: None,
            listen_cancel: Arc::new(AtomicBool::new(false)),
            listen_rx: None,
            dial_rx: None,
            discover_rx: None,
            chat_rx: None,
            log: Vec::new(),
        }
    }

    fn is_connected(&self) -> bool {
        self.phase == Phase::Connected
    }

    /// **Listen** is offered only from idle (nothing in flight).
    fn can_listen(&self) -> bool {
        self.phase == Phase::Idle && !self.discovering && self.dial_rx.is_none()
    }

    /// **Stop listening** while a listener thread is waiting.
    fn can_stop_listening(&self) -> bool {
        self.phase == Phase::Listening
    }

    /// **Discover** browses only from idle.
    fn can_discover(&self) -> bool {
        self.phase == Phase::Idle && !self.discovering && self.dial_rx.is_none()
    }

    /// **Connect** needs an idle window and a non-blank address.
    fn can_dial(&self) -> bool {
        self.phase == Phase::Idle
            && !self.discovering
            && self.listen_rx.is_none()
            && !self.dial_address.trim().is_empty()
    }

    /// **Send** needs a live connection and non-blank draft text (the
    /// line protocol itself would happily carry blank lines; the
    /// button simply avoids sending accidental empty messages).
    fn can_send(&self) -> bool {
        self.is_connected()
            && self.sender.is_some()
            && !self.input_text.trim().is_empty()
    }

    /// **Disconnect** is offered while connected.
    fn can_disconnect(&self) -> bool {
        self.is_connected()
    }

    /// One-line status for the top of the window.
    fn status_text(&self) -> String {
        match self.phase {
            Phase::Connected => {
                let peer = self
                    .peer_addr
                    .map(|addr| addr.to_string())
                    .unwrap_or_else(|| "peer".to_string());
                format!("Connected to {peer} — type below and press Send (or Enter)")
            }
            Phase::Listening => {
                let addr = self
                    .listening_addr
                    .map(|addr| addr.to_string())
                    .unwrap_or_else(|| "?".to_string());
                match &self.lan_hint {
                    Some(lan) => format!(
                        "Listening on {addr} — on this Wi-Fi, dial {lan}; \
                         waiting for a peer… (share an address out-of-band \
                         to connect across the internet)"
                    ),
                    None => format!(
                        "Listening on {addr} — waiting for a peer… \
                         (share an address out-of-band to connect across \
                         the internet)"
                    ),
                }
            }
            Phase::Connecting => format!("Connecting to {}…", self.dial_address.trim()),
            Phase::Idle => {
                if self.discovering {
                    "Searching this Wi-Fi for p2p_chat peers via mDNS (3 s)…".to_string()
                } else {
                    "Not connected — listen, discover LAN peers, or dial an \
                     address directly. No account or server needed."
                        .to_string()
                }
            }
        }
    }

    fn log(&mut self, message: String) {
        self.log.push(message);
        let excess = self.log.len().saturating_sub(MAX_LOG_LINES);
        if excess > 0 {
            self.log.drain(..excess);
        }
    }

    fn push_message(&mut self, line: String) {
        self.messages.push(line);
        let excess = self.messages.len().saturating_sub(MAX_MESSAGES);
        if excess > 0 {
            self.messages.drain(..excess);
        }
    }

    fn push_own(&mut self, text: &str) {
        self.push_message(format!("You: {text}"));
    }

    fn push_peer(&mut self, text: &str) {
        self.push_message(format!("Peer: {text}"));
    }

    fn push_system(&mut self, text: &str) {
        self.push_message(format!("System: {text}"));
    }

    /// Stores a discovery result and logs the outcome (also used by
    /// the polling code when the browse thread reports back).
    fn apply_discovered(&mut self, peers: Vec<DiscoveredPeer>) {
        let count = peers.len();
        self.discovered = peers;
        self.discovering = false;
        if count == 0 {
            self.log(
                "no p2p_chat peers found on this network — peers must \
                 press Listen on the same Wi-Fi"
                    .to_string(),
            );
        } else {
            self.log(format!(
                "{count} peer{} found on the LAN",
                if count == 1 { "" } else { "s" }
            ));
        }
    }

    /// Fills the dial box from a discovered peer (row selection; the
    /// connection itself is `connect_discovered`).
    fn select_peer(&mut self, index: usize) {
        if let Some(peer) = self.discovered.get(index) {
            self.dial_address = peer.address.to_string();
            self.log(format!(
                "selected {} at {}",
                peer.name, peer.address
            ));
        }
    }

    /// Starts listening in the background: bind, announce on the LAN
    /// (unless turned off), then block in `accept` off the UI thread.
    fn start_listen(&mut self) {
        if !self.can_listen() {
            return;
        }
        let port = match parse_port(&self.port_text) {
            Ok(port) => port,
            Err(error) => {
                self.log(error);
                return;
            }
        };
        let bind_ip = self.bind_ip.trim().to_string();
        if bind_ip.is_empty() {
            self.log("bind IP is empty — use 0.0.0.0 (all IPv4) or :: (IPv6)".to_string());
            return;
        }
        let name = self.name.trim().to_string();
        let announce = self.announce_on_lan;
        let bind = format_bind(&bind_ip, port);
        let (tx, rx) = channel();
        self.listen_cancel = Arc::new(AtomicBool::new(false));
        let cancel = Arc::clone(&self.listen_cancel);
        self.listen_rx = Some(rx);
        self.phase = Phase::Listening;
        self.listening_addr = None;
        self.lan_hint = None;
        let bind_for_thread = bind.clone();
        std::thread::spawn(move || {
            let (listener, addr) = match listen(&bind_for_thread) {
                Ok(pair) => pair,
                Err(error) => {
                    let _ = tx.send(ListenEvent::Failed(format!(
                        "could not listen on {bind_for_thread}: {error}"
                    )));
                    return;
                }
            };
            let mut daemon = None;
            let mut note = None;
            if announce {
                match primary_local_ipv4() {
                    Some(ip) if bind_ip_would_reach(&bind_ip, ip) => {
                        let peer_name = if name.is_empty() {
                            format!("peer-{}", addr.port())
                        } else {
                            name.clone()
                        };
                        match advertise(&peer_name, ip, addr.port()) {
                            Ok(started) => {
                                daemon = Some(started);
                                note = Some(format!("announced as '{peer_name}' on the LAN via mDNS"));
                            }
                            Err(error) => {
                                note = Some(format!(
                                    "mDNS announcement failed ({error}); direct dial still works"
                                ));
                            }
                        }
                    }
                    Some(_) => {
                        note = Some(format!(
                            "not announcing on the LAN because --bind {bind_ip} \
                             is not this host's LAN address"
                        ));
                    }
                    None => {
                        note = Some("no LAN IPv4 address found — mDNS announcement skipped".to_string());
                    }
                }
            }
            if tx
                .send(ListenEvent::Listening {
                    addr,
                    note,
                })
                .is_err()
            {
                return;
            }
            match p2p_chat::accept(&listener) {
                Ok(link) => {
                    if cancel.load(Ordering::SeqCst) {
                        let _ = tx.send(ListenEvent::Cancelled);
                    } else {
                        let _ = tx.send(ListenEvent::Connected { link, daemon });
                    }
                }
                Err(error) => {
                    let _ = tx.send(ListenEvent::Failed(format!("accept failed: {error}")));
                }
            }
        });
        self.log(format!("listening starting on {bind}…"));
    }

    /// Asks the listener thread to stop: arms the cancel flag, then
    /// makes a throwaway loopback connection so the blocked `accept`
    /// wakes up, sees the flag, and discards it.
    fn stop_listening(&mut self) {
        if !self.can_stop_listening() {
            return;
        }
        self.listen_cancel.store(true, Ordering::SeqCst);
        if let Some(addr) = self.listening_addr {
            let wake = if addr.ip().is_unspecified() {
                SocketAddr::new(IpAddr::from([127, 0, 0, 1]), addr.port())
            } else {
                addr
            };
            let _ = TcpStream::connect(wake);
        }
        self.log("stopping listener…".to_string());
    }

    /// Starts the ~3 s mDNS browse in the background.
    fn start_discover(&mut self) {
        if !self.can_discover() {
            return;
        }
        let (tx, rx) = channel();
        self.discover_rx = Some(rx);
        self.discovering = true;
        std::thread::spawn(move || {
            let result = discover(DISCOVER_TIMEOUT).map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        self.log("discovering LAN peers via mDNS (3 s)…".to_string());
    }

    /// Dials `address` in the background (connecting can block).
    fn start_dial(&mut self, address: String) {
        if self.phase != Phase::Idle || self.discovering || self.listen_rx.is_some() {
            return;
        }
        let address = address.trim().to_string();
        if address.is_empty() {
            self.log("type a peer address first (host:port)".to_string());
            return;
        }
        self.dial_address = address.clone();
        let (tx, rx) = channel();
        self.dial_rx = Some(rx);
        self.phase = Phase::Connecting;
        let address_for_thread = address.clone();
        std::thread::spawn(move || {
            let result = connect(&address_for_thread).map_err(|error| {
                format!("could not connect to {address_for_thread}: {error}")
            });
            let _ = tx.send(result);
        });
        self.log(format!("connecting to {address}…"));
    }

    /// Dials a discovered LAN peer by list index.
    fn connect_discovered(&mut self, index: usize) {
        self.select_peer(index);
        let address = self.dial_address.clone();
        self.start_dial(address);
    }

    /// Sends the draft input as one chat line. On success the line
    /// joins the transcript as `You: …` and the box clears; a draft
    /// of exactly `/quit` also leaves the chat (like the CLI). A
    /// failed send is logged and the draft kept for a retry.
    fn send_message(&mut self) {
        let Some(sender) = self.sender.as_mut() else {
            self.log("not connected — nothing was sent".to_string());
            return;
        };
        let text = self.input_text.clone();
        match sender.send_line(&text) {
            Ok(()) => {
                let quit = text == "/quit";
                self.push_own(&text);
                self.input_text.clear();
                if quit {
                    self.push_system("You left the chat");
                    self.disconnect_local();
                }
            }
            Err(error) => {
                self.log(format!("could not send: {error}"));
            }
        }
    }

    /// Tears the connection down locally (best-effort `close_write`,
    /// then drop sender/daemon/receiver). The receiving thread
    /// notices via its channel closing or the peer's EOF; a thread
    /// blocked in `recv_line` when we disconnect may linger until
    /// the peer closes its side — unavoidable with the library's
    /// split halves, harmless for a demo.
    fn disconnect_local(&mut self) {
        if let Some(sender) = self.sender.take() {
            let _ = sender.close_write();
        }
        self.chat_rx = None;
        // Taking (and dropping) the daemon withdraws the LAN announcement.
        let _ = self.daemon.take();
        self.peer_addr = None;
        self.listening_addr = None;
        self.lan_hint = None;
        if self.phase == Phase::Connected || self.phase == Phase::Listening {
            self.phase = Phase::Idle;
        }
    }

    /// **Disconnect** button: tell the peer we are leaving, then
    /// tear down (the CLI sends `/quit` the same way).
    fn disconnect(&mut self) {
        if !self.can_disconnect() {
            return;
        }
        if let Some(sender) = self.sender.as_mut() {
            let _ = sender.send_line("/quit");
        }
        self.push_system("You left the chat");
        self.disconnect_local();
        self.log("disconnected".to_string());
    }

    /// Adopts a freshly connected link: splits it, starts the
    /// receiving thread, and records the peer/daemon.
    fn on_connected(&mut self, link: PeerLink, daemon: Option<ServiceDaemon>) {
        let peer = link.peer_addr();
        let (receiver, sender) = link.split();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut receiver = receiver;
            loop {
                let event = match receiver.recv_line() {
                    Ok(Some(text)) if text == "/quit" => ChatEvent::PeerLeft,
                    Ok(Some(text)) => ChatEvent::Line(text),
                    Ok(None) => ChatEvent::Disconnected,
                    Err(error) => ChatEvent::Failed(error.to_string()),
                };
                let terminal = !matches!(event, ChatEvent::Line(_));
                if tx.send(event).is_err() {
                    break;
                }
                if terminal {
                    break;
                }
            }
        });
        self.sender = Some(sender);
        self.chat_rx = Some(rx);
        self.daemon = daemon;
        self.peer_addr = Some(peer);
        self.listening_addr = None;
        self.lan_hint = None;
        self.phase = Phase::Connected;
        self.push_system(&format!("Connected to {peer}"));
        self.log(format!("connected to {peer}"));
    }

    /// Drains the listener thread's events into the state.
    fn poll_listen(&mut self) {
        let Some(rx) = self.listen_rx.take() else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(ListenEvent::Listening { addr, note }) => {
                    self.listening_addr = Some(addr);
                    self.lan_hint = primary_local_ipv4()
                        .map(|ip| format!("{ip}:{}", addr.port()));
                    self.log(format!("listening on {addr}"));
                    if let Some(note) = note {
                        self.log(note);
                    }
                }
                Ok(ListenEvent::Connected { link, daemon }) => {
                    self.on_connected(link, daemon);
                    return;
                }
                Ok(ListenEvent::Failed(error)) => {
                    self.log(error);
                    self.phase = Phase::Idle;
                    self.listening_addr = None;
                    self.log("listening stopped".to_string());
                    return;
                }
                Ok(ListenEvent::Cancelled) => {
                    self.phase = Phase::Idle;
                    self.listening_addr = None;
                    self.lan_hint = None;
                    self.log("listening stopped".to_string());
                    return;
                }
                Err(TryRecvError::Empty) => {
                    self.listen_rx = Some(rx);
                    return;
                }
                Err(TryRecvError::Disconnected) => {
                    if self.phase == Phase::Listening {
                        self.phase = Phase::Idle;
                        self.listening_addr = None;
                        self.log("listener ended".to_string());
                    }
                    return;
                }
            }
        }
    }

    /// Takes the dial thread's result, if it has landed.
    fn poll_dial(&mut self) {
        let Some(rx) = self.dial_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(link)) => self.on_connected(link, None),
            Ok(Err(error)) => {
                self.log(error);
                self.phase = Phase::Idle;
            }
            Err(TryRecvError::Empty) => {
                self.dial_rx = Some(rx);
            }
            Err(TryRecvError::Disconnected) => {
                self.log("connecting ended without a result".to_string());
                self.phase = Phase::Idle;
            }
        }
    }

    /// Takes the discovery thread's result, if it has landed.
    fn poll_discover(&mut self) {
        let Some(rx) = self.discover_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(peers)) => self.apply_discovered(peers),
            Ok(Err(error)) => {
                self.discovering = false;
                self.log(format!("discovery failed: {error}"));
            }
            Err(TryRecvError::Empty) => {
                self.discover_rx = Some(rx);
            }
            Err(TryRecvError::Disconnected) => {
                self.discovering = false;
                self.log("discovery ended without a result".to_string());
            }
        }
    }

    /// Drains incoming chat lines into the transcript.
    fn poll_incoming(&mut self) {
        let Some(rx) = self.chat_rx.take() else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(ChatEvent::Line(text)) => {
                    self.push_peer(&text);
                }
                Ok(ChatEvent::PeerLeft) => {
                    self.push_system("Peer left the chat");
                    self.disconnect_local();
                    self.log("peer left the chat".to_string());
                    return;
                }
                Ok(ChatEvent::Disconnected) => {
                    self.push_system("Peer disconnected");
                    self.disconnect_local();
                    self.log("peer disconnected".to_string());
                    return;
                }
                Ok(ChatEvent::Failed(error)) => {
                    self.push_system(&format!("connection error: {error}"));
                    self.disconnect_local();
                    self.log(format!("connection error: {error}"));
                    return;
                }
                Err(TryRecvError::Empty) => {
                    self.chat_rx = Some(rx);
                    return;
                }
                Err(TryRecvError::Disconnected) => {
                    if self.is_connected() {
                        self.push_system("Peer disconnected");
                        self.disconnect_local();
                    }
                    return;
                }
            }
        }
    }

    /// Polls every background channel (called once per frame).
    fn poll_background(&mut self) {
        self.poll_listen();
        self.poll_dial();
        self.poll_discover();
        self.poll_incoming();
    }

    /// Draws the whole window content into `ui` (called from `App::ui`).
    fn show(&mut self, ui: &mut egui::Ui) {
        self.poll_background();
        if self.phase != Phase::Idle || self.discovering {
            ui.ctx().request_repaint_after(REPAINT_DELAY);
        }

        let mut staged_dial_peer: Option<usize> = None;
        let mut send_on_enter = false;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("P2P Chat");
            ui.label(egui::RichText::new(
                "Serverless peer-to-peer chat over one direct TCP connection — \
                 listen, find a peer on this Wi-Fi, or dial an address a peer \
                 shared with you.",
            ));
            ui.separator();
            ui.label(egui::RichText::new(self.status_text()).strong());

            ui.add_space(4.0);
            ui.label(egui::RichText::new("1. Listen (then share your address)").strong());
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.name)
                        .desired_width(130.0)
                        .hint_text("e.g. Alice (optional)"),
                );
                ui.label("Bind:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.bind_ip)
                        .desired_width(110.0)
                        .hint_text("0.0.0.0"),
                );
                ui.label("Port:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.port_text)
                        .desired_width(70.0)
                        .hint_text("any"),
                );
                ui.checkbox(&mut self.announce_on_lan, "Announce on LAN (mDNS)");
            });
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.can_listen(), egui::Button::new("🎧 Listen"))
                    .clicked()
                {
                    self.start_listen();
                }
                if ui
                    .add_enabled(
                        self.can_stop_listening(),
                        egui::Button::new("⏹ Stop listening"),
                    )
                    .clicked()
                {
                    self.stop_listening();
                }
                ui.weak("Blank port = OS picks one; the status line shows the real address to share.");
            });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("2. Discover on this Wi-Fi (mDNS, no server)").strong(),
            );
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.can_discover(),
                        egui::Button::new("🔍 Discover LAN peers"),
                    )
                    .clicked()
                {
                    self.start_discover();
                }
                if self.discovering {
                    ui.weak("searching for 3 seconds…");
                }
            });
            if self.discovered.is_empty() {
                ui.weak("(no peers discovered yet — press Discover, or dial an address below)");
            } else {
                let peers_snapshot = self.discovered.clone();
                for (index, peer) in peers_snapshot.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.button("Dial").clicked() {
                            staged_dial_peer = Some(index);
                        }
                        ui.label(format!("{} — {}", peer.name, peer.address));
                    });
                }
            }

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("3. Dial a peer address (shared out-of-band)").strong(),
            );
            let mut dial_clicked = false;
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.dial_address)
                        .desired_width(280.0)
                        .hint_text("192.168.1.20:4700  or  [2001:db8::1]:4700"),
                );
                if ui
                    .add_enabled(self.can_dial(), egui::Button::new("📞 Connect"))
                    .clicked()
                {
                    dial_clicked = true;
                }
            });
            if dial_clicked {
                let address = self.dial_address.clone();
                self.start_dial(address);
            }
            if let Some(index) = staged_dial_peer {
                self.connect_discovered(index);
            }

            ui.separator();
            ui.label(egui::RichText::new("Conversation:").strong());
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if self.messages.is_empty() {
                        ui.weak("(no messages yet — connect to a peer to start chatting)");
                    }
                    for message in &self.messages {
                        ui.label(message);
                    }
                });

            ui.horizontal(|ui| {
                let hint = if self.is_connected() {
                    "Type a message… Enter sends (/quit leaves)"
                } else {
                    "Connect to a peer first, then type here…"
                };
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.input_text)
                        .desired_width(380.0)
                        .hint_text(hint),
                );
                if response.lost_focus()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter))
                {
                    send_on_enter = true;
                }
                if ui
                    .add_enabled(self.can_send(), egui::Button::new("Send"))
                    .clicked()
                {
                    self.send_message();
                }
                if ui
                    .add_enabled(self.can_disconnect(), egui::Button::new("Disconnect"))
                    .clicked()
                {
                    self.disconnect();
                }
            });

            if !self.log.is_empty() {
                ui.separator();
                ui.label(egui::RichText::new("Events:").strong());
                for entry in &self.log {
                    ui.label(format!("- {entry}"));
                }
            }

            ui.collapsing("Help", |ui| {
                ui.label(
                    "One peer presses Listen; the status line then shows the \
                     address to share. On the same Wi-Fi the other peer can \
                     press Discover (peers announce themselves with mDNS — \
                     the network itself is the directory, no server) and dial \
                     the listing, or dial the shared address directly. Across \
                     the internet, share your public IPv4 address plus the \
                     port (your router must forward it) or a global IPv6 \
                     address, out-of-band — spoken, messaged, written down. \
                     With no coordination server there is no NAT hole-punching: \
                     behind carrier-grade/symmetric NAT on both sides two \
                     peers simply cannot reach each other (see ../README.MD). \
                     Type one line at a time and press Send or Enter; \
                     /quit (or Disconnect) leaves. The transport is plaintext \
                     TCP with no authentication — anyone who can reach a \
                     listening port can connect, so treat this as a LAN \
                     demo, not a private messenger.",
                );
            });
        });
        if send_on_enter && self.can_send() {
            self.send_message();
        }
    }
}

impl eframe::App for P2pGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the egui window. Returns `Err` only if the native
/// window/event loop cannot be created (e.g. no display); network
/// problems are states shown inside the window, not errors.
fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(egui::vec2(680.0, 560.0))
            .with_title("P2P Chat"),
        ..Default::default()
    };
    eframe::run_native(
        "P2P Chat",
        options,
        Box::new(|_creation_context| Ok(Box::new(P2pGuiApp::empty()))),
    )
}

/// One-shot, non-interactive discovery report (the `--check` mode).
/// Returns the process exit code: `0` when an mDNS browse completed
/// (peers found are printed, possibly none), `1` when browsing itself
/// failed (e.g. no multicast-capable interface).
fn run_check() -> i32 {
    println!("p2p_chat_gui --check");
    println!("mDNS service type: {SERVICE_TYPE}");
    match primary_local_ipv4() {
        Some(ip) => println!("primary LAN IPv4: {ip}"),
        None => println!("primary LAN IPv4: (none found)"),
    }
    match discover(Duration::from_millis(500)) {
        Ok(peers) if peers.is_empty() => {
            println!("no p2p_chat peers discovered (500 ms browse)");
            0
        }
        Ok(peers) => {
            println!("{} peer(s) discovered:", peers.len());
            for peer in &peers {
                println!("  - {} at {}", peer.name, peer.address);
            }
            0
        }
        Err(error) => {
            eprintln!("error: discovery failed: {error}");
            eprintln!(
                "tip: peers must press Listen on the same Wi-Fi; \
                 mDNS needs a multicast-capable LAN interface"
            );
            1
        }
    }
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 p2p_chat_gui            egui window (default)\n\
     \x20 p2p_chat_gui --check    brief mDNS LAN browse once; exit 1 if browsing fails\n\
     \x20 p2p_chat_gui --help     show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            if let Err(error) = run_gui() {
                eprintln!("could not run the P2P Chat GUI: {error}");
                std::process::exit(1);
            }
        }
        Some("--check" | "check") => std::process::exit(run_check()),
        Some("--help" | "-h" | "help") => println!("{}", usage()),
        Some(other) => {
            eprintln!("Unknown argument '{other}'\n\n{}", usage());
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(name: &str, address: &str) -> DiscoveredPeer {
        DiscoveredPeer {
            name: name.to_string(),
            address: address.parse().expect("test address should parse"),
        }
    }

    /// Loopback pair with the GUI side recorded as `Connected`:
    /// returns the app, the peer's receiving half, and the peer's
    /// sending half (for feeding the app's incoming channel).
    fn connected_app() -> (P2pGuiApp, p2p_chat::LineReceiver, p2p_chat::LineSender) {
        let (listener, addr) = listen("127.0.0.1:0").expect("listen should succeed");
        let dialer = connect(&addr.to_string()).expect("connect should succeed");
        let accepted = p2p_chat::accept(&listener).expect("accept should succeed");
        let peer_addr = accepted.peer_addr();
        let (peer_recv, peer_send) = dialer.split();
        let (app_recv, app_send) = accepted.split();
        let mut app = P2pGuiApp::empty();
        app.sender = Some(app_send);
        app.peer_addr = Some(peer_addr);
        app.phase = Phase::Connected;
        // Park the app-side receiver in a thread through the same
        // channel the real receiver thread uses.
        let (tx, rx) = channel();
        app.chat_rx = Some(rx);
        std::thread::spawn(move || {
            let mut receiver = app_recv;
            loop {
                let event = match receiver.recv_line() {
                    Ok(Some(text)) if text == "/quit" => ChatEvent::PeerLeft,
                    Ok(Some(text)) => ChatEvent::Line(text),
                    Ok(None) => ChatEvent::Disconnected,
                    Err(error) => ChatEvent::Failed(error.to_string()),
                };
                let terminal = !matches!(event, ChatEvent::Line(_));
                if tx.send(event).is_err() || terminal {
                    break;
                }
            }
        });
        (app, peer_recv, peer_send)
    }

    #[test]
    fn empty_app_is_idle_with_defaults_and_cannot_act() {
        let app = P2pGuiApp::empty();
        assert_eq!(app.phase, Phase::Idle);
        assert_eq!(app.bind_ip, "0.0.0.0");
        assert_eq!(parse_port(&app.port_text), Ok(0));
        assert!(app.announce_on_lan);
        assert!(!app.is_connected());
        assert!(app.can_listen());
        assert!(app.can_discover());
        assert!(!app.can_dial());
        assert!(!app.can_send());
        assert!(!app.can_disconnect());
        assert!(!app.can_stop_listening());
        assert!(app.status_text().contains("Not connected"));
        assert!(app.messages.is_empty());
    }

    #[test]
    fn format_bind_handles_ipv4_ipv6_and_bracketed() {
        assert_eq!(format_bind("0.0.0.0", 4700), "0.0.0.0:4700");
        assert_eq!(format_bind("192.168.1.20", 0), "192.168.1.20:0");
        assert_eq!(format_bind("::", 4700), "[::]:4700");
        assert_eq!(format_bind("[::1]", 9), "[::1]:9");
    }

    #[test]
    fn parse_port_accepts_blank_and_numbers_rejects_junk() {
        assert_eq!(parse_port(""), Ok(0));
        assert_eq!(parse_port("  "), Ok(0));
        assert_eq!(parse_port("4700"), Ok(4700));
        assert_eq!(parse_port(" 4700 "), Ok(4700));
        assert!(parse_port("http").is_err());
        assert!(parse_port("99999").is_err());
        assert!(parse_port("-1").is_err());
    }

    #[test]
    fn bind_ip_would_reach_matches_listen_and_exact_lan_only() {
        let lan: IpAddr = "192.168.1.20".parse().expect("lan ip");
        assert!(bind_ip_would_reach("0.0.0.0", lan));
        assert!(bind_ip_would_reach("::", lan));
        assert!(bind_ip_would_reach("192.168.1.20", lan));
        assert!(!bind_ip_would_reach("10.0.0.2", lan));
    }

    #[test]
    fn send_without_connection_logs_and_keeps_draft() {
        let mut app = P2pGuiApp::empty();
        app.input_text = "hello?".to_string();
        app.send_message();
        assert_eq!(app.input_text, "hello?");
        assert!(app
            .log
            .iter()
            .any(|entry| entry.contains("not connected")));
        assert!(app.messages.is_empty());
    }

    #[test]
    fn send_message_delivers_line_and_records_you_prefix() {
        let (mut app, mut peer_recv, _peer_send) = connected_app();
        app.input_text = "hello from the gui".to_string();
        assert!(app.can_send());
        app.send_message();
        assert_eq!(
            peer_recv.recv_line().expect("peer recv should succeed"),
            Some("hello from the gui".to_string())
        );
        assert_eq!(app.messages, vec!["You: hello from the gui".to_string()]);
        assert!(app.input_text.is_empty());
    }

    #[test]
    fn incoming_lines_poll_into_transcript_as_peer_prefix() {
        let (mut app, _peer_recv, mut peer_send) = connected_app();
        peer_send.send_line("hi from the other side").expect("peer send");
        // Wait briefly for the receiver thread to forward the line.
        for _ in 0..50 {
            app.poll_background();
            if app.messages.iter().any(|m| m.contains("hi from the other side")) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(app
            .messages
            .iter()
            .any(|m| m == "Peer: hi from the other side"));
        assert!(app.is_connected());
    }

    #[test]
    fn peer_quit_line_disconnects_the_app() {
        let (mut app, _peer_recv, mut peer_send) = connected_app();
        peer_send.send_line("/quit").expect("peer send quit");
        for _ in 0..50 {
            app.poll_background();
            if !app.is_connected() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!app.is_connected());
        assert_eq!(app.phase, Phase::Idle);
        assert!(app.sender.is_none());
        assert!(app
            .messages
            .iter()
            .any(|m| m.contains("Peer left the chat")));
    }

    #[test]
    fn sending_quit_sends_line_records_it_and_disconnects() {
        let (mut app, mut peer_recv, _peer_send) = connected_app();
        app.input_text = "/quit".to_string();
        app.send_message();
        assert_eq!(
            peer_recv.recv_line().expect("peer recv should succeed"),
            Some("/quit".to_string())
        );
        assert!(!app.is_connected());
        assert!(app.messages.contains(&"You: /quit".to_string()));
        assert!(app
            .messages
            .iter()
            .any(|m| m.contains("You left the chat")));
    }

    #[test]
    fn apply_discovered_stores_peers_and_select_fills_dial_box() {
        let mut app = P2pGuiApp::empty();
        app.apply_discovered(vec![
            peer("Alice", "192.168.1.20:4700"),
            peer("Bob", "192.168.1.30:4701"),
        ]);
        assert_eq!(app.discovered.len(), 2);
        assert!(!app.discovering);
        app.select_peer(1);
        assert_eq!(app.dial_address, "192.168.1.30:4701");
        // Out-of-range selection is a harmless no-op.
        app.select_peer(9);
        assert_eq!(app.dial_address, "192.168.1.30:4701");
        assert!(app.can_dial());
    }

    #[test]
    fn log_is_capped_and_transcript_is_capped() {
        let mut app = P2pGuiApp::empty();
        for index in 0..(MAX_LOG_LINES + 3) {
            app.log(format!("line {index}"));
        }
        assert_eq!(app.log.len(), MAX_LOG_LINES);
        assert_eq!(app.log[0], "line 3");
        for index in 0..(MAX_MESSAGES + 5) {
            app.push_system(&format!("msg {index}"));
        }
        assert_eq!(app.messages.len(), MAX_MESSAGES);
        assert!(app.messages[0].contains("msg 5"));
    }

    #[test]
    fn status_text_tracks_each_phase() {
        let mut app = P2pGuiApp::empty();
        app.phase = Phase::Listening;
        app.listening_addr = Some("0.0.0.0:4700".parse().expect("addr"));
        app.lan_hint = Some("192.168.1.20:4700".to_string());
        let status = app.status_text();
        assert!(status.contains("Listening on 0.0.0.0:4700"), "{status}");
        assert!(status.contains("192.168.1.20:4700"), "{status}");
        app.phase = Phase::Connecting;
        app.dial_address = "203.0.113.7:4700".to_string();
        assert!(app.status_text().contains("Connecting to 203.0.113.7:4700"));
        app.phase = Phase::Connected;
        app.peer_addr = Some("192.168.1.20:4700".parse().expect("peer addr"));
        assert!(app.status_text().contains("Connected to 192.168.1.20:4700"));
    }

    #[test]
    fn usage_lists_window_check_and_help_modes() {
        let usage = usage();
        assert!(usage.contains("p2p_chat_gui"));
        assert!(usage.contains("--check"));
        assert!(usage.contains("--help"));
    }

    #[test]
    fn run_check_never_panics() {
        // Exit code is machine-dependent (0 when an mDNS browse
        // completes, 1 without multicast); the contract is simply
        // that it returns one of them instead of hanging/panicking.
        let code = run_check();
        assert!(code == 0 || code == 1, "unexpected exit code {code}");
    }
}

