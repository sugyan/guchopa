//! Puzzles with a known rating. A change of the ladder that moves the
//! rating of a puzzle, or the way of the solver through it, shows here
//! before it shows in the puzzles that the generator makes.

use guchopa_core::Puzzle;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Reason, Technique, deductions};
use guchopa_solver::{ExactSolver, Uniqueness};

/// A puzzle and what the solver makes of it.
struct Rated {
    /// The puzzle in the text format.
    text: &'static str,
    /// Its rating.
    difficulty: Difficulty,
    /// The number of steps of the solver.
    steps: usize,
    /// How often the steps use each technique, in the order of the ladder.
    uses: [usize; 15],
    /// The deductions in the chain of every what-if among the steps.
    chains: &'static [usize],
}

/// The five tiers, the easiest first.
const TIERS: [Difficulty; 5] = [
    Difficulty::Easy,
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
    Difficulty::Master,
];

/// Two puzzles or more of every tier, each with one solution. Between them
/// every technique makes a step.
const RATED: [Rated; 11] = [
    Rated {
        text: "
            +---------+
            | . . . P |
            |         |
            | P . . P |
            | =       |
            | . . .x. |
            |         |
            | . . . . |
            +---------+",
        difficulty: Difficulty::Easy,
        steps: 10,
        uses: [4, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . . . . . |
            |             |
            | . .=. R R . |
            |             |
            | . . . R . . |
            |             |
            | . . . . . . |
            |   = x     = |
            | . R . . . . |
            |             |
            | P . . P . . |
            +-------------+",
        difficulty: Difficulty::Easy,
        steps: 24,
        uses: [10, 5, 4, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +---------+
            | . . . P |
            | = =     |
            | . . . . |
            |         |
            | . P R . |
            |         |
            | . . .x. |
            +---------+",
        difficulty: Difficulty::Medium,
        steps: 11,
        uses: [2, 1, 0, 5, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . .=. . R |
            |             |
            | .=. . . . . |
            |       x     |
            | . . . . . P |
            |             |
            | . . . . . . |
            | =       =   |
            | . .x.x.x. . |
            |             |
            | . . . . . R |
            +-------------+",
        difficulty: Difficulty::Medium,
        steps: 27,
        uses: [11, 2, 5, 4, 1, 0, 1, 2, 1, 0, 0, 0, 0, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . . . .=. |
            |             |
            | . . .=. . . |
            | x         = |
            | . . . . . . |
            |             |
            | .=. . . . R |
            |   =         |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        difficulty: Difficulty::Hard,
        steps: 31,
        uses: [9, 2, 4, 8, 1, 0, 1, 4, 1, 0, 1, 0, 0, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +-----------------+
            | R . R . .x. R . |
            |   x             |
            | . . . R .=. . . |
            |                 |
            | . . . . . . .=. |
            |                 |
            | . . . . . R R . |
            |                 |
            | . . . .x. . . . |
            |   x             |
            | . . .x. . . . . |
            |                 |
            | . . . . . .x. . |
            |   =           = |
            | . . . P . R . . |
            +-----------------+",
        difficulty: Difficulty::Hard,
        steps: 44,
        uses: [17, 10, 4, 5, 1, 1, 1, 3, 0, 1, 0, 1, 0, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +---------+
            | . P . . |
            |         |
            | . . .=. |
            |       = |
            | . . . . |
            |         |
            | . .x.x. |
            +---------+",
        difficulty: Difficulty::Expert,
        steps: 12,
        uses: [3, 1, 3, 3, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +-------------+
            | . .x. . . . |
            | =         x |
            | . . R . . . |
            |             |
            | . . .=. . . |
            |             |
            | . P . .=. . |
            |         x   |
            | . . . R . . |
            |             |
            | . P . . . . |
            +-------------+",
        difficulty: Difficulty::Expert,
        steps: 26,
        uses: [6, 6, 5, 5, 0, 0, 0, 0, 0, 0, 1, 1, 2, 0, 0],
        chains: &[],
    },
    Rated {
        text: "
            +-------------+
            | P . . .x. . |
            | x           |
            | . . . .=. . |
            |   =         |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . .x. |
            | =         = |
            | . . . . . . |
            +-------------+",
        difficulty: Difficulty::Master,
        steps: 30,
        uses: [12, 1, 3, 5, 1, 1, 1, 2, 1, 0, 1, 1, 0, 1, 0],
        chains: &[3],
    },
    Rated {
        text: "
            +-------------+
            | . .=. . . . |
            |       x     |
            | . . . . . P |
            |   x         |
            | . . . .=. . |
            |   x x       |
            | . . . . . . |
            |             |
            | . . . . . . |
            |   x     x = |
            | . . .x. . . |
            +-------------+",
        difficulty: Difficulty::Master,
        steps: 32,
        uses: [7, 4, 5, 4, 2, 1, 1, 1, 0, 0, 1, 1, 0, 3, 2],
        chains: &[4, 4, 4, 5, 6],
    },
    Rated {
        text: "
            +-------------+
            | . .xP . .x. |
            |         =   |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . .xP . . . |
            |             |
            | . . . .=. . |
            |           x |
            | P .x. . . . |
            +-------------+",
        difficulty: Difficulty::Master,
        steps: 30,
        uses: [6, 4, 4, 6, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 3],
        chains: &[5, 5, 6, 4],
    },
];

/// The solver that uses the techniques up to the tier `max_tier`.
fn up_to(max_tier: Difficulty) -> LogicSolver {
    LogicSolver::new(LogicConfig {
        max_tier,
        ..LogicConfig::default()
    })
}

#[test]
fn the_rated_puzzles_keep_their_rating_and_their_steps() {
    for rated in &RATED {
        let puzzle: Puzzle = rated.text.parse().unwrap();
        let Uniqueness::Unique(solution) = ExactSolver::new().uniqueness(&puzzle) else {
            panic!("the puzzle has one solution\n{puzzle}");
        };
        let result = LogicSolver::default()
            .solve_with_difficulty(&puzzle)
            .unwrap();
        assert_eq!(result.solution, Some(solution), "{puzzle}");
        assert_eq!(result.difficulty, Some(rated.difficulty), "{puzzle}");
        assert_eq!(result.steps.len(), rated.steps, "{puzzle}");

        let uses = Technique::LADDER.map(|technique| {
            let steps = result.steps.iter();
            steps.filter(|step| step.technique == technique).count()
        });
        assert_eq!(uses, rated.uses, "{puzzle}");
        let chains = result.steps.iter().filter_map(|step| match &step.reason {
            Reason::WhatIf { chain, .. } => Some(deductions(chain).count()),
            _ => None,
        });
        assert_eq!(chains.collect::<Vec<_>>(), rated.chains, "{puzzle}");
    }
}

#[test]
fn a_rating_is_the_lowest_tier_whose_techniques_solve_the_puzzle() {
    for rated in &RATED {
        let puzzle: Puzzle = rated.text.parse().unwrap();
        for tier in TIERS {
            let solved = tier >= rated.difficulty;
            assert_eq!(
                up_to(tier).solvable(&puzzle),
                Ok(solved),
                "{tier:?}\n{puzzle}"
            );
        }
    }
}

#[test]
fn the_rated_puzzles_cover_the_tiers_and_the_techniques() {
    for tier in TIERS {
        let of_tier = RATED.iter().filter(|rated| rated.difficulty == tier);
        assert!(of_tier.count() >= 2, "{tier:?}");
    }
    for (rung, technique) in Technique::LADDER.into_iter().enumerate() {
        let used = RATED.iter().any(|rated| rated.uses[rung] > 0);
        assert!(used, "no puzzle has a step of {technique}");
    }
    // The pinned numbers agree with each other.
    for rated in &RATED {
        assert_eq!(rated.uses.iter().sum::<usize>(), rated.steps);
        let what_ifs = rated.uses[13] + rated.uses[14];
        assert_eq!(rated.chains.len(), what_ifs);
    }
}
