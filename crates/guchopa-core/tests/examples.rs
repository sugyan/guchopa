//! The documented example puzzles have exactly one solution.
//!
//! The search below knows nothing about the game. It tries every hand in
//! every empty cell and leaves the judgement to `violations`, so these tests
//! also show that the rule checker neither rejects the solution nor lets a
//! second board pass.

use guchopa_core::{Cell, Grid, Hand, Puzzle, Solution, is_solved, violations};

/// Finds up to `limit` solutions of `puzzle`.
fn solve(puzzle: &Puzzle, limit: usize) -> Vec<Grid> {
    let mut cells = puzzle.givens().clone();
    let empty: Vec<Cell> = cells
        .iter()
        .filter(|(_, hand)| hand.is_none())
        .map(|(cell, _)| cell)
        .collect();
    let mut found = Vec::new();
    search(puzzle, &mut cells, &empty, &mut found, limit);
    found
}

/// Fills the cells of `empty` in every way that breaks no rule on the way
/// and collects the full boards, up to `limit`.
fn search(puzzle: &Puzzle, cells: &mut Grid, empty: &[Cell], found: &mut Vec<Grid>, limit: usize) {
    let Some((&cell, rest)) = empty.split_first() else {
        found.push(cells.clone());
        return;
    };
    for hand in puzzle.rules().hands {
        if found.len() == limit {
            break;
        }
        cells.set(cell, Some(hand));
        // A rule that is broken among the filled cells stays broken, so
        // nothing is lost by giving up here.
        if violations(puzzle, cells).is_empty() {
            search(puzzle, cells, rest, found, limit);
        }
    }
    cells.set(cell, None);
}

fn grid(rows: &[&str]) -> Grid {
    let n = u8::try_from(rows.len()).unwrap();
    let mut grid = Grid::new(n);
    for (cell, letter) in Cell::all(n).zip(rows.concat().chars()) {
        grid.set(cell, Hand::from_letter(letter));
    }
    grid
}

/// Checks that the board with the given rows is the only solution of the
/// puzzle that `text` draws.
fn assert_unique(text: &str, rows: &[&str]) {
    let puzzle: Puzzle = text.parse().unwrap();
    let expected = grid(rows);
    assert_eq!(
        solve(&puzzle, 2),
        std::slice::from_ref(&expected),
        "{puzzle}"
    );
    assert!(is_solved(&puzzle, &expected));
    let solution = Solution::new(puzzle.rules(), &expected).unwrap();
    assert!(solution.satisfies(&puzzle));
}

#[test]
fn the_small_example_has_one_solution() {
    let text = "
        +---------+
        | .=. . . |
        |         |
        | .xR . . |
        |         |
        | . . . . |
        |       x |
        | P . . . |
        +---------+";
    assert_unique(text, &["RRPP", "PRPR", "RPRP", "PPRR"]);
}

#[test]
fn the_example_with_two_hands_has_one_solution() {
    let text = "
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
    let rows = ["PRRPRP", "RPPRPR", "RPRPRP", "PRPRPR", "PPRRPR", "RRPPRP"];
    assert_unique(text, &rows);
}

#[test]
fn the_example_with_three_hands_has_one_solution() {
    let text = "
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
    let rows = ["RPSSRP", "PSRPSR", "PPSSRR", "SRRPPS", "SRPRPS", "RSPRSP"];
    assert_unique(text, &rows);
}

#[test]
fn a_puzzle_without_clues_has_more_than_one_solution() {
    // The search really stops at the limit instead of at the first board.
    let puzzle: Puzzle = "
        +---------+
        | . . . . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+"
        .parse()
        .unwrap();
    assert_eq!(solve(&puzzle, 2).len(), 2);
    assert_eq!(solve(&puzzle, usize::MAX).len(), 90);
}
