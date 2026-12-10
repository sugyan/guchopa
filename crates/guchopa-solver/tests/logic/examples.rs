//! The example puzzles of the documentation.

use guchopa_core::{Cell, Grid, Hand, Hands, Puzzle};
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Technique, Unsupported};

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
    assert_eq!(uses, [5, 5, 6, 7, 1, 0, 1, 1, 0, 0, 0, 0]);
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

#[test]
fn the_example_with_three_hands_is_refused() {
    let puzzle: Puzzle = THREE_HANDS.parse().unwrap();
    assert_eq!(puzzle.rules().hands, Hands::Three);
    let solver = LogicSolver::default();
    let refused = Unsupported {
        rules: puzzle.rules(),
    };

    assert_eq!(solver.solve_with_difficulty(&puzzle), Err(refused));
    assert_eq!(solver.solvable(&puzzle), Err(refused));
    assert_eq!(solver.next_step(&puzzle, puzzle.givens()), Err(refused));
}
