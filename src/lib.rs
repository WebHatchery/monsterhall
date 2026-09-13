//! Public library boundary for Monsterhall's data, simulation, state, and UI.
//!
//! The binary is deliberately thin: it owns the native window configuration
//! and frame loop, while this crate exposes the game coordinator and the
//! shared modules to integration tests and other tooling.

pub mod data;
pub mod engine;
pub mod game;
pub mod state;
pub mod ui;

pub use game::Game;
