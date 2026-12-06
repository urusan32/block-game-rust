//! Synthesized chiptune audio: no audio files.
//!
//! `synth` and `music`/`sfx` are pure sample generation; `output` connects
//! the synth to the sound card with cpal.

pub mod music;
pub mod output;
pub mod sfx;
pub mod synth;

pub use output::AudioOut;
pub use synth::{AudioCommand, Synth};
