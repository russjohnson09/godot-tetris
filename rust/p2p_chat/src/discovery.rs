//! LAN peer discovery over multicast DNS (mDNS / DNS-SD).
//!
//! Peers on the same Wi-Fi network announce themselves with
//! [`advertise`] and find each other with [`discover`]. mDNS is a
//! link-local multicast protocol (RFC 6762/6763): announcements are
//! answered by the peers themselves, so there is no discovery server
//! to run, depend on, or keep online. Discovery inherently only works
//! within one broadcast/multicast domain — i.e. the shared LAN. Across
//! the internet, peers connect to an address shared out-of-band
//! instead (see the crate docs in `lib.rs`).

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

/// mDNS service type every `p2p_chat` peer announces and browses for.
pub const SERVICE_TYPE: &str = "_p2pchat._tcp.local.";

/// One peer found on the LAN by [`discover`]: its display name and the
/// socket address to dial with [`crate::connect`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredPeer {
    pub name: String,
    pub address: SocketAddr,
}

/// Announces this peer on the LAN under `name` at `ip:port`.
///
/// The returned daemon must be kept alive for the announcement to
/// stay up; dropping it (or calling `daemon.shutdown()`) withdraws
/// the announcement. The daemon runs its own thread inside `mdns-sd`.
///
/// # Errors
///
/// Propagates `mdns_sd` errors (no multicast-capable interface,
/// invalid instance name, ...). Discovery is best-effort by design:
/// callers that fail here can still be reached by dialing their
/// printed address directly.
pub fn advertise(
    name: &str,
    ip: IpAddr,
    port: u16,
) -> Result<ServiceDaemon, mdns_sd::Error> {
    let daemon = ServiceDaemon::new()?;
    let instance = sanitize_instance_name(name);
    let host_name = format!("{}.local.", sanitize_instance_name(&ip.to_string()));
    let properties = [("name", name)];
    let info = ServiceInfo::new(
        SERVICE_TYPE,
        &instance,
        &host_name,
        ip.to_string(),
        port,
        &properties[..],
    )?;
    daemon.register(info)?;
    Ok(daemon)
}

/// Browses the LAN for `timeout` and returns every `p2p_chat` peer
/// that announced itself in that window (deduplicated by address).
///
/// # Errors
///
/// Propagates `mdns_sd` errors from starting the mDNS daemon or
/// browsing. On machines without multicast the Err branch is normal;
/// the caller can still dial addresses directly.
pub fn discover(timeout: Duration) -> Result<Vec<DiscoveredPeer>, mdns_sd::Error> {
    let daemon = ServiceDaemon::new()?;
    let receiver = daemon.browse(SERVICE_TYPE)?;
    let mut peers: Vec<DiscoveredPeer> = Vec::new();
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = match deadline.checked_duration_since(Instant::now()) {
            Some(remaining) => remaining,
            None => break,
        };
        match receiver.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(resolved)) => {
                if let Some(peer) = peer_from_resolved(&resolved) {
                    if !peers.contains(&peer) {
                        peers.push(peer);
                    }
                }
            }
            // Timeout (the normal end) or disconnect: stop browsing.
            Ok(_) => {}
            Err(_) => break,
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    daemon.shutdown()?;
    Ok(peers)
}

fn peer_from_resolved(resolved: &mdns_sd::ResolvedService) -> Option<DiscoveredPeer> {
    let mut addresses = resolved.get_addresses_v4();
    let ip = addresses.drain().next()?;
    Some(DiscoveredPeer {
        name: mdns_sd::instance_name_unescaped(resolved.get_fullname()),
        address: SocketAddr::new(IpAddr::from(ip), resolved.get_port()),
    })
}

/// Turns a free-form display name into a safe mDNS instance name:
/// keeps letters, digits, spaces, `-` and `_`, replaces everything
/// else with `-`, and falls back to `"peer"` when nothing usable
/// remains.
pub fn sanitize_instance_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let cleaned = cleaned.trim();
    // mDNS labels are at most 63 bytes; staying well under that keeps
    // the full instance name valid on every resolver.
    let truncated: String = cleaned.chars().take(40).collect();
    let truncated = truncated.trim();
    if truncated.is_empty() {
        "peer".to_string()
    } else {
        truncated.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_keeps_normal_names() {
        assert_eq!(sanitize_instance_name("Alice's PC"), "Alice-s PC");
        assert_eq!(sanitize_instance_name("bob-1"), "bob-1");
        assert_eq!(sanitize_instance_name("  spaced  "), "spaced");
    }

    #[test]
    fn sanitize_falls_back_when_nothing_usable_remains() {
        assert_eq!(sanitize_instance_name(""), "peer");
        assert_eq!(sanitize_instance_name("///"), "---");
        assert_eq!(sanitize_instance_name("   "), "peer");
    }

    #[test]
    fn sanitize_truncates_long_names() {
        let long = "a".repeat(100);
        assert_eq!(sanitize_instance_name(&long).len(), 40);
    }

    #[test]
    fn discover_with_tiny_timeout_does_not_hang() {
        // Headless sandboxes may have no multicast at all; both the Ok
        // and Err outcomes are acceptable, hanging is not.
        match discover(Duration::from_millis(50)) {
            Ok(peers) => {
                for peer in &peers {
                    assert_ne!(peer.address.port(), 0);
                }
            }
            Err(_) => {}
        }
    }
}
