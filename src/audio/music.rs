//! The two original themes, written as note lists.
//!
//! A track is a string of "NOTE/STEPS" tokens, where NOTE is like C4, F#5 or
//! A#2 ("-" for a rest) and STEPS is the length in sixteenth notes. Every
//! track of a theme has the same total length and they all loop together.

use super::synth::Wave;
use crate::sound::Theme;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub freq: Option<f32>,
    pub steps: u32,
}

pub struct TrackDef {
    pub wave: Wave,
    pub gain: f32,
    pub notes: Vec<Note>,
}

pub struct ThemeDef {
    pub bpm: f32,
    pub tracks: Vec<TrackDef>,
}

const LEAD: Wave = Wave::Square(0.5);
const HARMONY: Wave = Wave::Square(0.25);
const BASS: Wave = Wave::Triangle;

fn note_frequency(name: &str) -> Option<f32> {
    let mut chars = name.chars();
    let semitone = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = chars.collect();
    let (accidental, octave) = match rest.strip_prefix('#') {
        Some(o) => (1, o),
        None => match rest.strip_prefix('b') {
            Some(o) => (-1, o),
            None => (0, rest.as_str()),
        },
    };
    let octave: i32 = octave.parse().ok()?;
    let midi = 12 * (octave + 1) + semitone + accidental;
    Some(440.0 * 2f32.powf((midi - 69) as f32 / 12.0))
}

pub fn parse_track(text: &str) -> Vec<Note> {
    text.split_whitespace()
        .map(|token| {
            let (name, steps) = token
                .split_once('/')
                .unwrap_or_else(|| panic!("bad note token {token:?}"));
            let steps = steps
                .parse()
                .unwrap_or_else(|_| panic!("bad note length in {token:?}"));
            let freq = if name == "-" {
                None
            } else {
                Some(note_frequency(name).unwrap_or_else(|| panic!("bad note name in {token:?}")))
            };
            Note { freq, steps }
        })
        .collect()
}

/// A bar of eighth notes alternating between a root and its octave.
fn octave_bar(low: &str, high: &str) -> String {
    format!("{low}/2 {high}/2 ").repeat(4)
}

/// A bar of off-beat eighth-note stabs.
fn offbeat_bar(note: &str) -> String {
    format!("-/2 {note}/2 ").repeat(4)
}

pub fn theme(theme: Theme) -> ThemeDef {
    match theme {
        Theme::Menu => menu_theme(),
        Theme::Game => game_theme(),
    }
}

/// Calm, in C major.
fn menu_theme() -> ThemeDef {
    let lead = "E5/4 G5/4 C6/6 B5/2  A5/4 G5/4 E5/8  F5/4 A5/4 D6/6 C6/2  B5/4 G5/4 D5/8 \
                E5/4 G5/4 C6/4 E6/4  D6/4 C6/2 A5/2 G5/8  F5/2 E5/2 D5/2 F5/2 A5/4 G5/4  C5/12 -/4";
    let harmony = "G4/8 E4/8  E4/8 C4/8  A4/8 F4/8  D4/8 B3/8 \
                   G4/8 E4/8  A4/8 F4/8  F4/8 D4/8  E4/8 -/8";
    let bass = "C3/4 G3/4 C3/4 G3/4  A2/4 E3/4 A2/4 E3/4  D3/4 A3/4 D3/4 A3/4  G2/4 D3/4 G2/4 D3/4 \
                C3/4 G3/4 C3/4 G3/4  F2/4 C3/4 F2/4 C3/4  D3/4 A3/4 G2/4 D3/4  C3/8 G2/4 C3/4";
    ThemeDef {
        bpm: 96.0,
        tracks: vec![
            TrackDef {
                wave: LEAD,
                gain: 0.10,
                notes: parse_track(lead),
            },
            TrackDef {
                wave: HARMONY,
                gain: 0.05,
                notes: parse_track(harmony),
            },
            TrackDef {
                wave: BASS,
                gain: 0.22,
                notes: parse_track(bass),
            },
        ],
    }
}

/// Driving, in D minor.
fn game_theme() -> ThemeDef {
    let lead = "D5/2 F5/2 A5/2 D6/2 C6/4 A5/4  A#5/2 A5/2 G5/2 F5/2 G5/8 \
                C5/2 E5/2 G5/2 C6/2 A#5/4 G5/4  A5/2 G5/2 F5/2 E5/2 F5/4 A5/4 \
                D6/4 -/2 D6/2 C6/2 A#5/2 A5/4  A#5/4 -/2 A#5/2 A5/2 G5/2 F5/4 \
                E5/2 F5/2 G5/2 A5/2 A#5/2 C6/2 C#6/4  D6/8 A5/4 -/4";
    let roots = [
        ("D3", "D4"),
        ("A#2", "A#3"),
        ("C3", "C4"),
        ("F2", "F3"),
        ("D3", "D4"),
        ("G2", "G3"),
        ("A2", "A3"),
        ("D3", "D4"),
    ];
    let bass: String = roots.iter().map(|(lo, hi)| octave_bar(lo, hi)).collect();
    let stabs = ["F4", "D4", "E4", "A4", "F4", "A#4", "C#5", "A4"];
    let harmony: String = stabs.iter().map(|n| offbeat_bar(n)).collect();
    ThemeDef {
        bpm: 144.0,
        tracks: vec![
            TrackDef {
                wave: LEAD,
                gain: 0.10,
                notes: parse_track(lead),
            },
            TrackDef {
                wave: HARMONY,
                gain: 0.05,
                notes: parse_track(&harmony),
            },
            TrackDef {
                wave: BASS,
                gain: 0.22,
                notes: parse_track(&bass),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_of_each_theme_have_equal_length() {
        for t in [Theme::Menu, Theme::Game] {
            let lengths: Vec<u32> = theme(t)
                .tracks
                .iter()
                .map(|tr| tr.notes.iter().map(|n| n.steps).sum())
                .collect();
            assert!(
                lengths.iter().all(|&l| l == lengths[0]),
                "{t:?}: {lengths:?}"
            );
            assert_eq!(lengths[0] % 16, 0, "{t:?} is not whole bars");
        }
    }

    #[test]
    fn a4_is_440() {
        assert_eq!(note_frequency("A4"), Some(440.0));
    }
}
