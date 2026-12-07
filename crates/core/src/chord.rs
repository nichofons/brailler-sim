//! Release-all chord detection (milestone 3).
//!
//! A chord opens on the first dot-key press, collects every dot key pressed
//! while it is open, and commits when all keys are released.

use crate::{Cell, Key};

/// What the chord detector produced from a key edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordEvent {
    Cell(Cell),
    Space,
    Backspace,
    LineFeed,
}

#[derive(Debug, Default)]
pub struct ChordDetector {
    held: u16,
    collected: u8,
}

impl ChordDetector {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed one clean key edge. Returns an event when a chord commits.
    pub fn on_edge(&mut self, _key: Key, _pressed: bool) -> Option<ChordEvent> {
        // TODO(milestone 3): track `held`, OR dots into `collected`,
        // commit when `held == 0`.
        let _ = (self.held, self.collected);
        None
    }
}
