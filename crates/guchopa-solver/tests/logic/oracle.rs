//! The steps of the logic solver against the exact solver: a step may only
//! fill a cell with the hand that every solution has there.

use guchopa_core::{Cell, Grid, Hand, Puzzle, Solution};
use guchopa_solver::ExactSolver;
use guchopa_solver::logic::{Action, Difficulty, LogicConfig, LogicSolver, Step, Technique};

use crate::common::{Lcg, cut, full_board, minimal_puzzle};

/// The solver that stops after the techniques of the lowest tier.
fn easy_solver() -> LogicSolver {
    LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Easy,
        ..LogicConfig::default()
    })
}

/// The cell and the hand of every action of `step`.
fn placements(step: &Step) -> impl Iterator<Item = (Cell, Hand)> + '_ {
    step.actions.iter().map(move |action| match *action {
        Action::Place { cell, hand } => (cell, hand),
        Action::Eliminate { .. } => panic!("the two-hand game has no notes: {step:?}"),
    })
}

/// Puts the hands of `step` into `placed`. Every action has to fill an
/// empty cell.
fn apply(placed: &mut Grid, step: &Step) {
    assert!(!step.actions.is_empty(), "{step:?}");
    for (cell, hand) in placements(step) {
        assert_eq!(placed.get(cell), None, "{step:?}");
        placed.set(cell, Some(hand));
    }
}

/// Checks that every action of `step` is forced on the board of `puzzle`
/// with the cells of `placed`: with the other hand in its cell, the board
/// has no solution.
fn assert_forced(puzzle: &Puzzle, placed: &Grid, step: &Step) {
    let exact = ExactSolver::new();
    for (cell, hand) in placements(step) {
        let other = if hand == Hand::Rock {
            Hand::Paper
        } else {
            Hand::Rock
        };
        let mut cells = placed.clone();
        cells.set(cell, Some(other));
        let refuted = Puzzle::new(puzzle.rules(), cells, puzzle.signs().clone()).unwrap();
        assert_eq!(exact.count(&refuted, 1), 0, "{step:?}\n{puzzle}");
    }
}

/// Follows the solver from the board of `puzzle` with the cells of
/// `placed` for as long as it finds a step, checks every step and returns
/// the last board.
fn walk(solver: &LogicSolver, puzzle: &Puzzle, placed: &Grid) -> Grid {
    let mut placed = placed.clone();
    while let Some(step) = solver.next_step(puzzle, &placed).unwrap() {
        assert_forced(puzzle, &placed, &step);
        apply(&mut placed, &step);
    }
    placed
}

#[test]
fn every_step_on_a_random_board_is_forced() {
    let solver = LogicSolver::default();
    let mut rng = Lcg::new(11);
    let mut steps_seen = 0;
    for (n, boards) in [(4, 60), (6, 60), (8, 30), (10, 12), (16, 3)] {
        for _ in 0..boards {
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (rng.below(50), rng.below(60));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            let last = walk(&solver, &puzzle, puzzle.givens());
            // The board has the solution that it was cut from, and maybe
            // others; the steps stay within all of them.
            for (cell, hand) in last.filled() {
                assert_eq!(hand, solution.get(cell), "{puzzle}");
            }
            steps_seen += last.count() - puzzle.givens().count();
        }
    }
    assert!(steps_seen > 1_000, "{steps_seen}");
}

#[test]
fn every_step_from_a_part_of_the_solution_is_forced() {
    let solver = LogicSolver::default();
    let mut rng = Lcg::new(12);
    for (n, boards) in [(4, 40), (6, 40), (8, 20)] {
        for _ in 0..boards {
            let solution = full_board(&mut rng, n);
            let signs = rng.below(40);
            let puzzle = cut(&mut rng, &solution, 0, signs);
            // What a player may have entered: any part of the solution.
            let entered = rng.below(70);
            let mut placed = Grid::new(n);
            for (cell, hand) in solution.iter() {
                if rng.chance(entered) {
                    placed.set(cell, Some(hand));
                }
            }
            let last = walk(&solver, &puzzle, &placed);
            for (cell, hand) in last.filled() {
                assert_eq!(hand, solution.get(cell), "{puzzle}");
            }
        }
    }
}

/// What the solver makes of a puzzle with exactly one solution: checks
/// the result against the solution and returns whether the puzzle was
/// solved. Every step is counted in `uses` under its technique, in the
/// order of the ladder.
fn check_unique(puzzle: &Puzzle, solution: &Solution, uses: &mut [usize; 14]) -> bool {
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(puzzle).unwrap();
    for step in &result.steps {
        let rung = Technique::LADDER.iter().position(|&t| t == step.technique);
        uses[rung.expect("the ladder holds every technique")] += 1;
    }

    // Every step agrees with the solution and is the next step of its
    // board.
    let mut placed = puzzle.givens().clone();
    for step in &result.steps {
        assert_eq!(
            solver.next_step(puzzle, &placed).unwrap().as_ref(),
            Some(step)
        );
        for (cell, hand) in placements(step) {
            assert_eq!(hand, solution.get(cell), "{step:?}\n{puzzle}");
        }
        apply(&mut placed, step);
    }
    assert_eq!(solver.next_step(puzzle, &placed), Ok(None));

    // The solver either arrives at the solution or stops short of it.
    let solved = placed.is_full();
    assert_eq!(result.solution.as_ref(), solved.then_some(solution));
    let tiers = result.steps.iter().map(|step| step.technique.difficulty());
    assert_eq!(
        result.difficulty,
        solved.then(|| tiers.max().unwrap_or(Difficulty::Easy))
    );
    assert_eq!(solver.solvable(puzzle), Ok(solved));

    // With the easy techniques alone the solver takes the same steps up
    // to the first one that needs more.
    let easy = easy_solver().solve_with_difficulty(puzzle).unwrap();
    let shared = result
        .steps
        .iter()
        .take_while(|step| step.technique.difficulty() == Difficulty::Easy)
        .count();
    assert_eq!(easy.steps, result.steps[..shared]);
    let easily_solved = solved && shared == result.steps.len();
    assert_eq!(easy.solution.is_some(), easily_solved);
    assert_eq!(easy.difficulty, easily_solved.then_some(Difficulty::Easy));
    assert_eq!(easy_solver().solvable(puzzle), Ok(easily_solved));
    solved
}

#[test]
fn the_steps_of_a_puzzle_with_one_solution_agree_with_it() {
    let mut rng = Lcg::new(13);
    let mut uses = [0; 14];
    let (mut puzzles_seen, mut solved) = (0, 0);
    for (n, puzzles) in [(4, 60), (6, 80), (8, 12)] {
        for _ in 0..puzzles {
            let solution = full_board(&mut rng, n);
            let puzzle = minimal_puzzle(&mut rng, &solution);
            solved += usize::from(check_unique(&puzzle, &solution, &mut uses));
        }
        puzzles_seen += puzzles;
    }
    // The solver solves most of the puzzles, and on the way it uses every
    // technique of the ladder but `last-pair` and `group-count`, which
    // make no step so far.
    assert!(2 * solved > puzzles_seen, "{solved} of {puzzles_seen}");
    let made = uses[..8].iter().chain(&uses[10..]);
    assert!(made.clone().all(|&count| count > 0), "{uses:?}");
}

#[test]
fn the_steps_of_a_puzzle_with_spare_clues_agree_with_its_solution() {
    let mut rng = Lcg::new(14);
    let exact = ExactSolver::new();
    let mut unique = 0;
    for (n, puzzles) in [(4, 80), (6, 80), (8, 20)] {
        for _ in 0..puzzles {
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (20 + rng.below(30), 20 + rng.below(40));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            if exact.count(&puzzle, 2) == 1 {
                check_unique(&puzzle, &solution, &mut [0; 14]);
                unique += 1;
            }
        }
    }
    assert!(unique > 60, "{unique}");
}
