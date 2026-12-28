//! Hints as a player meets them: a game is played from the givens of a
//! generated puzzle to its solution by asking for a hint again and again
//! and doing what it says.
//!
//! Every step of a hint has to agree with the solution and to pass the
//! reader of `guchopa_solver::logic::verify` on the board that the player
//! has at that moment. Along the way the player makes mistakes, which the
//! next hint has to name, all of them and nothing else, and scribbles
//! notes, which must not change a hint.
//!
//! A hint goes one step further than the solver: on a board where the
//! solver finds nothing within its limits, the hint is the what-if with
//! the shortest chain of any length. The tests hold such a step to the
//! definition of the solver without the limit on the chain.

use guchopa_core::{Board, Cell, Edge, Grid, Hand, HandSet, Hands, Puzzle, Sign, Solution};
use guchopa_generator::{GeneratorParams, Style, capabilities, generate_seeded};
use guchopa_solver::logic::verify::{first_step, verify_reason, verify_step};
use guchopa_solver::logic::{
    Action, Difficulty, Hint, HintError, LogicConfig, LogicSolver, Reason, Step, Technique,
    deductions,
};

use crate::common::{Lcg, TWO, styled_puzzle};

/// What a number of games have shown.
#[derive(Debug, Default)]
struct Seen {
    /// The games, and how many of them the hints alone brought to the end.
    games: usize,
    unaided: usize,
    /// The hints with a step, by the technique in the order of the ladder.
    steps: [usize; 15],
    /// Those of them that the solver does not take: a what-if with a
    /// chain beyond its limit.
    beyond: usize,
    /// The games with such a step.
    extended: usize,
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

/// Checks the step of a hint of `solver` on the board `placed`, which
/// holds no mistake. Returns whether the step is beyond the solver: a
/// what-if with a chain that is longer than its limit.
///
/// A step within the limits is the step of the solver and passes the
/// reader as one. A step beyond them is shown only where the solver has
/// none, and it is the step that the definition puts first once the limit
/// on the chain is out of the way.
fn check_step(solver: &LogicSolver, puzzle: &Puzzle, placed: &Grid, step: &Step) -> bool {
    let config = solver.config();
    let context = || format!("{step:#?}\non {placed:?}\nof\n{puzzle}");
    let own = solver.next_step(puzzle, placed).expect("two hands");
    let limit = usize::from(config.short_chain.max(config.long_chain));
    let beyond = matches!(
        &step.reason,
        Reason::WhatIf { chain, .. } if deductions(chain).count() > limit
    );
    if !beyond {
        assert_eq!(own.as_ref(), Some(step), "{}", context());
        if let Err(error) = verify_step(puzzle, placed, step, &config) {
            panic!(
                "the reader refuses the step of a hint: {error}\n{}",
                context()
            );
        }
        return false;
    }
    assert_eq!(own, None, "{}", context());
    assert_eq!(config.max_tier, Difficulty::Master, "{}", context());
    assert_eq!(step.technique, Technique::WhatIfLong, "{}", context());
    if let Err(error) = verify_reason(puzzle, placed, &step.actions, &step.reason) {
        panic!(
            "the reader refuses the reason of a hint: {error}\n{}",
            context()
        );
    }
    // A chain has at most one deduction for every cell, so on a board of
    // these sizes none is longer than the largest limit that a configuration
    // can hold.
    assert!(puzzle.size() <= 14, "{}", context());
    let patient = LogicConfig {
        long_chain: u8::MAX,
        ..config
    };
    let defined = first_step(puzzle, placed, &patient);
    assert_eq!(defined.as_ref(), Some(step), "{}", context());
    true
}

/// Plays `puzzle` from the board `board`, which holds no mistake, to the
/// end by following the hints of `solver`. Where a hint finds no step, the
/// player looks the first empty cell up in the solution. Returns the steps
/// of the hints, each with the number of times that the player got more
/// than the solver gives up to and including it: the cells that were
/// looked up and the steps beyond the solver.
fn play(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    mut board: Board,
    rng: &mut Lcg,
    seen: &mut Seen,
) -> Vec<(usize, Step)> {
    let n = puzzle.size();
    let mut steps: Vec<(usize, Step)> = Vec::new();
    let mut helped = 0;
    let beyond_before = seen.beyond;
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
                if check_step(solver, puzzle, board.cells(), step) {
                    seen.beyond += 1;
                    helped += 1;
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
                steps.push((helped, step.clone()));
            }
            Hint::Stuck => {
                let mut empty = Cell::all(n).filter(|&cell| board.get(cell).is_none());
                let cell = empty.next().unwrap_or_else(|| panic!("{}", context()));
                board.set(cell, Some(solution.get(cell)));
                seen.stuck += 1;
                helped += 1;
            }
            Hint::Solved => {
                assert_eq!(board.cells(), &solution.to_grid(), "{}", context());
                seen.games += 1;
                seen.unaided += usize::from(helped == 0);
                seen.extended += usize::from(seen.beyond > beyond_before);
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
            for seed in 0..puzzles {
                let seed = 2_000_000 * number + seed;
                let (puzzle, solution) = &styled_puzzle(seed, size, style);
                let start = Board::new(puzzle.givens().clone());
                let steps = play(solver, puzzle, solution, start, &mut rng, &mut seen);

                // The hints of a game are the steps of the solver for as
                // long as the player needs no other help, and a game
                // without such help is a puzzle that the solver rates.
                let result = solver.solve_with_difficulty(puzzle).unwrap();
                let unaided: Vec<&Step> = steps
                    .iter()
                    .filter(|(helped, _)| *helped == 0)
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
    assert!(seen.steps[12..].iter().all(|&count| count > 0), "{seen:?}");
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
    // Some of these puzzles are beyond the techniques: on some boards a
    // hint finds a chain that is too long for the solver, and on others
    // nothing at all.
    assert!(seen.stuck > 0 && seen.unaided < seen.games, "{seen:?}");
    assert!(seen.beyond > 0, "{seen:?}");
}

/// Plays puzzles that `generate` makes, which all have a rating, from
/// boards on which the player has already filled one to three cells with
/// the hands of the solution: for every size of `sizes`, that many
/// puzzles of each style, without a difficulty and with the hardest that
/// the generator offers there, and each of them from `boards` boards.
///
/// Such entries are what the solver does not do in its own order, and a
/// what-if can get longer when more cells are known. So the hints of
/// these games are not the steps of the rating, and some go beyond the
/// limit of the solver; but none of them may leave the player alone.
fn games_after_entries(sizes: &[(u8, u64)], boards: usize) -> Seen {
    let solver = LogicSolver::default();
    let mut rng = Lcg::new(11);
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        let offered = capabilities()
            .iter()
            .filter(|entry| (entry.rules, entry.size) == (TWO, size));
        for entry in offered {
            let hardest = entry.difficulties.last().copied();
            for difficulty in [None, hardest] {
                for seed in 0..puzzles {
                    let params = GeneratorParams {
                        rules: TWO,
                        size,
                        style: entry.style,
                        difficulty,
                    };
                    let made = generate_seeded(seed, &params).expect("an offered request");
                    let open: Vec<Cell> = Cell::all(size)
                        .filter(|&cell| made.puzzle.givens().get(cell).is_none())
                        .collect();
                    for _ in 0..boards {
                        let mut board = Board::new(made.puzzle.givens().clone());
                        for _ in 0..1 + rng.below(3) {
                            let cell = open[rng.below(open.len())];
                            board.set(cell, Some(made.solution.get(cell)));
                        }
                        let steps = play(
                            &solver,
                            &made.puzzle,
                            &made.solution,
                            board,
                            &mut rng,
                            &mut seen,
                        );
                        // No step asks for more than the rating says,
                        // also where its chain is beyond the limit.
                        for (_, step) in &steps {
                            let tier = step.technique.difficulty();
                            assert!(tier <= made.difficulty, "{step:?}\n{}", made.puzzle);
                        }
                    }
                }
            }
        }
    }
    seen
}

#[test]
fn hints_never_leave_a_player_of_a_generated_puzzle_alone() {
    let seen = games_after_entries(&[(4, 3), (6, 6), (8, 1)], 3);
    assert_eq!(seen.games, 3 * 2 * 3 * (3 + 6 + 1));
    assert_eq!(seen.stuck, 0, "{seen:?}");
    assert_eq!(seen.unaided + seen.extended, seen.games, "{seen:?}");
    assert!(seen.steps[12..].iter().all(|&count| count > 0), "{seen:?}");
}

/// The same on the boards of the chain, the largest that the generator
/// offers.
#[test]
#[ignore = "plays 360 puzzles of 10x10 and 12x12 from 1,800 boards; run it in release mode"]
fn hints_never_leave_a_player_of_a_large_board_alone() {
    let seen = games_after_entries(&[(10, 40), (12, 20)], 5);
    println!("{seen:#?}");
    assert_eq!(seen.games, 3 * 2 * 5 * (40 + 20));
    assert_eq!(seen.stuck, 0, "{seen:?}");
    assert_eq!(seen.unaided + seen.extended, seen.games, "{seen:?}");
}

#[test]
#[ignore = "plays 2,310 puzzles from 23,100 boards; run it in release mode"]
fn hints_never_leave_a_player_alone_on_a_large_sample() {
    let seen = games_after_entries(&[(4, 100), (6, 250), (8, 35)], 10);
    println!("{seen:#?}");
    assert_eq!(seen.games, 3 * 2 * 10 * (100 + 250 + 35));
    assert_eq!(seen.stuck, 0, "{seen:?}");
    // Some of the boards are beyond the limit of the solver.
    assert!(seen.beyond > 0, "{seen:?}");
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
            for seed in 0..seeds {
                let seed = 3_000_000 * number + seed;
                let (puzzle, solution) = &styled_puzzle(seed, size, style);
                let start = |puzzle: &Puzzle| Board::new(puzzle.givens().clone());
                assert!(matches!(
                    solver.hint(puzzle, &start(puzzle)),
                    Ok(Hint::Step(_) | Hint::Stuck)
                ));

                // No clue of such a puzzle can be removed: without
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
