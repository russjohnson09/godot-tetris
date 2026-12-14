//! Shared shim: the WebRTC/Firebase online-play implementation
//! lives in the `checkers_network` crate (`rust/checkers/network`)
//! so both this ggez app and the Godot extension
//! (`rust/checkers/checkers_godot`) drive exactly the same
//! handshake, hosted-games listing, wire format and Firebase
//! Auth calls. Re-exporting it here keeps every existing
//! `crate::network::…` path in this app (and its tests) working
//! unchanged.
pub use checkers_network::*;
