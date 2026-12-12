//! Hints as a player meets them: a game is played from the givens of a
//! generated puzzle to its solution by asking for a hint again and again
//! and doing what it says.
//!
//! Every step of a hint has to agree with the solution and to pass the
//! reader of `guchopa_solver::logic::verify` on the board that the player
//! has at that moment. Along the way the player makes mistakes, which the
//! next hint has to name, all of them and nothing else, and scribbles
//! notes, which must not change a hint.

use guchopa_core::{Board, Cell, Edge, Grid, Hand, HandSet, Hands, Puzzle, Sign, Solution};
use guchopa_generator::{GeneratorParams, Style, generate_seeded};
use guchopa_solver::logic::verify::verify_step;
use guchopa_solver::logic::{
    Action, Difficulty, Hint, HintError, LogicConfig, LogicSolver, Step, Technique,
};

use crate::common::{Lcg, TWO};

/// What a number of games have shown.
#[derive(Debug, Default)]
struct Seen {
    /// The games, and how many of them the hints alone brought to the end.
    games: usize,
    unaided: usize,
    /// The hints with a step, by the technique in the order of the ladder.
    steps: [usize; 12],
    /// The hints that found no step, after each of which the player looked
    /// one cell up in the solution.
    stuck: usize,
    /// The boards with wrong entries, and the wrong entries on them.
    spoiled: usize,
    mistakes: usize,
}

fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Rock => Hand::Paper,
        Hand::Paper | Hand::Scissors => Hand::Rock,
    }
}

/// Some notes for every cell of `board`, whatever the cell holds.
fn scribble(rng: &mut Lcg, board: &mut Board) {
    let notes = [
        HandSet::default(),
        HandSet::only(Hand::Rock),
        HandSet::only(Hand::Paper),
        HandSet::full(Hands::Two),
    ];
    for cell in Cell::all(board.size()) {
        board.set_note(cell, notes[rng.below(notes.len())]);
    }
}

/// Makes up to three entries of `board` wrong, among the cells that are
/// not given: an empty cell gets the hand that the solution does not have
/// there, and so does a cell that was right. Checks that the hint names
/// exactly these cells, in row-major order.
fn check_mistakes(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    board: &Board,
    rng: &mut Lcg,
    seen: &mut Seen,
) {
    let n = puzzle.size();
    let open: Vec<Cell> = Cell::all(n)
        .filter(|&cell| puzzle.givens().get(cell).is_none())
        .collect();
    if open.is_empty() {
        return;
    }
    let mut spoiled = board.clone();
    let mut wrong: Vec<Cell> = Vec::new();
    for _ in 0..1 + rng.below(3) {
        let cell = open[rng.below(open.len())];
        spoiled.set(cell, Some(other(solution.get(cell))));
        if !wrong.contains(&cell) {
            wrong.push(cell);
        }
    }
    // Row-major order is the order of the cells as a type.
    wrong.sort();
    seen.spoiled += 1;
    seen.mistakes += wrong.len();
    assert_eq!(
        solver.hint(puzzle, &spoiled),
        Ok(Hint::Mistakes { cells: wrong }),
        "{:?}\nof\n{puzzle}",
        spoiled.cells()
    );
}

/// Plays `puzzle` from its givens to the end by following the hints of
/// `solver`. Where a hint finds no step, the player looks the first empty
/// cell up in the solution. Returns the steps of the hints and the number
/// of cells that were looked up before each of them.
fn play(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    rng: &mut Lcg,
    seen: &mut Seen,
) -> Vec<(usize, Step)> {
    let config = solver.config();
    let n = puzzle.size();
    let mut board = Board::new(puzzle.givens().clone());
    let mut steps: Vec<(usize, Step)> = Vec::new();
    let mut looked_up = 0;
    // Every hint but the last one fills a cell.
    for _ in 0..=usize::from(n) * usize::from(n) {
        scribble(rng, &mut board);
        check_mistakes(solver, puzzle, solution, &board, rng, seen);
        let hint = solver
            .hint(puzzle, &board)
            .expect("a puzzle of the generator");
        let context = || format!("{hint:#?}\non {:?}\nof\n{puzzle}", board.cells());
        match &hint {
            Hint::Step(step) => {
                if let Err(error) = verify_step(puzzle, board.cells(), step, &config) {
                    panic!(
                        "the reader refuses the step of a hint: {error}\n{}",
                        context()
                    );
                }
                assert!(!step.actions.is_empty(), "{}", context());
                for action in &step.actions {
                    let Action::Place { cell, hand } = *action else {
                        panic!("the two-hand game has no notes\n{}", context());
                    };
                    assert_eq!(hand, solution.get(cell), "{}", context());
                    assert_eq!(board.get(cell), None, "{}", context());
                }
                for action in &step.actions {
                    board.set(action.cell(), Some(action.hand()));
                }
                let rung = Technique::LADDER.iter().position(|&t| t == step.technique);
                seen.steps[rung.expect("the ladder holds every technique")] += 1;
                steps.push((looked_up, step.clone()));
            }
            Hint::Stuck => {
                let mut empty = Cell::all(n).filter(|&cell| board.get(cell).is_none());
                let cell = empty.next().unwrap_or_else(|| panic!("{}", context()));
                board.set(cell, Some(solution.get(cell)));
                seen.stuck += 1;
                looked_up += 1;
            }
            Hint::Solved => {
                assert_eq!(board.cells(), &solution.to_grid(), "{}", context());
                seen.games += 1;
                seen.unaided += usize::from(looked_up == 0);
                return steps;
            }
            Hint::Mistakes { .. } => panic!("the player made no mistake\n{}", context()),
        }
    }
    panic!("the game does not end\n{puzzle}");
}

/// Plays the puzzles of the generator with the hints of `solver`: for
/// every size of `sizes`, that many puzzles of each style.
fn games(solver: &LogicSolver, sizes: &[(u8, u64)]) -> Seen {
    let mut rng = Lcg::new(7);
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        for (number, style) in (0..).zip(Style::ALL) {
            let params = GeneratorParams {
                rules: TWO,
                size,
                style,
            };
            for seed in 0..puzzles {
                let seed = 2_000_000 * number + seed;
                let generated = generate_seeded(seed, &params).expect("an offered size");
                let (puzzle, solution) = (&generated.puzzle, &generated.solution);
                let steps = play(solver, puzzle, solution, &mut rng, &mut seen);

                // The hints of a game are the steps of the solver for as
                // long as the player needs no other help, and a game
                // without such help is a puzzle that the solver rates.
                let result = solver.solve_with_difficulty(puzzle).unwrap();
                let unaided: Vec<&Step> = steps
                    .iter()
                    .filter(|(looked_up, _)| *looked_up == 0)
                    .map(|(_, step)| step)
                    .collect();
                assert_eq!(unaided, result.steps.iter().collect::<Vec<_>>(), "{puzzle}");
                let aided = steps.len() != unaided.len() || !solved_by(&result.steps, puzzle);
                assert_eq!(result.difficulty.is_none(), aided, "{puzzle}");
            }
        }
    }
    seen
}

/// Whether `steps` fill every cell of `puzzle` that is not given.
fn solved_by(steps: &[Step], puzzle: &Puzzle) -> bool {
    let n = usize::from(puzzle.size());
    let filled: usize = steps.iter().map(|step| step.actions.len()).sum();
    puzzle.givens().count() + filled == n * n
}

#[test]
fn hints_lead_from_the_givens_to_the_solution() {
    let solver = LogicSolver::default();
    let seen = games(&solver, &[(4, 10), (6, 20), (8, 3)]);
    assert_eq!(seen.games, 99);
    // Most puzzles need nothing but hints, and the games have seen steps
    // of every tier.
    assert!(2 * seen.unaided > seen.games, "{seen:?}");
    assert!(seen.steps.iter().sum::<usize>() > 1_000, "{seen:?}");
    assert!(seen.steps[..8].iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.steps[10] > 0 && seen.steps[11] > 0, "{seen:?}");
    // Every board of every game was also shown with wrong entries.
    assert!(seen.spoiled > seen.steps.iter().sum::<usize>(), "{seen:?}");
    assert!(seen.mistakes > seen.spoiled, "{seen:?}");
}

#[test]
fn a_solver_of_the_lowest_tier_gives_hints_as_far_as_it_gets() {
    // The hints of a limited solver stop where a harder technique is
    // needed. The player looks a cell up and asks again: the game still
    // ends, and every step of a hint is an easy one.
    let solver = LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Easy,
        ..LogicConfig::default()
    });
    let seen = games(&solver, &[(4, 6), (6, 12), (8, 2)]);
    assert_eq!(seen.games, 60);
    assert!(seen.stuck > seen.games, "{seen:?}");
    assert!(seen.unaided < seen.games, "{seen:?}");
    assert!(seen.steps[..4].iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.steps[4..].iter().all(|&count| count == 0), "{seen:?}");
}

#[test]
#[ignore = "plays 1,350 puzzles to the end; run it in release mode"]
fn hints_lead_to_the_solution_of_a_large_sample() {
    let solver = LogicSolver::default();
    let seen = games(&solver, &[(4, 100), (6, 300), (8, 50)]);
    println!("{seen:#?}");
    assert_eq!(seen.games, 1_350);
    assert!(seen.steps.iter().all(|&count| count > 0), "{seen:?}");
    // Some of these puzzles are beyond the techniques.
    assert!(seen.stuck > 0 && seen.unaided < seen.games, "{seen:?}");
}

/// The puzzle with the cells of `givens` and the signs of `puzzle`.
fn with_givens(puzzle: &Puzzle, givens: Grid) -> Puzzle {
    Puzzle::new(puzzle.rules(), givens, puzzle.signs().clone()).expect("hands of the game")
}

#[test]
fn a_puzzle_without_exactly_one_solution_has_no_hint() {
    let solver = LogicSolver::default();
    for (number, style) in (0..).zip(Style::ALL) {
        for (size, seeds) in [(4, 4), (6, 4), (8, 1)] {
            let params = GeneratorParams {
                rules: TWO,
                size,
                style,
            };
            for seed in 0..seeds {
                let seed = 3_000_000 * number + seed;
                let generated = generate_seeded(seed, &params).expect("an offered size");
                let (puzzle, solution) = (&generated.puzzle, &generated.solution);
                let start = |puzzle: &Puzzle| Board::new(puzzle.givens().clone());
                assert!(matches!(
                    solver.hint(puzzle, &start(puzzle)),
                    Ok(Hint::Step(_) | Hint::Stuck)
                ));

                // No clue of a generated puzzle can be removed: without
                // any one of them the puzzle has several solutions. That
                // stays an error on every board, also on the solution.
                let n = puzzle.size();
                for cell in Cell::all(n) {
                    let mut open = puzzle.clone();
                    if open.remove_given(cell).is_some() {
                        let hint = solver.hint(&open, &start(&open));
                        assert_eq!(hint, Err(HintError::NotUnique), "{open}");
                        let full = Board::new(solution.to_grid());
                        let hint = solver.hint(&open, &full);
                        assert_eq!(hint, Err(HintError::NotUnique), "{open}");
                    }
                }
                for edge in Edge::all(n) {
                    let mut open = puzzle.clone();
                    if open.remove_sign(edge).is_some() {
                        let hint = solver.hint(&open, &start(&open));
                        assert_eq!(hint, Err(HintError::NotUnique), "{open}");
                    }
                }

                // One more clue that contradicts the one solution leaves
                // none: a given in an empty cell, or a sign on a free edge.
                for (cell, hand) in solution.iter() {
                    if puzzle.givens().get(cell).is_none() {
                        let mut givens = puzzle.givens().clone();
                        givens.set(cell, Some(other(hand)));
                        let broken = with_givens(puzzle, givens);
                        let hint = solver.hint(&broken, &start(&broken));
                        assert_eq!(hint, Err(HintError::NoSolution), "{broken}");
                    }
                }
                for edge in Edge::all(n) {
                    if puzzle.signs().get(edge).is_none() {
                        let wrong = match solution.sign(edge) {
                            Sign::Same => Sign::Differ,
                            _ => Sign::Same,
                        };
                        let mut broken = puzzle.clone();
                        broken
                            .set_sign(edge, Some(wrong))
                            .expect("a sign of the game");
                        let hint = solver.hint(&broken, &start(&broken));
                        assert_eq!(hint, Err(HintError::NoSolution), "{broken}");
                    }
                }
            }
        }
    }
}
