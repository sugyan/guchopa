//! The calls of the engine with their answers, as one file that both sides
//! of the WebAssembly boundary are held to.
//!
//! `tests/fixtures/contract.json` is an object with an entry per call: its
//! name, and under it the method, the parameters and either the `result` or
//! the `error`. The test below makes every call natively and compares the
//! answers with the file. The tests in `tests/node` replay it on the built
//! WebAssembly module, which has to give the same results, and errors with
//! the same codes. The message of an error is in the file too, but the
//! message of a request that could not be read comes from the data format
//! and may differ on the other side.
//!
//! After a change that is meant to move an answer, write the file anew:
//!
//! ```text
//! GUCHOPA_UPDATE_FIXTURES=1 cargo test -p guchopa-wasm --test contract
//! ```
//!
//! The boards of the hints are not written by hand: each is the board of a
//! puzzle that the generator, or a part of it, makes, after a number of hints
//! were followed from the givens.
//!
//! The calls below are those of the two-hand game, and `contract/three_hands.rs`
//! has those of the three-hand game. In the file, the calls of one kind stand
//! together, those of the two-hand game first.

use std::collections::BTreeSet;
use std::sync::LazyLock;
use std::{env, fs};

use guchopa_core::{Board, Cell, Grid, Hand, HandSet, Hands, Puzzle, Rules, Signs};
use guchopa_generator::{GameRng, Style, reduce, sample_solution};
use guchopa_solver::logic::{
    Action, Difficulty, Hint, LogicConfig, LogicSolver, Reason, Step, Technique, deductions,
};
use guchopa_wasm::api::{
    self, ErrorCode, GenerateRequest, GenerateResult, HintRequest, serve_generate, serve_hint,
    serve_info, serve_solve,
};
use serde_json::{Map, Value, json};

#[path = "contract/three_hands.rs"]
mod three_hands;

/// The file with the calls and their answers.
const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/contract.json");

/// The environment variable that makes the test write the file.
const UPDATE: &str = "GUCHOPA_UPDATE_FIXTURES";

const TWO: Rules = Rules { hands: Hands::Two };
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// A puzzle whose first row asks for three rocks.
const IMPOSSIBLE: &str = "\
+---------+
| R=.=. . |
|         |
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
";

/// One call of the engine.
struct Call {
    name: String,
    method: &'static str,
    params: Value,
}

impl Call {
    fn new(name: impl Into<String>, method: &'static str, params: Value) -> Call {
        Call {
            name: name.into(),
            method,
            params,
        }
    }

    /// The entry of the call in the file: the call with its answer.
    fn entry(&self) -> Value {
        let serializer = serde_json::value::Serializer;
        let params = self.params.clone();
        let answer = match self.method {
            "info" => serve_info(serializer),
            "generate" => serve_generate(params, serializer),
            "hint" => serve_hint(params, serializer),
            "solve" => serve_solve(params, serializer),
            other => panic!("{other} is not a method of the engine"),
        };
        let (key, value) = match answer {
            Ok(result) => ("result", result),
            Err(error) => ("error", json!(error)),
        };
        json!({ "method": self.method, "params": self.params, key: value })
    }
}

/// A board on the way of the solver through a generated puzzle, where the
/// next hint is a step of a certain technique.
struct StepCase {
    /// What the step shows, for the name of the call.
    name: &'static str,
    size: u8,
    style: Style,
    difficulty: Option<Difficulty>,
    seed: u64,
    /// How many hints are followed from the givens before the call.
    followed: usize,
    /// The technique of the step that the call answers with.
    technique: Technique,
}

impl StepCase {
    const fn new(
        name: &'static str,
        (size, style, difficulty, seed): (u8, Style, Option<Difficulty>, u64),
        followed: usize,
        technique: Technique,
    ) -> StepCase {
        StepCase {
            name,
            size,
            style,
            difficulty,
            seed,
            followed,
            technique,
        }
    }
}

/// Boards for a step of every technique but `what-if-long`, and of every kind
/// of reason, found by a search through the puzzles of the first seeds; each
/// is one with a short answer on the smallest board that shows it. The
/// comments tell what the reason of a step shows beyond its kind.
const STEPS: [StepCase; 28] = [
    StepCase::new("pair", (4, Style::Mixed, None, 2), 9, Technique::Pair),
    StepCase::new(
        "sandwich",
        (4, Style::Mixed, None, 7),
        12,
        Technique::Sandwich,
    ),
    StepCase::new("sign", (4, Style::Mixed, None, 1), 4, Technique::Sign),
    StepCase::new(
        "quota-full",
        (4, Style::Mixed, None, 0),
        10,
        Technique::QuotaFull,
    ),
    StepCase::new(
        "equal-pair-capped",
        (4, Style::Mixed, None, 116),
        5,
        Technique::EqualPairCapped,
    ),
    StepCase::new(
        "equal-pair-quota",
        (4, Style::Mixed, None, 101),
        0,
        Technique::EqualPairQuota,
    ),
    StepCase::new(
        "cross-pair-count",
        (4, Style::Mixed, None, 7),
        7,
        Technique::CrossPairCount,
    ),
    // Two cells are free, so every action puts the other hand into a
    // blocked cell; the witnesses are three in a row.
    StepCase::new(
        "last-one",
        (6, Style::Classic, None, 104),
        7,
        Technique::LastOne,
    ),
    // One cell is free and takes the missing hand.
    StepCase::new(
        "last-one-with-one-free-cell",
        (6, Style::Mixed, None, 66),
        19,
        Technique::LastOne,
    ),
    // The pair cannot take the last two of a hand: three of the other hand
    // would stand in a row.
    StepCase::new(
        "last-pair",
        (6, Style::Mixed, None, 123),
        0,
        Technique::LastPair,
    ),
    // The witness is a broken sign.
    StepCase::new(
        "last-pair-with-a-broken-sign",
        (6, Style::Mixed, None, 22),
        14,
        Technique::LastPair,
    ),
    // The groups are a pair of `x` and a pair beside a cell with the other
    // hand.
    StepCase::new(
        "group-count",
        (8, Style::Mixed, None, 14),
        17,
        Technique::GroupCount,
    ),
    // The groups are a pair of `x` and three empty cells in a row.
    StepCase::new(
        "group-count-with-a-triple",
        (8, Style::Mixed, None, 14),
        16,
        Technique::GroupCount,
    ),
    // The groups are a pair of `x` and the two cells on both sides of a cell
    // with the other hand.
    StepCase::new(
        "group-count-with-a-cap-between",
        (8, Style::Mixed, None, 352),
        5,
        Technique::GroupCount,
    ),
    StepCase::new(
        "balanced-block",
        (6, Style::Mixed, None, 0),
        5,
        Technique::BalancedBlock,
    ),
    StepCase::new(
        "line-enumeration",
        (6, Style::Mixed, Some(Difficulty::Hard), 92),
        16,
        Technique::LineEnumeration,
    ),
    // A sign ties the two cells of every side. The line has two ways left,
    // with one hand for the cell that is filled.
    StepCase::new(
        "rectangle",
        (4, Style::Mixed, Some(Difficulty::Expert), 213),
        2,
        Technique::Rectangle,
    ),
    // Every side leads from a cell of an `=` pair to the cell beside the pair,
    // which takes the other hand.
    StepCase::new(
        "rectangle-with-equal-pairs",
        (4, Style::Mixed, Some(Difficulty::Expert), 32),
        0,
        Technique::Rectangle,
    ),
    // Two sides hold the last two cells of a line that are not in a pair of
    // `x`: one of these lines has no such pair, the other has one.
    StepCase::new(
        "rectangle-with-counts",
        (4, Style::Mixed, Some(Difficulty::Expert), 197),
        1,
        Technique::Rectangle,
    ),
    // Every side comes from the ways that its line has left. The relation
    // leaves the line of the step one way, which fills it.
    StepCase::new(
        "rectangle-with-lists",
        (4, Style::Mixed, Some(Difficulty::Expert), 7),
        0,
        Technique::Rectangle,
    ),
    // One line is known by three ways, as many as a list may have.
    StepCase::new(
        "rectangle-with-a-list-of-three-ways",
        (6, Style::Mixed, None, 98),
        7,
        Technique::Rectangle,
    ),
    // The line of the step has three ways left.
    StepCase::new(
        "rectangle-with-three-ways",
        (6, Style::Mixed, Some(Difficulty::Expert), 152),
        17,
        Technique::Rectangle,
    ),
    // The chain ends with two hands for one cell.
    StepCase::new(
        "what-if-with-a-conflict",
        (4, Style::Mixed, None, 354),
        0,
        Technique::WhatIfShort,
    ),
    // The chains of the next three end with a broken rule of each kind.
    StepCase::new(
        "what-if-with-three-in-a-row",
        (4, Style::SignHeavy, None, 337),
        1,
        Technique::WhatIfShort,
    ),
    StepCase::new(
        "what-if-with-a-broken-quota",
        (4, Style::SignHeavy, None, 157),
        0,
        Technique::WhatIfShort,
    ),
    StepCase::new(
        "what-if-with-a-broken-sign",
        (4, Style::Mixed, None, 357),
        0,
        Technique::WhatIfShort,
    ),
    // A move of the chain is a last-one whose blocked cell would break a
    // sign. Outside of a chain no step has such a witness: a cheaper
    // technique always fills a cell at a sign that a last-one could run
    // into.
    StepCase::new(
        "what-if-with-a-witness-of-a-broken-sign",
        (4, Style::SignHeavy, None, 129),
        1,
        Technique::WhatIfShort,
    ),
    // A move of the chain is a last-pair, the last technique that a chain
    // follows: it gives the cell of the conflict one of its two hands.
    StepCase::new(
        "what-if-with-a-last-pair-in-the-chain",
        (6, Style::SignHeavy, Some(Difficulty::Master), 38),
        6,
        Technique::WhatIfShort,
    ),
];

/// The two-hand puzzle that the generator makes for the parameters.
fn generated(size: u8, style: Style, difficulty: Option<Difficulty>, seed: u64) -> GenerateResult {
    generated_by(TWO, size, style, difficulty, seed)
}

/// The puzzle of either game that the generator makes for the parameters.
fn generated_by(
    rules: Rules,
    size: u8,
    style: Style,
    difficulty: Option<Difficulty>,
    seed: u64,
) -> GenerateResult {
    let request = GenerateRequest {
        rules,
        size,
        seed,
        difficulty,
        style,
    };
    api::generate(&request).expect("the parameters are offered")
}

/// The hint of the engine for a board.
fn hint(puzzle: &Puzzle, board: &Board) -> Hint {
    let request = HintRequest {
        puzzle: puzzle.clone(),
        board: board.clone(),
    };
    api::hint(&request).expect("the board is one of the puzzle")
}

/// The step of a hint that is one.
fn step(puzzle: &Puzzle, board: &Board) -> Step {
    match hint(puzzle, board) {
        Hint::Step(step) => step,
        other => panic!("the hint is no step but {other:?}"),
    }
}

/// Does with the board what a page does with a step that its player accepts.
/// A hand goes into its cell. A hand that is ruled out, which only the
/// three-hand game does, leaves the note of the cell; a note that is empty, or
/// would become empty, holds the two other hands then.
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

/// The board of someone who starts with the givens of `puzzle` and follows
/// the hints: up to `limit` steps, or fewer if a hint is no step.
fn follow(puzzle: &Puzzle, limit: usize) -> (Board, usize) {
    let mut board = Board::new(puzzle.givens().clone());
    for followed in 0..limit {
        let Hint::Step(step) = hint(puzzle, &board) else {
            return (board, followed);
        };
        accept(&mut board, &step);
    }
    (board, limit)
}

/// The call for the hint after `followed` hints from the givens of a puzzle,
/// which is a step of `technique`.
fn call_after(name: String, puzzle: &Puzzle, followed: usize, technique: Technique) -> Call {
    let (board, steps) = follow(puzzle, followed);
    assert_eq!(steps, followed, "{name}");
    assert_eq!(step(puzzle, &board).technique, technique, "{name}");
    Call::new(name, "hint", hint_params(puzzle, &board))
}

/// The parameters of a call for a hint.
fn hint_params(puzzle: &Puzzle, board: &Board) -> Value {
    json!({ "puzzle": puzzle, "board": board })
}

/// The parameters of a call to solve a puzzle.
fn solve_params(puzzle: &Puzzle) -> Value {
    json!({ "puzzle": puzzle })
}

/// A puzzle with one solution that the techniques do not find. The generator
/// makes none, so this one is made from its parts: a full board from which
/// every clue is removed that the uniqueness of the solution does not need.
fn beyond_the_techniques() -> Puzzle {
    minimal(TWO, 6, Style::Mixed, 540)
}

/// A puzzle from which no clue can go without a second solution, made from
/// the parts of the generator, which on its own makes puzzles that the
/// techniques solve without a long what-if and that are no harder than it
/// offers.
fn minimal(rules: Rules, size: u8, style: Style, seed: u64) -> Puzzle {
    let mut rng = GameRng::new(seed);
    let full = sample_solution(&mut rng, rules, size).expect("the size is drawn");
    reduce(&mut rng, &full, style)
}

/// The first `count` cells of `puzzle` without a given.
fn empty_cells(puzzle: &Puzzle, count: usize) -> Vec<Cell> {
    let empty = Cell::all(puzzle.size()).filter(|&cell| puzzle.givens().get(cell).is_none());
    let cells: Vec<Cell> = empty.take(count).collect();
    assert_eq!(cells.len(), count);
    cells
}

/// The other hand of the two-hand game.
fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Rock => Hand::Paper,
        _ => Hand::Rock,
    }
}

/// The calls that generate a puzzle: every size, every style and every
/// difficulty at least once, and requests without a style or a difficulty.
fn generate_calls() -> Vec<Call> {
    let two = json!({ "hands": 2 });
    let calls = [
        (
            "generate-with-defaults",
            json!({ "rules": two, "size": 4, "seed": "0" }),
        ),
        (
            "generate-easy",
            json!({ "rules": two, "size": 6, "seed": "1", "difficulty": "easy", "style": "classic" }),
        ),
        (
            "generate-medium",
            json!({ "rules": two, "size": 8, "seed": "2", "difficulty": "medium" }),
        ),
        // The first two attempts give puzzles of other tiers.
        (
            "generate-hard",
            json!({ "rules": two, "size": 6, "seed": "1", "difficulty": "hard", "style": "mixed" }),
        ),
        (
            "generate-expert",
            json!({ "rules": two, "size": 4, "seed": "3", "difficulty": "expert", "style": "sign-heavy" }),
        ),
        (
            "generate-master",
            json!({ "rules": two, "size": 6, "seed": "4", "difficulty": "master", "style": "sign-heavy" }),
        ),
        // The full boards of the two largest sizes come from a chain of random
        // moves, which has to give the same board on both sides.
        (
            "generate-size-10",
            json!({ "rules": two, "size": 10, "seed": "1", "difficulty": "expert", "style": "sign-heavy" }),
        ),
        (
            "generate-size-12",
            json!({ "rules": two, "size": 12, "seed": "1" }),
        ),
        // A seed that no number of JavaScript holds exactly.
        (
            "generate-with-the-largest-seed",
            json!({ "rules": two, "size": 4, "seed": "18446744073709551615", "style": "classic" }),
        ),
    ];
    named("generate", calls)
}

/// The calls for a hint that succeed: every kind of hint, a step of every
/// technique and with every kind of reason, and chains with a move of every
/// technique that a what-if follows.
fn hint_calls() -> Vec<Call> {
    let mut calls = Vec::new();
    for case in &STEPS {
        let puzzle = generated(case.size, case.style, case.difficulty, case.seed).puzzle;
        let name = format!("hint-{}", case.name);
        calls.push(call_after(name, &puzzle, case.followed, case.technique));
    }

    // The generator makes no puzzle that needs a long chain, so these two
    // come from its parts. The second is on the largest board that is
    // offered, where rows and columns have numbers of two digits.
    let long = Technique::WhatIfLong;
    let puzzle = minimal(TWO, 4, Style::SignHeavy, 711);
    calls.push(call_after("hint-what-if-long".into(), &puzzle, 0, long));
    let puzzle = minimal(TWO, 12, Style::Mixed, 45);
    let name = "hint-what-if-long-at-size-12".into();
    calls.push(call_after(name, &puzzle, 48, long));

    let GenerateResult {
        puzzle, solution, ..
    } = generated(4, Style::Mixed, None, 0);
    let empty = empty_cells(&puzzle, 3);

    // Two wrong entries and a right one between them.
    let mut board = Board::new(puzzle.givens().clone());
    board.set(empty[0], Some(other(solution.get(empty[0]))));
    board.set(empty[1], Some(solution.get(empty[1])));
    board.set(empty[2], Some(other(solution.get(empty[2]))));
    assert!(matches!(hint(&puzzle, &board), Hint::Mistakes { .. }));
    calls.push(Call::new(
        "hint-mistakes",
        "hint",
        hint_params(&puzzle, &board),
    ));

    let board = Board::new(solution.to_grid());
    assert_eq!(hint(&puzzle, &board), Hint::Solved);
    calls.push(Call::new(
        "hint-solved",
        "hint",
        hint_params(&puzzle, &board),
    ));

    // The notes of a board do not change its hint, not even wrong ones.
    let mut board = Board::new(puzzle.givens().clone());
    let without_notes = hint(&puzzle, &board);
    board.set_note(empty[0], HandSet::full(Hands::Two));
    board.set_note(empty[1], HandSet::only(other(solution.get(empty[1]))));
    assert_eq!(hint(&puzzle, &board), without_notes);
    calls.push(Call::new(
        "hint-with-notes",
        "hint",
        hint_params(&puzzle, &board),
    ));

    // An entry of the player can put every what-if of a board beyond the
    // number of deductions that the solver follows. The hint is then the
    // what-if with the shortest chain all the same. Here the player has
    // filled one cell of a puzzle whose first step is a chain of twelve
    // deductions, the most that the solver follows.
    let puzzle = minimal(TWO, 6, Style::SignHeavy, 2108);
    let rating = LogicSolver::default()
        .solve_with_difficulty(&puzzle)
        .expect("a game that is served");
    let solution = rating.solution.expect("the puzzle is rated");
    let mut board = Board::new(puzzle.givens().clone());
    let entry = Cell::new(0, 3);
    assert_eq!(board.get(entry), None);
    board.set(entry, Some(solution.get(entry)));
    let step = step(&puzzle, &board);
    let Reason::WhatIf { chain, .. } = &step.reason else {
        panic!("the hint is a what-if: {step:?}");
    };
    let limit = usize::from(LogicConfig::default().long_chain);
    let length = deductions(chain).count();
    assert!(length > limit, "{length}");
    assert_eq!(step.technique, Technique::WhatIfLong);
    calls.push(Call::new(
        "hint-what-if-beyond-the-limit-of-the-solver",
        "hint",
        hint_params(&puzzle, &board),
    ));

    let puzzle = beyond_the_techniques();
    let (board, _) = follow(&puzzle, usize::MAX);
    assert_eq!(hint(&puzzle, &board), Hint::Stuck);
    calls.push(Call::new(
        "hint-stuck",
        "hint",
        hint_params(&puzzle, &board),
    ));
    calls
}

/// The calls that solve a puzzle: one of every size, and one for which no
/// hint leads to the end.
fn solve_calls() -> Vec<Call> {
    let puzzle = |size| generated(size, Style::Mixed, None, 0).puzzle;
    let calls = [
        ("solve-size-4", puzzle(4)),
        ("solve-size-6", puzzle(6)),
        ("solve-size-8", puzzle(8)),
        ("solve-size-10", puzzle(10)),
        ("solve-size-12", puzzle(12)),
        ("solve-beyond-the-techniques", beyond_the_techniques()),
    ];
    named(
        "solve",
        calls.map(|(name, puzzle)| (name, solve_params(&puzzle))),
    )
}

/// The calls that fail, with an error of every code that a caller can
/// provoke.
///
/// Two codes are missing. `target-not-reached` needs a request for which
/// none of the attempts gives a puzzle of the difficulty; the generator
/// offers a difficulty only where a seed with that fate is too rare to be
/// found. `internal` is not the fault of a request.
fn error_calls() -> Vec<Call> {
    let two = json!({ "hands": 2 });
    let GenerateResult {
        puzzle, solution, ..
    } = generated(4, Style::Classic, None, 0);
    let (given, _) = puzzle.givens().filled().next().expect("a given");
    let blank_4 = Puzzle::new(TWO, Grid::new(4), Signs::new(4)).expect("a blank puzzle");

    // A board with scissors in the two-hand game.
    let mut scissors = solution.to_grid();
    scissors.set(empty_cells(&puzzle, 1)[0], Some(Hand::Scissors));

    // A puzzle of a size that its game does not have.
    let odd = json!({ "rules": two, "size": 5, "givens": Grid::new(5), "signs": Signs::new(5) });

    let impossible: Puzzle = IMPOSSIBLE.parse().expect("a puzzle in the text format");

    let generate = [
        // Requests that cannot be read.
        (
            "error-invalid-request-seed-with-a-sign",
            json!({ "rules": two, "size": 6, "seed": "-1" }),
        ),
        (
            "error-invalid-request-seed-too-large",
            json!({ "rules": two, "size": 6, "seed": "18446744073709551616" }),
        ),
        (
            "error-invalid-request-seed-as-a-number",
            json!({ "rules": two, "size": 6, "seed": 1 }),
        ),
        (
            "error-invalid-request-unknown-field",
            json!({ "rules": two, "size": 6, "seed": "1", "dificulty": "easy" }),
        ),
        (
            "error-invalid-request-missing-field",
            json!({ "rules": two, "seed": "1" }),
        ),
        ("error-invalid-request-list", json!([two, 6, "1"])),
        // A size that the game does not have at all.
        (
            "error-invalid-request-size",
            json!({ "rules": two, "size": 5, "seed": "1" }),
        ),
        // Sizes and difficulties that exist but are not offered, with one of
        // the largest boards of the other game among them.
        (
            "error-unsupported-size",
            json!({ "rules": two, "size": 14, "seed": "1" }),
        ),
        (
            "error-unsupported-difficulty",
            json!({ "rules": two, "size": 4, "seed": "1", "difficulty": "hard", "style": "classic" }),
        ),
        (
            "error-unsupported-game",
            json!({ "rules": { "hands": 3 }, "size": 12, "seed": "1" }),
        ),
    ];
    let hint = [
        (
            "error-invalid-request-puzzle",
            json!({ "puzzle": odd, "board": Board::new(Grid::new(5)) }),
        ),
        (
            "error-invalid-request-board-size",
            hint_params(&puzzle, &Board::new(Grid::new(6))),
        ),
        ("error-invalid-request-board-without-a-given", {
            let mut cells = puzzle.givens().clone();
            cells.set(given, None);
            hint_params(&puzzle, &Board::new(cells))
        }),
        (
            "error-invalid-request-board-with-scissors",
            hint_params(&puzzle, &Board::new(scissors)),
        ),
        (
            "error-no-solution",
            hint_params(&impossible, &Board::new(impossible.givens().clone())),
        ),
        (
            "error-not-unique",
            hint_params(&blank_4, &Board::new(Grid::new(4))),
        ),
    ];
    let solve = [
        // The request for a hint is none to solve.
        (
            "error-invalid-request-solve",
            hint_params(&puzzle, &Board::new(puzzle.givens().clone())),
        ),
        ("error-no-solution-solve", solve_params(&impossible)),
        ("error-not-unique-solve", solve_params(&blank_4)),
    ];
    let mut calls = named("generate", generate);
    calls.extend(named("hint", hint));
    calls.extend(named("solve", solve));
    calls
}

/// The calls of one method by their names.
fn named(
    method: &'static str,
    calls: impl IntoIterator<Item = (&'static str, Value)>,
) -> Vec<Call> {
    let call = |(name, params)| Call::new(name, method, params);
    calls.into_iter().map(call).collect()
}

/// Every call of the file, in its order.
fn calls() -> Vec<Call> {
    let mut calls = vec![Call::new("info", "info", Value::Null)];
    calls.extend(generate_calls());
    calls.extend(three_hands::generate_calls());
    calls.extend(hint_calls());
    calls.extend(three_hands::hint_calls());
    calls.extend(solve_calls());
    calls.extend(three_hands::solve_calls());
    calls.extend(error_calls());
    calls.extend(three_hands::error_calls());
    calls
}

/// The entries of the file: every call by its name, with its answer.
static ENTRIES: LazyLock<Vec<(String, Value)>> = LazyLock::new(entries);

/// Makes the entries of the file.
fn entries() -> Vec<(String, Value)> {
    let entries: Vec<(String, Value)> = calls()
        .into_iter()
        .map(|call| {
            let entry = call.entry();
            (call.name, entry)
        })
        .collect();
    let names: BTreeSet<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names.len(), entries.len(), "two calls share a name");
    entries
}

/// The text of the file: a line for the method, the parameters and the
/// answer of every call. A puzzle with one number per line would fill
/// pages.
fn render(entries: &[(String, Value)]) -> String {
    let mut text = String::from("{\n");
    for (index, (name, entry)) in entries.iter().enumerate() {
        let fields = entry.as_object().expect("an entry is an object");
        text.push_str(&format!("  {}: {{\n", json!(name)));
        // The answer comes last: `error` and `result` sort apart.
        let keys = ["method", "params", "result", "error"];
        let present: Vec<&str> = keys
            .into_iter()
            .filter(|&key| fields.contains_key(key))
            .collect();
        assert_eq!(present.len(), fields.len());
        for (position, key) in present.iter().enumerate() {
            let comma = if position + 1 < present.len() {
                ","
            } else {
                ""
            };
            text.push_str(&format!("    {}: {}{comma}\n", json!(key), fields[*key]));
        }
        let comma = if index + 1 < entries.len() { "," } else { "" };
        text.push_str(&format!("  }}{comma}\n"));
    }
    text.push_str("}\n");
    text
}

/// Calls `visit` with every object inside `value`, itself included.
fn objects<'a>(value: &'a Value, visit: &mut impl FnMut(&'a Map<String, Value>)) {
    match value {
        Value::Object(map) => {
            visit(map);
            for inner in map.values() {
                objects(inner, visit);
            }
        }
        Value::Array(list) => {
            for inner in list {
                objects(inner, visit);
            }
        }
        _ => {}
    }
}

/// The entries of a call about the game with the rules `rules`. The other
/// calls, about nothing that is a game, are left out.
fn of_game(entries: &[(String, Value)], rules: Rules) -> Vec<&Value> {
    let rules = json!(rules);
    let is_about = |entry: &&Value| {
        let params = &entry["params"];
        params["rules"] == rules || params["puzzle"]["rules"] == rules
    };
    entries
        .iter()
        .map(|(_, entry)| entry)
        .filter(is_about)
        .collect()
}

/// The text values of the field `field` of the objects that `key` leads to
/// anywhere inside the entries: `found(entries, "witness", "kind")` gives
/// the kinds of all witnesses.
fn found<'a>(entries: &[&'a Value], key: &str, field: &str) -> BTreeSet<&'a str> {
    let mut values = BTreeSet::new();
    for entry in entries {
        objects(entry, &mut |map| {
            if let Some(text) = map.get(key).and_then(|inner| inner[field].as_str()) {
                values.insert(text);
            }
        });
    }
    values
}

/// The codes of the errors that the calls of a method have among the entries.
fn codes<'a>(entries: &[&'a Value], method: &str) -> BTreeSet<&'a str> {
    let calls = entries.iter().filter(|entry| entry["method"] == method);
    calls
        .filter_map(|entry| entry["error"]["code"].as_str())
        .collect()
}

/// The set of the names of the codes.
fn names(codes: &[ErrorCode]) -> BTreeSet<&'static str> {
    set(codes.iter().map(|code| code.name()))
}

/// The set of the given names.
fn set<'a>(names: impl IntoIterator<Item = &'a str>) -> BTreeSet<&'a str> {
    names.into_iter().collect()
}

#[test]
fn the_engine_answers_every_call_as_the_file_says() {
    let entries = &*ENTRIES;
    let text = render(entries);
    if env::var_os(UPDATE).is_some() {
        fs::write(FIXTURE, &text).expect("the file can be written");
    }
    let file = fs::read_to_string(FIXTURE).expect("the file can be read");
    let expected: Value = serde_json::from_str(&file).expect("the file is JSON");
    let expected = expected.as_object().expect("the file is an object");
    for (name, entry) in entries {
        assert_eq!(
            expected.get(name),
            Some(entry),
            "the call {name} has another answer than the file; \
             set {UPDATE} to write the file anew"
        );
    }
    assert_eq!(
        expected.len(),
        entries.len(),
        "the file has calls that the test does not make"
    );
    assert_eq!(file, text, "the file is not laid out as the test writes it");
}

#[test]
fn the_calls_show_every_shape_of_an_answer() {
    show_every_shape_of_two_hands(&of_game(&ENTRIES, TWO));
    three_hands::show_every_shape(&of_game(&ENTRIES, THREE));
    // The call of `info` is about both games, and it cannot fail.
    let info = ENTRIES
        .iter()
        .filter(|(_, entry)| entry["method"] == "info");
    assert!(info.clone().count() > 0);
    assert!(info.clone().all(|(_, entry)| entry["error"].is_null()));
}

/// Holds the calls of the two-hand game to what they are there for.
fn show_every_shape_of_two_hands(entries: &[&Value]) {
    let results = || {
        entries
            .iter()
            .filter_map(|entry| entry.get("result").map(|result| (*entry, result)))
    };

    // Every kind of hint, and a step of every technique.
    let hints = || results().filter(|(entry, _)| entry["method"] == "hint");
    let kinds: BTreeSet<&str> = hints()
        .filter_map(|(_, hint)| hint["kind"].as_str())
        .collect();
    assert_eq!(kinds, set(["mistakes", "solved", "step", "stuck"]));
    let techniques: BTreeSet<&str> = hints()
        .filter_map(|(_, hint)| hint["step"]["technique"].as_str())
        .collect();
    assert_eq!(techniques, set(Technique::LADDER.map(Technique::name)));

    // Every kind of reason, of witness, of contradiction and of a broken
    // rule at the end of a chain.
    let reasons = set([
        "pair",
        "sandwich",
        "sign",
        "quota-full",
        "equal-pair-capped",
        "equal-pair-quota",
        "cross-pair-count",
        "last-one",
        "last-pair",
        "group-count",
        "balanced-block",
        "line-enumeration",
        "rectangle",
        "what-if",
    ]);
    let top: BTreeSet<&str> = hints()
        .filter_map(|(_, hint)| hint["step"]["reason"]["kind"].as_str())
        .collect();
    assert_eq!(top, reasons);
    // A count of groups with every kind of group: a pair of `x`, a pair
    // beside a cell with the other hand, and three empty cells in a row.
    for groups in ["pairs", "capped", "triples"] {
        let shown = hints().any(|(_, hint)| {
            let reason = &hint["step"]["reason"];
            reason["kind"] == "group-count"
                && reason[groups]
                    .as_array()
                    .is_some_and(|list| !list.is_empty())
        });
        assert!(shown, "{groups}");
    }
    // The other hand is beside the two cells of such a pair and between them.
    let capped = hints().filter_map(|(_, hint)| hint["step"]["reason"]["capped"].as_array());
    let apart: BTreeSet<u64> = capped
        .flatten()
        .map(|pair| {
            let at = |cell: usize| {
                let place = |axis: &str| pair["cells"][cell][axis].as_u64().expect("a number");
                place("row") + place("col")
            };
            at(1) - at(0)
        })
        .collect();
    assert_eq!(apart, BTreeSet::from([1, 2]));
    // A rectangle with every kind of side, with both relations and with one,
    // two and three ways for its line; a count with and without a pair, and a
    // list of two and of three ways.
    let rectangles = || {
        let reasons = hints().map(|(_, hint)| &hint["step"]["reason"]);
        reasons.filter(|reason| reason["kind"] == "rectangle")
    };
    let relations: BTreeSet<&str> = rectangles()
        .filter_map(|reason| reason["relation"].as_str())
        .collect();
    assert_eq!(relations, set(["differ", "same"]));
    let ways = |reason: &Value| reason["total"].as_u64();
    let left: BTreeSet<u64> = rectangles().filter_map(ways).collect();
    assert_eq!(left, BTreeSet::from([1, 2, 3]));
    let mut kinds = BTreeSet::new();
    let mut paired = BTreeSet::new();
    let mut listed = BTreeSet::new();
    for side in rectangles().flat_map(|reason| reason["sides"].as_array().expect("three sides")) {
        let why = &side["why"];
        let kind = why["kind"].as_str().expect("a kind");
        kinds.insert(kind);
        match kind {
            "count" => paired.extend(why["pairs"].as_array().map(|pairs| !pairs.is_empty())),
            "list" => listed.extend(ways(why)),
            _ => {}
        }
    }
    assert_eq!(kinds, set(["count", "equal-pair", "list", "sign"]));
    assert_eq!(paired, BTreeSet::from([false, true]));
    assert_eq!(listed, BTreeSet::from([2, 3]));
    // Inside the chains, a move of every technique that a what-if follows:
    // the first nine of the ladder and no other.
    let followed = set(Technique::LADDER[..9]
        .iter()
        .map(|technique| technique.name()));
    let mut links = BTreeSet::new();
    for (_, hint) in hints() {
        for link in hint["step"]["reason"]["chain"]
            .as_array()
            .into_iter()
            .flatten()
        {
            links.extend(link["reason"]["kind"].as_str());
        }
    }
    assert_eq!(links, followed);
    assert_eq!(found(entries, "witness", "kind"), set(["sign", "triple"]));
    assert_eq!(
        found(entries, "contradiction", "kind"),
        set(["conflict", "rule"])
    );
    assert_eq!(
        found(entries, "violation", "kind"),
        set(["quota", "sign", "triple"])
    );

    // Puzzles of every size, style and difficulty that the engine offers.
    let puzzles = || results().filter(|(entry, _)| entry["method"] == "generate");
    let sizes: BTreeSet<u64> = puzzles()
        .filter_map(|(_, result)| result["puzzle"]["size"].as_u64())
        .collect();
    assert_eq!(sizes, BTreeSet::from([4, 6, 8, 10, 12]));
    let styles: BTreeSet<&str> = puzzles()
        .filter_map(|(_, result)| result["style"].as_str())
        .collect();
    assert_eq!(styles, set(Style::ALL.map(Style::name)));
    let targets: BTreeSet<&str> = puzzles()
        .filter_map(|(entry, _)| entry["params"]["difficulty"].as_str())
        .collect();
    assert_eq!(targets, set(Difficulty::ALL.map(Difficulty::name)));
    assert!(puzzles().any(|(entry, _)| entry["params"].get("difficulty").is_none()));
    assert!(puzzles().any(|(_, result)| result["stats"]["attempts"] != 1));

    // The solution of a puzzle of every size, as the rows of the board.
    let solved: BTreeSet<usize> = results()
        .filter(|(entry, _)| entry["method"] == "solve")
        .filter_map(|(_, rows)| rows.as_array().map(Vec::len))
        .collect();
    assert_eq!(solved, BTreeSet::from([4, 6, 8, 10, 12]));

    // An error of every code that a caller can provoke, for each method
    // that can fail with it.
    assert_eq!(
        codes(entries, "generate"),
        names(&[ErrorCode::InvalidRequest, ErrorCode::Unsupported])
    );
    for method in ["hint", "solve"] {
        assert_eq!(
            codes(entries, method),
            names(&[
                ErrorCode::InvalidRequest,
                ErrorCode::NoSolution,
                ErrorCode::NotUnique,
            ]),
            "{method}"
        );
    }
}
