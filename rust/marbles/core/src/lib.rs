//! After Dark Marbles screensaver core simulation.
//!
//! This crate implements the classic 1992 After Dark Marbles screensaver
//! (MARBLES2.AD): colourful marbles drop from the top, bounce through a
//! field of pins, and "magically" stack on a lattice at the bottom.
//!
//! One marble is in play at a time. It falls with gravity, bounces off
//! pins (lively, ~85% velocity return), walls (~65%), and the floor (~55%).
//! When it comes to rest, it snaps to the nearest valid lattice slot:
//! the bottom row at x = 16n, each row above offset by half a marble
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
