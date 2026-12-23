//! `p2p_chat` demo binary: a two-peer line chat over one direct TCP
//! connection, with no server of any kind.
//!
//! ```sh
//! # Terminal A — listen (pick any name; default port is ephemeral):
//! cargo run --manifest-path rust/p2p_chat/Cargo.toml -- listen --name Alice
//!
//! # Terminal B — same Wi-Fi: discover A, then dial it:
//! cargo run --manifest-path rust/p2p_chat/Cargo.toml -- discover
//! cargo run --manifest-path rust/p2p_chat/Cargo.toml -- dial 192.168.1.20:4700
//! # ...or in one step:
//! cargo run --manifest-path rust/p2p_chat/Cargo.toml -- discover --connect 0
//!
//! # Across the internet: A listens, B dials A's public address
//! # (shared out-of-band; needs a port-forward on IPv4, or global IPv6):
//! cargo run --manifest-path rust/p2p_chat/Cargo.toml -- dial 203.0.113.7:4700
//! ```
//!
//! Type lines to chat; `/quit` (or Ctrl-D) ends the chat.

use p2p_chat::{accept, advertise, connect, discover, listen, primary_local_ipv4, PeerLink};
use std::io::{BufRead, Write};
use std::net::IpAddr;
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "usage:
  p2p_chat listen [--name NAME] [--port N] [--bind IP] [--no-mdns]
  p2p_chat dial ADDRESS [--name NAME]
  p2p_chat discover [--timeout SECS] [--connect INDEX]";

/// Parsed command-line flags shared by the three subcommands.
#[derive(Default)]
struct Args {
    positional: Vec<String>,
    name: Option<String>,
    port: Option<u16>,
    bind: Option<String>,
    timeout_secs: Option<u64>,
    connect_index: Option<usize>,
    no_mdns: bool,
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = argv.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let args = match parse_args(rest) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let result = match command.as_str() {
        "listen" => cmd_listen(&args),
        "dial" => cmd_dial(&args),
        "discover" => cmd_discover(&args),
        _ => {
            eprintln!("error: unknown command '{command}'\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_dial(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let Some(address) = args.positional.first() else {
        eprintln!("error: dial needs an ADDRESS (host:port)\n{USAGE}");
        return Err("missing address".into());
    };
    let link = connect(address)?;
    println!("connected to {}", link.peer_addr());
    chat(link);
    Ok(())
}

fn cmd_listen(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let bind_ip = args.bind.clone().unwrap_or_else(|| "0.0.0.0".to_string());
    let bind = format_bind(&bind_ip, args.port.unwrap_or(0));
    let (listener, addr) = listen(&bind)?;
    println!("listening on {addr}");
    let _daemon = advertise_if_wanted(args, &bind_ip, addr.port());
    if let Some(ip) = primary_local_ipv4() {
        println!(
            "on the same Wi-Fi, dial {ip}:{} (or use `discover`)",
            addr.port()
        );
    }
    println!(
        "across the internet, share <your public IPv4 or IPv6>:{} with your peer",
        addr.port()
    );
    println!("waiting for a peer…");
    let stdout = std::io::stdout();
    let _ = stdout.lock().flush();
    let link = accept(&listener)?;
    println!("peer connected from {}", link.peer_addr());
    chat(link);
    Ok(())
}

fn cmd_discover(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let timeout = Duration::from_secs(args.timeout_secs.unwrap_or(3));
    let peers = discover(timeout)?;
    if peers.is_empty() {
        println!("no p2p_chat peers found on this network (mDNS, {timeout:?} browse)");
        println!("tip: peers must run `p2p_chat listen` on the same Wi-Fi");
        return Ok(());
    }
    for (i, peer) in peers.iter().enumerate() {
        println!("[{i}] {}  {}", peer.name, peer.address);
    }
    let Some(index) = args.connect_index else {
        return Ok(());
    };
    let Some(peer) = peers.get(index) else {
        println!("no peer at index {index}");
        return Ok(());
    };
    let link = connect(&peer.address.to_string())?;
    println!("connected to {} ({})", peer.name, peer.address);
    chat(link);
    Ok(())
}

/// Runs the two-thread chat loop until either side ends it.
fn chat(link: PeerLink) {
    let (mut receiver, mut sender) = link.split();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            let quit = line == "/quit";
            if sender.send_line(&line).is_err() || quit {
                break;
            }
        }
        let _ = sender.close_write();
    });
    loop {
        match receiver.recv_line() {
            Ok(Some(text)) if text == "/quit" => {
                println!("peer left the chat");
                break;
            }
            Ok(Some(text)) => println!("peer: {text}"),
            Ok(None) => {
                println!("peer disconnected");
                break;
            }
            Err(e) => {
                eprintln!("connection error: {e}");
                break;
            }
        }
        let _ = std::io::stdout().flush();
    }
}

/// Starts the mDNS announcement unless `--no-mdns` was given or the
/// bind address would make the announcement wrong. Returns the daemon
/// (kept alive by the caller) or `None` when not advertising.
/// Announcement failures are reported but not fatal: direct dialing
/// by address still works.
fn advertise_if_wanted(args: &Args, bind_ip: &str, port: u16) -> Option<mdns_sd::ServiceDaemon> {
    if args.no_mdns {
        return None;
    }
    let ip = primary_local_ipv4()?;
    if !bind_ip_would_reach(bind_ip, ip) {
        eprintln!("note: not announcing on the LAN because --bind {bind_ip} is not this host's LAN address");
        return None;
    }
    let name = args.name.clone().unwrap_or_else(|| format!("peer-{port}"));
    match advertise(&name, ip, port) {
        Ok(daemon) => {
            println!("announced as '{name}' on the LAN via mDNS");
            Some(daemon)
        }
        Err(e) => {
            eprintln!("note: mDNS announcement failed ({e}); direct dial still works");
            None
        }
    }
}

fn bind_ip_would_reach(bind_ip: &str, ip: IpAddr) -> bool {
    bind_ip == "0.0.0.0" || bind_ip == "::" || bind_ip == ip.to_string()
}

fn format_bind(bind_ip: &str, port: u16) -> String {
    if bind_ip.contains(':') && !bind_ip.starts_with('[') {
        format!("[{bind_ip}]:{port}")
    } else {
        format!("{bind_ip}:{port}")
    }
}

fn parse_args(rest: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--name" => args.name = Some(take_value(rest, &mut i, "--name")?),
            "--port" => {
                args.port = Some(
                    take_value(rest, &mut i, "--port")?
                        .parse()
                        .map_err(|_| "--port must be a number".to_string())?,
                )
            }
            "--bind" => args.bind = Some(take_value(rest, &mut i, "--bind")?),
            "--timeout" => {
                args.timeout_secs = Some(
                    take_value(rest, &mut i, "--timeout")?
                        .parse()
                        .map_err(|_| "--timeout must be a number of seconds".to_string())?,
                )
            }
            "--connect" => {
                args.connect_index = Some(
                    take_value(rest, &mut i, "--connect")?
                        .parse()
                        .map_err(|_| "--connect must be a peer index".to_string())?,
                )
            }
            "--no-mdns" => args.no_mdns = true,
            other if !other.starts_with('-') => args.positional.push(other.to_string()),
            other => return Err(format!("unknown flag '{other}'")),
        }
        i += 1;
    }
    Ok(args)
}

fn take_value(rest: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    *i += 1;
    rest.get(*i)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}
