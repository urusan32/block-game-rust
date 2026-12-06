//! Block Game: all game logic, headless and deterministic.
//!
//! The binary (`main.rs`) feeds this library elapsed milliseconds and key
//! state, draws what it exposes, and forwards its sounds to the audio output.

pub mod app;
pub mod audio;
pub mod bag;
pub mod board;
pub mod game;
pub mod input;
pub mod piece;
pub mod rng;
pub mod rules;
pub mod scores;
pub mod sound;
