//! Puzzles of the three-hand game with a known rating, like those of the
//! two-hand game in `ratings.rs`: a change that moves a rating or the way of
//! the solver through a puzzle shows here first.

use guchopa_core::{Puzzle, violations};
use guchopa_solver::logic::verify::first_step_with_marks;
use guchopa_solver::logic::{
    Action, Difficulty, LogicConfig, LogicSolver, Reason, Step, Technique, chain_length,
};
use guchopa_solver::{ExactSolver, Uniqueness};

use super::{Progress, TECHNIQUES};

/// A puzzle and what the solver makes of it.
struct Rated {
    /// The puzzle in the text format, without the line that names the hands.
    text: &'static str,
    /// Its rating, or `None` when the solver gives up.
    difficulty: Option<Difficulty>,
    /// The number of steps of the solver.
    steps: usize,
    /// How often the steps use each technique, in the order of the ladder.
    uses: [usize; TECHNIQUES],
    /// The length of every what-if among the steps.
    lengths: &'static [usize],
}

/// Two puzzles or more of every tier and one that the solver does not rate,
/// each with one solution. Between them every technique makes a step.
const RATED: [Rated; 16] = [
    Rated {
        text: "
            +-------------+
            | .<. . . .<. |
            |             |
            | .=. . . .=. |
            |             |
            | . .>R . . . |
            |       =     |
            | . . R R . . |
            |           ^ |
            | . .=S . . . |
            |             |
            | . P . . . S |
            +-------------+",
        difficulty: Some(Difficulty::Easy),
        steps: 29,
        uses: [8, 20, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | R . S>. . . |
            |             |
            | . . . . P P |
            |       v v   |
            | . .<. . . . |
            |   v   ^     |
            | . . . . . . |
            |     =       |
            | R . R .=. . |
            |           v |
            | . . . .>. . |
            +-------------+",
        difficulty: Some(Difficulty::Easy),
        steps: 29,
        uses: [10, 18, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | R . . . .=. |
            |     =       |
            | . . P>. . . |
            |             |
            | . . .>. . . |
            |           = |
            | P . .<. R . |
            |             |
            | . .=. .<. . |
            |             |
            | . . . . . . |
            +-------------+",
        difficulty: Some(Difficulty::Medium),
        steps: 29,
        uses: [8, 16, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . . S . P |
            |     v =     |
            | . . . . . . |
            | v           |
            | . . . . . . |
            |             |
            | R . .<.=. S |
            |             |
            | .=. . . R . |
            |             |
            | .=R . . . . |
            +-------------+",
        difficulty: Some(Difficulty::Medium),
        steps: 28,
        uses: [7, 17, 1, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . . .<.=. |
            |             |
            | . S . . . P |
            |     ^       |
            | R .>. . . . |
            |       ^     |
            | . R . . . . |
            |             |
            | R . . . . . |
            |             |
            | P S . .>R . |
            +-------------+",
        difficulty: Some(Difficulty::Hard),
        steps: 27,
        uses: [6, 14, 1, 2, 0, 0, 1, 2, 0, 1, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . . . . . |
            |   v     ^ ^ |
            | . . .>. . . |
            |             |
            | . .>. .<. . |
            |             |
            | . P . .=. . |
            |     v v     |
            | .>. . . . . |
            |   v   v     |
            | R=. . . . . |
            +-------------+",
        difficulty: Some(Difficulty::Hard),
        steps: 33,
        uses: [13, 13, 1, 2, 1, 1, 0, 2, 0, 0, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------------+
            | .>.>. . S . . . S |
            |     =             |
            | . .<.<. . . . . . |
            |   =     ^         |
            | . . . . . R S . . |
            |   v               |
            | .>. S . . .>. R S |
            | ^                 |
            | . P . . . R .=. . |
            |                   |
            | . . .>. . . . . S |
            |         ^         |
            | .=. S R . . . . . |
            |               v   |
            | . . . . . . S .=. |
            |     v             |
            | . . . . . R . .>. |
            +-------------------+",
        difficulty: Some(Difficulty::Hard),
        steps: 60,
        uses: [16, 30, 2, 3, 1, 0, 0, 3, 5, 0, 0, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | .=. . . . . |
            |             |
            | P . . R . . |
            |     ^       |
            | . . . . S . |
            |   v     =   |
            | P S . . . . |
            |     =       |
            | . . . . . . |
            |       v     |
            | R . . . . . |
            +-------------+",
        difficulty: Some(Difficulty::Expert),
        steps: 30,
        uses: [6, 19, 1, 2, 0, 0, 0, 1, 0, 0, 1, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | . . . .>.<. |
            | ^   v       |
            | . . . . . . |
            |   ^         |
            | .>. P<. . . |
            |   ^   =     |
            | . . . . . . |
            |             |
            | .>. . .=. . |
            | =           |
            | . . .<. . . |
            +-------------+",
        difficulty: Some(Difficulty::Expert),
        steps: 36,
        uses: [11, 17, 0, 2, 0, 0, 0, 3, 0, 1, 2, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------------+
            | . . . . . . .<. S |
            | =                 |
            | . . . . . . . . P |
            |   =     ^ v     ^ |
            | . . . . . S . . . |
            | =             v   |
            | . S . .=. . . . . |
            |   =       ^   =   |
            | R .=. .<. . . . . |
            |             =   ^ |
            | . . . . R . . . P |
            |         ^         |
            | . . . . . . .<.<R |
            |       v ^         |
            | . . .<S . . . . . |
            |     v             |
            | . .>. .>. .=P . . |
            +-------------------+",
        difficulty: Some(Difficulty::Expert),
        steps: 69,
        uses: [26, 29, 3, 6, 0, 0, 0, 1, 3, 0, 1, 0, 0],
        lengths: &[],
    },
    Rated {
        text: "
            +-------------+
            | P . . .=. . |
            |             |
            | . S . . . . |
            | = v =       |
            | . . . .<. . |
            |             |
            | .=. . . . . |
            |             |
            | . .>. . .=. |
            |     =       |
            | . .>. . P . |
            +-------------+",
        difficulty: Some(Difficulty::Master),
        steps: 39,
        uses: [10, 18, 0, 3, 1, 1, 0, 1, 0, 1, 0, 4, 0],
        lengths: &[2, 2, 1, 2],
    },
    // A puzzle without a sign. Nearly every one of this size is easy.
    Rated {
        text: "
            +-------------+
            | . . P . . R |
            |             |
            | S . . . . . |
            |             |
            | . P . P R . |
            |             |
            | P . . S . S |
            |             |
            | . P R . . . |
            |             |
            | P . . S . P |
            +-------------+",
        difficulty: Some(Difficulty::Master),
        steps: 23,
        uses: [0, 22, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0],
        lengths: &[2],
    },
    Rated {
        text: "
            +-------------+
            | . . . . . . |
            | v         ^ |
            | .=. .>. .>. |
            |         v = |
            | . . . R . . |
            |             |
            | . . .<. R . |
            |             |
            | . . . . . . |
            |     v     ^ |
            | R>. . . . . |
            +-------------+",
        difficulty: Some(Difficulty::Master),
        steps: 41,
        uses: [11, 16, 1, 1, 1, 1, 0, 3, 0, 1, 0, 2, 4],
        lengths: &[2, 4, 5, 11, 7, 9],
    },
    Rated {
        text: "
            +-------------+
            | . . S .>. . |
            |             |
            | . .=. . .=. |
            |             |
            | .=. . . . R |
            |             |
            | R . . . .>. |
            |             |
            | .>. . . . . |
            |       =   v |
            | P .=. .>. . |
            +-------------+",
        difficulty: Some(Difficulty::Master),
        steps: 42,
        uses: [8, 15, 1, 3, 2, 0, 0, 3, 1, 1, 0, 5, 3],
        lengths: &[8, 6, 6, 2, 2, 3, 3, 2],
    },
    Rated {
        text: "
            +-------------+
            | . . . . .>. |
            |             |
            | . . . . . . |
            | = ^         |
            | . . . R .<. |
            |       =   = |
            | .>.<. . . . |
            |             |
            | S . . . . . |
            |     ^       |
            | . . .>.>. . |
            +-------------+",
        difficulty: Some(Difficulty::Master),
        steps: 53,
        uses: [11, 17, 2, 3, 0, 0, 0, 2, 0, 1, 0, 4, 13],
        lengths: &[8, 8, 8, 9, 11, 12, 13, 8, 8, 8, 3, 3, 4, 6, 7, 3, 6],
    },
    Rated {
        text: "
            +-------------+
            | .>. . . .>. |
            | v v         |
            | . . . . . . |
            |           ^ |
            | . . .=. . . |
            |             |
            | . .<. .<. . |
            |           v |
            | . .<. . .>P |
            | v     v     |
            | .<. .<. .<. |
            +-------------+",
        difficulty: None,
        steps: 17,
        uses: [4, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 3, 7],
        lengths: &[2, 6, 5, 13, 12, 4, 4, 5, 7, 11],
    },
];

fn puzzle(rated: &Rated) -> Puzzle {
    let text = format!("hands=3{}", rated.text);
    text.parse().expect("the text is a puzzle")
}

/// The one of the puzzles that the solver does not rate.
pub fn beyond_the_ladder() -> Puzzle {
    let beyond = RATED.iter().find(|rated| rated.difficulty.is_none());
    puzzle(beyond.expect("one of the puzzles has no rating"))
}

#[test]
fn the_rated_puzzles_keep_their_rating_and_their_steps() {
    for rated in &RATED {
        let puzzle = puzzle(rated);
        let Uniqueness::Unique(solution) = ExactSolver::new().uniqueness(&puzzle) else {
            panic!("the puzzle has one solution\n{puzzle}");
        };
        let result = LogicSolver::default()
            .solve_with_difficulty(&puzzle)
            .unwrap();
        let is_rated = rated.difficulty.is_some();
        assert_eq!(result.solution, is_rated.then_some(solution), "{puzzle}");
        assert_eq!(result.difficulty, rated.difficulty, "{puzzle}");
        assert_eq!(result.steps.len(), rated.steps, "{puzzle}");

        let uses = Technique::THREE_HAND_LADDER.map(|technique| {
            let steps = result.steps.iter();
            steps.filter(|step| step.technique == technique).count()
        });
        assert_eq!(uses, rated.uses, "{puzzle}");
        let lengths = result.steps.iter().filter_map(|step| match &step.reason {
            Reason::WhatIf {
                chain,
                contradiction,
                ..
            } => Some(chain_length(chain, contradiction)),
            _ => None,
        });
        assert_eq!(lengths.collect::<Vec<_>>(), rated.lengths, "{puzzle}");
    }
}

#[test]
fn a_rating_is_the_lowest_tier_whose_techniques_solve_the_puzzle() {
    for rated in &RATED {
        let puzzle = puzzle(rated);
        for tier in Difficulty::ALL {
            let solver = LogicSolver::new(LogicConfig {
                max_tier: tier,
                ..LogicConfig::default()
            });
            let solved = rated.difficulty.is_some_and(|rating| tier >= rating);
            assert_eq!(solver.solvable(&puzzle), Ok(solved), "{tier}\n{puzzle}");
        }
    }
}

#[test]
fn the_rated_puzzles_cover_the_tiers_and_the_techniques() {
    for tier in Difficulty::ALL {
        let of_tier = RATED.iter().filter(|rated| rated.difficulty == Some(tier));
        assert!(of_tier.count() >= 2, "{tier}");
    }
    for (rung, technique) in Technique::THREE_HAND_LADDER.into_iter().enumerate() {
        let used = RATED.iter().any(|rated| rated.uses[rung] > 0);
        assert!(used, "no puzzle has a step of {technique}");
    }
    // The pinned numbers agree with each other.
    for rated in &RATED {
        assert_eq!(rated.uses.iter().sum::<usize>(), rated.steps);
        let [.., short, long] = rated.uses;
        assert_eq!(rated.lengths.len(), short + long);
        let limit = usize::from(LogicConfig::default().short_chain);
        let longer = rated.lengths.iter().filter(|&&length| length > limit);
        assert_eq!(longer.count(), long);
    }
}

#[test]
fn a_puzzle_beyond_the_ladder_ends_where_no_technique_helps() {
    let puzzle = beyond_the_ladder();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();
    // The steps up to there are listed all the same. They leave cells empty,
    // and no hand in any of these leads to a contradiction, however far it is
    // followed.
    let mut end = Progress::new(puzzle.givens());
    for step in &result.steps {
        end.apply(step);
    }
    let Progress { placed, marks } = &end;
    assert!(!placed.is_full());
    let next = solver.next_step_with_marks(&puzzle, placed, marks);
    assert_eq!(next, Ok(None));
    let defined = first_step_with_marks(&puzzle, placed, marks, &solver.config());
    assert_eq!(defined, None);
}

#[test]
fn a_limit_on_a_what_if_ends_the_way_at_the_first_one_that_is_longer() {
    // The seventh what-if of this puzzle has the length 13, and none has a
    // greater one.
    let long = RATED
        .iter()
        .find(|rated| rated.difficulty.is_some() && rated.lengths.contains(&13));
    let puzzle = puzzle(long.expect("one of the puzzles has such a what-if"));
    let all = LogicSolver::default()
        .solve_with_difficulty(&puzzle)
        .unwrap();
    let limited = |limit| {
        let solver = LogicSolver::new(LogicConfig {
            long_chain: Some(limit),
            ..LogicConfig::default()
        });
        solver.solve_with_difficulty(&puzzle).unwrap()
    };
    assert_eq!(limited(13), all);
    let hasty = limited(12);
    assert_eq!((hasty.solution, hasty.difficulty), (None, None));
    assert_eq!(hasty.steps, all.steps[..9]);
    assert_eq!(all.steps[9].technique, Technique::WhatIfLong);
}

#[test]
fn a_full_board_that_breaks_a_rule_is_no_solution() {
    // The two givens break the sign between them. Every assumption then ends
    // in that contradiction, so the steps fill the board all the same.
    let puzzle: Puzzle = "
        hands=3
        +-------------+
        | R=P . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+"
        .parse()
        .unwrap();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();
    let filled = |step: &Step| matches!(step.actions[..], [Action::Place { .. }]);
    assert_eq!(result.steps.iter().filter(|step| filled(step)).count(), 34);
    assert_eq!((result.solution, result.difficulty), (None, None));
    assert_eq!(solver.solvable(&puzzle), Ok(false));

    // Givens that break no rule can lead there as well, and with easy steps
    // alone: a sign fills each of the two empty cells, and the hand of the
    // second one breaks the sign below it.
    let puzzle: Puzzle = "
        hands=3
        +-------------+
        | S=S>P P>R=R |
        | ^ v = v v v |
        | R<P=P>R>S=. |
        | =   v v v v |
        | R>S<R>S>P=P |
        | ^ ^ v v v ^ |
        | P>R>S>P>R>S |
        | ^ ^ ^ ^ ^ ^ |
        | S>P>R>S>P>. |
        | v v   ^ ^ = |
        | P>R>S<R>S>P |
        +-------------+"
        .parse()
        .unwrap();
    assert_eq!(violations(&puzzle, puzzle.givens()), []);
    assert_eq!(
        ExactSolver::new().uniqueness(&puzzle),
        Uniqueness::NoSolution
    );
    let result = solver.solve_with_difficulty(&puzzle).unwrap();
    let easy = |step: &Step| step.technique.difficulty() == Difficulty::Easy;
    assert!(result.steps.len() == 2 && result.steps.iter().all(easy));
    assert_eq!((result.solution, result.difficulty), (None, None));
    assert_eq!(solver.solvable(&puzzle), Ok(false));
}
