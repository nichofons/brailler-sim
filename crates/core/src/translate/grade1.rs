//! UEB Grade 1 (uncontracted) translation (milestones 1–2).
//!
//! Translation is a pure function of one line's cells, so it runs again after
//! every edit and indicator state (numbers, capitals) stays correct.

use crate::Cell;
use alloc::string::String;

/// Placeholder for a cell the translator doesn't know.
pub const UNKNOWN: char = '\u{FFFD}';

/// Translates one line of cells. `Cell::EMPTY` is a space.
pub fn translate_line(cells: &[Cell]) -> String {
    // TODO(milestone 1): letters a–z.
    // TODO(milestone 2): number indicator, capital indicators, punctuation.
    cells
        .iter()
        .map(|c| if *c == Cell::EMPTY { ' ' } else { UNKNOWN })
        .collect()
}
