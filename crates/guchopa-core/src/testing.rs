//! Helpers shared by the unit tests of this crate.

use crate::geom::{Cell, Edge};
use crate::grid::{Grid, Signs};
use crate::hand::Hand;
use crate::puzzle::Puzzle;
use crate::rules::Rules;
use crate::sign::Sign;

/// A puzzle with two hands, 5 givens and 8 signs, and one solution.
pub(crate) const TWO_HANDS: &str = "\
+-------------+
| . . R . . . |
|             |
| . . . . . . |
|   =     x   |
| . . .x. . . |
|         x x |
| . .x. . . R |
|   x         |
| . P . . . . |
|         x   |
| R . . P . . |
+-------------+";

/// The rows of the solution of [`TWO_HANDS`].
pub(crate) const TWO_HANDS_SOLUTION: [&str; 6] =
    ["PRRPRP", "RPPRPR", "RPRPRP", "PRPRPR", "PPRRPR", "RRPPRP"];

/// A puzzle with three hands, 5 givens and 8 signs, and one solution.
pub(crate) const THREE_HANDS: &str = "\
hands=3
+-------------+
| . . .=. . . |
|     ^       |
| . . . . . . |
|       ^   = |
| . . . S . . |
|       v     |
| . . . .=. S |
| =           |
| . R . . . . |
|             |
| R>. . . S . |
+-------------+";

/// The rows of the solution of [`THREE_HANDS`].
pub(crate) const THREE_HANDS_SOLUTION: [&str; 6] =
    ["RPSSRP", "PSRPSR", "PPSSRR", "SRRPPS", "SRPRPS", "RSPRSP"];

/// A small puzzle with two hands, 2 givens and 3 signs, and one solution.
pub(crate) const SMALL: &str = "\
+---------+
| .=. . . |
|         |
| .xR . . |
|         |
| . . . . |
|       x |
| P . . . |
+---------+";

/// The rows of the solution of [`SMALL`].
pub(crate) const SMALL_SOLUTION: [&str; 4] = ["RRPP", "PRPR", "RPRP", "PPRR"];

/// Builds a grid from one string per row, with the letter of a hand or `.`
/// for an empty cell in every column.
pub(crate) fn grid(rows: &[&str]) -> Grid {
    let n = u8::try_from(rows.len()).expect("too many rows");
    let mut grid = Grid::new(n);
    for (row, text) in (0..n).zip(rows) {
        assert_eq!(
            text.chars().count(),
            rows.len(),
            "row {row} is not {n} long"
        );
        for (col, letter) in (0..n).zip(text.chars()) {
            let hand = match letter {
                '.' => None,
                _ => Some(Hand::from_letter(letter).expect("not a hand or `.`")),
            };
            grid.set(Cell::new(row, col), hand);
        }
    }
    grid
}

/// A puzzle of size `n` with a clue in about half of its cells and on about
/// half of its edges. The clues look random but are always the same. They
/// usually contradict each other: the puzzle serves to move clues around,
/// not to be solved.
pub(crate) fn scattered(rules: Rules, n: u8) -> Puzzle {
    // A linear congruential generator, seeded by the board.
    let mut state = 12_345 + u32::from(n) * 1_000 + rules.hands as u32;
    let mut below = |bound: usize| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as usize % bound
    };
    let hands: Vec<Hand> = rules.hands.iter().collect();
    let signs: Vec<Sign> = Sign::ALL
        .into_iter()
        .filter(|sign| sign.valid_for(rules.hands))
        .collect();
    let mut puzzle = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
    for cell in Cell::all(n) {
        if below(2) == 0 {
            let hand = hands[below(hands.len())];
            puzzle.set_given(cell, Some(hand)).unwrap();
        }
    }
    for edge in Edge::all(n) {
        if below(2) == 0 {
            let sign = signs[below(signs.len())];
            puzzle.set_sign(edge, Some(sign)).unwrap();
        }
    }
    puzzle
}

/// The board whose cell in row `r` and column `c` holds the hand with index
/// `(r + c) mod k`. Its diagonal stripes keep every rule on every board size
/// that is a multiple of the number of hands `k`.
pub(crate) fn stripes(rules: Rules, n: u8) -> Grid {
    let mut grid = Grid::new(n);
    for cell in Cell::all(n) {
        let index = (usize::from(cell.row) + usize::from(cell.col)) % rules.hands.count();
        grid.set(cell, Hand::from_index(index));
    }
    grid
}
