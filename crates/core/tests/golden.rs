//! Golden tests: cell sequences to text.

use brailler_core::translate::grade1::translate_line;
use brailler_core::Cell;

fn cells(dots: &[&[u8]]) -> Vec<Cell> {
    dots.iter().map(|d| Cell::from_dots(d)).collect()
}

#[test]
fn spaces_only() {
    assert_eq!(translate_line(&cells(&[&[], &[]])), "  ");
}

#[test]
#[ignore = "milestone 1"]
fn hello() {
    // h e l l o
    let line = cells(&[&[1, 2, 5], &[1, 5], &[1, 2, 3], &[1, 2, 3], &[1, 3, 5]]);
    assert_eq!(translate_line(&line), "hello");
}
