//! Hints of the three-hand game, whose notes say which hands the player has
//! ruled out already.
//!
//! `hints.txt` has boards with notes and the hint for each, or the error: how
//! the notes of a player act and what is no board of a puzzle. The games play
//! puzzles from the givens to the end: with hints alone, where every hint has
//! to be the step that the rating takes there, also on the puzzles that the
//! generator makes for everything that it offers, and with entries of the
//! player and notes of every kind between the hints, where nothing is
//! promised but that a hint is right, that its certificates can be checked
//! with the notes, and that the game comes to an end. On master puzzles of
//! the generator such games come to boards on which the solver has no step.
//! None is known in which a player who writes down every elimination of the
//! hints is left without one there.

use guchopa_core::{Board, Cell, Hand, HandSet, Hands, Line, Puzzle, Solution};
use guchopa_generator::{GeneratorParams, Style, capabilities, generate_seeded};
use guchopa_solver::logic::verify::verify_step_with_marks;
use guchopa_solver::logic::{
    Action, Difficulty, Hint, HintError, InvalidBoard, LogicConfig, LogicSolver, Marks, Reason,
    Step, Technique, chain_length,
};
use guchopa_solver::{ExactSolver, Solver};
use serde_json::{Value, json};

use super::{THREE, full_board, minimal_puzzle, puzzle_within, ratings};
use crate::common::Lcg;

/// Requests with their answers: each has a name, a drawing, the board as the
/// letters of its rows, the notes as cells with the hands that they hold,
/// and the hint as the JSON of the engine contract on one line, or an error.
const HINTS: &str = include_str!("hints.txt");

struct Request {
    name: &'static str,
    puzzle: Puzzle,
    board: &'static str,
    notes: &'static str,
    answer: &'static str,
}

fn requests() -> impl Iterator<Item = Request> {
    HINTS.split("# ").skip(1).map(|part| {
        let (name, rest) = part.split_once('\n').expect("a name and a puzzle");
        let (drawing, rest) = rest.split_once("board: ").expect("a puzzle and a board");
        let (board, rest) = rest.split_once("\nnotes:").expect("a board and its notes");
        let (notes, answer) = rest.split_once('\n').expect("the notes and an answer");
        Request {
            name,
            puzzle: drawing.parse().expect("the drawing is a puzzle"),
            board,
            notes: notes.trim(),
            answer: answer.trim_end(),
        }
    })
}

/// The board of a request as a document of the engine contract. The notes
/// are written down as they are, also where they do not fit the board.
fn document(request: &Request) -> Value {
    let number = |letter: char| match letter {
        '.' => Value::Null,
        letter => json!(
            ["R", "P", "S"]
                .iter()
                .position(|name| name.starts_with(letter))
                .unwrap_or(9)
        ),
    };
    let row = |row: &str| Value::Array(row.chars().map(number).collect());
    let cells: Vec<Value> = request.board.split('/').map(row).collect();
    if request.notes.is_empty() {
        return json!({ "cells": cells });
    }
    let n = usize::from(request.puzzle.size());
    let mut notes = vec![vec![json!([]); n]; n];
    for note in request.notes.split(';') {
        let (cell, hands) = note.split_once(':').expect("a cell and its note");
        let (row, col) = cell.split_once(',').expect("a row and a column");
        let (row, col): (usize, usize) = (row.parse().unwrap(), col.parse().unwrap());
        notes.resize(notes.len().max(row + 1), vec![json!([]); n]);
        notes[row][col] = Value::Array(hands.chars().map(number).collect());
    }
    json!({ "cells": cells, "notes": notes })
}

/// The answer to a request: the hint as JSON, or the error by its code in
/// the engine contract.
fn answer(solver: &LogicSolver, puzzle: &Puzzle, document: Value) -> String {
    let Ok(board) = serde_json::from_value::<Board>(document) else {
        return "error: invalid-request".to_owned();
    };
    match solver.hint(puzzle, &board) {
        Ok(hint) => serde_json::to_string(&hint).unwrap(),
        Err(HintError::InvalidBoard(_)) => "error: invalid-request".to_owned(),
        Err(HintError::NoSolution) => "error: no-solution".to_owned(),
        Err(HintError::NotUnique) => "error: not-unique".to_owned(),
        Err(HintError::Unsupported(error)) => panic!("{error}"),
    }
}

#[test]
fn every_request_has_the_answer_that_is_written_down_for_it() {
    let solver = LogicSolver::default();
    let mut seen = 0;
    for request in requests() {
        let found = answer(&solver, &request.puzzle, document(&request));
        assert_eq!(found, request.answer, "{}", request.name);
        seen += 1;
    }
    assert_eq!(seen, 26);
}

#[test]
fn a_limit_on_the_length_of_a_what_if_holds_for_a_hint_as_well() {
    let long = requests().find(|request| request.name == "a what-if of the length thirteen");
    let request = long.expect("one of the requests has this name");
    let limited = |limit| {
        let solver = LogicSolver::new(LogicConfig {
            long_chain: Some(limit),
            ..LogicConfig::default()
        });
        answer(&solver, &request.puzzle, document(&request))
    };
    assert_eq!(limited(13), request.answer);
    // The board has no shorter one, so there is nothing to show.
    assert_eq!(limited(12), r#"{"kind":"stuck"}"#);
}

#[test]
fn a_chain_of_forty_nine_deductions_is_a_step_and_a_hint() {
    // A master puzzle that the generator makes with many signs. A lower limit in
    // the search takes the step away, and one that only a hint has takes the hint
    // away.
    let puzzle: Puzzle = "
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
        +-------------------+"
        .parse()
        .expect("the text draws a puzzle");
    // The first six steps of the solver fill no cell. These are the notes of a
    // player who has followed them.
    let notes = "
        .  .  .  .  RS .  .  .  .
        .  .  .  .  RS .  .  .  .
        .  .  .  .  PS .  .  .  .
        .  .  .  RS RP RP RS .  .
        .  .  .  .  .  .  .  .  .
        .  .  .  .  RP .  .  .  .
        RS .  .  .  RP .  PS .  .
        .  .  .  .  PS .  .  .  .
        .  .  .  .  RS .  .  .  .";
    let mut board = Board::new(puzzle.givens().clone());
    for (cell, note) in Cell::all(9).zip(notes.split_whitespace()) {
        board.set_note(cell, note.chars().filter_map(Hand::from_letter).collect());
    }
    let marks = shown(&board);
    let solver = LogicSolver::default();
    let rated = solver.solve_with_difficulty(&puzzle).unwrap();
    assert_eq!(rated.difficulty, Some(Difficulty::Master));
    let mut ruled_out = Marks::new(9);
    for step in &rated.steps[..6] {
        ruled_out.record(step);
    }
    assert_eq!(marks, ruled_out);

    let step = &rated.steps[6];
    let length = match &step.reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => chain_length(chain, contradiction),
        reason => panic!("the step is a what-if: {reason:?}"),
    };
    assert_eq!((step.technique, length), (Technique::WhatIfLong, 49));
    let config = solver.config();
    let read = verify_step_with_marks(&puzzle, board.cells(), &marks, step, &config);
    assert_eq!(read, Ok(()));
    let next = |solver: &LogicSolver| solver.next_step_with_marks(&puzzle, board.cells(), &marks);
    let hint = |solver: &LogicSolver| solver.hint(&puzzle, &board);
    let limited = |limit| {
        LogicSolver::new(LogicConfig {
            long_chain: Some(limit),
            ..config
        })
    };
    // A limit of just this length changes nothing. Below it the solver has no
    // step, and the hint says so.
    for solver in [solver, limited(49)] {
        assert_eq!(next(&solver), Ok(Some(step.clone())));
        assert_eq!(hint(&solver), Ok(Hint::Step(step.clone())));
    }
    assert_eq!(next(&limited(48)), Ok(None));
    assert_eq!(hint(&limited(48)), Ok(Hint::Stuck));
}

#[test]
fn a_wrong_board_is_refused_before_the_puzzle_is_solved() {
    let solver = LogicSolver::default();
    for request in requests() {
        // Also the puzzles without a solution and with several.
        let n = request.puzzle.size();
        let other = if n == 6 { 9 } else { 6 };
        let refused = Err(HintError::InvalidBoard(InvalidBoard::Size {
            board: other,
            puzzle: n,
        }));
        let board = Board::new(guchopa_core::Grid::new(other));
        assert_eq!(solver.hint(&request.puzzle, &board), refused);
        let first = request.puzzle.givens().filled().next();
        let (cell, _) = first.expect("every one of the puzzles has a given");
        let empty = Board::new(guchopa_core::Grid::new(n));
        let refused = Err(HintError::InvalidBoard(InvalidBoard::Given { cell }));
        assert_eq!(solver.hint(&request.puzzle, &empty), refused);
    }
}

/// Does what a page does with the actions of a hint that the player accepts:
/// a hand goes into its cell, and a hand that is ruled out leaves the note.
/// A note that is empty, or would become empty, holds the two other hands
/// then.
fn accept(board: &mut Board, step: &Step) {
    for action in &step.actions {
        match *action {
            Action::Place { cell, hand } => board.set(cell, Some(hand)),
            Action::Eliminate { cell, hand } => {
                let mut note = board.note(cell);
                note.remove(hand);
                if note.is_empty() {
                    note = HandSet::full(Hands::Three);
                    note.remove(hand);
                }
                board.set_note(cell, note);
            }
        }
    }
}

/// The hands that the notes of the board show as ruled out, as marks.
fn shown(board: &Board) -> Marks {
    let mut marks = Marks::new(board.size());
    for cell in Cell::all(board.size()) {
        let note = board.note(cell);
        for hand in Hand::ALL {
            if !note.is_empty() && !note.contains(hand) {
                marks.insert(cell, hand);
            }
        }
    }
    marks
}

/// The hands that the filled cells leave for `cell`, as a page with automatic
/// candidates finds them: a hand whose quota is full in the row or the column
/// is left out, and so is one that would be the third in a row.
fn candidates(board: &Board, cell: Cell) -> HandSet {
    let n = board.size();
    let mut left = HandSet::full(Hands::Three);
    for hand in Hand::ALL {
        let is_out = |line: &Line| {
            let holds = |pos: i16| {
                let pos = u8::try_from(pos).ok().filter(|&pos| pos < n);
                pos.is_some_and(|pos| board.get(line.cell(pos)) == Some(hand))
            };
            let count = line.cells(n).filter(|&cell| board.get(cell) == Some(hand));
            let pos = i16::from(line.position(cell).expect("a line of the cell"));
            count.count() >= usize::from(n / 3)
                || [(-2, -1), (-1, 1), (1, 2)]
                    .iter()
                    .any(|(a, b)| holds(pos + a) && holds(pos + b))
        };
        if cell.lines().iter().any(is_out) {
            left.remove(hand);
        }
    }
    left
}

/// The board as a page with automatic candidates sends it: every empty cell
/// has its candidates as a note, without the hands that accepted hints have
/// struck out, which are in the notes of `board`.
fn with_candidates(board: &Board) -> Board {
    let struck = shown(board);
    let mut sent = Board::new(board.cells().clone());
    for cell in Cell::all(board.size()) {
        if board.get(cell).is_none() {
            let mut note = candidates(board, cell);
            for hand in Hand::ALL
                .into_iter()
                .filter(|&hand| struck.contains(cell, hand))
            {
                note.remove(hand);
            }
            sent.set_note(cell, note);
        }
    }
    sent
}

/// What a number of games have shown.
#[derive(Debug, Default)]
struct Seen {
    games: usize,
    /// The games on a page with automatic candidates.
    automatic: usize,
    /// The games that ended with a hint that finds nothing.
    stuck: usize,
    /// The games on puzzles with a rating, by the rating.
    rated: [usize; 5],
    /// The hints with a step, by the technique in the order of the ladder.
    steps: [usize; super::TECHNIQUES],
    /// The hints with a what-if of a length of more than twelve.
    very_long: usize,
    /// The hints of a higher tier than the rating of the puzzle, in the games
    /// with entries of the player. Only the tiers are compared, so a master
    /// puzzle never has one, however long the chain of a what-if is.
    above: usize,
    /// The hints on boards on which the solver has no step with everything
    /// that the notes show, in the games with entries of the player.
    last_resort: usize,
}

/// Checks a step that a hint shows on `board`: it says nothing that is wrong
/// in the solution, something in it is new, and it passes the reader, for
/// whom the notes are the eliminations of the earlier steps.
fn check(puzzle: &Puzzle, solution: &Solution, board: &Board, step: &Step, seen: &mut Seen) {
    let context = || format!("{step:#?}\non {board:?}\nof\n{puzzle}");
    let marks = shown(board);
    let config = LogicConfig::default();
    if let Err(error) = verify_step_with_marks(puzzle, board.cells(), &marks, step, &config) {
        panic!("the reader refuses a hint: {error}\n{}", context());
    }
    let mut is_new = false;
    for action in &step.actions {
        let (cell, held) = (action.cell(), solution.get(action.cell()));
        assert_eq!(board.get(cell), None, "{}", context());
        match *action {
            Action::Place { hand, .. } => {
                assert_eq!(hand, held, "{}", context());
                is_new = true;
            }
            Action::Eliminate { hand, .. } => {
                assert_ne!(hand, held, "{}", context());
                is_new |= !marks.contains(cell, hand);
            }
        }
    }
    assert!(is_new, "the notes show the whole step\n{}", context());
    let mut ladder = Technique::THREE_HAND_LADDER.into_iter();
    let rung = ladder.position(|technique| technique == step.technique);
    seen.steps[rung.expect("a technique of the ladder")] += 1;
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        seen.very_long += usize::from(chain_length(chain, contradiction) > 12);
    }
}

/// Plays `puzzle` with hints alone, on a page with automatic candidates or
/// without. The hints are the steps of the solver one by one, and where
/// these end without a solution, there is no further hint.
fn play_with_hints_alone(puzzle: &Puzzle, solution: &Solution, automatic: bool, seen: &mut Seen) {
    let solver = LogicSolver::default();
    let result = solver.solve_with_difficulty(puzzle).unwrap();
    let mut board = Board::new(puzzle.givens().clone());
    let mut path = result.steps.iter();
    loop {
        let sent = if automatic {
            with_candidates(&board)
        } else {
            board.clone()
        };
        match solver
            .hint(puzzle, &sent)
            .expect("the puzzle has one solution")
        {
            Hint::Step(step) => {
                let expected = path.next();
                assert_eq!(Some(&step), expected, "{sent:?}\nof\n{puzzle}");
                let text = |step: &Step| serde_json::to_string(step).unwrap();
                assert_eq!(Some(text(&step)), expected.map(text));
                check(puzzle, solution, &sent, &step, seen);
                accept(&mut board, &step);
            }
            Hint::Solved => {
                assert_eq!(board.cells(), &solution.to_grid());
                break;
            }
            Hint::Stuck => {
                assert_eq!(result.difficulty, None, "{puzzle}");
                let step = solver.next_step_with_marks(puzzle, board.cells(), &shown(&board));
                assert_eq!(step, Ok(None), "{board:?}\nof\n{puzzle}");
                seen.stuck += 1;
                break;
            }
            Hint::Mistakes { cells } => panic!("no entry is wrong: {cells:?}\n{puzzle}"),
        }
    }
    assert!(path.next().is_none(), "{puzzle}");
    seen.games += 1;
    seen.automatic += usize::from(automatic);
    if let Some(rating) = result.difficulty {
        seen.rated[rating as usize] += 1;
    }
}

#[test]
fn hints_alone_do_not_finish_a_puzzle_that_the_solver_does_not_rate() {
    let puzzle = ratings::beyond_the_ladder();
    let solutions = ExactSolver::new().solve(&puzzle, 2);
    let [solution] = &solutions[..] else {
        panic!("the puzzle has one solution:\n{puzzle}");
    };
    // Every elimination of the solver is in the notes in the end, so the look
    // of last resort finds none there that is hidden.
    let mut seen = Seen::default();
    for automatic in [false, true] {
        play_with_hints_alone(&puzzle, solution, automatic, &mut seen);
    }
    assert_eq!((seen.games, seen.stuck, seen.rated), (2, 2, [0; 5]));
}

/// Plays puzzles with hints alone, for every size as many of every style and
/// kind as `sizes` says: puzzles from which no clue can be removed, half of
/// them with `differ` signs, and puzzles that the solver solves within a cap.
/// A third of the games are played with automatic candidates.
fn games_with_hints_alone(seed: u64, sizes: &[(u8, usize)]) -> Seen {
    let mut rng = Lcg::new(seed);
    let mut seen = Seen::default();
    for &(n, puzzles) in sizes {
        for style in Style::ALL {
            for number in 0..puzzles {
                let solution = full_board(&mut rng, n);
                let puzzle = minimal_puzzle(&mut rng, &solution, style, [0, 40][number % 2]);
                play_with_hints_alone(&puzzle, &solution, number % 3 == 2, &mut seen);
                for cap in Difficulty::ALL {
                    let solution = full_board(&mut rng, n);
                    let puzzle = puzzle_within(&mut rng, &solution, style, cap);
                    let automatic = (number + cap as usize) % 3 == 2;
                    play_with_hints_alone(&puzzle, &solution, automatic, &mut seen);
                }
            }
        }
    }
    seen
}

#[test]
fn a_game_with_hints_alone_takes_the_steps_of_the_rating() {
    // An expert puzzle is rare at this size. This seed has one.
    let seen = games_with_hints_alone(153, &[(6, 1)]);
    assert_eq!((seen.games, seen.automatic), (3 * 6, 3));
    assert!(seen.rated.iter().all(|&count| count > 0), "{seen:?}");
    // At most the puzzles that are minimal for one solution are unrated.
    assert!(
        seen.rated.iter().sum::<usize>() + 3 >= seen.games,
        "{seen:?}"
    );
}

#[test]
#[ignore = "slow without optimization: hundreds of games"]
fn many_games_with_hints_alone_take_the_steps_of_the_rating() {
    let seen = games_with_hints_alone(96, &[(6, 60), (9, 12), (12, 1)]);
    println!("{seen:?}");
    assert_eq!((seen.games, seen.automatic), (3 * 6 * 73, 3 * 145));
    // Expert puzzles are rare without a generator that looks for them.
    for (tier, count) in Difficulty::ALL.into_iter().zip(seen.rated) {
        let least = if tier == Difficulty::Expert { 10 } else { 100 };
        assert!(count > least, "{tier}: {seen:?}");
    }
    assert!(seen.stuck > 0 && seen.very_long > 0, "{seen:?}");
}

/// Plays the puzzles that `generate` makes with hints alone: for every size,
/// every style and every difficulty that it offers, and for a request without
/// a difficulty, those of the first `seeds` seeds. All of them are rated, so
/// every hint is a step of the rating, and the last one solves the puzzle. A
/// third of the games are played with automatic candidates.
fn games_on_generated_puzzles(seeds: impl Fn(u8) -> u64) -> Seen {
    let mut seen = Seen::default();
    for entry in capabilities().iter().filter(|entry| entry.rules == THREE) {
        let targets = entry.difficulties.iter().copied();
        for difficulty in targets.map(Some).chain([None]) {
            let params = GeneratorParams {
                rules: THREE,
                size: entry.size,
                style: entry.style,
                difficulty,
            };
            for seed in 0..seeds(entry.size) {
                let made = generate_seeded(seed, &params).expect("an offered request");
                let before = seen.rated[made.difficulty as usize];
                let automatic = (seed + seen.games as u64) % 3 == 2;
                play_with_hints_alone(&made.puzzle, &made.solution, automatic, &mut seen);
                // The rating of the game is the one of the generator.
                assert_eq!(seen.rated[made.difficulty as usize], before + 1);
                assert!(difficulty.is_none_or(|target| target == made.difficulty));
            }
        }
    }
    assert_eq!(seen.stuck, 0, "{seen:?}");
    seen
}

#[test]
fn a_game_with_hints_alone_on_a_generated_puzzle_takes_the_steps_of_the_rating() {
    let seen = games_on_generated_puzzles(|_| 1);
    assert!(seen.rated.iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.automatic > 0 && seen.automatic < seen.games);
}

#[test]
#[ignore = "slow without optimization: more than a thousand games"]
fn many_games_with_hints_alone_on_generated_puzzles_take_the_steps_of_the_rating() {
    // Expert puzzles are asked for at 9x9 alone.
    let seen = games_on_generated_puzzles(|size| if size == 6 { 100 } else { 60 });
    println!("{seen:?}");
    assert!(seen.rated.iter().all(|&count| count > 100), "{seen:?}");
}

/// Notes of a player for some of the cells: any set of hands, whether or not
/// it has the right one.
fn scribble(rng: &mut Lcg, board: &mut Board) {
    for cell in Cell::all(board.size()) {
        if rng.chance(10) {
            let mut note = HandSet::EMPTY;
            for hand in Hand::ALL {
                if rng.chance(60) {
                    note.insert(hand);
                }
            }
            board.set_note(cell, note);
        }
    }
}

/// Whether `step`, the hint for `board`, is a what-if on a board on which the
/// solver has no step with everything that the notes show. It rules out one
/// hand then, as every what-if does.
fn is_last_resort(puzzle: &Puzzle, board: &Board, step: &Step) -> bool {
    if !matches!(step.reason, Reason::WhatIf { .. }) {
        return false;
    }
    assert!(matches!(step.actions[..], [Action::Eliminate { .. }]));
    let own = LogicSolver::default().next_step_with_marks(puzzle, board.cells(), &shown(board));
    own.expect("a puzzle with three hands").is_none()
}

/// Plays `puzzle`, which the solver rates, with a hint in most turns and a
/// right entry of the player in a random cell in about `percent` in a hundred
/// of them. With `scribbled` the player also writes notes that may be wrong.
fn play_with_entries(
    puzzle: &Puzzle,
    solution: &Solution,
    (percent, scribbled): (usize, bool),
    rng: &mut Lcg,
    seen: &mut Seen,
) {
    let solver = LogicSolver::default();
    let rated = solver.solve_with_difficulty(puzzle).unwrap();
    let rating = rated.difficulty.expect("the solver solves the puzzle");
    let mut board = Board::new(puzzle.givens().clone());
    seen.games += 1;
    seen.rated[rating as usize] += 1;
    loop {
        if scribbled {
            scribble(rng, &mut board);
        }
        let open: Vec<Cell> = Cell::all(puzzle.size())
            .filter(|&cell| board.get(cell).is_none())
            .collect();
        if !open.is_empty() && rng.chance(percent) {
            let cell = open[rng.below(open.len())];
            board.set(cell, Some(solution.get(cell)));
            continue;
        }
        match solver
            .hint(puzzle, &board)
            .expect("the puzzle has one solution")
        {
            Hint::Step(step) => {
                check(puzzle, solution, &board, &step, seen);
                seen.above += usize::from(step.technique.difficulty() > rating);
                seen.last_resort += usize::from(is_last_resort(puzzle, &board, &step));
                accept(&mut board, &step);
            }
            Hint::Solved => {
                assert_eq!(board.cells(), &solution.to_grid());
                return;
            }
            Hint::Stuck => {
                seen.stuck += 1;
                return;
            }
            // A wrong note is no wrong entry.
            Hint::Mistakes { cells } => panic!("no entry is wrong: {cells:?}\n{puzzle}"),
        }
    }
}

/// Plays games with right entries of the player on puzzles that the solver
/// solves within the caps from medium on, as many of every size and style as
/// `sizes` says.
fn games_with_entries(seed: u64, sizes: &[(u8, usize)]) -> Seen {
    let mut rng = Lcg::new(seed);
    let mut seen = Seen::default();
    for &(n, puzzles) in sizes {
        for style in Style::ALL {
            for number in 0..puzzles {
                for cap in &Difficulty::ALL[1..] {
                    let solution = full_board(&mut rng, n);
                    let puzzle = puzzle_within(&mut rng, &solution, style, *cap);
                    let how = ([5, 15, 30][number % 3], number % 2 == 1);
                    play_with_entries(&puzzle, &solution, how, &mut rng, &mut seen);
                }
            }
        }
    }
    seen
}

#[test]
fn a_hint_is_right_whatever_the_player_enters_and_notes() {
    let seen = games_with_entries(97, &[(6, 3)]);
    assert_eq!(seen.games, 3 * 4 * 3);
    assert!(
        seen.steps.iter().filter(|&&count| count > 0).count() > 8,
        "{seen:?}"
    );
    // No hint of a higher tier than the rating is known, and none comes up here.
    assert_eq!(seen.above, 0, "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: hundreds of games"]
fn hints_are_right_in_many_games_with_entries_and_notes() {
    let seen = games_with_entries(98, &[(6, 90), (9, 18), (12, 1)]);
    println!("{seen:?}");
    assert_eq!(seen.games, 3 * 4 * 109);
    assert!(seen.steps.iter().all(|&count| count > 20), "{seen:?}");
    assert_eq!(seen.above, 0, "{seen:?}");
}

/// Plays `games` games with right entries of the player for each of three
/// shares of them on a master puzzle of the generator at 9x9. The player
/// writes down what the hints rule out and nothing else.
fn games_on_a_master_puzzle(style: Style, seed: u64, games: usize, seen: &mut Seen) {
    let params = GeneratorParams {
        style,
        difficulty: Some(Difficulty::Master),
        ..GeneratorParams::new(THREE, 9)
    };
    let made = generate_seeded(seed, &params).expect("an offered request");
    let mut rng = Lcg::new(seed);
    for percent in [5, 15, 30] {
        for _ in 0..games {
            let how = (percent, false);
            play_with_entries(&made.puzzle, &made.solution, how, &mut rng, seen);
        }
    }
}

#[test]
#[ignore = "slow without optimization: more than a thousand games on master puzzles of 9x9"]
fn no_game_with_right_entries_on_a_master_puzzle_ends_without_a_hint() {
    let mut seen = Seen::default();
    for style in Style::ALL {
        for seed in 0..12 {
            games_on_a_master_puzzle(style, seed, 10, &mut seen);
        }
    }
    // Puzzles on which such games are known to come to boards without a step
    // of the solver.
    for seed in [213, 392, 637, 958, 970] {
        games_on_a_master_puzzle(Style::SignHeavy, seed, 40, &mut seen);
    }
    println!("{seen:?}");
    assert_eq!((seen.games, seen.stuck), (3 * (3 * 12 * 10 + 5 * 40), 0));
    // Without a look of last resort, all of these would be the end of a game.
    assert!(seen.last_resort > 10, "{seen:?}");
}

#[test]
fn a_wrong_entry_is_named_before_anything_is_looked_for() {
    let mut rng = Lcg::new(99);
    let solver = LogicSolver::default();
    let solution = full_board(&mut rng, 6);
    let puzzle = minimal_puzzle(&mut rng, &solution, Style::Mixed, 0);
    let mut board = Board::new(puzzle.givens().clone());
    let mut wrong = Vec::new();
    for cell in Cell::all(6).filter(|&cell| puzzle.givens().get(cell).is_none()) {
        if rng.chance(30) {
            let hand = Hand::ALL
                .into_iter()
                .find(|&hand| hand != solution.get(cell));
            board.set(cell, hand);
            wrong.push(cell);
        }
    }
    scribble(&mut rng, &mut board);
    assert!(wrong.len() > 2);
    let hint = solver.hint(&puzzle, &board);
    assert_eq!(hint, Ok(Hint::Mistakes { cells: wrong }));

    // The full board of the solution is solved, whatever the notes say.
    let mut full = Board::new(solution.to_grid());
    scribble(&mut rng, &mut full);
    assert_eq!(solver.hint(&puzzle, &full), Ok(Hint::Solved));
    assert_eq!(ExactSolver::new().solve(&puzzle, 2), [solution]);
}

#[test]
fn a_solver_of_a_lower_tier_gives_the_hints_that_it_has() {
    let mut rng = Lcg::new(100);
    // The expert solver follows no what-if.
    for (max_tier, cap) in [
        (Difficulty::Easy, Difficulty::Hard),
        (Difficulty::Expert, Difficulty::Master),
    ] {
        let solver = LogicSolver::new(LogicConfig {
            max_tier,
            ..LogicConfig::default()
        });
        let mut stuck = 0;
        for _ in 0..6 {
            let solution = full_board(&mut rng, 6);
            let puzzle = puzzle_within(&mut rng, &solution, Style::Mixed, cap);
            let result = solver.solve_with_difficulty(&puzzle).unwrap();
            let mut board = Board::new(puzzle.givens().clone());
            for expected in &result.steps {
                let hint = solver.hint(&puzzle, &board);
                assert_eq!(hint, Ok(Hint::Step(expected.clone())));
                accept(&mut board, expected);
            }
            if result.solution.is_none() {
                assert_eq!(solver.hint(&puzzle, &board), Ok(Hint::Stuck));
                stuck += 1;
            }
        }
        assert!(stuck > 0, "{max_tier}");
    }
}
