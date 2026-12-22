//! Pins the puzzles of a few seeds.
//!
//! A seed, its parameters and the version of the generator name a puzzle
//! for good, on every platform. These tests notice a change to the stream
//! of random numbers, to the order of the line table, to the sampler of
//! the boards up to 8x8, to the removal, to the attempts at a difficulty,
//! to an answer of the exact solver to the question whether a puzzle has
//! one solution, or to an answer of the logic solver to the questions
//! whether it solves a puzzle within a tier, whether the puzzle is
//! comfortable and how it rates it. A change that is meant to give other
//! puzzles raises `GENERATOR_VERSION` and replaces the texts below.
//!
//! No puzzle here is larger than 8x8, because the generator offers none.
//! The tests of the sampler pin full boards of the larger sizes, which are
//! drawn in another way.
//!
//! The order in which the exact solver searches is not among these: the
//! generator only asks it for that answer, which does not depend on the
//! order. The tests of the solver pin its search order. The ladder of the
//! logic solver and its limits are among them: a puzzle is kept or dropped
//! by its rating.

use guchopa_core::{Hands, Puzzle, Rules};
use guchopa_generator::{GENERATOR_VERSION, GeneratorParams, Style, generate_seeded};
use guchopa_solver::logic::Difficulty::{self, Easy, Expert, Hard, Master, Medium};
use guchopa_solver::logic::LogicSolver;

/// A pinned puzzle: what was asked for and what came of it.
struct Case {
    size: u8,
    style: Style,
    /// The difficulty that was asked for, if any.
    target: Option<Difficulty>,
    seed: u64,
    /// The puzzle in the text format.
    text: &'static str,
    /// The rating of the puzzle.
    rating: Difficulty,
    /// The numbers of its givens and of its signs.
    clues: (u32, u32),
    /// The number of attempts that it took.
    attempts: u32,
}

const CASES: [Case; 10] = [
    Case {
        size: 4,
        style: Style::Mixed,
        target: None,
        seed: 0,
        text: "\
+---------+
| . P .=. |
|         |
| . . . . |
|         |
| Rx. . . |
|         |
| . . R . |
+---------+",
        rating: Medium,
        clues: (3, 2),
        attempts: 1,
    },
    Case {
        size: 4,
        style: Style::SignHeavy,
        target: Some(Expert),
        seed: 7,
        text: "\
+---------+
| . .x. R |
|         |
| . .x.x. |
|   x   x |
| . . . . |
|     x   |
| .x. . . |
+---------+",
        rating: Expert,
        clues: (1, 7),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: None,
        seed: 1,
        text: "\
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
        rating: Medium,
        clues: (7, 2),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: Some(Easy),
        seed: 8,
        text: "\
+-------------+
| . . . . . . |
|             |
| Rx. . . . . |
|   =         |
| . . . . . P |
|       x   = |
| . .x.x. . . |
|       x     |
| . R . . . . |
|   x       x |
| . . R . .x. |
+-------------+",
        rating: Easy,
        clues: (4, 10),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Classic,
        target: Some(Medium),
        seed: 3,
        text: "\
+-------------+
| . . R . . P |
|             |
| . . . . R . |
|             |
| . . . . . . |
|             |
| R R . R . . |
|             |
| . . R . P . |
|             |
| . P . . . P |
+-------------+",
        rating: Medium,
        clues: (10, 0),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::SignHeavy,
        target: Some(Hard),
        seed: 2,
        text: "\
+-------------+
| .x. .=. . . |
|             |
| . . .=. . R |
|         x   |
| . . . . . . |
| =         = |
| .x. . . .x. |
|     =   x   |
| . .x. . . . |
|       x     |
| . . . .x. . |
+-------------+",
        rating: Hard,
        clues: (1, 13),
        attempts: 3,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: Some(Master),
        seed: 5,
        text: "\
+-------------+
| .=. . . . . |
|     x       |
| . . . . . . |
|             |
| P . . . . R |
|           x |
| . .x. . . . |
|             |
| . . . . . P |
|     =       |
| . .=. . . . |
+-------------+",
        rating: Master,
        clues: (3, 6),
        attempts: 5,
    },
    Case {
        size: 8,
        style: Style::Mixed,
        target: Some(Expert),
        seed: 4,
        text: "\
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
|     =         = |
| . . . P . . .=. |
+-----------------+",
        rating: Expert,
        clues: (5, 14),
        attempts: 1,
    },
    Case {
        size: 8,
        style: Style::Classic,
        // A rating that cannot be asked for at this size and in this
        // style.
        target: None,
        seed: 1,
        text: "\
+-----------------+
| P . . . P . R . |
|                 |
| . R . R . . . . |
|                 |
| . . . R . P . P |
|                 |
| . . . . . . . . |
|                 |
| . . . . R R . . |
|                 |
| . . . . . . . P |
|                 |
| . . P . . . R . |
|                 |
| . R . . . P . . |
+-----------------+",
        rating: Expert,
        clues: (15, 0),
        attempts: 1,
    },
    Case {
        size: 8,
        style: Style::SignHeavy,
        target: None,
        seed: u64::MAX,
        text: "\
+-----------------+
| .x. R . . . . . |
|     x           |
| .=. . . .=. . . |
|   =         x = |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|         =       |
| . . . . . . . . |
|                 |
| . .x. . . .=. . |
|                 |
| . .=. . . . . . |
|                 |
| . . . . . . . . |
+-----------------+",
        rating: Master,
        clues: (1, 11),
        attempts: 1,
    },
];

#[test]
fn the_puzzles_of_the_pinned_seeds_did_not_change() {
    assert_eq!(
        GENERATOR_VERSION, 3,
        "new puzzles for the seeds need new texts in this test"
    );
    let rules = Rules { hands: Hands::Two };
    let rater = LogicSolver::default();
    for case in &CASES {
        let Case {
            size,
            style,
            target,
            seed,
            ..
        } = *case;
        let params = GeneratorParams {
            rules,
            size,
            style,
            difficulty: target,
        };
        let context = format!("size {size}, {style}, {target:?}, seed {seed}");
        let generated = generate_seeded(seed, &params).expect("the table offers this");
        assert_eq!(generated.puzzle.to_string(), case.text, "{context}");
        assert_eq!(generated.difficulty, case.rating, "{context}");
        let stats = generated.stats;
        assert_eq!((stats.givens, stats.signs), case.clues, "{context}");
        assert_eq!(stats.attempts, case.attempts, "{context}");

        // The text is the puzzle, the board that comes with it is its
        // solution, and the rating is the one that the solver gives the
        // text.
        let puzzle: Puzzle = case.text.parse().expect("the text is a puzzle");
        assert_eq!(puzzle, generated.puzzle);
        assert!(generated.solution.satisfies(&puzzle));
        let rated = rater.solve_with_difficulty(&puzzle).expect("two hands");
        assert_eq!(rated.difficulty, Some(case.rating), "{context}");
    }
}

#[test]
fn every_style_and_every_difficulty_is_pinned_at_least_once() {
    for style in Style::ALL {
        assert!(CASES.iter().any(|case| case.style == style), "{style}");
    }
    for difficulty in Difficulty::ALL {
        let asked_for = CASES.iter().any(|case| case.target == Some(difficulty));
        assert!(asked_for, "{difficulty}");
    }
    // A puzzle of any difficulty, and one that took several attempts.
    assert!(CASES.iter().any(|case| case.target.is_none()));
    assert!(CASES.iter().any(|case| case.attempts > 1));
}
