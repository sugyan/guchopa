//! Prints the steps of the logic solver for every puzzle of a file, or its
//! hints for the boards of another one, as lines of JSON, or compares them
//! with such lines from elsewhere.
//!
//! ```bash
//! cargo run --release -p guchopa-solver --example step_lines -- <puzzles> [<lines>]
//! cargo run --release -p guchopa-solver --example step_lines -- --hints <puzzles> <boards> [<lines>]
//! ```
//!
//! The file `<puzzles>` holds any number of puzzles of either game in the
//! text format of `guchopa-core`; lines outside of their frames are skipped.
//! Every step is a line
//!
//! ```text
//! {"puzzle":0,"index":0,"step":{"technique":...,"actions":[...],"reason":{...}}}
//! ```
//!
//! with the number of the puzzle and of the step, both from 0, and every
//! puzzle ends with a line
//!
//! ```text
//! {"puzzle":0,"steps":21,"solved":true,"difficulty":"easy"}
//! ```
//!
//! A puzzle is solved when the steps lead to a solution. On one without a
//! solution they can fill the board all the same, which then breaks a rule:
//! `solved` is `false` and `difficulty` is `null` there.
//!
//! With `<lines>`, a file with such lines or `-` for standard input, nothing
//! of this is printed. The lines are compared with those of the solver, as
//! JSON values and as text, and the first few puzzles with a difference are
//! shown. This is how another implementation of the same definition is held
//! against the solver on puzzles that are not part of the repository. The
//! exit status is 0 only when every puzzle has the same steps.
//!
//! With `--hints`, every line of the file `<boards>` asks for one hint:
//!
//! ```text
//! 0 ...SS./..P.../....../....../....../....RR 1,4:PS;2,0:R
//! ```
//!
//! It has the number of the puzzle, the rows of the board with the givens and
//! the entries of the player as letters, and the notes, each as the row and
//! the column of a cell, counted from 0, with the hands that it holds. The
//! notes can be left out or be a `-`. The answer is a line with the hint, or
//! with the error of the engine contract:
//!
//! ```text
//! {"kind":"solved"}
//! {"error":{"code":"not-unique","message":"the puzzle has more than one solution"}}
//! ```
//!
//! They are compared in the same way, one line with the other; of an error
//! only the code counts.

use std::fmt::Write as _;
use std::io::{self, Read as _, Write as _};
use std::process::ExitCode;
use std::{env, fs};

use guchopa_core::{Board, Cell, Grid, Hand, HandSet, MAX_SIZE, Puzzle};
use guchopa_solver::logic::{HintError, LogicSolver};
use serde_json::{Value, json};

/// How many puzzles or boards with a difference are shown.
const SHOWN: usize = 5;

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        ["--hints", puzzles, boards] => print_hints(puzzles, boards).map(|()| true),
        ["--hints", puzzles, boards, lines] => compare_hints(puzzles, boards, lines),
        [puzzles] => print_lines(puzzles).map(|()| true),
        [puzzles, lines] => compare(puzzles, lines),
        _ => Err("usage: step_lines <puzzles> [<lines>]\n       \
                  step_lines --hints <puzzles> <boards> [<lines>]"
            .to_owned()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("step_lines: {message}");
            ExitCode::from(2)
        }
    }
}

/// Reads a file, or standard input for `-`.
fn read(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut text = String::new();
        let read = io::stdin().read_to_string(&mut text);
        read.map(|_| text)
            .map_err(|error| format!("standard input: {error}"))
    } else {
        fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
    }
}

/// The puzzles of `text`: from a line that opens a frame to the one that
/// closes it, with the line that names the hands if there is one before it.
fn puzzles(text: &str) -> Result<Vec<Puzzle>, String> {
    let mut puzzles = Vec::new();
    let mut hands = "";
    let mut frame: Option<String> = None;
    for (number, line) in (1..).zip(text.lines()) {
        let line = line.trim();
        let edge = line.starts_with('+');
        if let Some(drawn) = &mut frame {
            let _ = writeln!(drawn, "{line}");
            if edge {
                let puzzle = drawn.parse().map_err(|error| {
                    format!("the puzzle that ends in line {number} is none: {error}")
                })?;
                puzzles.push(puzzle);
                frame = None;
                hands = "";
            }
        } else if edge {
            frame = Some(format!("{hands}\n{line}\n"));
        } else if line.starts_with("hands=") {
            hands = line;
        }
    }
    match frame {
        Some(_) => Err("the last puzzle has no lower edge".to_owned()),
        None => Ok(puzzles),
    }
}

/// The lines of the puzzle with the number `index`: its steps and its end.
fn lines_of(solver: &LogicSolver, index: usize, puzzle: &Puzzle) -> Vec<String> {
    let result = solver
        .solve_with_difficulty(puzzle)
        .expect("the solver knows both games");
    let mut lines = Vec::with_capacity(result.steps.len() + 1);
    for (number, step) in result.steps.iter().enumerate() {
        let step = serde_json::to_string(step).expect("a step can be written");
        lines.push(format!(
            r#"{{"puzzle":{index},"index":{number},"step":{step}}}"#
        ));
    }
    lines.push(format!(
        r#"{{"puzzle":{index},"steps":{},"solved":{},"difficulty":{}}}"#,
        result.steps.len(),
        result.solution.is_some(),
        json!(result.difficulty)
    ));
    lines
}

fn print_lines(path: &str) -> Result<(), String> {
    let puzzles = puzzles(&read(path)?).map_err(|error| format!("{path}: {error}"))?;
    let solver = LogicSolver::default();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (index, puzzle) in puzzles.iter().enumerate() {
        for line in lines_of(&solver, index, puzzle) {
            writeln!(out, "{line}").map_err(|error| format!("standard output: {error}"))?;
        }
    }
    out.flush()
        .map_err(|error| format!("standard output: {error}"))
}

/// Compares the lines of the solver with those of the file `lines` and
/// returns whether every puzzle has the same ones.
fn compare(path: &str, lines: &str) -> Result<bool, String> {
    let puzzles = puzzles(&read(path)?).map_err(|error| format!("{path}: {error}"))?;
    let text = read(lines)?;
    let mut others: Vec<Vec<(&str, Value)>> = vec![Vec::new(); puzzles.len()];
    for (number, line) in (1..).zip(text.lines()) {
        let value: Value = serde_json::from_str(line)
            .map_err(|error| format!("line {number} of {lines} is no JSON: {error}"))?;
        let index = value["puzzle"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok());
        let of_puzzle = index.and_then(|index| others.get_mut(index));
        let of_puzzle = of_puzzle
            .ok_or_else(|| format!("line {number} of {lines} is of no puzzle of {path}"))?;
        of_puzzle.push((line, value));
    }

    let solver = LogicSolver::default();
    let (mut steps, mut same_text, mut equal, mut shorter, mut different) = (0, 0, 0, 0, 0);
    for (index, puzzle) in puzzles.iter().enumerate() {
        let own = lines_of(&solver, index, puzzle);
        let other = &others[index];
        let agree = |at: usize| {
            other.get(at).is_some_and(|(text, value)| {
                own[at] == *text
                    || serde_json::from_str::<Value>(&own[at]).ok().as_ref() == Some(value)
            })
        };
        let shared = (0..own.len()).take_while(|&at| agree(at)).count();
        same_text += (0..shared).filter(|&at| own[at] == other[at].0).count();
        steps += own.len() - 1;
        if shared == own.len() && other.len() == own.len() {
            equal += 1;
        } else {
            // The solver stopped, and the other list agrees up to there.
            let stops = shared == own.len() - 1 && other.len() > own.len();
            if stops {
                shorter += 1;
            } else {
                different += 1;
            }
            if shorter + different <= SHOWN {
                let kind = if stops { "ends" } else { "differs" };
                let here = own.get(shared).map_or("(no line)", String::as_str);
                let there = other.get(shared).map_or("(no line)", |(text, _)| text);
                println!("puzzle {index} {kind} at line {shared}:");
                println!("  here:  {here}\n  there: {there}");
            }
        }
    }
    println!(
        "{} puzzles, {steps} steps: {equal} equal, {shorter} equal up to where the solver \
         stops here, {different} different; {same_text} lines are the same text",
        puzzles.len()
    );
    Ok(equal == puzzles.len())
}

/// The answers of the solver to the requests of `boards` for the puzzles of
/// `puzzles`, both the names of files, one line for each.
fn hints(puzzles: &str, boards: &str) -> Result<Vec<String>, String> {
    let known = self::puzzles(&read(puzzles)?).map_err(|error| format!("{puzzles}: {error}"))?;
    let solver = LogicSolver::default();
    let mut answers = Vec::new();
    for (number, line) in (1..).zip(read(boards)?.lines()) {
        let mut parts = line.split_whitespace();
        let (index, rows, notes) = (parts.next(), parts.next(), parts.next());
        let puzzle = index
            .and_then(|index| index.parse().ok())
            .and_then(|index: usize| known.get(index));
        let (Some(puzzle), Some(rows)) = (puzzle, rows) else {
            return Err(format!(
                "line {number} of {boards} is no board of a puzzle of {puzzles}"
            ));
        };
        answers.push(answer(&solver, puzzle, rows, notes.unwrap_or("-")));
    }
    Ok(answers)
}

/// The hint for a board, or the error, as a line of JSON.
fn answer(solver: &LogicSolver, puzzle: &Puzzle, rows: &str, notes: &str) -> String {
    let refused = |code: &str, message: String| {
        json!({ "error": { "code": code, "message": message } }).to_string()
    };
    let board = match board(rows, notes) {
        Ok(board) => board,
        Err(message) => return refused("invalid-request", message),
    };
    match solver.hint(puzzle, &board) {
        Ok(hint) => serde_json::to_string(&hint).expect("a hint can be written"),
        Err(error) => {
            let code = match error {
                HintError::Unsupported(_) => "unsupported",
                HintError::InvalidBoard(_) => "invalid-request",
                HintError::NoSolution => "no-solution",
                HintError::NotUnique => "not-unique",
            };
            refused(code, error.to_string())
        }
    }
}

/// The hand of a letter, or `None` for a letter of no hand.
fn hand(letter: char) -> Option<Hand> {
    Hand::ALL.into_iter().find(|hand| hand.letter() == letter)
}

/// The board with the hands of `rows` and with `notes`, if they fit together.
fn board(rows: &str, notes: &str) -> Result<Board, String> {
    let rows: Vec<Vec<char>> = rows.split('/').map(|row| row.chars().collect()).collect();
    let size = rows.len();
    let n = u8::try_from(size).ok().filter(|&n| n <= MAX_SIZE);
    let (Some(n), true) = (n, rows.iter().all(|row| row.len() == size)) else {
        return Err("the board is no square of a known size".to_owned());
    };
    let mut cells = Grid::new(n);
    for (cell, &letter) in Cell::all(n).zip(rows.iter().flatten()) {
        if letter != '.' {
            let hand = hand(letter).ok_or("the board has a letter that is no hand")?;
            cells.set(cell, Some(hand));
        }
    }
    let mut board = Board::new(cells);
    for note in notes.split(';').filter(|note| !matches!(*note, "" | "-")) {
        let (cell, hands) = note.split_once(':').ok_or("a note has no hands")?;
        let (row, col) = cell.split_once(',').ok_or("a note has no cell")?;
        let number = |text: &str| text.parse().map_err(|_| "a note has no cell");
        let cell = Cell::new(number(row)?, number(col)?);
        if !cell.is_inside(n) {
            return Err("a note lies outside the board".to_owned());
        }
        let mut set = HandSet::EMPTY;
        for letter in hands.chars() {
            set.insert(hand(letter).ok_or("a note has a letter that is no hand")?);
        }
        board.set_note(cell, set);
    }
    Ok(board)
}

fn print_hints(puzzles: &str, boards: &str) -> Result<(), String> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for answer in hints(puzzles, boards)? {
        writeln!(out, "{answer}").map_err(|error| format!("standard output: {error}"))?;
    }
    out.flush()
        .map_err(|error| format!("standard output: {error}"))
}

/// Compares the answers of the solver with those of the file `lines` and
/// returns whether they are the same.
fn compare_hints(puzzles: &str, boards: &str, lines: &str) -> Result<bool, String> {
    let own = hints(puzzles, boards)?;
    let text = read(lines)?;
    let others: Vec<&str> = text.lines().collect();
    if own.len() != others.len() {
        return Err(format!(
            "{boards} has {} boards and {lines} {} answers",
            own.len(),
            others.len()
        ));
    }
    let (mut same_text, mut errors, mut different) = (0, 0, 0);
    for (number, (own, other)) in (1..).zip(own.iter().zip(others)) {
        let [here, there] = [own.as_str(), other]
            .map(|line| serde_json::from_str::<Value>(line).unwrap_or(Value::Null));
        let code = |value: &Value| value["error"]["code"].clone();
        let is_error = code(&here) != Value::Null;
        errors += usize::from(is_error);
        same_text += usize::from(own == other);
        if own != other && here != there && !(is_error && code(&here) == code(&there)) {
            different += 1;
            if different <= SHOWN {
                println!("the answer {number} differs:\n  here:  {own}\n  there: {other}");
            }
        }
    }
    println!(
        "{} boards, {errors} of them refused: {different} different; {same_text} lines are the \
         same text",
        own.len()
    );
    Ok(different == 0)
}
