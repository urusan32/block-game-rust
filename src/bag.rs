//! Where pieces come from.

use crate::piece::PieceKind;
use crate::rng::Rng;
use std::collections::VecDeque;

pub trait PieceSource {
    fn next_piece(&mut self) -> PieceKind;
    /// Called when a new game starts.
    fn reset(&mut self);
}

/// The "bag of 7" randomizer: every group of 7 consecutive pieces contains
/// each shape exactly once, in shuffled order.
pub struct BagSource {
    rng: Rng,
    bag: Vec<PieceKind>,
}

impl BagSource {
    pub fn new(seed: u64) -> BagSource {
        BagSource {
            rng: Rng::new(seed),
            bag: Vec::new(),
        }
    }
}

impl PieceSource for BagSource {
    fn next_piece(&mut self) -> PieceKind {
        if self.bag.is_empty() {
            self.bag = PieceKind::ALL.to_vec();
            self.rng.shuffle(&mut self.bag);
        }
        self.bag.pop().expect("bag was just refilled")
    }

    /// A new game starts with a fresh bag, so the first 7 pieces of every
    /// game are one complete set.
    fn reset(&mut self) {
        self.bag.clear();
    }
}

/// A fixed, repeating order of pieces, for tests.
pub struct ScriptedSource {
    script: Vec<PieceKind>,
    queue: VecDeque<PieceKind>,
}

impl ScriptedSource {
    pub fn new(script: Vec<PieceKind>) -> ScriptedSource {
        assert!(
            !script.is_empty(),
            "a piece script needs at least one piece"
        );
        ScriptedSource {
            queue: script.iter().copied().collect(),
            script,
        }
    }
}

impl PieceSource for ScriptedSource {
    fn next_piece(&mut self) -> PieceKind {
        if self.queue.is_empty() {
            self.queue.extend(self.script.iter().copied());
        }
        self.queue.pop_front().expect("queue was just refilled")
    }

    fn reset(&mut self) {
        self.queue = self.script.iter().copied().collect();
    }
}
