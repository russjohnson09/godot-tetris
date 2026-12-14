//! After Dark Marbles screensaver core simulation.
//!
//! This crate implements the classic 1992 After Dark Marbles screensaver
//! (MARBLES2.AD): colourful marbles drop from the top, bounce through a
//! field of pins, and "magically" stack on a lattice at the bottom.
//!
//! Marbles drop from the top (one at a time by default; up to
//! `SimConfig::max_concurrent` at once, spaced by `SimConfig::drop_delay`),
//! fall with gravity, and bounce off pins (lively, ~85% velocity return),
//! walls (~65%), the floor (~55%), and each other when several are in
//! flight. When one comes to rest, it snaps to the nearest valid lattice
//! slot: the bottom row at x = 16n, each row above offset by half a marble
//! and 14px up, nestled in the hollow between two below.
//!
//! The simulation is display-independent; rendering lives in the
//! separate `marbles_app` crate.

pub mod marble;
pub mod pin;
pub mod simulation;

pub use marble::Marble;
pub use pin::{Pin, PinSize};
pub use simulation::{MarblesSim, PinCount, SimConfig, Speed};
