//! Pins the boards that the search finds first.
//!
//! Which solutions a puzzle has does not depend on the order of the search,
//! but the solution that is found first does, and with it every board that a
//! caller draws with `solve_with` and its own choices. The order follows
//! from the cell that the search branches on. These tests notice a change
//! to it. One that is meant replaces the boards below; for a generator that
//! draws its boards with `solve_with`, it also gives a seed another puzzle.

use guchopa_core::{Hands, Line, Puzzle, Rules, Solution};
use guchopa_solver::ExactSolver;

use crate::common::{Lcg, empty, letters};

const TWO: Rules = Rules { hands: Hands::Two };
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// The first board of the puzzle without clues: the rules, the seed of the
/// choices, the number of branches up to the board, and its rows. Without a
/// seed every branch tries its lowest hand first; with one, the hand that
/// an `Lcg` of that seed names. The size is the number of rows.
type Case = (Rules, Option<u64>, usize, &'static [&'static str]);

const CASES: [Case; 6] = [
    (
        TWO,
        None,
        9,
        &["RRPRPP", "RRPRPP", "PPRPRR", "RRPRPP", "PPRPRR", "PPRPRR"],
    ),
    (
        TWO,
        Some(1),
        12,
        &["RPRRPP", "RRPRPP", "PPRPRR", "PPRRPR", "RRPPRP", "PRPPRR"],
    ),
    (
        TWO,
        None,
        36,
        &[
            "RRPRRPRRPPRPPRPP",
            "RRPRRPRRPPRPPRPP",
            "PPRPPRPPRRPRRPRR",
            "RRPRRPRRPPRPPRPP",
            "RRPRRPRRPPRPPRPP",
            "PPRPPRPPRRPRRPRR",
            "RRPRRPRRPPRPPRPP",
            "RRPRRPRRPPRPPRPP",
            "PPRPPRPPRRPRRPRR",
            "PPRPPRPPRRPRRPRR",
            "RRPRRPRRPPRPPRPP",
            "PPRPPRPPRRPRRPRR",
            "PPRPPRPPRRPRRPRR",
            "RRPRRPRRPPRPPRPP",
            "PPRPPRPPRRPRRPRR",
            "PPRPPRPPRRPRRPRR",
        ],
    ),
    (
        TWO,
        Some(1),
        74,
        &[
            "RPRRPRPRRPPRPRPP",
            "PRRPRRPRRPPRPRPP",
            "PRPPRPRPPRRPRPRR",
            "RPPRPRRPPRRPRRPP",
            "RPRPRPPRRPPRPRPR",
            "PRRPRRPRRPPRPPRP",
            "RRPRPPRPPRRPRRPP",
            "PPRPPRRPRRPRPRPR",
            "PPRPRPPRRPRPRPRR",
            "RRPRRPPRPPRPRPRP",
            "PRRPPRRPPRPRPRPR",
            "RPPRPRRPRPRRPPRP",
            "PRPRRPPRPRPPRPRR",
            "RPRPPRPPRPRRPRPR",
            "RPPRPPRRPRRPRPRP",
            "PRPRRPRPPRPPRPRR",
        ],
    ),
    (
        THREE,
        None,
        34,
        &[
            "RRPRPSPSS",
            "RRPRPSPSS",
            "PPRSSRSRP",
            "RRSRPSPSP",
            "PPSPRRSRS",
            "SSRPSPRPR",
            "PPSSRRSRP",
            "SSRPSPRPR",
            "SSPSRPRPR",
        ],
    ),
    (
        THREE,
        Some(1),
        42,
        &[
            "SRRPRSPPS",
            "RPRPRSPSS",
            "RSPRPPSSR",
            "SSPSRRPPR",
            "RPRSPRSSP",
            "PPSRSSRRP",
            "PRPSPRSRS",
            "SRSPSPRPR",
            "PSSRSPRRP",
        ],
    ),
];

/// A puzzle with few clues, the number of branches up to its first board
/// when every branch tries its highest hand first, and the rows of that
/// board. The searches run into contradictions on the way, so these boards
/// also depend on how the search counts the failures of a line.
type CluedCase = (&'static str, usize, &'static [&'static str]);

const CLUED_CASES: [CluedCase; 2] = [
    (
        "
        +-----------------+
        | . . . . . . . . |
        |               x |
        | . . . . . . .x. |
        |                 |
        | . . . . R . . . |
        |   x             |
        | . . . . . . .=. |
        | x       x     = |
        | . . . . . P . . |
        |   x             |
        | . . . . . . . P |
        |       x         |
        | .x. P . . . . . |
        |                 |
        | .x. . . .=. . . |
        +-----------------+",
        10,
        &[
            "PRRPRPPR", "PPRRPRRP", "RRPPRRPP", "RPPRPPRR", "PPRPRPRR", "RRPRPRPP", "PRPPRRPR",
            "RPRRPPRP",
        ],
    ),
    (
        "
        hands=3
        +-------------+
        | . . . . . . |
        |         ^   |
        | . . .>. . . |
        |             |
        | . . . . . . |
        | ^           |
        | . .x. .<. . |
        |             |
        | . .=. . . . |
        |   x       v |
        | . .>. . . . |
        +-------------+",
        12,
        &["RSSRPP", "PPRSSR", "RPPSRS", "PRSRPS", "SRRPSP", "SSPPRR"],
    ),
];

/// The rows of a board, one letter per cell.
fn rows(solution: &Solution) -> Vec<String> {
    (0..solution.size())
        .map(|row| letters(solution.line(Line::Row(row))))
        .collect()
}

#[test]
fn the_first_board_of_a_search_is_pinned() {
    let solver = ExactSolver::new();
    for (rules, seed, branches, expected) in CASES {
        let n = u8::try_from(expected.len()).unwrap();
        let mut rng = seed.map(Lcg::new);
        let mut asked = 0;
        let board = solver
            .solve_with(&empty(rules, n), 1, |hands| {
                asked += 1;
                rng.as_mut().map_or(0, |rng| rng.below(hands))
            })
            .pop()
            .expect("a board exists");
        assert_eq!(rows(&board), expected, "{rules:?} {n} {seed:?}");
        assert_eq!(asked, branches, "{rules:?} {n} {seed:?}");
    }
}

#[test]
fn the_first_board_of_a_puzzle_with_few_clues_is_pinned() {
    let solver = ExactSolver::new();
    for (text, branches, expected) in CLUED_CASES {
        let puzzle: Puzzle = text.parse().expect("the text is a puzzle");
        let mut asked = 0;
        let board = solver
            .solve_with(&puzzle, 1, |hands| {
                asked += 1;
                hands - 1
            })
            .pop()
            .expect("the puzzle has a solution");
        assert!(board.satisfies(&puzzle));
        assert_eq!(rows(&board), expected, "{puzzle}");
        assert_eq!(asked, branches, "{puzzle}");
    }
}
