//! Helpers for the tests of the words: puzzles from text, and the words
//! for a step line by line.

use guchopa_core::{Cell, Hand, Puzzle};
use guchopa_solver::logic::{Action, Hint, LogicSolver, Step};

use super::hint_text;

pub(super) fn puzzle(text: &str) -> Puzzle {
    text.parse().expect("the text draws a puzzle")
}

/// The step that the solver takes first on the board that `text`
/// draws, where every hand counts as placed.
pub(super) fn first_step(text: &str) -> Step {
    let puzzle = puzzle(text);
    let step = LogicSolver::default().next_step(&puzzle, puzzle.givens());
    step.unwrap().expect("the board has a step")
}

/// The words for the first step on the board that `text` draws, line
/// by line.
pub(super) fn told(text: &str) -> Vec<String> {
    let hint = Hint::Step(first_step(text));
    let told = hint_text(&puzzle(text), &hint);
    told.lines().map(String::from).collect()
}

/// The words for `step` as a hint on the board that `text` draws, line
/// by line.
pub(super) fn told_of(text: &str, step: Step) -> Vec<String> {
    let told = hint_text(&puzzle(text), &Hint::Step(step));
    told.lines().map(String::from).collect()
}

pub(super) fn place(row: u8, col: u8, hand: Hand) -> Action {
    Action::Place {
        cell: Cell::new(row, col),
        hand,
    }
}

/// An empty board of size `n`. The tests of the `group-count` tell
/// steps on it that they build by hand: the words of that reason need
/// the size of the board only.
pub(super) fn empty(n: usize) -> String {
    let frame = format!("+{}+", "-".repeat(2 * n + 1));
    let cells = format!("| {} |", vec!["."; n].join(" "));
    let between = format!("| {} |", " ".repeat(2 * n - 1));
    let mut lines = vec![frame.clone()];
    for row in 0..n {
        if row > 0 {
            lines.push(between.clone());
        }
        lines.push(cells.clone());
    }
    lines.push(frame);
    lines.join("\n")
}
