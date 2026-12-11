//! One game in progress: the falling piece, gravity, locking, scoring.

use crate::bag::PieceSource;
use crate::board::Board;
use crate::piece::PieceKind;
use crate::rules::{self, BOARD_WIDTH};

/// The falling piece: its shape, rotation and bounding-box position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Active {
    pub kind: PieceKind,
    pub rotation: u8,
    pub row: i32,
    pub col: i32,
}

impl Active {
    /// The four board cells (row, col) the piece covers.
    pub fn cells(&self) -> [(i32, i32); 4] {
        self.kind
            .cells(self.rotation)
            .map(|(r, c)| (r + self.row, c + self.col))
    }

    fn offset(self, rows: i32, cols: i32) -> Active {
        Active {
            row: self.row + rows,
            col: self.col + cols,
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEvent {
    Moved,
    Rotated,
    Locked,
    LinesCleared(u32),
    LevelUp,
    GameOver,
}

/// Column offsets tried, in order, when a rotation doesn't fit.
const ROTATION_KICKS: [i32; 5] = [0, -1, 1, -2, 2];

pub struct Game {
    pub board: Board,
    /// None once the game is over.
    pub active: Option<Active>,
    pub next: PieceKind,
    pub score: u32,
    pub lines: u32,
    pub start_level: u32,
    /// Milliseconds since the last gravity tick (or since the piece spawned).
    gravity_elapsed: u32,
    /// Down is held.
    soft_drop_held: bool,
    /// A piece locked while Down was held: soft drop stays off until Down
    /// is released, so it doesn't carry over to the next piece.
    soft_drop_blocked: bool,
    events: Vec<GameEvent>,
}

impl Game {
    pub fn new(start_level: u32, source: &mut dyn PieceSource) -> Game {
        let first = source.next_piece();
        let mut game = Game {
            board: Board::default(),
            active: None,
            next: first,
            score: 0,
            lines: 0,
            start_level,
            gravity_elapsed: 0,
            soft_drop_held: false,
            soft_drop_blocked: false,
            events: Vec::new(),
        };
        game.spawn(source);
        game
    }

    pub fn level(&self) -> u32 {
        rules::level(self.start_level, self.lines)
    }

    pub fn is_over(&self) -> bool {
        self.active.is_none()
    }

    /// Events since the last call.
    pub fn take_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// Current gravity interval, taking soft drop into account.
    pub fn interval(&self) -> u32 {
        let normal = rules::gravity_ms(self.level());
        if self.soft_dropping() {
            normal.min(rules::SOFT_DROP_MS)
        } else {
            normal
        }
    }

    fn fits(&self, piece: &Active) -> bool {
        piece.cells().iter().all(|&(r, c)| self.board.is_free(r, c))
    }

    /// Makes `piece` the falling piece if it fits.
    fn try_move(&mut self, piece: Active) -> bool {
        let fits = self.fits(&piece);
        if fits {
            self.active = Some(piece);
        }
        fits
    }

    /// Moves the piece sideways by `cols` if it fits.
    pub fn shift(&mut self, cols: i32) {
        if self
            .active
            .is_some_and(|p| self.try_move(p.offset(0, cols)))
        {
            self.events.push(GameEvent::Moved);
        }
    }

    /// Rotates clockwise (`direction` = 1) or counter-clockwise (-1),
    /// trying the sideways kicks in order.
    pub fn rotate(&mut self, direction: i32) {
        let Some(piece) = self.active else {
            return;
        };
        let rotation = (piece.rotation as i32 + direction).rem_euclid(4) as u8;
        let kicked = |kick| Active {
            rotation,
            col: piece.col + kick,
            ..piece
        };
        if ROTATION_KICKS
            .iter()
            .any(|&kick| self.try_move(kicked(kick)))
        {
            self.events.push(GameEvent::Rotated);
        }
    }

    /// Whether soft drop is in effect for the current piece.
    pub fn soft_dropping(&self) -> bool {
        self.soft_drop_held && !self.soft_drop_blocked
    }

    /// Tells the game whether Down is held.
    pub fn set_soft_drop(&mut self, held: bool) {
        if !held {
            self.soft_drop_blocked = false;
        }
        let was_dropping = self.soft_dropping();
        self.soft_drop_held = held;
        if self.soft_dropping() && !was_dropping {
            // Time already waited counts toward the first soft-drop tick, but
            // if that tick is already due it comes on the next millisecond and
            // the rest follow one interval apart: at most one row falls at once.
            self.gravity_elapsed = self.gravity_elapsed.min(self.interval() - 1);
        }
    }

    /// Drops the piece as far as it goes and locks it immediately.
    pub fn hard_drop(&mut self, source: &mut dyn PieceSource) {
        while let Some(piece) = self.active
            && self.try_move(piece.offset(1, 0))
        {
            self.score += 2;
        }
        self.lock(source);
    }

    /// Advances the gravity clock.
    pub fn advance(&mut self, ms: u32, source: &mut dyn PieceSource) {
        if self.is_over() {
            return;
        }
        self.gravity_elapsed += ms;
        while !self.is_over() && self.gravity_elapsed >= self.interval() {
            self.gravity_elapsed -= self.interval();
            self.gravity_tick(source);
        }
    }

    fn gravity_tick(&mut self, source: &mut dyn PieceSource) {
        let Some(piece) = self.active else {
            return;
        };
        if !self.try_move(piece.offset(1, 0)) {
            self.lock(source);
        } else if self.soft_dropping() {
            self.score += 1;
        }
    }

    fn lock(&mut self, source: &mut dyn PieceSource) {
        let Some(piece) = self.active.take() else {
            return;
        };
        for (r, c) in piece.cells() {
            self.board.set(r as usize, c as usize, Some(piece.kind));
        }
        self.events.push(GameEvent::Locked);
        if self.soft_drop_held {
            self.soft_drop_blocked = true;
        }

        let level_before = self.level();
        let cleared = self.board.clear_full_rows();
        if cleared > 0 {
            self.score += rules::line_score(cleared, level_before);
            self.lines += cleared;
            self.events.push(GameEvent::LinesCleared(cleared));
            if self.level() > level_before {
                self.events.push(GameEvent::LevelUp);
            }
        }
        self.spawn(source);
    }

    /// Releases the next piece at the top, scanning sideways for room.
    /// If there is none, the game is over.
    fn spawn(&mut self, source: &mut dyn PieceSource) {
        let kind = self.next;
        self.next = source.next_piece();
        let start = Active {
            kind,
            rotation: 0,
            row: kind.spawn_row(),
            col: kind.spawn_col(),
        };
        self.gravity_elapsed = 0;
        if !spawn_offsets().any(|offset| self.try_move(start.offset(0, offset))) {
            self.events.push(GameEvent::GameOver);
        }
    }
}

/// 0, -1, +1, -2, +2, ... far enough to cover every column.
fn spawn_offsets() -> impl Iterator<Item = i32> {
    std::iter::once(0).chain((1..=BOARD_WIDTH as i32).flat_map(|d| [-d, d]))
}
