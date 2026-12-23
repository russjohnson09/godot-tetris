//! `p2p_chat` — peer-to-peer line chat with **no server dependencies**.
//!
//! Two peers talk over one direct TCP connection. There is no
//! signalling server, STUN/TURN server, relay, or bootstrap node
//! anywhere in the design:
//!
//! - **On a shared Wi-Fi / LAN**, peers find each other with multicast
//!   DNS (mDNS, RFC 6762/6763) via the `mdns-sd` crate: [`advertise`]
//!   announces this peer, [`discover`] lists peers that announced
//!   themselves. mDNS is a link-local multicast protocol — the
//!   "directory" is the network itself, not a server.
//! - **Across the internet**, one peer listens on a TCP port and the
//!   other connects to its address, which is shared out-of-band (read
//!   it out, send it in a message, write it on paper — the same way
//!   one shares an IP address today). This works with a public IPv4
//!   address plus a router port-forward, or with a global IPv6 address
//!   (no port-forward needed). It does **not** traverse carrier-grade
//!   NAT or symmetric NATs — with no coordination server to exchange
//!   rendezvous hints through, that is impossible in general; see
//!   `README.MD` for details and the alternatives that were rejected
//!   because they reintroduce servers.
//!
//! # Wire protocol
//!
//! Deliberately minimal: one UTF-8 message per line (`\n`-terminated)
//! over the TCP stream. [`PeerLink::send_line`] rejects embedded
//! newlines so the framing cannot desynchronise.
//!
//! # Example
//!
//! ```no_run
//! use p2p_chat::{connect, listen};
//!
//! // Listener side (prints the address to share with the other peer):
//! let (listener, addr) = listen("0.0.0.0:0")?;
//! println!("share this address: {addr}");
//! let mut peer = p2p_chat::accept(&listener)?;
//! peer.send_line("hello")?;
//! println!("peer said: {:?}", peer.recv_line()?);
//!
//! // Dialer side:
//! let mut peer = connect("192.168.1.20:5200")?;
//! peer.send_line("hello")?;
//! # Ok::<(), std::io::Error>(())
//! ```
//!
//! On a LAN the dialer can instead pick an address from [`discover`].
//!
//! # Security note
//!
//! The transport is plaintext TCP with no authentication: anyone who
//! can reach the listening port can connect and chat. That is fine
//! for a LAN toy/demo; do not expose it to the internet expecting
//! privacy. See `README.MD`.

pub mod discovery;

pub use discovery::{advertise, discover, DiscoveredPeer, SERVICE_TYPE};

use std::io::{self, BufRead, BufReader, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};

/// A connected peer: one half reads lines, the other writes them.
///
/// Use [`PeerLink::split`] to hand the halves to two threads (the chat
/// binary does this: one thread copies stdin to the peer, the main
/// thread prints whatever the peer sends).
pub struct PeerLink {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    peer_addr: SocketAddr,
}

/// The receiving half of a split [`PeerLink`].
pub struct LineReceiver {
    reader: BufReader<TcpStream>,
}

/// The sending half of a split [`PeerLink`].
pub struct LineSender {
    writer: TcpStream,
}

/// Binds a TCP listener on `bind` (e.g. `"0.0.0.0:0"` for all IPv4
/// interfaces on an ephemeral port, `"[::]:4700"` for IPv6) and returns
/// it with the actual local address to share with the dialing peer.
///
/// # Errors
///
/// Propagates the underlying `std::io` bind error (address in use,
/// permission denied, ...).
pub fn listen(bind: &str) -> io::Result<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind(bind)?;
    let addr = listener.local_addr()?;
    Ok((listener, addr))
}

/// Accepts one incoming peer connection.
///
/// # Errors
///
/// Propagates the underlying `std::io` accept error.
pub fn accept(listener: &TcpListener) -> io::Result<PeerLink> {
    let (stream, peer_addr) = listener.accept()?;
    PeerLink::from_stream(stream, peer_addr)
}

/// Connects to a peer at `address`: an IP socket address
/// (`"192.168.1.20:5200"`, `"[2001:db8::1]:5200"`) or a host name with
/// port (`"my-pc.local:5200"`). This is the across-the-internet path
/// when the address is a public IPv4/IPv6 address shared out-of-band,
/// and equally the LAN path when a specific address is known.
///
/// # Errors
///
/// Propagates DNS-resolution and connect errors from `std`.
pub fn connect(address: &str) -> io::Result<PeerLink> {
    let stream = TcpStream::connect(address)?;
    let peer_addr = stream.peer_addr()?;
    PeerLink::from_stream(stream, peer_addr)
}

impl PeerLink {
    fn from_stream(stream: TcpStream, peer_addr: SocketAddr) -> io::Result<PeerLink> {
        // The reader owns a clone of the socket; the writer keeps the
        // original. try_clone can only fail on OS handle exhaustion,
        // which we propagate like any other io error.
        let reader = BufReader::new(stream.try_clone()?);
        Ok(PeerLink {
            reader,
            writer: stream,
            peer_addr,
        })
    }

    /// The remote end's socket address.
    pub fn peer_addr(&self) -> SocketAddr {
        self.peer_addr
    }

    /// Sends one line (without its trailing newline) to the peer.
    ///
    /// # Errors
    ///
    /// Returns `InvalidInput` if `line` contains a newline (the wire
    /// framing is one message per line), or propagates write errors.
    pub fn send_line(&mut self, line: &str) -> io::Result<()> {
        check_line(line)?;
        self.writer.write_all(line.as_bytes())?;
        self.writer.write_all(b"\n")?;
        self.writer.flush()
    }

    /// Receives one line from the peer, without its trailing newline.
    /// Returns `Ok(None)` when the peer has closed the connection
    /// (clean EOF).
    pub fn recv_line(&mut self) -> io::Result<Option<String>> {
        read_line(&mut self.reader)
    }

    /// Splits the link into independent receiving/sending halves that
    /// can run on separate threads.
    pub fn split(self) -> (LineReceiver, LineSender) {
        (
            LineReceiver {
                reader: self.reader,
            },
            LineSender {
                writer: self.writer,
            },
        )
    }
}

impl LineReceiver {
    /// Like [`PeerLink::recv_line`], for the split receiving half.
    pub fn recv_line(&mut self) -> io::Result<Option<String>> {
        read_line(&mut self.reader)
    }
}

impl LineSender {
    /// Like [`PeerLink::send_line`], for the split sending half.
    pub fn send_line(&mut self, line: &str) -> io::Result<()> {
        check_line(line)?;
        self.writer.write_all(line.as_bytes())?;
        self.writer.write_all(b"\n")?;
        self.writer.flush()
    }

    /// Half-closes the connection so the peer sees EOF after the lines
    /// already queued.
    pub fn close_write(&self) -> io::Result<()> {
        self.writer.shutdown(std::net::Shutdown::Write)
    }
}

fn check_line(line: &str) -> io::Result<()> {
    if line.contains('\n') || line.contains('\r') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "chat lines must not contain newlines",
        ));
    }
    Ok(())
}

fn read_line(reader: &mut BufReader<TcpStream>) -> io::Result<Option<String>> {
    let mut buf = String::new();
    let n = reader.read_line(&mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    while buf.ends_with('\n') || buf.ends_with('\r') {
        buf.pop();
    }
    Ok(Some(buf))
}

/// Best-effort primary LAN IPv4 address of this machine, for use in
/// mDNS announcements and in the address printed for a peer to dial
/// on the same network.
///
/// Implemented with the standard "UDP socket connected to a public
/// address" trick: `connect` on a UDP socket sends nothing, it only
/// makes the OS pick the outgoing interface, whose address
/// `local_addr` then reports. Returns `None` when there is no route
/// (offline machine, container without external routing).
pub fn primary_local_ipv4() -> Option<IpAddr> {
    for target in ["8.8.8.8:80", "1.1.1.1:80", "192.168.0.1:80"] {
        if let Some(ip) = local_ip_toward(target) {
            return Some(ip);
        }
    }
    None
}

fn local_ip_toward(target: &str) -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect(target).ok()?;
    let addr = socket.local_addr().ok()?;
    let ip = addr.ip();
    if ip.is_unspecified() {
        None
    } else {
        Some(ip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// Connects a loopback pair: returns the accepted and dialed ends.
    fn loopback_pair() -> (PeerLink, PeerLink) {
        let (listener, addr) = listen("127.0.0.1:0").expect("listen should succeed");
        let dialer = connect(&addr.to_string()).expect("connect should succeed");
        let accepted = accept(&listener).expect("accept should succeed");
        (accepted, dialer)
    }

    #[test]
    fn lines_round_trip_between_peers() {
        let (mut accepted, mut dialer) = loopback_pair();
        dialer
            .send_line("hello there")
            .expect("send should succeed");
        assert_eq!(
            accepted.recv_line().expect("recv should succeed"),
            Some("hello there".to_string())
        );
        accepted
            .send_line("hi yourself")
            .expect("send should succeed");
        assert_eq!(
            dialer.recv_line().expect("recv should succeed"),
            Some("hi yourself".to_string())
        );
    }

    #[test]
    fn embedded_newlines_are_rejected() {
        let (_accepted, mut dialer) = loopback_pair();
        let err = dialer
            .send_line("two\nlines")
            .expect_err("newline in a line must be rejected");
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn split_halves_work_on_separate_threads() {
        let (accepted, dialer) = loopback_pair();
        let (mut recv, mut send) = accepted.split();
        let (mut peer_recv, mut peer_send) = dialer.split();
        let handle = std::thread::spawn(move || {
            peer_send.send_line("from thread").expect("send");
            peer_recv.recv_line().expect("recv")
        });
        send.send_line("reply").expect("send");
        assert_eq!(
            recv.recv_line().expect("recv"),
            Some("from thread".to_string())
        );
        assert_eq!(
            handle.join().expect("thread should finish"),
            Some("reply".to_string())
        );
    }

    #[test]
    fn closed_peer_reads_as_eof() {
        let (accepted, dialer) = loopback_pair();
        let (_recv, send) = dialer.split();
        send.close_write().expect("half-close should succeed");
        let mut accepted = accepted;
        assert_eq!(accepted.recv_line().expect("recv"), None);
    }

    #[test]
    fn listen_on_port_zero_picks_a_real_port() {
        let (_listener, addr) = listen("127.0.0.1:0").expect("listen should succeed");
        assert_ne!(addr.port(), 0);
        assert_eq!(addr.ip(), IpAddr::from([127, 0, 0, 1]));
    }
}
