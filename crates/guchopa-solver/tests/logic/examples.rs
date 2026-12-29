//! The example puzzles of the documentation.

use guchopa_core::{Cell, Grid, Hand, Hands, Puzzle};
use guchopa_solver::logic::verify::first_step;
use guchopa_solver::logic::{
    Difficulty, LogicConfig, LogicSolver, Reason, SolveResult, Technique, deductions,
};
use guchopa_solver::{ExactSolver, Uniqueness};

/// The example of the two-hand game: 5 givens and 8 signs.
const TWO_HANDS: &str = "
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
const TWO_HANDS_SOLUTION: [&str; 6] = ["PRRPRP", "RPPRPR", "RPRPRP", "PRPRPR", "PPRRPR", "RRPPRP"];

/// The example of the three-hand game.
const THREE_HANDS: &str = "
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

/// The board with the given rows, one letter per cell.
fn board(rows: &[&str]) -> Grid {
    let n = u8::try_from(rows.len()).unwrap();
    let mut grid = Grid::new(n);
    for (cell, letter) in Cell::all(n).zip(rows.concat().chars()) {
        grid.set(cell, Hand::from_letter(letter));
    }
    grid
}

#[test]
fn the_example_with_two_hands_is_medium() {
    let puzzle: Puzzle = TWO_HANDS.parse().unwrap();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();

    let solution = result.solution.expect("the techniques solve the example");
    assert_eq!(solution.to_grid(), board(&TWO_HANDS_SOLUTION));
    assert_eq!(result.difficulty, Some(Difficulty::Medium));
    assert_eq!(result.steps.len(), 26);
    assert_eq!(solver.solvable(&puzzle), Ok(true));

    // How often the solution uses each technique, in the order of the
    // ladder.
    let uses = Technique::LADDER.map(|technique| {
        let steps = result.steps.iter();
        steps.filter(|step| step.technique == technique).count()
    });
    assert_eq!(uses, [5, 5, 6, 7, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn the_example_with_two_hands_is_too_hard_for_the_easy_techniques() {
    let puzzle: Puzzle = TWO_HANDS.parse().unwrap();
    let all = LogicSolver::default()
        .solve_with_difficulty(&puzzle)
        .unwrap();
    let easy = LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Easy,
        ..LogicConfig::default()
    });
    let result = easy.solve_with_difficulty(&puzzle).unwrap();

    assert_eq!((result.solution, result.difficulty), (None, None));
    assert_eq!(easy.solvable(&puzzle), Ok(false));
    // The easy solver takes the same steps for as long as it can.
    let shared = result.steps.len();
    assert_eq!(shared, 3);
    assert_eq!(result.steps, all.steps[..shared]);
    assert_eq!(all.steps[shared].technique.difficulty(), Difficulty::Medium);
}

/// A minimal puzzle that needs one rectangle.
const RECTANGLE: &str = "
    +-------------+
    | . . . . . . |
    |   =         |
    | . . . P . . |
    |             |
    | .=. . . . . |
    |     =       |
    | . . .x. . . |
    |             |
    | .=. . . .x. |
    |             |
    | . . . P .=. |
    +-------------+";

/// The rows of the solution of [`RECTANGLE`].
const RECTANGLE_SOLUTION: [&str; 6] = ["RPRRPP", "PPRPRR", "RRPPRP", "RRPRPP", "PPRRPR", "PRPPRR"];

/// A minimal puzzle that needs one what-if with a short chain: five moves
/// in four deductions.
const SHORT_WHAT_IF: &str = "
    +-------------+
    | . . . . . . |
    | =           |
    | . . . .xR . |
    |             |
    | . .x. .x. . |
    |             |
    | R . . P . . |
    |     x     = |
    | . . .x.x. . |
    |             |
    | . . . . . . |
    +-------------+";

/// The rows of the solution of [`SHORT_WHAT_IF`].
const SHORT_WHAT_IF_SOLUTION: [&str; 6] =
    ["RPPRPR", "RRPPRP", "PPRRPR", "RRPPRP", "PRRPRP", "PPRRPR"];

/// A minimal puzzle that needs one what-if with a chain of five
/// deductions.
const LONG_WHAT_IF: &str = "
    +-------------+
    | P . . . . . |
    |     =       |
    | . . . . . . |
    |   x       = |
    | . . . . . . |
    | x           |
    | . R . . . . |
    |         x   |
    | . .=. .x. . |
    |             |
    | . .x. . . . |
    +-------------+";

/// The rows of the solution of [`LONG_WHAT_IF`].
const LONG_WHAT_IF_SOLUTION: [&str; 6] =
    ["PRPRRP", "PRPRPR", "RPRPPR", "PRRPRP", "RPPRPR", "RPRPRP"];

/// A minimal puzzle on which nothing but a what-if helps from the start, and
/// the shortest one has a chain of thirteen deductions.
const VERY_LONG_WHAT_IF: &str = "
    +-------------+
    | . . . . R . |
    |             |
    | . . . . . . |
    |             |
    | . . P . . R |
    |             |
    | . . . .=. . |
    |             |
    | . . . . . . |
    | = x         |
    | . .=. . . . |
    +-------------+";

/// The rows of the solution of [`VERY_LONG_WHAT_IF`].
const VERY_LONG_WHAT_IF_SOLUTION: [&str; 6] =
    ["RRPPRP", "RPRRPP", "PRPPRR", "RPPRRP", "PPRRPR", "PRRPPR"];

/// A minimal puzzle on which the solver takes six steps and finds no other.
const UNRATED: &str = "
    +-------------+
    | . . .=. . . |
    |             |
    | . .x. . .x. |
    |       x     |
    | . .=. .=. . |
    |             |
    | . . . . . . |
    |       x     |
    | . . . . .=P |
    |             |
    | . . .=. . . |
    +-------------+";

/// The solver that uses the techniques up to the tier `max_tier`.
fn up_to(max_tier: Difficulty) -> LogicSolver {
    LogicSolver::new(LogicConfig {
        max_tier,
        ..LogicConfig::default()
    })
}

/// The solver that takes a what-if up to the length `short_chain` as a short
/// one and up to `long_chain` as a long one.
fn within(short_chain: u8, long_chain: u8) -> LogicSolver {
    LogicSolver::new(LogicConfig {
        short_chain,
        long_chain: Some(long_chain),
        ..LogicConfig::default()
    })
}

/// How often the steps of `result` use each technique, in the order of
/// the ladder.
fn uses(result: &SolveResult) -> [usize; 15] {
    Technique::LADDER.map(|technique| {
        let steps = result.steps.iter();
        steps.filter(|step| step.technique == technique).count()
    })
}

/// The moves and the deductions in the chain of the only what-if of
/// `result`.
fn chain_length(result: &SolveResult) -> (usize, usize) {
    let mut chains = result.steps.iter().filter_map(|step| match &step.reason {
        Reason::WhatIf { chain, .. } => Some((chain.len(), deductions(chain).count())),
        _ => None,
    });
    let length = chains.next().expect("the steps hold a what-if");
    assert_eq!(chains.next(), None);
    length
}

#[test]
fn a_puzzle_that_needs_a_rectangle_is_expert() {
    let puzzle: Puzzle = RECTANGLE.parse().unwrap();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();

    let solution = result.solution.as_ref().expect("the techniques solve it");
    assert_eq!(solution.to_grid(), board(&RECTANGLE_SOLUTION));
    assert_eq!(result.difficulty, Some(Difficulty::Expert));
    let expected = [8, 0, 5, 8, 2, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0];
    assert_eq!(uses(&result), expected);
    // No what-if is among the steps, so a solver that has none takes them
    // too. Below expert it stops where the rectangle is needed.
    let expert = up_to(Difficulty::Expert);
    assert_eq!(expert.solve_with_difficulty(&puzzle), Ok(result.clone()));
    let hard = up_to(Difficulty::Hard);
    let stuck = hard.solve_with_difficulty(&puzzle).unwrap();
    assert_eq!((stuck.solution, stuck.difficulty), (None, None));
    assert_eq!(hard.solvable(&puzzle), Ok(false));
    let shared = stuck.steps.len();
    assert_eq!(stuck.steps, result.steps[..shared]);
    assert_eq!(result.steps[shared].technique, Technique::Rectangle);

    // A solver that may not list a completion has no rectangle. It needs a
    // what-if there, and for that solver the puzzle is master.
    let blind = LogicSolver::new(LogicConfig {
        max_completions: 0,
        ..LogicConfig::default()
    });
    let hasty = blind.solve_with_difficulty(&puzzle).unwrap();
    assert_eq!(hasty.steps[shared].technique, Technique::WhatIfShort);
    assert_eq!(chain_length(&hasty), (5, 4));
    assert_eq!(hasty.difficulty, Some(Difficulty::Master));
    assert_eq!(hasty.solution, result.solution);
}

#[test]
fn a_puzzle_that_needs_a_short_what_if_is_master() {
    let puzzle: Puzzle = SHORT_WHAT_IF.parse().unwrap();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();

    let solution = result.solution.as_ref().expect("the techniques solve it");
    assert_eq!(solution.to_grid(), board(&SHORT_WHAT_IF_SOLUTION));
    assert_eq!(result.difficulty, Some(Difficulty::Master));
    let expected = [7, 1, 7, 10, 1, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0];
    assert_eq!(uses(&result), expected);
    // One deduction of the chain fills two cells that the contradiction
    // needs: the length is the number of deductions.
    assert_eq!(chain_length(&result), (5, 4));

    // Below master the solver stops where the what-if is needed.
    let expert = up_to(Difficulty::Expert);
    let stuck = expert.solve_with_difficulty(&puzzle).unwrap();
    assert_eq!((stuck.solution, stuck.difficulty), (None, None));
    assert_eq!(expert.solvable(&puzzle), Ok(false));
    let shared = stuck.steps.len();
    assert_eq!(stuck.steps, result.steps[..shared]);
    assert_eq!(result.steps[shared].technique, Technique::WhatIfShort);
    // Four deductions are as many as a short chain may have. With a lower
    // limit the what-if is a long one, and without those there is none.
    assert_eq!(within(4, 4).solvable(&puzzle), Ok(true));
    let hasty = within(3, 4).solve_with_difficulty(&puzzle).unwrap();
    assert_eq!(hasty.steps[shared].technique, Technique::WhatIfLong);
    assert_eq!(hasty.difficulty, Some(Difficulty::Master));
    assert_eq!(within(3, 3).solvable(&puzzle), Ok(false));
}

#[test]
fn a_puzzle_that_needs_a_long_what_if_is_master() {
    let puzzle: Puzzle = LONG_WHAT_IF.parse().unwrap();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();

    let solution = result.solution.as_ref().expect("the techniques solve it");
    assert_eq!(solution.to_grid(), board(&LONG_WHAT_IF_SOLUTION));
    assert_eq!(result.difficulty, Some(Difficulty::Master));
    let expected = [5, 3, 5, 7, 2, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1];
    assert_eq!(uses(&result), expected);
    assert_eq!(chain_length(&result), (6, 5));

    // A chain of five deductions is one too long for a short what-if. A
    // solver that takes no longer ones does not solve the puzzle.
    assert_eq!(up_to(Difficulty::Expert).solvable(&puzzle), Ok(false));
    assert_eq!(within(4, 4).solvable(&puzzle), Ok(false));
    let patient = within(5, 5).solve_with_difficulty(&puzzle).unwrap();
    let expected = [5, 3, 5, 7, 2, 1, 1, 1, 0, 0, 1, 1, 0, 1, 0];
    assert_eq!(uses(&patient), expected);
    assert_eq!(patient.difficulty, Some(Difficulty::Master));
    assert_eq!(patient.solution, result.solution);
}

#[test]
fn a_what_if_of_any_length_makes_a_puzzle_master() {
    let puzzle: Puzzle = VERY_LONG_WHAT_IF.parse().unwrap();
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();

    let solution = result.solution.as_ref().expect("the techniques solve it");
    assert_eq!(solution.to_grid(), board(&VERY_LONG_WHAT_IF_SOLUTION));
    assert_eq!(result.difficulty, Some(Difficulty::Master));
    let lengths = result.steps.iter().filter_map(|step| match &step.reason {
        Reason::WhatIf { chain, .. } => Some(deductions(chain).count()),
        _ => None,
    });
    assert_eq!(lengths.collect::<Vec<_>>(), [13, 12, 5, 6, 7, 11, 3]);
    assert_eq!(result.steps[0].technique, Technique::WhatIfLong);

    // A solver with a limit just below the longest chain has no first step.
    assert_eq!(within(4, 13).solve_with_difficulty(&puzzle), Ok(result));
    let hasty = within(4, 12).solve_with_difficulty(&puzzle).unwrap();
    assert_eq!((hasty.solution, hasty.difficulty), (None, None));
    assert_eq!(hasty.steps, []);
}

#[test]
fn a_puzzle_beyond_the_techniques_is_unrated() {
    let puzzle: Puzzle = UNRATED.parse().unwrap();
    let Uniqueness::Unique(solution) = ExactSolver::new().uniqueness(&puzzle) else {
        panic!("the puzzle has one solution");
    };
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();
    assert_eq!((&result.solution, result.difficulty), (&None, None));
    assert_eq!(solver.solvable(&puzzle), Ok(false));

    // The steps that there are agree with the one solution. On the board
    // after them no technique applies, and no hand in any empty cell leads
    // to a contradiction, however far it is followed.
    let expected = [1, 0, 2, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0];
    assert_eq!(uses(&result), expected);
    let mut placed = puzzle.givens().clone();
    for action in result.steps.iter().flat_map(|step| &step.actions) {
        assert_eq!(action.hand(), solution.get(action.cell()));
        placed.set(action.cell(), Some(action.hand()));
    }
    assert!(!placed.is_full());
    assert_eq!(solver.next_step(&puzzle, &placed), Ok(None));
    assert_eq!(first_step(&puzzle, &placed, &solver.config()), None);
}

#[test]
fn the_example_with_three_hands_is_solved_by_the_techniques() {
    let puzzle: Puzzle = THREE_HANDS.parse().unwrap();
    assert_eq!(puzzle.rules().hands, Hands::Three);
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(&puzzle).unwrap();

    let unique = ExactSolver::new().uniqueness(&puzzle);
    let Uniqueness::Unique(solution) = unique else {
        panic!("the puzzle has one solution");
    };
    assert_eq!(result.solution, Some(solution));
    assert_eq!(result.difficulty, Some(Difficulty::Hard));
    assert_eq!(solver.solvable(&puzzle), Ok(true));
    let uses = Technique::THREE_HAND_LADDER.map(|technique| {
        let steps = result.steps.iter();
        steps.filter(|step| step.technique == technique).count()
    });
    assert_eq!(uses, [7, 17, 1, 2, 0, 0, 1, 1, 0, 0, 0, 0, 0]);

    // The techniques of the lower tiers fill cells only and stop where a
    // whole line has to be looked at.
    let medium = up_to(Difficulty::Medium);
    let stuck = medium.solve_with_difficulty(&puzzle).unwrap();
    assert_eq!((stuck.solution, stuck.difficulty), (None, None));
    let shared = stuck.steps.len();
    assert_eq!(stuck.steps, result.steps[..shared]);
    let next = result.steps[shared].technique;
    assert_eq!(next.difficulty(), Difficulty::Hard);
}
