//! The 10x20 play area. Row 0 is the top.

use crate::piece::PieceKind;
use crate::rules::{BOARD_HEIGHT, BOARD_WIDTH};

pub type Row = [Option<PieceKind>; BOARD_WIDTH];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    rows: [Row; BOARD_HEIGHT],
}

impl Default for Board {
    fn default() -> Self {
        Board {
            rows: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
        }
    }
}

impl Board {
    pub fn get(&self, row: usize, col: usize) -> Option<PieceKind> {
        self.rows[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, cell: Option<PieceKind>) {
        self.rows[row][col] = cell;
    }

    /// True if (row, col) is inside the board and empty. The top of the
    /// board counts as a wall.
    pub fn is_free(&self, row: i32, col: i32) -> bool {
        row >= 0
            && col >= 0
            && (row as usize) < BOARD_HEIGHT
            && (col as usize) < BOARD_WIDTH
            && self.rows[row as usize][col as usize].is_none()
    }

    /// Removes full rows, moves the rows above down, returns how many were cleared.
    pub fn clear_full_rows(&mut self) -> u32 {
        let kept: Vec<Row> = self
            .rows
            .iter()
            .filter(|row| row.iter().any(|c| c.is_none()))
            .copied()
            .collect();
        let cleared = BOARD_HEIGHT - kept.len();
        let mut rows = [[None; BOARD_WIDTH]; BOARD_HEIGHT];
        rows[cleared..].copy_from_slice(&kept);
        self.rows = rows;
        cleared as u32
    }
}
