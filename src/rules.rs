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

/// Gravity tick interval in milliseconds for each level; later levels use 50.
const GRAVITY_MS: [u32; 16] = [
    800, 720, 630, 550, 470, 380, 300, 220, 130, 100, 80, 80, 80, 70, 70, 70,
];

pub fn gravity_ms(level: u32) -> u32 {
    GRAVITY_MS.get(level as usize).copied().unwrap_or(50)
}

/// Points for clearing `lines` rows at once, at `level` (the level before the clear).
pub fn line_score(lines: u32, level: u32) -> u32 {
    const BASE: [u32; 5] = [0, 100, 300, 500, 800];
    BASE.get(lines as usize).copied().unwrap_or(0) * (level + 1)
}

pub fn level(start_level: u32, lines: u32) -> u32 {
    start_level + lines / 10
}
