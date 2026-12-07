//! A six-dot braille cell.

/// Six-dot braille cell as a bit mask: bit `n` is dot `n + 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cell(u8);

impl Cell {
    pub const EMPTY: Cell = Cell(0);

    /// Builds a cell from a mask; bits above dot 6 are dropped.
    pub const fn from_mask(mask: u8) -> Cell {
        Cell(mask & 0b11_1111)
    }

    /// Builds a cell from dot numbers 1–6, e.g. `Cell::from_dots(&[1, 2])` is `b`.
    pub fn from_dots(dots: &[u8]) -> Cell {
        let mut mask = 0;
        for &d in dots {
            if (1..=6).contains(&d) {
                mask |= 1 << (d - 1);
            }
        }
        Cell(mask)
    }

    pub const fn mask(self) -> u8 {
        self.0
    }

    pub const fn has_dot(self, dot: u8) -> bool {
        dot >= 1 && dot <= 6 && self.0 & (1 << (dot - 1)) != 0
    }

    /// Unicode braille pattern, `U+2800 + mask`.
    pub fn to_unicode(self) -> char {
        // Every value 0x2800..=0x283F is a valid char.
        char::from_u32(0x2800 + self.0 as u32).unwrap_or('\u{2800}')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_mapping() {
        assert_eq!(Cell::EMPTY.to_unicode(), '⠀');
        assert_eq!(Cell::from_dots(&[1]).to_unicode(), '⠁');
        assert_eq!(Cell::from_dots(&[3, 4, 5, 6]).to_unicode(), '⠼');
    }

    #[test]
    fn has_dot() {
        let c = Cell::from_dots(&[1, 4]);
        assert!(c.has_dot(1) && c.has_dot(4));
        assert!(!c.has_dot(2) && !c.has_dot(7));
    }
}
