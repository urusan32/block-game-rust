//! Window, keyboard, drawing and audio device. All rules live in the library.

mod focus;

use block_game::app::{App, Menu, Screen};
use block_game::audio::{AudioCommand, AudioOut};
use block_game::bag::BagSource;
use block_game::game::Game;
use block_game::input::{Input, Key};
use block_game::piece::PieceKind;
use block_game::rules::{BOARD_HEIGHT, BOARD_WIDTH};
use macroquad::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

const WINDOW_TITLE: &str = "Block Game";

/// Logical screen size; the picture is scaled to fit the window.
const SCREEN_W: f32 = 640.0;
const SCREEN_H: f32 = 720.0;
const CELL: f32 = 30.0;
const BOARD_X: f32 = 40.0;
const BOARD_Y: f32 = 70.0;
const PANEL_X: f32 = BOARD_X + CELL * BOARD_WIDTH as f32 + 40.0;

const BACKGROUND: Color = Color::new(0.06, 0.07, 0.11, 1.0);
const WELL: Color = Color::new(0.02, 0.02, 0.05, 1.0);
const FRAME: Color = Color::new(0.35, 0.38, 0.52, 1.0);
const TEXT: Color = Color::new(0.88, 0.90, 0.95, 1.0);
const DIM: Color = Color::new(0.55, 0.58, 0.68, 1.0);
const ACCENT: Color = Color::new(1.0, 0.78, 0.30, 1.0);

fn window_conf() -> Conf {
    Conf {
        window_title: WINDOW_TITLE.to_string(),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let scores_path = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("scores.txt")));
    let mut app = App::new(Box::new(BagSource::new(seed)), scores_path);
    let audio = AudioOut::start();

    let mut last_music = None;
    let mut last_volume = None;
    let mut leftover_ms = 0.0f64;
    let mut focus = focus::FocusRequest::new();

    loop {
        focus.poll(WINDOW_TITLE);
        let input = read_input();
        // Long stalls (e.g. window dragged) are capped rather than replayed.
        leftover_ms += (get_frame_time() as f64 * 1000.0).min(250.0);
        let ms = leftover_ms.floor();
        leftover_ms -= ms;

        for sound in app.update(ms as u32, &input) {
            audio.send(AudioCommand::Sfx(sound));
        }
        let music = app.music();
        if last_music != Some(music) {
            audio.send(AudioCommand::Music(music));
            last_music = Some(music);
        }
        let volume = app.options.music_volume;
        if last_volume != Some(volume) {
            audio.send(AudioCommand::Volume(volume as f32 / 10.0));
            last_volume = Some(volume);
        }
        if app.should_exit() {
            break;
        }

        draw(&app);
        next_frame().await;
    }
}

const KEY_MAP: [(KeyCode, Key); 9] = [
    (KeyCode::Left, Key::Left),
    (KeyCode::Right, Key::Right),
    (KeyCode::Up, Key::Up),
    (KeyCode::Down, Key::Down),
    (KeyCode::Space, Key::Space),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::KpEnter, Key::Enter),
    (KeyCode::Escape, Key::Esc),
    (KeyCode::Backspace, Key::Backspace),
];

const LETTERS: [(KeyCode, char); 26] = [
    (KeyCode::A, 'A'),
    (KeyCode::B, 'B'),
    (KeyCode::C, 'C'),
    (KeyCode::D, 'D'),
    (KeyCode::E, 'E'),
    (KeyCode::F, 'F'),
    (KeyCode::G, 'G'),
    (KeyCode::H, 'H'),
    (KeyCode::I, 'I'),
    (KeyCode::J, 'J'),
    (KeyCode::K, 'K'),
    (KeyCode::L, 'L'),
    (KeyCode::M, 'M'),
    (KeyCode::N, 'N'),
    (KeyCode::O, 'O'),
    (KeyCode::P, 'P'),
    (KeyCode::Q, 'Q'),
    (KeyCode::R, 'R'),
    (KeyCode::S, 'S'),
    (KeyCode::T, 'T'),
    (KeyCode::U, 'U'),
    (KeyCode::V, 'V'),
    (KeyCode::W, 'W'),
    (KeyCode::X, 'X'),
    (KeyCode::Y, 'Y'),
    (KeyCode::Z, 'Z'),
];

fn read_input() -> Input {
    let mut input = Input::default();
    let all = KEY_MAP
        .iter()
        .copied()
        .chain(LETTERS.iter().map(|&(code, c)| (code, Key::Letter(c))));
    for (code, key) in all {
        if is_key_down(code) && !input.held.contains(&key) {
            input.held.push(key);
        }
        if is_key_pressed(code) {
            input.pressed.push(key);
        }
    }
    input
}

/// Maps logical coordinates to the window.
struct View {
    scale: f32,
    x0: f32,
    y0: f32,
}

impl View {
    fn current() -> View {
        let scale = (screen_width() / SCREEN_W).min(screen_height() / SCREEN_H);
        View {
            scale,
            x0: (screen_width() - SCREEN_W * scale) / 2.0,
            y0: (screen_height() - SCREEN_H * scale) / 2.0,
        }
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let s = self.scale;
        draw_rectangle(self.x0 + x * s, self.y0 + y * s, w * s, h * s, color);
    }

    fn frame(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let s = self.scale;
        draw_rectangle_lines(
            self.x0 + x * s,
            self.y0 + y * s,
            w * s,
            h * s,
            3.0 * s,
            color,
        );
    }

    /// Text with its baseline at `y`.
    fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let s = self.scale;
        draw_text(text, self.x0 + x * s, self.y0 + y * s, size * s, color);
    }

    fn text_width(&self, text: &str, size: f32) -> f32 {
        measure_text(text, None, (size * self.scale) as u16, 1.0).width / self.scale
    }

    fn centered(&self, text: &str, center_x: f32, y: f32, size: f32, color: Color) {
        let w = self.text_width(text, size);
        self.text(text, center_x - w / 2.0, y, size, color);
    }
}

fn piece_color(kind: PieceKind) -> Color {
    match kind {
        PieceKind::I => Color::new(0.25, 0.80, 0.85, 1.0),
        PieceKind::O => Color::new(0.95, 0.80, 0.25, 1.0),
        PieceKind::T => Color::new(0.70, 0.40, 0.90, 1.0),
        PieceKind::S => Color::new(0.45, 0.85, 0.35, 1.0),
        PieceKind::Z => Color::new(0.95, 0.40, 0.40, 1.0),
        PieceKind::J => Color::new(0.30, 0.50, 0.95, 1.0),
        PieceKind::L => Color::new(0.98, 0.60, 0.25, 1.0),
    }
}

fn draw_cell(view: &View, x: f32, y: f32, color: Color) {
    let dark = Color::new(color.r * 0.55, color.g * 0.55, color.b * 0.55, 1.0);
    view.rect(x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0, dark);
    view.rect(x + 4.0, y + 4.0, CELL - 8.0, CELL - 8.0, color);
}

fn draw(app: &App) {
    clear_background(BACKGROUND);
    let view = View::current();
    match app.screen() {
        Screen::MainMenu | Screen::Options => {
            if let Some(menu) = app.menu() {
                draw_menu(&view, &menu, app.screen() == Screen::Options);
            }
        }
        Screen::HighScores => draw_high_scores(&view, app),
        Screen::Playing | Screen::Paused | Screen::GameOver => {
            if let Some(game) = app.game() {
                draw_game(&view, game, app.play_area_visible());
            }
            match app.screen() {
                Screen::Paused => draw_paused(&view),
                Screen::GameOver => draw_game_over(&view, app),
                _ => {}
            }
        }
    }
}

fn draw_menu(view: &View, menu: &Menu, is_options: bool) {
    let cx = SCREEN_W / 2.0;
    view.centered(menu.title, cx, 190.0, 64.0, ACCENT);
    for (i, item) in menu.items.iter().enumerate() {
        let y = 320.0 + i as f32 * 52.0;
        if i == menu.selected {
            view.centered(&format!("> {item} <"), cx, y, 36.0, ACCENT);
        } else {
            view.centered(item, cx, y, 36.0, TEXT);
        }
    }
    let hint = if is_options {
        "Up/Down: choose   Left/Right or Enter: change   Esc: back"
    } else {
        "Up/Down: choose   Enter: select"
    };
    view.centered(hint, cx, SCREEN_H - 40.0, 20.0, DIM);
}

fn draw_game(view: &View, game: &Game, show_board: bool) {
    let board_w = CELL * BOARD_WIDTH as f32;
    let board_h = CELL * BOARD_HEIGHT as f32;
    view.text("BLOCK GAME", BOARD_X, 50.0, 32.0, ACCENT);
    view.rect(BOARD_X, BOARD_Y, board_w, board_h, WELL);
    view.frame(
        BOARD_X - 3.0,
        BOARD_Y - 3.0,
        board_w + 6.0,
        board_h + 6.0,
        FRAME,
    );

    if show_board {
        for row in 0..BOARD_HEIGHT {
            for col in 0..BOARD_WIDTH {
                if let Some(kind) = game.board.get(row, col) {
                    let x = BOARD_X + col as f32 * CELL;
                    let y = BOARD_Y + row as f32 * CELL;
                    draw_cell(view, x, y, piece_color(kind));
                }
            }
        }
        if let Some(piece) = game.active {
            for (row, col) in piece.cells() {
                let x = BOARD_X + col as f32 * CELL;
                let y = BOARD_Y + row as f32 * CELL;
                draw_cell(view, x, y, piece_color(piece.kind));
            }
        }
    }

    // Side panel: next piece and stats.
    view.text("NEXT", PANEL_X, BOARD_Y + 24.0, 28.0, DIM);
    let box_y = BOARD_Y + 40.0;
    view.frame(PANEL_X, box_y, 5.0 * CELL, 4.0 * CELL, FRAME);
    let next = game.next;
    let cells = next.cells(0);
    let (min_c, max_c) = cells
        .iter()
        .fold((i32::MAX, i32::MIN), |(lo, hi), &(_, c)| {
            (lo.min(c), hi.max(c))
        });
    let (min_r, max_r) = cells
        .iter()
        .fold((i32::MAX, i32::MIN), |(lo, hi), &(r, _)| {
            (lo.min(r), hi.max(r))
        });
    let w = (max_c - min_c + 1) as f32 * CELL;
    let h = (max_r - min_r + 1) as f32 * CELL;
    let ox = PANEL_X + (5.0 * CELL - w) / 2.0;
    let oy = box_y + (4.0 * CELL - h) / 2.0;
    for (r, c) in cells {
        let x = ox + (c - min_c) as f32 * CELL;
        let y = oy + (r - min_r) as f32 * CELL;
        draw_cell(view, x, y, piece_color(next));
    }

    let stats = [
        ("SCORE", game.score),
        ("LEVEL", game.level()),
        ("LINES", game.lines),
    ];
    for (i, (label, value)) in stats.iter().enumerate() {
        let y = box_y + 4.0 * CELL + 70.0 + i as f32 * 90.0;
        view.text(label, PANEL_X, y, 28.0, DIM);
        view.text(&value.to_string(), PANEL_X, y + 40.0, 40.0, TEXT);
    }
}

fn overlay(view: &View, top: f32, height: f32) {
    view.rect(
        0.0,
        0.0,
        SCREEN_W,
        SCREEN_H,
        Color::new(0.0, 0.0, 0.0, 0.55),
    );
    view.rect(
        60.0,
        top,
        SCREEN_W - 120.0,
        height,
        Color::new(0.10, 0.11, 0.18, 0.96),
    );
    view.frame(60.0, top, SCREEN_W - 120.0, height, FRAME);
}

fn draw_paused(view: &View) {
    let cx = SCREEN_W / 2.0;
    overlay(view, 250.0, 200.0);
    view.centered("PAUSED", cx, 320.0, 56.0, ACCENT);
    view.centered("Esc / P: resume", cx, 375.0, 26.0, TEXT);
    view.centered("Q: quit to main menu", cx, 410.0, 26.0, TEXT);
}

fn draw_game_over(view: &View, app: &App) {
    let cx = SCREEN_W / 2.0;
    let score = app.game().map_or(0, |g| g.score);
    overlay(view, 200.0, 320.0);
    view.centered("GAME OVER", cx, 270.0, 56.0, ACCENT);
    view.centered(&format!("Score: {score}"), cx, 320.0, 32.0, TEXT);
    match app.initials() {
        Some(initials) => {
            view.centered("New high score!", cx, 375.0, 28.0, ACCENT);
            view.centered("Enter your initials:", cx, 410.0, 26.0, TEXT);
            let shown: String = initials
                .chars()
                .chain(std::iter::repeat('_'))
                .take(3)
                .map(|c| format!("{c} "))
                .collect();
            view.centered(shown.trim_end(), cx, 460.0, 44.0, TEXT);
            view.centered("Enter: confirm   Backspace: correct", cx, 500.0, 20.0, DIM);
        }
        None => view.centered("Press Enter", cx, 420.0, 28.0, DIM),
    }
}

fn draw_high_scores(view: &View, app: &App) {
    let cx = SCREEN_W / 2.0;
    view.centered("HIGH SCORES", cx, 110.0, 56.0, ACCENT);
    let columns = [
        (120.0, "RANK"),
        (220.0, "NAME"),
        (330.0, "SCORE"),
        (470.0, "LEVEL"),
    ];
    for (x, label) in columns {
        view.text(label, x, 180.0, 24.0, DIM);
    }
    let scores = app.high_scores();
    if scores.is_empty() {
        view.centered("No scores yet", cx, 300.0, 30.0, TEXT);
    }
    for (i, entry) in scores.iter().enumerate() {
        let y = 230.0 + i as f32 * 42.0;
        let color = if app.highlight() == Some(i) {
            ACCENT
        } else {
            TEXT
        };
        view.text(&format!("{:>2}.", i + 1), 120.0, y, 30.0, color);
        view.text(&entry.initials, 220.0, y, 30.0, color);
        view.text(&entry.score.to_string(), 330.0, y, 30.0, color);
        view.text(&entry.level.to_string(), 470.0, y, 30.0, color);
    }
    view.centered("Enter / Esc: back", cx, SCREEN_H - 40.0, 20.0, DIM);
}
