//! The screens and everything that moves between them.

use crate::bag::PieceSource;
use crate::game::{Game, GameEvent};
use crate::input::{Input, Key};
use crate::rules::{MAX_START_LEVEL, MAX_VOLUME, REPEAT_DELAY_MS, REPEAT_INTERVAL_MS};
use crate::scores::{self, HighScore};
use crate::sound::{MusicState, Sound, Theme};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    Playing,
    Paused,
    GameOver,
    HighScores,
    Options,
}

impl Screen {
    pub fn name(self) -> &'static str {
        match self {
            Screen::MainMenu => "main menu",
            Screen::Playing => "playing",
            Screen::Paused => "paused",
            Screen::GameOver => "game over",
            Screen::HighScores => "high scores",
            Screen::Options => "options",
        }
    }
}

/// Options last until the game is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub music: bool,
    pub music_volume: u8,
    pub sound_effects: bool,
    pub start_level: u32,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            music: true,
            music_volume: 7,
            sound_effects: true,
            start_level: 0,
        }
    }
}

const MAIN_MENU_ITEMS: [&str; 4] = ["Start", "High Scores", "Options", "Exit"];
const OPTION_ITEMS: usize = 5; // Music, Music volume, Sound effects, Starting level, Back

/// A menu as it should be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    pub title: &'static str,
    pub items: Vec<String>,
    pub selected: usize,
}

/// Left/Right auto-repeat state.
#[derive(Clone, Copy, Debug, Default)]
struct Repeat {
    /// -1 left, 1 right, 0 none.
    direction: i32,
    elapsed: u32,
    next_at: u32,
}

impl Repeat {
    fn start(direction: i32) -> Repeat {
        Repeat {
            direction,
            elapsed: 0,
            next_at: REPEAT_DELAY_MS,
        }
    }
}

fn direction_key(direction: i32) -> Key {
    if direction < 0 { Key::Left } else { Key::Right }
}

fn on_off(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

pub struct App {
    screen: Screen,
    main_selected: usize,
    options_selected: usize,
    pub options: Options,
    game: Option<Game>,
    source: Box<dyn PieceSource>,
    scores: Vec<HighScore>,
    scores_path: Option<PathBuf>,
    /// Some while the player is typing initials on the game over screen.
    initials: Option<String>,
    highlight: Option<usize>,
    repeat: Repeat,
    exit: bool,
    sounds: Vec<Sound>,
}

impl App {
    /// `scores_path`: where scores.txt lives (None: don't load or save).
    pub fn new(source: Box<dyn PieceSource>, scores_path: Option<PathBuf>) -> App {
        let scores = scores_path.as_deref().map(scores::load).unwrap_or_default();
        App {
            screen: Screen::MainMenu,
            main_selected: 0,
            options_selected: 0,
            options: Options::default(),
            game: None,
            source,
            scores,
            scores_path,
            initials: None,
            highlight: None,
            repeat: Repeat::default(),
            exit: false,
            sounds: Vec::new(),
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The game in progress, or the one that just ended (on the game over screen).
    pub fn game(&self) -> Option<&Game> {
        self.game.as_ref()
    }

    pub fn game_mut(&mut self) -> Option<&mut Game> {
        self.game.as_mut()
    }

    pub fn high_scores(&self) -> &[HighScore] {
        &self.scores
    }

    /// Index of the entry to highlight on the high score screen.
    pub fn highlight(&self) -> Option<usize> {
        self.highlight
    }

    /// The initials typed so far, if the player is entering a high score.
    pub fn initials(&self) -> Option<&str> {
        self.initials.as_deref()
    }

    pub fn should_exit(&self) -> bool {
        self.exit
    }

    pub fn play_area_visible(&self) -> bool {
        matches!(self.screen, Screen::Playing | Screen::GameOver)
    }

    /// The menu on screen, if the screen is a menu.
    pub fn menu(&self) -> Option<Menu> {
        match self.screen {
            Screen::MainMenu => Some(Menu {
                title: "BLOCK GAME",
                items: MAIN_MENU_ITEMS.iter().map(|s| s.to_string()).collect(),
                selected: self.main_selected,
            }),
            Screen::Options => {
                let o = &self.options;
                Some(Menu {
                    title: "OPTIONS",
                    items: vec![
                        format!("Music: {}", on_off(o.music)),
                        format!("Music volume: {}", o.music_volume),
                        format!("Sound effects: {}", on_off(o.sound_effects)),
                        format!("Starting level: {}", o.start_level),
                        "Back".to_string(),
                    ],
                    selected: self.options_selected,
                })
            }
            _ => None,
        }
    }

    pub fn music(&self) -> MusicState {
        let (theme, paused) = match self.screen {
            Screen::Playing => (Theme::Game, false),
            Screen::Paused => (Theme::Game, true),
            _ => (Theme::Menu, false),
        };
        MusicState {
            theme: self.options.music.then_some(theme),
            paused,
        }
    }

    /// Runs the keys pressed this frame, then `ms` milliseconds of game time.
    /// Returns the sound effects to play.
    pub fn update(&mut self, ms: u32, input: &Input) -> Vec<Sound> {
        for &key in &input.pressed {
            self.on_key(key);
        }
        if self.screen == Screen::Playing {
            self.run_time(ms, input);
        }
        let sounds = std::mem::take(&mut self.sounds);
        if self.options.sound_effects {
            sounds
        } else {
            Vec::new()
        }
    }

    fn on_key(&mut self, key: Key) {
        match self.screen {
            Screen::MainMenu => self.main_menu_key(key),
            Screen::Options => self.options_key(key),
            Screen::Playing => self.playing_key(key),
            Screen::Paused => self.paused_key(key),
            Screen::GameOver => self.game_over_key(key),
            Screen::HighScores => {
                if matches!(key, Key::Enter | Key::Esc) {
                    self.highlight = None;
                    self.screen = Screen::MainMenu;
                }
            }
        }
    }

    fn move_selection(&mut self, key: Key, selected: usize, count: usize) -> usize {
        match key {
            Key::Up => {
                self.sounds.push(Sound::MenuMove);
                (selected + count - 1) % count
            }
            Key::Down => {
                self.sounds.push(Sound::MenuMove);
                (selected + 1) % count
            }
            _ => selected,
        }
    }

    fn main_menu_key(&mut self, key: Key) {
        self.main_selected = self.move_selection(key, self.main_selected, MAIN_MENU_ITEMS.len());
        if key != Key::Enter {
            return;
        }
        self.sounds.push(Sound::MenuSelect);
        match self.main_selected {
            0 => self.start_game(),
            1 => {
                self.highlight = None;
                self.screen = Screen::HighScores;
            }
            2 => {
                self.options_selected = 0;
                self.screen = Screen::Options;
            }
            _ => self.exit = true,
        }
    }

    fn options_key(&mut self, key: Key) {
        self.options_selected = self.move_selection(key, self.options_selected, OPTION_ITEMS);
        let o = &mut self.options;
        let change: i32 = match key {
            Key::Left => -1,
            Key::Right => 1,
            Key::Enter => 0,
            Key::Esc => {
                self.screen = Screen::MainMenu;
                return;
            }
            _ => return,
        };
        // Left/Right step a value; Enter toggles or steps up, wrapping around.
        match self.options_selected {
            0 => o.music = !o.music,
            1 => o.music_volume = step(o.music_volume as u32, change, MAX_VOLUME as u32) as u8,
            2 => o.sound_effects = !o.sound_effects,
            3 => o.start_level = step(o.start_level, change, MAX_START_LEVEL),
            _ => {
                if key == Key::Enter {
                    self.screen = Screen::MainMenu;
                }
                return;
            }
        }
        self.sounds.push(Sound::MenuSelect);
    }

    fn start_game(&mut self) {
        self.source.reset();
        self.game = Some(Game::new(self.options.start_level, &mut *self.source));
        self.repeat = Repeat::default();
        self.screen = Screen::Playing;
    }

    fn playing_key(&mut self, key: Key) {
        let Some(game) = self.game.as_mut() else {
            return;
        };
        match key {
            Key::Left | Key::Right => {
                let direction = if key == Key::Left { -1 } else { 1 };
                game.shift(direction);
                self.repeat = Repeat::start(direction);
            }
            Key::Up | Key::Letter('X') => {
                game.rotate(1);
            }
            Key::Letter('Z') => {
                game.rotate(-1);
            }
            Key::Space => game.hard_drop(&mut *self.source),
            Key::Esc | Key::Letter('P') => self.screen = Screen::Paused,
            _ => {}
        }
        self.after_game_action();
    }

    fn paused_key(&mut self, key: Key) {
        match key {
            Key::Esc | Key::Letter('P') => self.screen = Screen::Playing,
            Key::Letter('Q') => {
                self.game = None;
                self.screen = Screen::MainMenu;
            }
            _ => {}
        }
    }

    fn game_over_key(&mut self, key: Key) {
        let Some(initials) = self.initials.as_mut() else {
            if matches!(key, Key::Enter | Key::Esc) {
                self.game = None;
                self.screen = Screen::MainMenu;
            }
            return;
        };
        match key {
            Key::Letter(c) if initials.len() < 3 && c.is_ascii_uppercase() => initials.push(c),
            Key::Backspace => {
                initials.pop();
            }
            Key::Enter if initials.len() == 3 => self.save_high_score(),
            _ => {}
        }
    }

    fn save_high_score(&mut self) {
        let (Some(initials), Some(game)) = (self.initials.take(), self.game.take()) else {
            return;
        };
        let entry = HighScore {
            initials,
            score: game.score,
            level: game.level(),
        };
        self.highlight = scores::insert(&mut self.scores, entry);
        if let Some(path) = &self.scores_path
            && let Err(err) = scores::save(path, &self.scores)
        {
            eprintln!("could not save high scores to {}: {err}", path.display());
        }
        self.screen = Screen::HighScores;
    }

    fn run_time(&mut self, ms: u32, input: &Input) {
        if let Some(game) = self.game.as_mut() {
            game.set_soft_drop(input.is_held(Key::Down));
        }
        // Step one millisecond at a time so auto-repeat and gravity
        // interleave exactly, whatever the frame length.
        for _ in 0..ms {
            self.step_repeat(input);
            if let Some(game) = self.game.as_mut() {
                game.advance(1, &mut *self.source);
            }
            self.after_game_action();
            if self.screen != Screen::Playing {
                break;
            }
        }
    }

    fn step_repeat(&mut self, input: &Input) {
        let mut direction = self.repeat.direction;
        if direction == 0 {
            return;
        }
        if !input.is_held(direction_key(direction)) {
            // If the other direction is still held, it takes over (with a fresh delay).
            if input.is_held(direction_key(-direction)) {
                direction = -direction;
                self.repeat = Repeat::start(direction);
            } else {
                self.repeat = Repeat::default();
                return;
            }
        }
        self.repeat.elapsed += 1;
        if self.repeat.elapsed >= self.repeat.next_at {
            self.repeat.next_at += REPEAT_INTERVAL_MS;
            if let Some(game) = self.game.as_mut() {
                game.shift(direction);
            }
        }
    }

    /// Turns game events into sounds and handles the end of the game.
    fn after_game_action(&mut self) {
        let Some(game) = self.game.as_mut() else {
            return;
        };
        for event in game.take_events() {
            self.sounds.push(match event {
                GameEvent::Moved => Sound::Move,
                GameEvent::Rotated => Sound::Rotate,
                GameEvent::Locked => Sound::Lock,
                GameEvent::LinesCleared(4) => Sound::ClearFour,
                GameEvent::LinesCleared(_) => Sound::Clear,
                GameEvent::LevelUp => Sound::LevelUp,
                GameEvent::GameOver => Sound::GameOver,
            });
        }
        if game.is_over() && self.screen == Screen::Playing {
            self.screen = Screen::GameOver;
            self.repeat = Repeat::default();
            self.initials = scores::qualifies(&self.scores, game.score).then(String::new);
        }
    }
}

/// Steps `value` by `change` within 0..=max. A change of 0 means "step up,
/// wrapping to 0 after max".
fn step(value: u32, change: i32, max: u32) -> u32 {
    match change {
        0 => {
            if value >= max {
                0
            } else {
                value + 1
            }
        }
        c if c < 0 => value.saturating_sub(1),
        _ => (value + 1).min(max),
    }
}
