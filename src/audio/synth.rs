//! Oscillators, the music sequencer and the sound effect voice.

use super::music::{self, Note};
use super::sfx::{self, Segment};
use crate::sound::{MusicState, Sound, Theme};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    /// Square wave with the given duty cycle (0-1).
    Square(f32),
    Triangle,
}

impl Wave {
    /// Value at `phase` (0-1), in -1..1.
    fn sample(self, phase: f32) -> f32 {
        match self {
            Wave::Square(duty) => {
                if phase < duty {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
        }
    }

    /// The value at `phase`, then advances `phase` by one sample of `freq`.
    fn next(self, phase: &mut f32, freq: f32, sample_rate: f32) -> f32 {
        let value = self.sample(*phase);
        *phase = (*phase + freq / sample_rate).fract();
        value
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AudioCommand {
    Music(MusicState),
    /// Music volume, 0-1.
    Volume(f32),
    Sfx(Sound),
}

/// One looping voice of a theme.
struct Track {
    wave: Wave,
    gain: f32,
    /// (frequency or rest, length in samples)
    notes: Vec<(Option<f32>, u32)>,
    index: usize,
    position: u32,
    phase: f32,
}

impl Track {
    fn next(&mut self, sample_rate: f32) -> f32 {
        let Some(&(freq, length)) = self.notes.get(self.index) else {
            return 0.0;
        };
        // A short gap at the end of each note keeps repeated notes distinct.
        let release = ((0.015 * sample_rate) as u32).min(length / 3);
        let value = match freq {
            Some(f) if self.position < length - release => {
                self.wave.next(&mut self.phase, f, sample_rate) * self.gain
            }
            _ => 0.0,
        };
        self.position += 1;
        if self.position >= length {
            self.position = 0;
            self.index = (self.index + 1) % self.notes.len();
        }
        value
    }
}

struct SfxVoice {
    sound: Sound,
    segments: Vec<Segment>,
    index: usize,
    position: u32,
    phase: f32,
}

impl SfxVoice {
    fn finished(&self) -> bool {
        self.index >= self.segments.len()
    }

    fn next(&mut self, sample_rate: f32) -> f32 {
        let Some(seg) = self.segments.get(self.index) else {
            return 0.0;
        };
        let length = ((seg.ms as f32 / 1000.0 * sample_rate) as u32).max(1);
        let t = self.position as f32 / length as f32;
        let freq = seg.from_hz + (seg.to_hz - seg.from_hz) * t;
        let value = if freq > 0.0 {
            seg.wave.next(&mut self.phase, freq, sample_rate) * seg.gain * (1.0 - 0.5 * t)
        } else {
            0.0
        };
        self.position += 1;
        if self.position >= length {
            self.position = 0;
            self.index += 1;
        }
        value
    }
}

pub struct Synth {
    sample_rate: f32,
    theme: Option<Theme>,
    paused: bool,
    volume: f32,
    tracks: Vec<Track>,
    sfx: Option<SfxVoice>,
}

impl Synth {
    pub fn new(sample_rate: f32) -> Synth {
        Synth {
            sample_rate,
            theme: None,
            paused: false,
            volume: 0.7,
            tracks: Vec::new(),
            sfx: None,
        }
    }

    pub fn handle(&mut self, command: AudioCommand) {
        match command {
            AudioCommand::Music(state) => {
                if state.theme != self.theme {
                    self.theme = state.theme;
                    self.tracks = state.theme.map(|t| self.build(t)).unwrap_or_default();
                }
                self.paused = state.paused;
            }
            AudioCommand::Volume(v) => self.volume = v.clamp(0.0, 1.0),
            AudioCommand::Sfx(sound) => {
                let busy = self
                    .sfx
                    .as_ref()
                    .is_some_and(|v| !v.finished() && v.sound.priority() > sound.priority());
                if !busy {
                    self.sfx = Some(SfxVoice {
                        sound,
                        segments: sfx::segments(sound),
                        index: 0,
                        position: 0,
                        phase: 0.0,
                    });
                }
            }
        }
    }

    fn build(&self, theme: Theme) -> Vec<Track> {
        let def = music::theme(theme);
        // Whole samples per step, so every track stays in sync forever.
        let step = (self.sample_rate * 60.0 / def.bpm / 4.0).round() as u32;
        def.tracks
            .iter()
            .map(|t| Track {
                wave: t.wave,
                gain: t.gain,
                notes: t
                    .notes
                    .iter()
                    .map(|&Note { freq, steps }| (freq, steps * step))
                    .collect(),
                index: 0,
                position: 0,
                phase: 0.0,
            })
            .collect()
    }

    /// Fills `out` with mono samples in -1..1.
    pub fn render(&mut self, out: &mut [f32]) {
        for sample in out.iter_mut() {
            let mut music = 0.0;
            if !self.paused {
                for track in &mut self.tracks {
                    music += track.next(self.sample_rate);
                }
            }
            let effect = self.sfx.as_mut().map_or(0.0, |v| v.next(self.sample_rate));
            *sample = (music * self.volume + effect).clamp(-1.0, 1.0);
        }
    }
}
