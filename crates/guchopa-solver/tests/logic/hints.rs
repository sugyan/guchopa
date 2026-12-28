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

use guchopa_core::{Board, Cell, Edge, Grid, Hand, HandSet, Hands, Line, Puzzle, Sign, Solution};
use guchopa_generator::{GeneratorParams, Style, capabilities, generate_seeded};
use guchopa_solver::logic::verify::{first_step, verify_reason, verify_step};
use guchopa_solver::logic::{
    Action, Difficulty, Hint, HintError, LogicConfig, LogicSolver, Reason, Step, Technique,
    deductions,
};
use guchopa_solver::{ExactSolver, Uniqueness};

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
    /// The hints that ask for more than the rating of the puzzle, which only
    /// an entry of the player can bring up.
    above: usize,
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

/// The requests of the two-hand game at a size whose puzzles
/// [`games_after_entries`] plays: for each style one without a difficulty,
/// one with the hardest that the generator offers there, and one for an
/// expert puzzle where it offers these as well.
fn hard_requests(size: u8) -> Vec<GeneratorParams> {
    let offered = capabilities()
        .iter()
        .filter(|entry| (entry.rules, entry.size) == (TWO, size));
    let requests = offered.flat_map(|entry| {
        let hardest = entry.difficulties.last().copied();
        let expert = Some(Difficulty::Expert)
            .filter(|expert| hardest != Some(*expert) && entry.difficulties.contains(expert));
        let asked = [None, hardest].into_iter().chain(expert.map(Some));
        asked.map(|difficulty| GeneratorParams {
            rules: TWO,
            size,
            style: entry.style,
            difficulty,
        })
    });
    requests.collect()
}

/// Plays puzzles that `generate` makes, which all have a rating, from
/// boards on which the player has already filled some cells: for every size
/// of `sizes`, that many puzzles of each of the [`hard_requests`], and each
/// of them from `boards` boards.
fn games_after_entries(sizes: &[(u8, u64)], boards: usize) -> Seen {
    let mut rng = Lcg::new(11);
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        for params in hard_requests(size) {
            for seed in 0..puzzles {
                let made = generate_seeded(seed, &params).expect("an offered request");
                let (puzzle, solution) = (&made.puzzle, &made.solution);
                for _ in 0..boards {
                    let rating = made.difficulty;
                    play_after_entries(puzzle, solution, rating, &mut rng, &mut seen);
                }
            }
        }
    }
    seen
}

/// Plays `puzzle`, which has the rating `rating`, from a board on which the
/// player has already filled one to three cells with the hands of the
/// solution.
///
/// Such entries are what the solver does not do in its own order, and a
/// what-if can get longer when more cells are known. So the hints of
/// these games are not the steps of the rating, and some go beyond the
/// limit of the solver; but none of them may leave the player alone.
fn play_after_entries(
    puzzle: &Puzzle,
    solution: &Solution,
    rating: Difficulty,
    rng: &mut Lcg,
    seen: &mut Seen,
) {
    let open: Vec<Cell> = Cell::all(puzzle.size())
        .filter(|&cell| puzzle.givens().get(cell).is_none())
        .collect();
    let mut board = Board::new(puzzle.givens().clone());
    for _ in 0..1 + rng.below(3) {
        let cell = open[rng.below(open.len())];
        board.set(cell, Some(solution.get(cell)));
    }
    let solver = LogicSolver::default();
    let steps = play(&solver, puzzle, solution, board.clone(), rng, seen);
    for (_, step) in &steps {
        if step.technique.difficulty() > rating {
            check_above(puzzle, board.cells(), rating, step);
            seen.above += 1;
        }
        for action in &step.actions {
            board.set(action.cell(), Some(action.hand()));
        }
    }
}

/// Checks a step of a hint that asks for more than the rating of the puzzle.
///
/// The way to such a hint is an entry that breaks up a group of a
/// `group-count`, as
/// [`an_entry_between_two_empty_cells_can_leave_only_a_what_if`] shows. All
/// ways of the line still agree on the cell that the count would fill, but no
/// technique counts them and they are too many to list, also with what a
/// rectangle says about two of the cells. So the puzzle is an expert one, the
/// hint is a what-if, and a solver of the tier expert that lists any number of
/// ways has a `line-enumeration` on this board.
fn check_above(puzzle: &Puzzle, placed: &Grid, rating: Difficulty, step: &Step) {
    let context = || format!("{step:#?}\non {placed:?}\nof\n{puzzle}");
    assert_eq!(rating, Difficulty::Expert, "{}", context());
    assert!(
        matches!(step.reason, Reason::WhatIf { .. }),
        "{}",
        context()
    );
    let patient = LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Expert,
        max_completions: u8::MAX,
        ..LogicConfig::default()
    });
    let listed = patient.next_step(puzzle, placed).expect("two hands");
    let technique = listed.map(|step| step.technique);
    assert_eq!(technique, Some(Technique::LineEnumeration), "{}", context());
}

/// The steps of the hints for a player of the puzzle that `text` draws who has
/// filled `entry` with the hand of the solution, up to the first one above
/// `most` or to the end, and the board after them. A step above `most` is the
/// last one and is not taken.
fn steps_after(text: &str, entry: Cell, most: Difficulty) -> (Puzzle, Board, Vec<Step>) {
    let puzzle: Puzzle = text.parse().expect("the text draws a puzzle");
    let Uniqueness::Unique(solution) = ExactSolver::new().uniqueness(&puzzle) else {
        panic!("the puzzle has one solution\n{puzzle}");
    };
    let solver = LogicSolver::default();
    let rated = solver.solve_with_difficulty(&puzzle).expect("two hands");
    assert_eq!(rated.difficulty, Some(Difficulty::Expert), "{puzzle}");
    let mut board = Board::new(puzzle.givens().clone());
    board.set(entry, Some(solution.get(entry)));
    let mut steps = Vec::new();
    loop {
        match solver.hint(&puzzle, &board).expect("one solution") {
            Hint::Step(step) => {
                let above = step.technique.difficulty() > most;
                steps.push(step.clone());
                if above {
                    return (puzzle, board, steps);
                }
                for action in &step.actions {
                    board.set(action.cell(), Some(action.hand()));
                }
            }
            Hint::Solved => return (puzzle, board, steps),
            hint => panic!("no step: {hint:?}\n{puzzle}"),
        }
    }
}

#[test]
fn an_entry_can_leave_a_rectangle_in_a_line_that_agrees_already() {
    // With a paper in the third cell of the first row the third column comes to
    // four ways that all have a rock in the fourth row. They are too many to
    // list, and the two of a rectangle are not.
    let text = "
        +-----------------+
        | . . . . . . . . |
        |       x         |
        | .x. . . . . . . |
        | =   x           |
        | . .=. . . . . . |
        |           x     |
        | . . . . .x. . . |
        |                 |
        | . . .=. . . . . |
        |         = =     |
        | . . . . . . .=. |
        |               = |
        | .=. . . . . . . |
        |             =   |
        | R . .=. . . . . |
        +-----------------+";
    let (_, _, steps) = steps_after(text, Cell::new(0, 2), Difficulty::Expert);
    let filled = Action::Place {
        cell: Cell::new(3, 2),
        hand: Hand::Rock,
    };
    let step = steps.iter().find(|step| step.actions.contains(&filled));
    let step = step.expect("the hints fill the board");
    let Reason::Rectangle { line, total, .. } = step.reason else {
        panic!("another step: {step:#?}");
    };
    assert_eq!((line, total), (Line::Col(2), 2));
    assert_eq!(step.actions, [filled]);
    // No step is a what-if, so the hints bring the player to the end.
    let above = |step: &Step| step.technique.difficulty() > Difficulty::Expert;
    assert!(!steps.iter().any(above), "{steps:#?}");
}

/// The one kind of entry that is known to bring up a hint above the rating of
/// a puzzle. A line of six cells always has a cheaper step, so the board has
/// lines of eight.
#[test]
fn an_entry_between_two_empty_cells_can_leave_only_a_what_if() {
    let text = "
        +-----------------+
        | . . R . . . . . |
        |         x       |
        | . .x. . . .x. . |
        |                 |
        | .x. . . . . . R |
        |       =         |
        | . . P . . . . . |
        |                 |
        | . . . . R R . . |
        |           x     |
        | . . P R . . .=. |
        |           x     |
        | .x. . . . . . . |
        | x               |
        | . .=. . P . . P |
        +-----------------+";
    let entry = Cell::new(2, 5);
    let (puzzle, mut board, steps) = steps_after(text, entry, Difficulty::Expert);
    let settled = [Action::Place {
        cell: Cell::new(2, 2),
        hand: Hand::Paper,
    }];
    let last = steps.last().expect("a hint");
    assert_eq!(last.technique, Technique::WhatIfShort);
    assert_eq!(last.actions, settled);
    // The third row is `.x. . R . P . R`. It needs two more rocks. The first
    // two cells take one of them, and the two empty cells around the paper take
    // the other, or three papers would stand in a row there. But a
    // `group-count` knows no group of this kind, so no technique of one line
    // has a step.
    let solver = LogicSolver::default();
    let in_line = solver.instances(&puzzle, board.cells());
    assert_eq!(in_line, Ok(Vec::new()), "{:?}", board.cells());
    // Without the entry the three cells are a group that takes a rock.
    board.set(entry, None);
    let in_line = solver.instances(&puzzle, board.cells()).unwrap();
    let step = in_line.iter().find(|step| step.actions == settled);
    let step = step.unwrap_or_else(|| panic!("{in_line:#?}"));
    let Reason::GroupCount { line, triples, .. } = &step.reason else {
        panic!("another step: {step:#?}");
    };
    assert_eq!(*line, Line::Row(2));
    assert_eq!(triples.concat(), [4, 5, 6].map(|col| Cell::new(2, col)));
}

/// The number of the games of [`games_after_entries`].
fn games_of(sizes: &[(u8, u64)], boards: usize) -> usize {
    let puzzles = |&(size, puzzles): &(u8, u64)| hard_requests(size).len() * puzzles as usize;
    boards * sizes.iter().map(puzzles).sum::<usize>()
}

#[test]
fn hints_never_leave_a_player_of_a_generated_puzzle_alone() {
    let sizes = [(4, 3), (6, 6), (8, 1)];
    let seen = games_after_entries(&sizes, 3);
    assert_eq!(seen.games, games_of(&sizes, 3));
    assert_eq!(seen.stuck, 0, "{seen:?}");
    assert_eq!(seen.unaided + seen.extended, seen.games, "{seen:?}");
    // No puzzle of the generator needs a long what-if. Only the entries of the
    // player can bring one up, and the large sample has some.
    let [.., rectangle, short, _] = seen.steps;
    assert!(rectangle > 0 && short > 0, "{seen:?}");
    // No step asks for more than the rating says.
    assert_eq!(seen.above, 0, "{seen:?}");
}

/// The same on the boards of the chain, the largest that the generator
/// offers.
#[test]
#[ignore = "plays 480 puzzles of 10x10 and 12x12 from 2,400 boards; run it in release mode"]
fn hints_never_leave_a_player_of_a_large_board_alone() {
    let sizes = [(10, 40), (12, 20)];
    let seen = games_after_entries(&sizes, 5);
    println!("{seen:#?}");
    assert_eq!(seen.games, games_of(&sizes, 5));
    assert_eq!(seen.stuck, 0, "{seen:?}");
    assert_eq!(seen.unaided + seen.extended, seen.games, "{seen:?}");
    // Some entry breaks up a group of a line and brings up a hint that asks for
    // more than the rating says, but such hints are rare.
    let hints: usize = seen.steps.iter().sum();
    assert!(10_000 * seen.above < hints, "{seen:?}");
}

#[test]
#[ignore = "plays 2,980 puzzles from 29,800 boards; run it in release mode"]
fn hints_never_leave_a_player_alone_on_a_large_sample() {
    let sizes = [(4, 100), (6, 250), (8, 35)];
    let seen = games_after_entries(&sizes, 10);
    println!("{seen:#?}");
    assert_eq!(seen.games, games_of(&sizes, 10));
    assert_eq!(seen.stuck, 0, "{seen:?}");
    assert_eq!(seen.unaided + seen.extended, seen.games, "{seen:?}");
    assert!(seen.steps[14] > 0, "{seen:?}");
    assert_eq!(seen.above, 0, "{seen:?}");
}

/// The same with puzzles that the generator does not make: the techniques
/// solve them, and they need a what-if with a chain that is nearly as long as
/// the solver follows, or just as long.
#[test]
#[ignore = "plays the hardest of 6,000 puzzles from 30 boards each; run it in release mode"]
fn hints_never_leave_a_player_of_a_harder_puzzle_alone() {
    let solver = LogicSolver::default();
    let long = usize::from(solver.config().long_chain) - 1;
    let is_long = |step: &Step| match &step.reason {
        Reason::WhatIf { chain, .. } => deductions(chain).count() >= long,
        _ => false,
    };
    let mut rng = Lcg::new(13);
    let mut seen = Seen::default();
    for (number, style) in (0..).zip(Style::ALL) {
        for seed in 0..2_000 {
            let (puzzle, solution) = &styled_puzzle(4_000_000 * number + seed, 6, style);
            let rated = solver.solve_with_difficulty(puzzle).expect("two hands");
            let Some(rating) = rated.difficulty else {
                continue;
            };
            if rated.steps.iter().any(is_long) {
                for _ in 0..30 {
                    play_after_entries(puzzle, solution, rating, &mut rng, &mut seen);
                }
            }
        }
    }
    println!("{seen:#?}");
    assert_eq!(seen.stuck, 0, "{seen:?}");
    // Some of the boards are beyond the limit of the solver.
    assert!(seen.beyond > 0, "{seen:?}");
    assert_eq!(seen.unaided + seen.extended, seen.games, "{seen:?}");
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
