//! The words of the tool for hints and for the steps of the logic solver.
//!
//! A hint is told the way a person would tell it to another: where to
//! look, what is there, and what follows. Rows, columns and the cells of a
//! line are counted from 1, and inside a sentence about one line a cell is
//! named by what tells it apart there: its column in a row, its row in a
//! column. Every text that a hint can show is in this module and the ones
//! below it.
//!
//! # What is where
//!
//! - This module: what the commands ask for. A hint starts with the name of
//!   its technique and the tier, and the module of the game says the rest.
//! - [`two_hands`] and [`three_hands`]: what each reason of the game rests
//!   on, and what follows. The two games share no reason but `sign` and the
//!   what-if, and these too are told in the words of the game.
//! - [`what_if`]: the frame of a what-if, in which a game tells its
//!   deductions and its contradictions.
//! - [`words`]: the names of cells and lines, and the small words.
//! - `reader`, for the tests: a reader who holds the words for a step of the
//!   three-hand game to its board.

use guchopa_core::{Board, Cell, Hands, Line, Puzzle};
use guchopa_solver::logic::{Action, Hint, Reason, Step, Technique, chain_length};

mod three_hands;
mod two_hands;
mod what_if;
mod words;

#[cfg(test)]
mod reader;
#[cfg(test)]
mod testing;

use words::cell_name;

/// What `guchopa hint` prints for `hint`, a hint for `board`, which is a
/// board of `puzzle`. The text has one or more lines and no line break at
/// its end.
pub fn hint_text(puzzle: &Puzzle, board: &Board, hint: &Hint) -> String {
    match hint {
        Hint::Mistakes { cells } => {
            let names: Vec<String> = cells.iter().map(|&cell| cell_name(cell)).collect();
            let count = match names.len() {
                1 => String::from("1 entry is"),
                count => format!("{count} entries are"),
            };
            format!("{count} wrong: {}.", names.join("; "))
        }
        Hint::Step(step) => step_text(puzzle, board, step),
        Hint::Solved => String::from("The board is solved."),
        Hint::Stuck => String::from("No technique finds a step on this board."),
    }
}

/// One step in full: the technique with its tier, what the step rests on
/// and what follows.
fn step_text(puzzle: &Puzzle, board: &Board, step: &Step) -> String {
    let technique = step.technique;
    let mut text = format!("{technique} ({})", technique.difficulty());
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        text += &match chain_length(chain, contradiction) {
            // The assumed hand breaks a rule by itself.
            0 => String::from(", a chain without a deduction"),
            1 => String::from(", a chain of 1 deduction"),
            count => format!(", a chain of {count} deductions"),
        };
    }
    text.push('\n');
    text + &match puzzle.rules().hands {
        Hands::Two => two_hands::step_text(puzzle, step),
        Hands::Three => three_hands::step_text(puzzle, board, step),
    }
}

/// One step on one line, for a list of steps of a game: its number, the
/// technique, what it does and the length of the chain of a what-if. A hand
/// that goes into a cell is written `r2c3=P`, and one that is ruled out there
/// `r2c3!=P`.
pub fn step_line(hands: Hands, number: usize, step: &Step) -> String {
    let width = name_width(hands);
    let mut text = format!("{number:>3}  {:<width$}", step.technique);
    for action in &step.actions {
        let Cell { row, col } = action.cell();
        let (row, col) = (usize::from(row) + 1, usize::from(col) + 1);
        let relation = match action {
            Action::Place { .. } => "=",
            Action::Eliminate { .. } => "!=",
        };
        let letter = action.hand().letter();
        text += &format!(" r{row}c{col}{relation}{letter}");
    }
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        text += &format!("  (chain of {})", chain_length(chain, contradiction));
    }
    text
}

/// The line that a reason is about. A what-if is about no line; its cell
/// is named by its row.
fn line_of(reason: &Reason) -> Line {
    match reason {
        Reason::Pair { line, .. }
        | Reason::Sandwich { line, .. }
        | Reason::QuotaFull { line, .. }
        | Reason::EqualPairCapped { line, .. }
        | Reason::EqualPairQuota { line, .. }
        | Reason::CrossPairCount { line, .. }
        | Reason::LastOne { line, .. }
        | Reason::LastPair { line, .. }
        | Reason::GroupCount { line, .. }
        | Reason::BalancedBlock { line, .. }
        | Reason::LineEnumeration { line, .. }
        | Reason::Rectangle { line, .. }
        | Reason::LastPlace { line, .. }
        | Reason::LineCount { line, .. }
        | Reason::HandFit { line, .. }
        | Reason::LineFit { line, .. } => *line,
        Reason::Sign { edge, .. } => edge.line(),
        Reason::LastHand { cell, .. } | Reason::WhatIf { cell, .. } => Line::Row(cell.row),
    }
}

/// The techniques of a game in the order of its ladder.
fn ladder(hands: Hands) -> &'static [Technique] {
    match hands {
        Hands::Two => &Technique::LADDER,
        Hands::Three => &Technique::THREE_HAND_LADDER,
    }
}

/// The length of the longest name of a technique of a game, for a list in
/// which the names stand in a column.
pub fn name_width(hands: Hands) -> usize {
    let names = ladder(hands).iter().map(|technique| technique.name().len());
    names.max().unwrap_or(0)
}

/// The techniques of a game with the number of steps that each made in
/// `steps`, in the order of the ladder. A technique without a step is left
/// out.
pub fn technique_counts(hands: Hands, steps: &[Step]) -> Vec<(Technique, usize)> {
    ladder(hands)
        .iter()
        .map(|&technique| {
            let made = steps.iter().filter(|step| step.technique == technique);
            (technique, made.count())
        })
        .filter(|&(_, count)| count > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_solver::logic::LogicSolver;

    use super::testing::{place, puzzle};
    use super::*;

    #[test]
    fn the_other_hints_are_one_sentence() {
        let puzzle = puzzle(
            "
            +---------+
            | .=. . . |
            |         |
            | .xR . . |
            |         |
            | . . . . |
            |       x |
            | P . . . |
            +---------+",
        );
        let mut board = Board::new(puzzle.givens().clone());
        let one = Hint::Mistakes {
            cells: vec![Cell::new(0, 3)],
        };
        assert_eq!(
            hint_text(&puzzle, &board, &one),
            "1 entry is wrong: row 1, column 4."
        );
        let three = Hint::Mistakes {
            cells: vec![Cell::new(0, 3), Cell::new(1, 0), Cell::new(3, 2)],
        };
        assert_eq!(
            hint_text(&puzzle, &board, &three),
            "3 entries are wrong: row 1, column 4; row 2, column 1; row 4, column 3."
        );
        assert_eq!(
            hint_text(&puzzle, &board, &Hint::Solved),
            "The board is solved."
        );
        assert_eq!(
            hint_text(&puzzle, &board, &Hint::Stuck),
            "No technique finds a step on this board."
        );

        // The hints of the solver come out the same way.
        board.set(Cell::new(0, 3), Some(R));
        let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
        assert_eq!(hint, one);
        board.set(Cell::new(0, 3), Some(P));
        let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
        assert!(hint_text(&puzzle, &board, &hint).starts_with("sign (easy)\n"));
    }
    #[test]
    fn the_lists_of_a_game_go_by_its_own_ladder() {
        let step = |technique, actions: &[Action]| Step {
            technique,
            actions: actions.to_vec(),
            reason: Reason::LastPlace {
                line: Line::Row(1),
                hand: P,
                cells: vec![],
                blocked: vec![],
            },
        };
        let ruled_out = Action::Eliminate {
            cell: Cell::new(1, 2),
            hand: P,
        };
        let steps = [
            step(Technique::LineFit, &[ruled_out, place(1, 4, R)]),
            step(Technique::Sign, &[place(1, 11, P)]),
            step(Technique::LongLineFit, &[place(1, 2, P)]),
            step(Technique::LineFit, &[ruled_out]),
        ];
        assert_eq!(
            technique_counts(Hands::Three, &steps),
            [
                (Technique::Sign, 1),
                (Technique::LineFit, 2),
                (Technique::LongLineFit, 1)
            ]
        );
        // A hand that is ruled out cannot be taken for one that is placed.
        assert_eq!(
            step_line(Hands::Three, 7, &steps[0]),
            "  7  line-fit           r2c3!=P r2c5=R"
        );
        assert_eq!(
            step_line(Hands::Three, 12, &steps[2]),
            " 12  long-line-fit      r2c3=P"
        );
        assert_eq!(name_width(Hands::Two), "equal-pair-capped".len());
        assert_eq!(name_width(Hands::Three), "chained-last-place".len());
    }
}
