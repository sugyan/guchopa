//! Helpers for the tests of the words: puzzles from text, and the words
//! for a step line by line.

use guchopa_core::{Board, Cell, Hand, Hands, Puzzle};
use guchopa_solver::logic::{
    Action, Difficulty, Hint, LogicConfig, LogicSolver, Marks, Step, Technique,
};

use super::hint_text;
use super::reader::Reader;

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

/// The what-if on the board that `text` draws, on which the simple techniques
/// find nothing. A solver that lists no way to complete a line finds no
/// `rectangle` either, which could come before the what-if.
pub(super) fn first_what_if(text: &str) -> Step {
    let puzzle = puzzle(text);
    let solver = LogicSolver::new(LogicConfig {
        max_completions: 0,
        ..LogicConfig::default()
    });
    let step = solver.next_step(&puzzle, puzzle.givens());
    let step = step.unwrap().expect("the board has a step");
    assert_eq!(step.technique.difficulty(), Difficulty::Master);
    step
}

/// The words for the [what-if](first_what_if) on the board that `text` draws,
/// line by line.
pub(super) fn told_what_if(text: &str) -> Vec<String> {
    told_of(text, first_what_if(text))
}

/// The words for the step of `technique` on the board that `text` draws that
/// does something to the cell in `row` and `col`, line by line. It need not
/// be the first step of the board. The `notes` are those of a player, as the
/// tool reads them, or nothing.
pub(super) fn told_by(
    technique: Technique,
    (row, col): (u8, u8),
    text: &str,
    notes: &str,
) -> Vec<String> {
    let wanted = |step: &Step| {
        let mut cells = step.actions.iter().map(|action| action.cell());
        step.technique == technique && cells.any(|cell| cell == Cell::new(row, col))
    };
    told_where(wanted, text, notes)
}

/// The words for the first step on the board that `text` draws, with the
/// `notes` of a player or nothing, for which `wanted` holds, line by line.
pub(super) fn told_where(wanted: impl Fn(&Step) -> bool, text: &str, notes: &str) -> Vec<String> {
    let puzzle = puzzle(text);
    let mut board = Board::new(puzzle.givens().clone());
    if !notes.is_empty() {
        crate::notes::read(notes, &mut board).expect("the notes fit the board");
    }
    let solver = LogicSolver::default();
    let steps = solver.instances_with_marks(&puzzle, board.cells(), &shown(&board));
    let step = steps.unwrap().into_iter().find(wanted);
    told_on(&puzzle, &board, step.expect("the board has such a step"))
}

/// The words for the first step on the board that `text` draws for a player
/// with these `notes`, line by line.
pub(super) fn told_next(text: &str, notes: &str) -> Vec<String> {
    let puzzle = puzzle(text);
    let mut board = Board::new(puzzle.givens().clone());
    crate::notes::read(notes, &mut board).expect("the notes fit the board");
    let solver = LogicSolver::default();
    let step = solver.next_step_with_marks(&puzzle, board.cells(), &shown(&board));
    let step = step.unwrap().expect("the board has a step");
    told_on(&puzzle, &board, step)
}

/// The hands that the notes of `board` show as ruled out: those that a note
/// does not hold.
pub(super) fn shown(board: &Board) -> Marks {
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

/// The words for `step` as a hint on the board that `text` draws, line
/// by line.
pub(super) fn told_of(text: &str, step: Step) -> Vec<String> {
    let puzzle = puzzle(text);
    let board = Board::new(puzzle.givens().clone());
    told_on(&puzzle, &board, step)
}

/// The words for `step` as a hint for `board`, line by line. What they say
/// about a board of the three-hand game is held to it.
fn told_on(puzzle: &Puzzle, board: &Board, step: Step) -> Vec<String> {
    let hint = Hint::Step(step.clone());
    let told = hint_text(puzzle, board, &hint);
    if puzzle.rules().hands == Hands::Three {
        let read = Reader::default().read(puzzle, board, None, &step, &told);
        read.unwrap_or_else(|error| panic!("{error}"));
    }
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
