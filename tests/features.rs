//! Runs the Gherkin scenarios in tests/features/ against the game library.
//!
//! The steps drive the App only through `App::update` with keys and
//! milliseconds, the same way the real game loop does.

use block_game::app::App;
use block_game::bag::{BagSource, PieceSource, ScriptedSource};
use block_game::game::Game;
use block_game::input::{Input, Key};
use block_game::piece::PieceKind;
use block_game::rules::{BOARD_HEIGHT, BOARD_WIDTH};
use block_game::scores;
use block_game::sound::{Sound, Theme};
use cucumber::gherkin::Step;
use cucumber::{World as _, given, then, when};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static WORLD_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[derive(cucumber::World)]
#[world(init = Self::new)]
struct GameWorld {
    app: Option<App>,
    pieces: Vec<PieceKind>,
    held: Vec<Key>,
    sounds: Vec<Sound>,
    scores_path: PathBuf,
    drawn: Vec<PieceKind>,
}

impl std::fmt::Debug for GameWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameWorld")
            .field("screen", &self.app.as_ref().map(|a| a.screen()))
            .field("held", &self.held)
            .field("sounds", &self.sounds)
            .finish()
    }
}

impl GameWorld {
    fn new() -> GameWorld {
        let n = WORLD_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("block-game-tests-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let scores_path = dir.join("scores.txt");
        let _ = std::fs::remove_file(&scores_path);
        GameWorld {
            app: None,
            pieces: parse_pieces("T I O S Z J L"),
            held: Vec::new(),
            sounds: Vec::new(),
            scores_path,
            drawn: Vec::new(),
        }
    }

    /// Starts the application on first use.
    fn app(&mut self) -> &mut App {
        if self.app.is_none() {
            let source = ScriptedSource::new(self.pieces.clone());
            self.app = Some(App::new(Box::new(source), Some(self.scores_path.clone())));
        }
        self.app.as_mut().unwrap()
    }

    fn game(&mut self) -> &mut Game {
        self.app().game_mut().expect("no game in progress")
    }

    fn update(&mut self, ms: u32, pressed: Vec<Key>) {
        let input = Input {
            held: self.held.clone(),
            pressed,
        };
        let sounds = self.app().update(ms, &input);
        self.sounds.extend(sounds);
    }

    fn press(&mut self, key: Key) {
        self.held.push(key);
        self.update(0, vec![key]);
        self.held.retain(|&k| k != key);
    }

    /// The board as text: '#' locked, '@' falling piece, '.' empty.
    fn board_rows(&mut self) -> Vec<String> {
        let game = self.game();
        let mut rows: Vec<Vec<char>> = (0..BOARD_HEIGHT)
            .map(|r| {
                (0..BOARD_WIDTH)
                    .map(|c| {
                        if game.board.get(r, c).is_some() {
                            '#'
                        } else {
                            '.'
                        }
                    })
                    .collect()
            })
            .collect();
        if let Some(piece) = game.active {
            for (r, c) in piece.cells() {
                if r >= 0 {
                    rows[r as usize][c as usize] = '@';
                }
            }
        }
        rows.into_iter().map(|r| r.into_iter().collect()).collect()
    }

    fn sound_names(&self) -> Vec<&'static str> {
        self.sounds.iter().map(|s| s.name()).collect()
    }
}

fn parse_pieces(text: &str) -> Vec<PieceKind> {
    text.split_whitespace()
        .map(|s| {
            let c = s.chars().next().unwrap();
            PieceKind::from_letter(c).unwrap_or_else(|| panic!("unknown piece {s}"))
        })
        .collect()
}

fn parse_key(name: &str) -> Key {
    match name {
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Space" => Key::Space,
        "Enter" => Key::Enter,
        "Esc" => Key::Esc,
        "Backspace" => Key::Backspace,
        s if s.len() == 1 && s.chars().all(|c| c.is_ascii_alphabetic()) => {
            Key::Letter(s.chars().next().unwrap().to_ascii_uppercase())
        }
        other => panic!("unknown key {other}"),
    }
}

fn docstring_lines(step: &Step) -> Vec<String> {
    step.docstring
        .as_deref()
        .expect("step needs a docstring")
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

fn piece_letter(text: &str) -> PieceKind {
    PieceKind::from_letter(text.chars().next().unwrap()).unwrap()
}

// ---------------------------------------------------------------- Given

#[given(regex = r#"^the pieces come in the order "([A-Z ]+)"$"#)]
fn pieces_order(w: &mut GameWorld, order: String) {
    w.pieces = parse_pieces(&order);
}

#[given(regex = r"^a new game(?: at level (\d+))?$")]
fn new_game(w: &mut GameWorld, level: String) {
    if let Ok(level) = level.parse() {
        w.app().options.start_level = level;
    }
    assert_eq!(w.app().screen().name(), "main menu");
    w.press(Key::Enter);
    assert_eq!(w.app().screen().name(), "playing");
    w.sounds.clear();
}

#[given(regex = r"^the game starts up$")]
#[when(regex = r"^the game starts up$")]
fn starts_up(w: &mut GameWorld) {
    w.app();
}

#[given(expr = "the board:")]
fn the_board(w: &mut GameWorld, step: &Step) {
    let lines = docstring_lines(step);
    let top = BOARD_HEIGHT - lines.len();
    let game = w.game();
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(
            line.len(),
            BOARD_WIDTH,
            "board row {line:?} is not {BOARD_WIDTH} wide"
        );
        for (c, ch) in line.chars().enumerate() {
            let cell = (ch == '#').then_some(PieceKind::O);
            game.board.set(top + i, c, cell);
        }
    }
}

#[given(regex = r"^columns (\d+) to (\d+) are filled from row (\d+) down$")]
fn fill_columns(w: &mut GameWorld, from: usize, to: usize, row: usize) {
    let game = w.game();
    for r in row..BOARD_HEIGHT {
        for c in from..=to {
            game.board.set(r, c, Some(PieceKind::O));
        }
    }
}

#[given(regex = r"^the player has (\d+) points$")]
fn has_points(w: &mut GameWorld, points: u32) {
    w.game().score = points;
}

#[given(regex = r"^(\d+) lines have been cleared$")]
fn lines_cleared_before(w: &mut GameWorld, lines: u32) {
    w.game().lines = lines;
}

#[given(expr = "the scores file contains:")]
fn scores_file(w: &mut GameWorld, step: &Step) {
    let text = step.docstring.clone().unwrap_or_default();
    let text: String = text.lines().map(|l| l.trim().to_string() + "\n").collect();
    std::fs::write(&w.scores_path, text).unwrap();
}

#[given(expr = "there is no scores file")]
fn no_scores_file(w: &mut GameWorld) {
    let _ = std::fs::remove_file(&w.scores_path);
}

// ---------------------------------------------------------------- When

#[given(regex = r"^I press (\S+)$")]
#[when(regex = r"^I press (\S+)$")]
fn press(w: &mut GameWorld, key: String) {
    w.press(parse_key(&key));
}

#[when(regex = r"^I press (\S+) (\d+) times$")]
fn press_times(w: &mut GameWorld, key: String, times: u32) {
    for _ in 0..times {
        w.press(parse_key(&key));
    }
}

#[when(regex = r"^I hold (\S+)$")]
fn hold(w: &mut GameWorld, key: String) {
    let key = parse_key(&key);
    w.held.push(key);
    w.update(0, vec![key]);
}

#[when(regex = r"^I release (\S+)$")]
fn release(w: &mut GameWorld, key: String) {
    let key = parse_key(&key);
    w.held.retain(|&k| k != key);
    w.update(0, vec![]);
}

#[given(regex = r"^(\d+) ms pass(?:es)?$")]
#[when(regex = r"^(\d+) ms pass(?:es)?$")]
fn time_passes(w: &mut GameWorld, ms: u32) {
    w.update(ms, vec![]);
}

#[when(regex = r#"^I type "([^"]*)"$"#)]
fn type_text(w: &mut GameWorld, text: String) {
    for c in text.chars() {
        w.press(Key::Letter(c.to_ascii_uppercase()));
    }
}

#[given(regex = r#"^I select "([^"]+)"$"#)]
#[when(regex = r#"^I select "([^"]+)"$"#)]
fn select(w: &mut GameWorld, item: String) {
    let menu = w.app().menu().expect("not on a menu");
    let target = menu
        .items
        .iter()
        .position(|i| i.starts_with(&item))
        .unwrap_or_else(|| panic!("no menu item {item:?} in {:?}", menu.items));
    while w.app().menu().unwrap().selected != target {
        w.press(Key::Down);
    }
    w.press(Key::Enter);
}

#[given(regex = r"^the stack reaches the top$")]
#[when(regex = r"^the stack reaches the top$")]
fn stack_reaches_top(w: &mut GameWorld) {
    // Fill everything except column 9 and the falling piece, then drop it.
    let game = w.game();
    let active: Vec<(i32, i32)> = game.active.map(|p| p.cells().to_vec()).unwrap_or_default();
    for r in 0..BOARD_HEIGHT {
        for c in 0..BOARD_WIDTH - 1 {
            if !active.contains(&(r as i32, c as i32)) {
                game.board.set(r, c, Some(PieceKind::O));
            }
        }
    }
    w.press(Key::Space);
}

#[when(regex = r"^I draw (\d+) pieces from a bag with seed (\d+)$")]
fn draw_from_bag(w: &mut GameWorld, count: usize, seed: u64) {
    let mut bag = BagSource::new(seed);
    w.drawn = (0..count).map(|_| bag.next_piece()).collect();
}

// ---------------------------------------------------------------- Then

#[then(regex = r#"^the screen is "([^"]+)"$"#)]
fn screen_is(w: &mut GameWorld, name: String) {
    assert_eq!(w.app().screen().name(), name);
}

#[then(regex = r"^the score is (\d+)$")]
fn score_is(w: &mut GameWorld, score: u32) {
    assert_eq!(w.game().score, score);
}

#[then(regex = r"^the level is (\d+)$")]
fn level_is(w: &mut GameWorld, level: u32) {
    assert_eq!(w.game().level(), level);
}

#[then(regex = r"^the line count is (\d+)$")]
fn line_count(w: &mut GameWorld, lines: u32) {
    assert_eq!(w.game().lines, lines);
}

#[then(regex = r"^the falling piece is ([IOTSZJL])$")]
fn falling_piece(w: &mut GameWorld, kind: String) {
    let active = w.game().active.expect("no falling piece");
    assert_eq!(active.kind, piece_letter(&kind));
}

#[then(regex = r"^the next piece is ([IOTSZJL])$")]
fn next_piece(w: &mut GameWorld, kind: String) {
    assert_eq!(w.game().next, piece_letter(&kind));
}

#[then(expr = "the top rows are:")]
fn top_rows(w: &mut GameWorld, step: &Step) {
    let expected = docstring_lines(step);
    let actual = w.board_rows();
    assert_eq!(
        actual[..expected.len()].to_vec(),
        expected,
        "\nwhole board:\n{}",
        actual.join("\n")
    );
}

#[then(expr = "the bottom rows are:")]
fn bottom_rows(w: &mut GameWorld, step: &Step) {
    let expected = docstring_lines(step);
    let actual = w.board_rows();
    assert_eq!(
        actual[BOARD_HEIGHT - expected.len()..].to_vec(),
        expected,
        "\nwhole board:\n{}",
        actual.join("\n")
    );
}

fn piece_cells(w: &mut GameWorld) -> Vec<(i32, i32)> {
    w.game().active.expect("no falling piece").cells().to_vec()
}

#[then(regex = r"^the piece's top row is (\d+)$")]
fn piece_top(w: &mut GameWorld, row: i32) {
    let top = piece_cells(w).iter().map(|c| c.0).min().unwrap();
    assert_eq!(top, row);
}

#[then(regex = r"^the piece's left column is (\d+)$")]
fn piece_left(w: &mut GameWorld, col: i32) {
    let left = piece_cells(w).iter().map(|c| c.1).min().unwrap();
    assert_eq!(left, col);
}

#[then(regex = r#"^the "([^"]+)" sound was played$"#)]
fn sound_played(w: &mut GameWorld, name: String) {
    assert!(
        w.sound_names().contains(&name.as_str()),
        "sounds: {:?}",
        w.sound_names()
    );
}

#[then(regex = r#"^the "([^"]+)" sound was not played$"#)]
fn sound_not_played(w: &mut GameWorld, name: String) {
    assert!(
        !w.sound_names().contains(&name.as_str()),
        "sounds: {:?}",
        w.sound_names()
    );
}

#[then(expr = "no sounds were played")]
fn no_sounds(w: &mut GameWorld) {
    assert!(w.sounds.is_empty(), "sounds: {:?}", w.sound_names());
}

#[then(regex = r"^the (menu|game) music is playing$")]
fn music_playing(w: &mut GameWorld, which: String) {
    let theme = if which == "menu" {
        Theme::Menu
    } else {
        Theme::Game
    };
    let music = w.app().music();
    assert_eq!(music.theme, Some(theme));
    assert!(!music.paused, "music is paused");
}

#[then(expr = "the music is paused")]
fn music_paused(w: &mut GameWorld) {
    assert!(w.app().music().paused);
}

#[then(expr = "no music is playing")]
fn no_music(w: &mut GameWorld) {
    assert_eq!(w.app().music().theme, None);
}

#[then(regex = r#"^the menu shows "([^"]+)"$"#)]
fn menu_shows(w: &mut GameWorld, item: String) {
    let menu = w.app().menu().expect("not on a menu");
    assert!(menu.items.contains(&item), "menu items: {:?}", menu.items);
}

#[then(regex = r#"^the selected item is "([^"]+)"$"#)]
fn selected_item(w: &mut GameWorld, item: String) {
    let menu = w.app().menu().expect("not on a menu");
    assert_eq!(menu.items[menu.selected], item);
}

#[then(expr = "the high score list is:")]
fn high_score_list(w: &mut GameWorld, step: &Step) {
    let expected = docstring_lines(step);
    let actual: Vec<String> = w.app().high_scores().iter().map(|e| e.to_line()).collect();
    assert_eq!(actual, expected);
}

#[then(expr = "the high score list is empty")]
fn high_score_list_empty(w: &mut GameWorld) {
    assert!(w.app().high_scores().is_empty());
}

#[then(expr = "the scores file contains:")]
fn scores_file_contains(w: &mut GameWorld, step: &Step) {
    let expected = docstring_lines(step);
    let text = std::fs::read_to_string(&w.scores_path).expect("scores file missing");
    let actual: Vec<String> = text.lines().map(str::to_string).collect();
    assert_eq!(actual, expected);
    // The file must also read back as the same list.
    assert_eq!(scores::format(&scores::parse(&text)), text);
}

#[then(expr = "there is still no scores file")]
fn still_no_scores_file(w: &mut GameWorld) {
    assert!(!w.scores_path.exists());
}

#[then(regex = r"^entry (\d+) is highlighted$")]
fn entry_highlighted(w: &mut GameWorld, entry: usize) {
    assert_eq!(w.app().highlight(), Some(entry - 1));
}

#[then(expr = "I am asked for my initials")]
fn asked_for_initials(w: &mut GameWorld) {
    assert!(w.app().initials().is_some());
}

#[then(expr = "I am not asked for my initials")]
fn not_asked_for_initials(w: &mut GameWorld) {
    assert!(w.app().initials().is_none());
}

#[then(regex = r#"^the initials so far are "([^"]*)"$"#)]
fn initials_so_far(w: &mut GameWorld, text: String) {
    assert_eq!(w.app().initials(), Some(text.as_str()));
}

#[then(regex = r"^the play area is (hidden|visible)$")]
fn play_area(w: &mut GameWorld, state: String) {
    assert_eq!(w.app().play_area_visible(), state == "visible");
}

#[then(expr = "the game exits")]
fn game_exits(w: &mut GameWorld) {
    assert!(w.app().should_exit());
}

#[then(regex = r"^each group of 7 contains every shape exactly once$")]
fn bag_groups(w: &mut GameWorld) {
    assert!(!w.drawn.is_empty() && w.drawn.len().is_multiple_of(7));
    for group in w.drawn.chunks(7) {
        for kind in PieceKind::ALL {
            assert_eq!(
                group.iter().filter(|&&k| k == kind).count(),
                1,
                "group {group:?}"
            );
        }
    }
}

fn main() {
    futures::executor::block_on(
        GameWorld::cucumber()
            .fail_on_skipped()
            .run_and_exit("tests/features"),
    );
}
