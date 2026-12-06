//! Sound effects as short sequences of pitch sweeps.

use super::synth::Wave;
use crate::sound::Sound;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub from_hz: f32,
    pub to_hz: f32,
    pub ms: u32,
    pub wave: Wave,
    pub gain: f32,
}

fn tone(hz: f32, ms: u32, wave: Wave, gain: f32) -> Segment {
    sweep(hz, hz, ms, wave, gain)
}

fn sweep(from_hz: f32, to_hz: f32, ms: u32, wave: Wave, gain: f32) -> Segment {
    Segment {
        from_hz,
        to_hz,
        ms,
        wave,
        gain,
    }
}

const SQ: Wave = Wave::Square(0.5);
const THIN: Wave = Wave::Square(0.125);
const TRI: Wave = Wave::Triangle;

pub fn segments(sound: Sound) -> Vec<Segment> {
    match sound {
        Sound::MenuMove => vec![tone(660.0, 25, THIN, 0.10)],
        Sound::MenuSelect => vec![tone(660.0, 30, SQ, 0.10), tone(990.0, 50, SQ, 0.10)],
        Sound::Move => vec![tone(300.0, 20, THIN, 0.07)],
        Sound::Rotate => vec![sweep(420.0, 700.0, 40, THIN, 0.08)],
        Sound::Lock => vec![sweep(180.0, 70.0, 70, TRI, 0.35)],
        Sound::Clear => [523.0, 659.0, 784.0]
            .iter()
            .map(|&hz| tone(hz, 60, SQ, 0.10))
            .collect(),
        Sound::ClearFour => {
            let mut s: Vec<Segment> = [523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0]
                .iter()
                .map(|&hz| tone(hz, 55, SQ, 0.11))
                .collect();
            s.push(sweep(1047.0, 1568.0, 220, SQ, 0.11));
            s
        }
        Sound::LevelUp => [392.0, 494.0, 587.0, 784.0, 0.0, 784.0]
            .iter()
            .map(|&hz| tone(hz, 70, THIN, 0.11))
            .collect(),
        Sound::GameOver => {
            let mut s: Vec<Segment> = [392.0, 370.0, 330.0, 294.0]
                .iter()
                .map(|&hz| tone(hz, 170, SQ, 0.10))
                .collect();
            s.push(sweep(262.0, 131.0, 500, SQ, 0.10));
            s
        }
    }
}
