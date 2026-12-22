//! Prints the steps of the logic solver for every puzzle of a file as lines
//! of JSON, or compares them with such lines from elsewhere.
//!
//! ```bash
//! cargo run --release -p guchopa-solver --example step_lines -- <puzzles>
//! cargo run --release -p guchopa-solver --example step_lines -- <puzzles> <lines>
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
//! With `<lines>`, a file with such lines or `-` for standard input, nothing
//! of this is printed. The lines are compared with those of the solver, as
//! JSON values and as text, and the first few puzzles with a difference are
//! shown. This is how another implementation of the same definition is held
//! against the solver on puzzles that are not part of the repository. The
//! exit status is 0 only when every puzzle has the same steps.

use std::fmt::Write as _;
use std::io::{self, Read as _, Write as _};
use std::process::ExitCode;
use std::{env, fs};

use guchopa_core::Puzzle;
use guchopa_solver::logic::LogicSolver;
use serde_json::{Value, json};

/// How many puzzles with a difference are shown.
const SHOWN: usize = 5;

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let result = match arguments.as_slice() {
        [puzzles] => print_lines(puzzles).map(|()| true),
        [puzzles, lines] => compare(puzzles, lines),
        _ => Err("usage: step_lines <puzzles> [<lines>]".to_owned()),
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
