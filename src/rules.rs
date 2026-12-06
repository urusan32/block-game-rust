//! Fixed numbers and formulas from the spec.

pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;

/// Gravity interval while soft drop is held (unless the normal one is shorter).
pub const SOFT_DROP_MS: u32 = 50;
/// Left/Right auto-repeat: delay before the first repeat, then the interval.
pub const REPEAT_DELAY_MS: u32 = 170;
pub const REPEAT_INTERVAL_MS: u32 = 50;

pub const MAX_START_LEVEL: u32 = 9;
pub const MAX_VOLUME: u8 = 10;

/// Gravity tick interval in milliseconds for a level.
pub fn gravity_ms(level: u32) -> u32 {
    match level {
        0 => 800,
        1 => 720,
        2 => 630,
        3 => 550,
        4 => 470,
        5 => 380,
        6 => 300,
        7 => 220,
        8 => 130,
        9 => 100,
        10..=12 => 80,
        13..=15 => 70,
        _ => 50,
    }
}

/// Points for clearing `lines` rows at once, at `level` (the level before the clear).
pub fn line_score(lines: u32, level: u32) -> u32 {
    let base = match lines {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    };
    base * (level + 1)
}

pub fn level(start_level: u32, lines: u32) -> u32 {
    start_level + lines / 10
}
