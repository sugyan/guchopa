//! The example puzzles of the documentation have exactly one solution.

use guchopa_core::{Hands, Puzzle, Rules};
use guchopa_solver::{ExactSolver, Solver, Uniqueness};

use crate::common::{brute_force, solution};

/// Checks that the board with the given rows is the only solution of the
/// puzzle that `text` draws, for the exact solver and for the brute force.
fn assert_unique(text: &str, rows: &[&str]) {
    let puzzle: Puzzle = text.parse().unwrap();
    let expected = solution(puzzle.rules(), rows);
    assert!(expected.satisfies(&puzzle));
    let solver = ExactSolver::new();
    assert_eq!(
        solver.solve(&puzzle, usize::MAX),
        std::slice::from_ref(&expected)
    );
    assert_eq!(solver.count(&puzzle, usize::MAX), 1);
    assert_eq!(
        solver.uniqueness(&puzzle),
        Uniqueness::Unique(expected.clone())
    );
    assert_eq!(brute_force(&puzzle, 2), [expected.to_grid()]);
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
    assert_eq!(text.parse::<Puzzle>().unwrap().rules().hands, Hands::Two);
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
    let rules = Rules {
        hands: Hands::Three,
    };
    assert_eq!(text.parse::<Puzzle>().unwrap().rules(), rules);
    assert_unique(text, &rows);
}
