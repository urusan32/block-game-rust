//! What the game asks the audio system to play.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    MenuMove,
    MenuSelect,
    Move,
    Rotate,
    Lock,
    Clear,
    ClearFour,
    LevelUp,
    GameOver,
}

impl Sound {
    pub const ALL: [Sound; 9] = [
        Sound::MenuMove,
        Sound::MenuSelect,
        Sound::Move,
        Sound::Rotate,
        Sound::Lock,
        Sound::Clear,
        Sound::ClearFour,
        Sound::LevelUp,
        Sound::GameOver,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Sound::MenuMove => "menu move",
            Sound::MenuSelect => "menu select",
            Sound::Move => "move",
            Sound::Rotate => "rotate",
            Sound::Lock => "lock",
            Sound::Clear => "clear",
            Sound::ClearFour => "clear four",
            Sound::LevelUp => "level up",
            Sound::GameOver => "game over",
        }
    }

    /// A sound only interrupts a playing sound of equal or lower priority.
    pub fn priority(self) -> u8 {
        match self {
            Sound::MenuMove | Sound::Move => 0,
            Sound::MenuSelect | Sound::Rotate => 1,
            Sound::Lock => 2,
            Sound::Clear => 3,
            Sound::ClearFour | Sound::LevelUp => 4,
            Sound::GameOver => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Menu,
    Game,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicState {
    /// None means silence.
    pub theme: Option<Theme>,
    /// Paused music keeps its position and resumes from there.
    pub paused: bool,
}
