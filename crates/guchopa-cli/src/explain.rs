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

use guchopa_core::{Cell, Hands, Line, Puzzle};
use guchopa_solver::logic::{Action, Hint, Reason, Step, Technique, chain_length};

mod three_hands;
mod two_hands;
mod what_if;
mod words;

#[cfg(test)]
mod testing;

use words::{cell_name, line_name, places};

/// What `guchopa hint` prints for `hint`, a hint for a board of `puzzle`.
/// The text has one or more lines and no line break at its end.
pub fn hint_text(puzzle: &Puzzle, hint: &Hint) -> String {
    match hint {
        Hint::Mistakes { cells } => {
            let names: Vec<String> = cells.iter().map(|&cell| cell_name(cell)).collect();
            let count = match names.len() {
                1 => String::from("1 entry is"),
                count => format!("{count} entries are"),
            };
            format!("{count} wrong: {}.", names.join("; "))
        }
        Hint::Step(step) => step_text(puzzle, step),
        Hint::Solved => String::from("The board is solved."),
        Hint::Stuck => String::from("No technique finds a step on this board."),
    }
}

/// One step in full: the technique with its tier, what the step rests on
/// and what follows.
fn step_text(puzzle: &Puzzle, step: &Step) -> String {
    let technique = step.technique;
    let mut text = format!("{technique} ({})", technique.difficulty());
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        text += &match chain_length(chain, contradiction) {
            1 => String::from(", a chain of 1 deduction"),
            count => format!(", a chain of {count} deductions"),
        };
    }
    text.push('\n');
    text + &match puzzle.rules().hands {
        Hands::Two => two_hands::step_text(puzzle, step),
        Hands::Three => three_hands::step_text(step),
    }
}

/// One step on one line, for a list of steps: its number, the technique,
/// the cells with the hands that go into them, such as `r2c3=P`, and the
/// length of the chain of a what-if.
pub fn step_line(number: usize, step: &Step) -> String {
    let mut text = format!("{number:>3}  {:<17}", step.technique);
    for action in &step.actions {
        let Cell { row, col } = action.cell();
        let (row, col) = (usize::from(row) + 1, usize::from(col) + 1);
        let relation = match action {
            Action::Place { .. } => '=',
            Action::Eliminate { .. } => '!',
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
        | Reason::LastPlace { line, .. }
        | Reason::LineCount { line, .. }
        | Reason::HandFit { line, .. }
        | Reason::LineFit { line, .. } => *line,
        Reason::Sign { edge, .. } => edge.line(),
        Reason::LastHand { cell, .. } | Reason::WhatIf { cell, .. } => Line::Row(cell.row),
    }
}

/// The cells and hands of `actions`, which all lie in `line`, as the main
/// part of a sentence: `row 2, column 3 is paper` for a single cell, and
/// `in row 2, columns 1 and 4 are paper and column 3 is not rock` for
/// several, where cells that take or that lose the same hand stand
/// together.
fn placements(line: Line, actions: &[Action]) -> String {
    let told = |action: &Action| match action {
        Action::Place { hand, .. } => hand.to_string(),
        Action::Eliminate { hand, .. } => format!("not {hand}"),
    };
    if let [action] = actions {
        return format!("{} is {}", cell_name(action.cell()), told(action));
    }
    let mut groups: Vec<(String, Vec<Cell>)> = Vec::new();
    for action in actions {
        let told = told(action);
        match groups.iter_mut().find(|(group, _)| *group == told) {
            Some((_, cells)) => cells.push(action.cell()),
            None => groups.push((told, vec![action.cell()])),
        }
    }
    let parts: Vec<String> = groups
        .iter()
        .map(|(told, cells)| {
            let verb = if cells.len() == 1 { "is" } else { "are" };
            format!("{} {verb} {told}", places(line, cells))
        })
        .collect();
    format!("in {}, {}", line_name(line), parts.join(" and "))
}

/// The techniques with the number of steps that each made in `steps`, in
/// the order of the ladder. A technique without a step is left out.
pub fn technique_counts(steps: &[Step]) -> Vec<(Technique, usize)> {
    Technique::LADDER
        .into_iter()
        .map(|technique| {
            let made = steps.iter().filter(|step| step.technique == technique);
            (technique, made.count())
        })
        .filter(|&(_, count)| count > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use guchopa_core::Board;
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_solver::logic::LogicSolver;

    use super::testing::puzzle;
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
        let one = Hint::Mistakes {
            cells: vec![Cell::new(0, 3)],
        };
        assert_eq!(
            hint_text(&puzzle, &one),
            "1 entry is wrong: row 1, column 4."
        );
        let three = Hint::Mistakes {
            cells: vec![Cell::new(0, 3), Cell::new(1, 0), Cell::new(3, 2)],
        };
        assert_eq!(
            hint_text(&puzzle, &three),
            "3 entries are wrong: row 1, column 4; row 2, column 1; row 4, column 3."
        );
        assert_eq!(hint_text(&puzzle, &Hint::Solved), "The board is solved.");
        assert_eq!(
            hint_text(&puzzle, &Hint::Stuck),
            "No technique finds a step on this board."
        );

        // The hints of the solver come out the same way.
        let mut board = Board::new(puzzle.givens().clone());
        board.set(Cell::new(0, 3), Some(R));
        let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
        assert_eq!(hint, one);
        board.set(Cell::new(0, 3), Some(P));
        let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
        assert!(hint_text(&puzzle, &hint).starts_with("sign (easy)\n"));
    }
}
