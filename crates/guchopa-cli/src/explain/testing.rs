//! Helpers for the tests of the words: puzzles from text, and the words
//! for a step line by line.

use guchopa_core::{Board, Cell, Hand, Puzzle};
use guchopa_solver::logic::{Action, Hint, LogicSolver, Step, Technique};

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

/// The words for the first step on the board that `text` draws, line by
/// line.
pub(super) fn told(text: &str) -> Vec<String> {
    told_of(text, first_step(text))
}

/// The words for the step of `technique` on the board that `text` draws that
/// does something to the cell in `row` and `col`, line by line. It need not
/// be the first step of the board.
pub(super) fn told_by(technique: Technique, (row, col): (u8, u8), text: &str) -> Vec<String> {
    let puzzle = puzzle(text);
    let steps = LogicSolver::default().instances(&puzzle, puzzle.givens());
    let wanted = |step: &Step| {
        let mut cells = step.actions.iter().map(|action| action.cell());
        step.technique == technique && cells.any(|cell| cell == Cell::new(row, col))
    };
    let step = steps.unwrap().into_iter().find(wanted);
    told_of(text, step.expect("the board has such a step"))
}

/// The words for `step` as a hint on the board that `text` draws, line
/// by line.
pub(super) fn told_of(text: &str, step: Step) -> Vec<String> {
    let puzzle = puzzle(text);
    let board = Board::new(puzzle.givens().clone());
    let told = hint_text(&puzzle, &board, &Hint::Step(step));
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
