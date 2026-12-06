//! Keyboard state, as the library sees it.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Space,
    Enter,
    Esc,
    Backspace,
    /// A letter key, always uppercase ('A'-'Z').
    Letter(char),
}

/// Keys held down right now, and keys that went down since the last update
/// (in the order they were pressed).
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub held: Vec<Key>,
    pub pressed: Vec<Key>,
}

impl Input {
    pub fn is_held(&self, key: Key) -> bool {
        self.held.contains(&key)
    }
}
