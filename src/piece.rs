//! The seven piece shapes and their rotation states.
//!
//! Each shape lists the four cells of its spawn state as (row, col) offsets
//! inside the piece's bounding box (row 0 is the top). The I piece uses a 4x4
//! box whose spawn state lies in the box's second row; all others use a 3x3
//! box with their spawn state in the top two rows of the box. The other
//! rotation states are the spawn state turned clockwise inside the box.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PieceKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

type Cells = [(i32, i32); 4];

/// Spawn states, in `PieceKind` order.
const SHAPES: [Cells; 7] = [
    [(1, 0), (1, 1), (1, 2), (1, 3)], // I
    [(0, 1), (0, 2), (1, 1), (1, 2)], // O
    [(0, 1), (1, 0), (1, 1), (1, 2)], // T
    [(0, 1), (0, 2), (1, 0), (1, 1)], // S
    [(0, 0), (0, 1), (1, 1), (1, 2)], // Z
    [(0, 0), (1, 0), (1, 1), (1, 2)], // J
    [(0, 2), (1, 0), (1, 1), (1, 2)], // L
];

const LETTERS: &str = "IOTSZJL";

impl PieceKind {
    pub const ALL: [PieceKind; 7] = [
        PieceKind::I,
        PieceKind::O,
        PieceKind::T,
        PieceKind::S,
        PieceKind::Z,
        PieceKind::J,
        PieceKind::L,
    ];

    pub fn letter(self) -> char {
        LETTERS.as_bytes()[self as usize] as char
    }

    pub fn from_letter(c: char) -> Option<PieceKind> {
        LETTERS
            .find(c.to_ascii_uppercase())
            .map(|i| PieceKind::ALL[i])
    }

    /// Cell offsets within the bounding box for a rotation state (0-3).
    pub fn cells(self, rotation: u8) -> Cells {
        let (size, turns) = match self {
            PieceKind::I => (4, rotation % 4),
            PieceKind::O => (3, 0), // a square looks the same every way
            _ => (3, rotation % 4),
        };
        // Each quarter turn clockwise maps (row, col) to (col, size - 1 - row).
        (0..turns).fold(SHAPES[self as usize], |cells, _| {
            cells.map(|(r, c)| (c, size - 1 - r))
        })
    }

    /// Board row of the bounding box's top when the piece spawns.
    /// The I piece's box starts one row above the board so that its cells
    /// are in row 0.
    pub fn spawn_row(self) -> i32 {
        if self == PieceKind::I { -1 } else { 0 }
    }

    /// Board column of the bounding box's left edge when the piece spawns,
    /// which puts every piece within columns 3-6.
    pub fn spawn_col(self) -> i32 {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rotation states as they were listed by hand before being computed.
    #[test]
    fn rotations_match_the_listed_states() {
        let listed: [[Cells; 4]; 7] = [
            [
                [(1, 0), (1, 1), (1, 2), (1, 3)],
                [(0, 2), (1, 2), (2, 2), (3, 2)],
                [(2, 0), (2, 1), (2, 2), (2, 3)],
                [(0, 1), (1, 1), (2, 1), (3, 1)],
            ],
            [[(0, 1), (0, 2), (1, 1), (1, 2)]; 4],
            [
                [(0, 1), (1, 0), (1, 1), (1, 2)],
                [(0, 1), (1, 1), (1, 2), (2, 1)],
                [(1, 0), (1, 1), (1, 2), (2, 1)],
                [(0, 1), (1, 0), (1, 1), (2, 1)],
            ],
            [
                [(0, 1), (0, 2), (1, 0), (1, 1)],
                [(0, 1), (1, 1), (1, 2), (2, 2)],
                [(1, 1), (1, 2), (2, 0), (2, 1)],
                [(0, 0), (1, 0), (1, 1), (2, 1)],
            ],
            [
                [(0, 0), (0, 1), (1, 1), (1, 2)],
                [(0, 2), (1, 1), (1, 2), (2, 1)],
                [(1, 0), (1, 1), (2, 1), (2, 2)],
                [(0, 1), (1, 0), (1, 1), (2, 0)],
            ],
            [
                [(0, 0), (1, 0), (1, 1), (1, 2)],
                [(0, 1), (0, 2), (1, 1), (2, 1)],
                [(1, 0), (1, 1), (1, 2), (2, 2)],
                [(0, 1), (1, 1), (2, 0), (2, 1)],
            ],
            [
                [(0, 2), (1, 0), (1, 1), (1, 2)],
                [(0, 1), (1, 1), (2, 1), (2, 2)],
                [(1, 0), (1, 1), (1, 2), (2, 0)],
                [(0, 0), (0, 1), (1, 1), (2, 1)],
            ],
        ];
        for kind in PieceKind::ALL {
            for rotation in 0..8u8 {
                let mut cells = kind.cells(rotation);
                cells.sort();
                let expected = listed[kind as usize][rotation as usize % 4];
                assert_eq!(cells, expected, "{kind:?} rotation {rotation}");
            }
        }
        for kind in PieceKind::ALL {
            assert_eq!(PieceKind::from_letter(kind.letter()), Some(kind));
        }
    }
}
