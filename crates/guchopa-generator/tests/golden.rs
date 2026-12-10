//! Pins the puzzles of a few seeds.
//!
//! A seed, its parameters and the version of the generator name a puzzle
//! for good, on every platform. These tests notice a change to the stream
//! of random numbers, to the order of the line table, to the sampler, to
//! the removal, or to an answer of the solver to the question whether a
//! puzzle has one solution. A change that is meant to give other puzzles
//! raises `GENERATOR_VERSION` and replaces the texts below.
//!
//! The order in which the solver searches is not among these: the
//! generator only asks it for that answer, which does not depend on the
//! order. The tests of the solver pin its search order.

use guchopa_core::{Hands, Puzzle, Rules};
use guchopa_generator::{GENERATOR_VERSION, GeneratorParams, Style, generate_seeded};

/// The size, the style and the seed of a puzzle, its text, and the numbers
/// of its givens and signs.
type Case = (u8, Style, u64, &'static str, u32, u32);

const CASES: [Case; 6] = [
    (
        4,
        Style::Mixed,
        0,
        "\
+---------+
| . P .=. |
|         |
| . . . . |
|         |
| Rx. . . |
|         |
| . . R . |
+---------+",
        3,
        2,
    ),
    (
        6,
        Style::Mixed,
        1,
        "\
+-------------+
| . . . . . . |
|             |
| . R . . . . |
|             |
| P . . . .=. |
|             |
| . . . R R . |
|             |
| P . . . . . |
|     =       |
| . R . . P . |
+-------------+",
        7,
        2,
    ),
    (
        6,
        Style::SignHeavy,
        2,
        "\
+-------------+
| . . .=. . . |
|             |
| . . . . .x. |
|     x       |
| . .=. . . . |
|             |
| . R . . . . |
|     x     = |
| . . . .x.x. |
|             |
| . .x.x. . . |
+-------------+",
        1,
        10,
    ),
    (
        6,
        Style::Classic,
        3,
        "\
+-------------+
| . . R . . P |
|             |
| . . . . R . |
|             |
| . . . . . . |
|             |
| R R . R . . |
|             |
| . . R . . . |
|             |
| . P . . . P |
+-------------+",
        9,
        0,
    ),
    (
        8,
        Style::Mixed,
        4,
        "\
+-----------------+
| .x. . . . . . . |
|     = x     =   |
| R . . .x.x. . . |
|           x     |
| . R . . . . . . |
|                 |
| . . . . . . . . |
| =               |
| . . . Px. . R . |
|                 |
| . . . . . . .x. |
|   x             |
| . . . . . . . . |
|               = |
| . . . P . . .=. |
+-----------------+",
        5,
        13,
    ),
    (
        8,
        Style::SignHeavy,
        u64::MAX,
        "\
+-----------------+
| . . R . .x. . . |
|     x           |
| . . . . .=. . . |
|   =         x = |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|         =       |
| . . . . . . . . |
|   = x       x   |
| . .x. . . .=. . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
+-----------------+",
        1,
        12,
    ),
];

#[test]
fn the_puzzles_of_the_pinned_seeds_did_not_change() {
    assert_eq!(
        GENERATOR_VERSION, 1,
        "new puzzles for the seeds need new texts in this test"
    );
    let rules = Rules { hands: Hands::Two };
    for (size, style, seed, text, givens, signs) in CASES {
        let params = GeneratorParams { rules, size, style };
        let generated = generate_seeded(seed, &params).expect("the size is offered");
        assert_eq!(
            generated.puzzle.to_string(),
            text,
            "size {size}, {style}, seed {seed}"
        );
        assert_eq!(
            (generated.stats.givens, generated.stats.signs),
            (givens, signs)
        );
        assert_eq!(generated.stats.attempts, 1);

        // The text is the puzzle, and the board that comes with it is its
        // solution.
        let puzzle: Puzzle = text.parse().expect("the text is a puzzle");
        assert_eq!(puzzle, generated.puzzle);
        assert!(generated.solution.satisfies(&puzzle));
    }
}

#[test]
fn every_style_is_pinned_at_least_once() {
    for style in Style::ALL {
        assert!(CASES.iter().any(|case| case.1 == style), "{style}");
    }
}
