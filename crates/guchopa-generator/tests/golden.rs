//! Pins the puzzles of a few seeds.
//!
//! A seed, its parameters and the version of the generator name a puzzle
//! for good, on every platform. These tests notice a change to the stream
//! of random numbers, to the order of the line table, to the sampler of
//! the full boards, to the removal, to the attempts at a difficulty,
//! to an answer of the exact solver to the question whether a puzzle has
//! one solution, or to an answer of the logic solver to the questions
//! whether it solves a puzzle within a tier, whether the puzzle is
//! comfortable and how it rates it. A change that is meant to give other
//! puzzles raises `GENERATOR_VERSION` and replaces the texts below.
//!
//! # Two hands
//!
//! There is a puzzle of every size that the generator offers of this game.
//! The boards up to 8x8 are drawn row by row, and those of 10x10 and 12x12
//! come from the chain of the sampler, so at these sizes the tests notice a
//! change to its start, to its moves, to the order of its draws and to the
//! number of its proposals. Each of the two has a puzzle in every style, one
//! of them without a difficulty.
//!
//! # Three hands
//!
//! There is a puzzle for everything that the generator offers of this game:
//! one without a difficulty and at least one of each difficulty, for every
//! size and style. The boards of 9x9 come from the squares of the sampler, so
//! these tests notice a change to the squares as well; those of 6x6 are drawn
//! row by row like the ones above. A line of the capability table that gets
//! another difficulty needs a puzzle here, and when that is its highest one,
//! the puzzle without a difficulty is another one from then on.
//!
//! # Both games
//!
//! The order in which the exact solver searches is not among these: the
//! generator only asks it for that answer, which does not depend on the
//! order. The tests of the solver pin its search order. The ladder of the
//! logic solver and its limits are among them: a puzzle is kept or dropped
//! by its rating. A what-if has no limit on the length of its chain. One master
//! puzzle of each game needs a chain of 49 deductions, so that these tests notice
//! a search that gives up on long chains.

use guchopa_core::{Hands, Puzzle, Rules};
use guchopa_generator::capabilities;
use guchopa_generator::{
    GENERATOR_VERSION, GeneratorParams, Style, exact_sizes, generate_seeded, supported_sizes,
};
use guchopa_solver::logic::Difficulty::{self, Easy, Expert, Hard, Master, Medium};
use guchopa_solver::logic::{LogicSolver, Reason, Step, chain_length};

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

const CASES: [Case; 18] = [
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
| . . . . R . .=. |
|                 |
| . P . . . . . . |
|           =   x |
| . . . . . . . . |
|                 |
| . . . . . . . P |
| x =   x         |
| . . . . . .=. . |
|                 |
| . . R . R . . . |
|                 |
| . . R . . . P . |
|                 |
| R . . . . R . P |
+-----------------+",
        rating: Expert,
        clues: (10, 7),
        attempts: 4,
    },
    Case {
        size: 8,
        style: Style::Classic,
        // A master puzzle that nobody asked for as one.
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
        rating: Master,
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
| . . R . .x. . . |
|     x           |
| . . . . .=. . . |
|   =         x = |
| . . . . .=. . . |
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
        rating: Master,
        clues: (1, 13),
        attempts: 1,
    },
    Case {
        size: 8,
        style: Style::Classic,
        target: Some(Master),
        seed: 2,
        text: "\
+-----------------+
| . . R . R . . . |
|                 |
| . . . . P P . P |
|                 |
| P . . . . . R . |
|                 |
| . . . . R . . . |
|                 |
| . P . R . . P . |
|                 |
| . . . . . P . . |
|                 |
| . R . R . R R . |
|                 |
| . . . R . . . . |
+-----------------+",
        rating: Master,
        clues: (17, 0),
        attempts: 3,
    },
    Case {
        size: 10,
        style: Style::Mixed,
        target: None,
        seed: 0,
        text: "\
+---------------------+
| . . . . . . . . . . |
|                 =   |
| P . R . . P . .=. R |
|               x     |
| . . . . . . . . . . |
|   x               x |
| . . . . . .=. . . . |
|       x             |
| . . . P . .x. . . . |
| =                   |
| . . . . . . . . . . |
|                     |
| . R . . R . P . . R |
| x                   |
| . R . . . P . R . R |
|                     |
| . . . . . . . . . . |
|                     |
| . . . . R . . . . . |
+---------------------+",
        rating: Master,
        clues: (14, 10),
        attempts: 1,
    },
    Case {
        size: 10,
        style: Style::SignHeavy,
        target: Some(Expert),
        seed: 3,
        text: "\
+---------------------+
| . .=. . . . . . . . |
|     =     x     =   |
| . . . . . . .=. .=. |
|         x   =       |
| . . . . . . . . . . |
|       x         x   |
| . . . . . . . . . . |
|                     |
| . . . . .x. .=. .x. |
|             x       |
| . . .x.xP . .x. .x. |
|       x   =         |
| . . .=. .=. . . . . |
|                     |
| . . . . . . . . . . |
|           x   x x   |
| .=. . . . . . .=. . |
|                     |
| .=. . . .x. . . . . |
+---------------------+",
        rating: Expert,
        clues: (1, 29),
        attempts: 1,
    },
    Case {
        size: 10,
        style: Style::SignHeavy,
        // The seventh step of the solver has a chain of 49 deductions.
        target: Some(Master),
        seed: 4,
        text: "\
+---------------------+
| . . .=. . . . . . . |
| x             x     |
| . . . . .x. . . .x. |
|       x             |
| . .=. . . . . . .=. |
|               =   = |
| . . . . . . . . . . |
|       =     x       |
| . . . . .=. . . . . |
|                     |
| . . .=. . . . . . . |
|                     |
| . . .=. . . . . . . |
|         x         x |
| . .xR . . . . . . . |
|                     |
| . . . . . . . . .=. |
|     =             = |
| . . .=. .x. . .x. . |
+---------------------+",
        rating: Master,
        clues: (1, 24),
        attempts: 1,
    },
    Case {
        size: 10,
        style: Style::Classic,
        target: Some(Master),
        seed: 2,
        text: "\
+---------------------+
| P R . . P . . . . . |
|                     |
| . . . R . . R R . . |
|                     |
| R R . . . . R R . . |
|                     |
| . R . . . . . . . . |
|                     |
| . . . . . . . . . . |
|                     |
| R . . . . R . R . . |
|                     |
| . . . P P . R . . R |
|                     |
| . P . . . . . . P . |
|                     |
| . . . . R . . . . . |
|                     |
| . . P . . . R . . . |
+---------------------+",
        rating: Master,
        clues: (23, 0),
        attempts: 4,
    },
    Case {
        size: 12,
        style: Style::Mixed,
        target: Some(Hard),
        seed: 3,
        text: "\
+-------------------------+
| .x.x. . . . R .x. R . . |
|     x                   |
| . . . R R . . . . . . . |
|   =         =           |
| . . . . . . . . . .=. . |
|                       x |
| . . . .=. . . . . . P . |
|                         |
| . . . . . . . . . . . . |
|         =               |
| R . . . P .=. . R . . R |
|                         |
| P . R . . .=. . . . P . |
|     =                   |
| . . . . . .=. . . .x. . |
|                         |
| . . . . . .x. . .=. . . |
|                         |
| . . . . .xR . . R . . . |
| =                 =     |
| . . . . . . . .=. . . . |
|     =                   |
| . .=. . . .x. . . . . P |
+-------------------------+",
        rating: Hard,
        clues: (15, 24),
        attempts: 2,
    },
    Case {
        size: 12,
        style: Style::SignHeavy,
        target: None,
        seed: 0,
        text: "\
+-------------------------+
| .x. . . . . . . . . .x. |
| =                       |
| . . . . .x. . .x. . . . |
|         =   =   x       |
| .=. . . . . . . . . . . |
|                 x       |
| . . . . . . . . . . .=. |
| x     x                 |
| . .x. . . . . . . . . R |
|         x   =       x   |
| . . .=. . . . .=. .=. . |
|                   =     |
| . . . . . . . . . . . . |
| x     =                 |
| .=. . . . .=. . . . . . |
|                         |
| . . . . . . . . .x. . . |
|     =               =   |
| .x. . . .x. . . . . . . |
|         x =             |
| . . . . . . . . . . . . |
|                         |
| . . . . . . . . . .=. . |
+-------------------------+",
        rating: Master,
        clues: (1, 33),
        attempts: 1,
    },
    Case {
        size: 12,
        style: Style::Classic,
        target: Some(Master),
        seed: 1,
        text: "\
+-------------------------+
| . . . . P P . . . . . . |
|                         |
| . R . . . . . . . . . R |
|                         |
| P . P . . . R . . . . R |
|                         |
| . . . . . P . P . . . . |
|                         |
| . . . . . . . . . R . . |
|                         |
| R . . . . . . . . . . . |
|                         |
| R . R . P . P . . R . . |
|                         |
| . . . . . . . . . . P . |
|                         |
| . R . . . R . . P . . R |
|                         |
| . . . . . . . . . R . . |
|                         |
| P . . . . . . P . . P . |
|                         |
| P . P . P . . P . R . . |
+-------------------------+",
        rating: Master,
        clues: (31, 0),
        attempts: 2,
    },
];

/// The length of the longest chain of a what-if among `steps`, or 0 when none
/// of them is a what-if.
fn longest_chain(steps: &[Step]) -> usize {
    let lengths = steps.iter().filter_map(|step| match &step.reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => Some(chain_length(chain, contradiction)),
        _ => None,
    });
    lengths.max().unwrap_or(0)
}

#[test]
fn the_puzzles_of_the_pinned_seeds_did_not_change() {
    assert_eq!(
        GENERATOR_VERSION, 5,
        "new puzzles for the seeds need new texts in this test"
    );
    let rules = Rules { hands: Hands::Two };
    let rater = LogicSolver::default();
    let mut longest = 0;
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
        longest = longest.max(longest_chain(&rated.steps));
    }
    assert!(longest > 40, "no puzzle has a long chain: {longest}");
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
    // Every size of the game. The boards of the chain have every style, and
    // puzzles with and without a difficulty.
    let rules = Rules { hands: Hands::Two };
    for &size in supported_sizes(rules) {
        let cases: Vec<&Case> = CASES.iter().filter(|case| case.size == size).collect();
        assert!(!cases.is_empty(), "size {size}");
        if !exact_sizes(rules).contains(&size) {
            for style in Style::ALL {
                assert!(cases.iter().any(|case| case.style == style), "{style}");
            }
            assert!(cases.iter().any(|case| case.target.is_none()), "{size}");
            assert!(cases.iter().any(|case| case.target.is_some()), "{size}");
        }
    }
    // A puzzle of any difficulty, and one that took several attempts.
    assert!(CASES.iter().any(|case| case.target.is_none()));
    assert!(CASES.iter().any(|case| case.attempts > 1));
}

/// The pinned puzzles of the three-hand game, in the order of the capability
/// table, for each of its lines first the one without a difficulty. One request
/// is here with two seeds.
const THREE_HANDS: [Case; 29] = [
    Case {
        size: 6,
        style: Style::Mixed,
        target: None,
        seed: 2,
        text: "\
hands=3
+-------------+
| . .=.>. . . |
|             |
| . . . .<. . |
|             |
| . .>. . .<S |
|             |
| . . . .>. . |
|   v         |
| .>. . R>. . |
|     =       |
| . S S . . . |
+-------------+",
        rating: Master,
        clues: (4, 10),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: Some(Easy),
        seed: 1,
        text: "\
hands=3
+-------------+
| . .<P .>.<. |
|   =         |
| . . . P . . |
|       v   = |
| . S .<. . . |
|             |
| . P .<S . . |
|   =         |
| . . . . P . |
|         ^ = |
| . . . . .<. |
+-------------+",
        rating: Easy,
        clues: (6, 12),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: Some(Medium),
        seed: 3,
        text: "\
hands=3
+-------------+
| . . . . . . |
|       =     |
| . . . . . . |
|         =   |
| . .<. .=. . |
| v v         |
| . . . P R . |
|             |
| S . P . . . |
|         v   |
| S . . . R P |
+-------------+",
        rating: Medium,
        clues: (7, 7),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: Some(Hard),
        seed: 3,
        text: "\
hands=3
+-------------+
| . . . . . P |
|           = |
| . R<. . . . |
|             |
| . . . . .>. |
|         =   |
| R . . S . . |
|     v =     |
| . . . . . . |
|     ^ ^     |
| . . . . . . |
+-------------+",
        rating: Hard,
        clues: (4, 8),
        attempts: 2,
    },
    Case {
        size: 6,
        style: Style::Mixed,
        target: Some(Master),
        seed: 4,
        text: "\
hands=3
+-------------+
| .<. .<. . . |
|           ^ |
| . .=R<. . . |
|             |
| . . P . . . |
| v           |
| . . P . .<. |
|             |
| .>. .<. R<. |
|   v         |
| . . . . . . |
+-------------+",
        rating: Master,
        clues: (4, 11),
        attempts: 4,
    },
    Case {
        size: 6,
        style: Style::SignHeavy,
        target: None,
        seed: 1,
        text: "\
hands=3
+-------------+
| .=. . . .<. |
|             |
| . . . . . . |
|             |
| . . .<.=. . |
|         = ^ |
| . . . . . . |
|   = ^       |
| . P<.<. . . |
| v       ^   |
| . . . . . . |
+-------------+",
        rating: Master,
        clues: (1, 12),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::SignHeavy,
        target: Some(Easy),
        seed: 5,
        text: "\
hands=3
+-------------+
| . .=. . .>S |
|           ^ |
| .=.<.<. . . |
| ^     ^     |
| . .>.=. . . |
| v   v   ^   |
| . . . .<. . |
| ^ ^         |
| . . .<. . . |
| ^ =         |
| R . . . . . |
+-------------+",
        rating: Easy,
        clues: (2, 19),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::SignHeavy,
        target: Some(Medium),
        seed: 6,
        text: "\
hands=3
+-------------+
| .>. .=.<S<. |
|   ^     =   |
| . .<. .=. . |
| v   v   ^   |
| . . . . . . |
|   =         |
| . .>. . . . |
|             |
| .>. .>. .>. |
|             |
| . . . . . . |
+-------------+",
        rating: Medium,
        clues: (1, 16),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::SignHeavy,
        target: Some(Hard),
        seed: 9,
        text: "\
hands=3
+-------------+
| . . . . . . |
|   v ^     ^ |
| . . .<. . . |
|       =     |
| . .<. . . . |
|   v     =   |
| .>.<.<R . . |
|             |
| . . . . . . |
|         v   |
| . .=.<.=. . |
+-------------+",
        rating: Hard,
        clues: (1, 15),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::SignHeavy,
        target: Some(Master),
        seed: 0,
        text: "\
hands=3
+-------------+
| . . .<.=. . |
| ^       ^   |
| . . . . . . |
|         ^   |
| . . .<. . . |
| ^     v     |
| . . . . . . |
|       ^   = |
| . .<. . P=. |
|             |
| . . . .=. . |
+-------------+",
        rating: Master,
        clues: (1, 13),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Classic,
        target: None,
        seed: 4,
        text: "\
hands=3
+-------------+
| . . R . . . |
|             |
| . P . R P . |
|             |
| . S . . S . |
|             |
| . . . P S . |
|             |
| R . S . . . |
|             |
| . . S R P . |
+-------------+",
        rating: Easy,
        clues: (13, 0),
        attempts: 1,
    },
    Case {
        size: 6,
        style: Style::Classic,
        target: Some(Easy),
        seed: 9,
        text: "\
hands=3
+-------------+
| P . S . S . |
|             |
| . . R . . . |
|             |
| . . . . P . |
|             |
| . P . R P R |
|             |
| S . P . . P |
|             |
| . P . . . R |
+-------------+",
        rating: Easy,
        clues: (14, 0),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Mixed,
        target: None,
        seed: 0,
        text: "\
hands=3
+-------------------+
| . P . . . .=. . . |
|         ^   =   v |
| . . .<. . .=. . . |
|     = ^           |
| . .<R . . S . . . |
| ^ v               |
| . . . P S . . . . |
|                   |
| S . P=. . .>. .>. |
|                   |
| . S .<. . . S P . |
|                   |
| . . . . R . .>. R |
|                   |
| . . . . . .>. . . |
| ^     v           |
| . . . . . S . P . |
+-------------------+",
        rating: Master,
        clues: (14, 19),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Mixed,
        target: Some(Easy),
        seed: 3,
        text: "\
hands=3
+-------------------+
| . . . . R R . P S |
|               =   |
| .=. . P . . . . . |
|             v     |
| .=. . .>. . .<. . |
|   ^       =       |
| .>S<.<. . . . . . |
|                   |
| . . . . .>P .<R . |
| ^     ^           |
| . . . .<.>R . . . |
|             =   v |
| . .<. . . . .<S . |
|     ^           ^ |
| . . . S S . . R S |
| ^   v         =   |
| . . S . . . . . P |
+-------------------+",
        rating: Easy,
        clues: (16, 26),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Mixed,
        target: Some(Medium),
        seed: 4,
        text: "\
hands=3
+-------------------+
| P>. . . .=.<. . . |
| ^             ^   |
| . . . P S . .>. . |
| v     =       ^   |
| . . . . . . . . R |
|           v       |
| . . . . R R . . . |
|   =   =   ^       |
| .<. . . . . . .>S |
|               v   |
| . . . .<. . . . . |
|         ^         |
| P . . . . . . . . |
|         ^   =     |
| . . . P . . . . . |
|     =             |
| . . .=. S . P . S |
+-------------------+",
        rating: Medium,
        clues: (12, 22),
        attempts: 2,
    },
    Case {
        size: 9,
        style: Style::Mixed,
        target: Some(Hard),
        seed: 10,
        text: "\
hands=3
+-------------------+
| .=.>. . .<P . . R |
|                 ^ |
| . R .<. . . S P . |
|       v           |
| . .<P=. .=. . . . |
|                 ^ |
| . . . . . . . P . |
|     v       ^     |
| . . . . .<S . . . |
|       v           |
| S P R . . . . . . |
|                   |
| .=. . . . P . .<. |
|               v   |
| . .=.>. . . .=.>. |
|     v   ^ v       |
| . R . . . . . . . |
+-------------------+",
        rating: Hard,
        clues: (13, 24),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Mixed,
        target: Some(Expert),
        seed: 2,
        text: "\
hands=3
+-------------------+
| . . . P . . . . . |
|                   |
| . . . . . .>. . . |
|             =     |
| . .=.<. .>. .<. . |
|             ^   ^ |
| . . .>. . .=. . . |
| v             v   |
| .>. P R R . .<. . |
|               ^   |
| .>P>. .<. . R<. . |
|                   |
| . . . . . . .<. . |
|                 ^ |
| . .>S . S . . . . |
|             v     |
| . . . .=. . S=.>. |
+-------------------+",
        rating: Expert,
        clues: (9, 26),
        attempts: 8,
    },
    Case {
        size: 9,
        style: Style::Mixed,
        target: Some(Master),
        seed: 6,
        text: "\
hands=3
+-------------------+
| .<. .>. S . .=R S |
|                   |
| . . .<P . R . . . |
|                 v |
| . . . . . . P . . |
|     ^             |
| . .=. . .<. .>. . |
|         ^         |
| . . . . . . . . . |
|     = v       ^   |
| . . .>. . .=. . . |
|         v     ^   |
| . .<. .=. . . . P |
|       =   =       |
| S .>. . .<. S . . |
|               ^ ^ |
| . . . . . . . . S |
+-------------------+",
        rating: Master,
        clues: (10, 25),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        target: None,
        seed: 4,
        text: "\
hands=3
+-------------------+
| .<. . . . . . . . |
|             ^     |
| . . . .<. . . . . |
| ^ =   ^         ^ |
| . .=. . . . .<.=. |
|     v =   =     ^ |
| . . . . . . . . . |
|     =   =   ^     |
| . . . . . . . . . |
|                   |
| .=. . . . . . . . |
|                   |
| .<.=. . . . . R=. |
|   =     =         |
| . .<.>. .<. . . . |
|       v         v |
| . . .<.>. . . . . |
+-------------------+",
        rating: Master,
        clues: (1, 30),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        target: Some(Easy),
        seed: 2,
        text: "\
hands=3
+-------------------+
| .<. .>. . . . . . |
|   v               |
| . .>.=. . .<. . . |
| =                 |
| . . . . . . . . . |
|       ^     ^     |
| . . . . . . .<. . |
| =         v v     |
| . .=.<.<.>.>. . . |
|     ^     ^ ^   v |
| . . .<.<. . .>.=. |
|           ^       |
| .=. . .>P>. . . . |
| v       v   v     |
| . . . . . . .>.<. |
|         =   v     |
| . . .<.>.=.>. . . |
+-------------------+",
        rating: Easy,
        clues: (1, 41),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        target: Some(Medium),
        seed: 3,
        text: "\
hands=3
+-------------------+
| . . . . .=.>. . . |
|             =     |
| . . . .>. . .>. . |
|           v     = |
| . .>. . . .>.<. . |
| v     ^       =   |
| . . . . . . . . . |
|   ^       v       |
| .>.<.<.=.>. . . . |
|   = ^ ^     v     |
| . . . . . . . . . |
| ^   =           v |
| .<. .<.=. . . . . |
| ^       v         |
| . . .>. .>. . . . |
| ^     =   =       |
| . . .=.>.=P>. . . |
+-------------------+",
        rating: Medium,
        clues: (1, 41),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        target: Some(Hard),
        seed: 7,
        text: "\
hands=3
+-------------------+
| . . . . .>. . . . |
| =                 |
| . . . . . . .>.<. |
| ^   ^   ^       v |
| .=. . .>.>. .>. . |
|       ^   =   v   |
| . . . . . . .>. . |
|         v     ^   |
| S .>. .>.=.>. .=. |
|         ^         |
| . . . . . . . . . |
|             v     |
| .<. . .>.>. . . . |
| ^       v         |
| . . . . . .<. .<. |
|   =         v v   |
| . . . .<.=. . .>. |
+-------------------+",
        rating: Hard,
        clues: (1, 38),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        target: Some(Expert),
        seed: 10,
        text: "\
hands=3
+-------------------+
| . .>. . . . .=. . |
|               v   |
| . . . . .=. . . . |
|             ^ ^ = |
| . . . .<. .<. . . |
|       =       v   |
| . .<.<P . . . . . |
|     v   v       v |
| . .=. . . . .>. . |
|   v ^ v =     =   |
| . . . . . . . . . |
|     v ^ ^         |
| . .<. .>.>. .>. . |
| v               = |
| . . .>. .>. .=.>. |
|       v     ^     |
| . . . .<. . .<. . |
+-------------------+",
        rating: Expert,
        clues: (1, 40),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        target: Some(Master),
        seed: 5,
        text: "\
hands=3
+-------------------+
| . . . . . . .=.>. |
|   =   ^     =     |
| . . . . . . .<.<. |
|     ^   ^   ^   v |
| . . . .<. .>. .>. |
|                   |
| . . .>. . .<. . . |
| ^     ^       ^ ^ |
| . . . . . . . . . |
| ^                 |
| . . . . .>. . . . |
| ^   ^   ^     =   |
| . . . .=. . . . . |
|         =         |
| .<.=. .<. .>.<. . |
|   v       ^ v   v |
| .<.<. . . . . . R |
+-------------------+",
        rating: Master,
        clues: (1, 39),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::SignHeavy,
        // The seventh step of the solver has a chain of 49 deductions.
        target: Some(Master),
        seed: 8,
        text: "\
hands=3
+-------------------+
| . .<. . . . . . . |
|       ^ =         |
| . .=. . . . .=.>. |
|               =   |
| . . . . . . . . . |
|                   |
| .<.<. .<. . .>.=. |
| ^       ^   =   = |
| . R . . .=. . . . |
|     v       ^     |
| .>. .<. . . . . . |
|         =         |
| . . .<. .=. .<. . |
| = v     ^         |
| .>. . . . . . . . |
| ^       ^ ^   ^   |
| . . . . . . .=. . |
+-------------------+",
        rating: Master,
        clues: (1, 34),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Classic,
        target: None,
        seed: 2,
        text: "\
hands=3
+-------------------+
| P . . R . R . R P |
|                   |
| . P R R . P . P . |
|                   |
| . . S S P . . . P |
|                   |
| . R . R . . . . R |
|                   |
| . R R P S . . . P |
|                   |
| . . . . . . . . . |
|                   |
| . . S . . R . P . |
|                   |
| S P . P . . . . . |
|                   |
| . . R . . R S . . |
+-------------------+",
        rating: Hard,
        clues: (31, 0),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Classic,
        target: Some(Easy),
        seed: 8,
        text: "\
hands=3
+-------------------+
| . . P P . S . . R |
|                   |
| . P . . S P R . S |
|                   |
| . S . R . . . R R |
|                   |
| P S . S . . . . . |
|                   |
| S . S . . P . R . |
|                   |
| . . . . R . R . . |
|                   |
| S S . . . . . S . |
|                   |
| . . . R . . R . . |
|                   |
| R . R . S . . S R |
+-------------------+",
        rating: Easy,
        clues: (32, 0),
        attempts: 1,
    },
    Case {
        size: 9,
        style: Style::Classic,
        target: Some(Hard),
        seed: 0,
        text: "\
hands=3
+-------------------+
| R . . . S . S . . |
|                   |
| R . . . P . R S R |
|                   |
| . . . . P P S S . |
|                   |
| . . . . . . S P . |
|                   |
| P . R S . S . R . |
|                   |
| . R . . . . . . . |
|                   |
| . . R P . . . R . |
|                   |
| R . R P . . . . P |
|                   |
| S S . . P . . S . |
+-------------------+",
        rating: Hard,
        clues: (31, 0),
        attempts: 2,
    },
    Case {
        size: 9,
        style: Style::Classic,
        target: Some(Master),
        seed: 10,
        text: "\
hands=3
+-------------------+
| . R . P . . S . R |
|                   |
| R . . R . P . . P |
|                   |
| . P . . . . S R . |
|                   |
| . . . S R . P . . |
|                   |
| . . S . . . . . P |
|                   |
| . . P S S . P . S |
|                   |
| S . . . . . . R . |
|                   |
| R R S . . P R S . |
|                   |
| S . . S R S . R . |
+-------------------+",
        rating: Master,
        clues: (34, 0),
        attempts: 2,
    },
];

#[test]
fn the_puzzles_of_three_hands_did_not_change() {
    assert_eq!(GENERATOR_VERSION, 5, "new puzzles need new texts here");
    let rules = Rules {
        hands: Hands::Three,
    };
    let rater = LogicSolver::default();
    let mut longest = 0;
    for case in &THREE_HANDS {
        let params = GeneratorParams {
            rules,
            size: case.size,
            style: case.style,
            difficulty: case.target,
        };
        let context = format!("{params:?}, seed {}", case.seed);
        let generated = generate_seeded(case.seed, &params).expect("the table offers this");
        assert_eq!(generated.puzzle.to_string(), case.text, "{context}");
        assert_eq!(generated.difficulty, case.rating, "{context}");
        let stats = generated.stats;
        assert_eq!((stats.givens, stats.signs), case.clues, "{context}");
        assert_eq!(stats.attempts, case.attempts, "{context}");

        // The text is the puzzle and has the rating.
        let puzzle: Puzzle = case.text.parse().expect("the text is a puzzle");
        assert_eq!(puzzle, generated.puzzle);
        assert!(generated.solution.satisfies(&puzzle));
        let rated = rater.solve_with_difficulty(&puzzle).expect("three hands");
        assert_eq!(rated.difficulty, Some(case.rating), "{context}");
        longest = longest.max(longest_chain(&rated.steps));
    }
    assert!(longest > 40, "no puzzle has a long chain: {longest}");
}

#[test]
fn everything_that_is_offered_of_three_hands_is_pinned() {
    let mut pinned: Vec<_> = THREE_HANDS
        .iter()
        .map(|case| (case.size, case.style, case.target))
        .collect();
    // The two puzzles of one request stand next to each other.
    pinned.dedup();
    let mut offered = Vec::new();
    for entry in capabilities() {
        if entry.rules.hands == Hands::Three {
            let targets = entry.difficulties.iter().copied().map(Some);
            for target in [None].into_iter().chain(targets) {
                offered.push((entry.size, entry.style, target));
            }
        }
    }
    assert_eq!(pinned, offered);
    // Some of them took more than one attempt.
    assert!(THREE_HANDS.iter().any(|case| case.attempts > 1));
}
