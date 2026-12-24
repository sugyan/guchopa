//! The measurements of a single puzzle, for a look at one case.

use guchopa_core::{Cell, Hand, Hands, Line, Puzzle};
use guchopa_solver::logic::{
    Action, Contradiction, Implication, LogicSolver, Reason, Step, chain_length, deductions,
};

use crate::markdown::{Align, Table, board, enumerated, mean};
use crate::profile::{Profile, ladder, technique_of};
use crate::report::texture;

/// Describes a puzzle in Markdown: the numbers that the report averages over
/// many puzzles, the steps of each technique, and every what-if step with
/// its chain.
pub fn describe(puzzle: &Puzzle) -> String {
    let profile = Profile::of(puzzle);
    let rating = profile.rating.map_or("unrated", |rating| rating.name());

    let rules = puzzle.rules();
    let mut table = texture::table(rules, ["Size", "Rating"]);
    let path = &profile.path;
    let mut row = vec![
        board(puzzle.size()),
        String::from(rating),
        profile.givens.to_string(),
        profile.signs.to_string(),
        profile.all_steps().to_string(),
        profile.steps_of_the_tier().to_string(),
    ];
    if rules.hands == Hands::Three {
        let ruling_out = profile.steps_with(|step| step.fills == 0);
        row.push(ruling_out.to_string());
    }
    row.extend([
        path.first.to_string(),
        mean(path.widths, path.boards),
        path.least.to_string(),
        path.single.to_string(),
    ]);
    table.row(row);

    let mut techniques = Table::new([
        ("Technique", Align::Left),
        ("Tier", Align::Left),
        ("Steps", Align::Right),
    ]);
    for &technique in ladder(rules) {
        let steps = profile.steps_by(technique);
        if steps > 0 {
            techniques.row(vec![
                format!("`{technique}`"),
                technique.difficulty().to_string(),
                steps.to_string(),
            ]);
        }
    }
    let mut text = format!("{table}");
    if !techniques.is_empty() {
        text += &format!("\n{techniques}");
    }

    let steps = LogicSolver::default()
        .solve_with_difficulty(puzzle)
        .expect("the solver knows both games")
        .steps;
    for (index, step) in steps.iter().enumerate() {
        if let Some(chain) = what_if(index + 1, step) {
            text += &format!("\n{chain}");
        }
    }
    text
}

/// The chain of a what-if step, one deduction on a line, or `None` for any
/// other step.
fn what_if(number: usize, step: &Step) -> Option<String> {
    let Reason::WhatIf {
        cell,
        assumed,
        chain,
        contradiction,
    } = &step.reason
    else {
        return None;
    };
    let length = deductions(chain).count();
    let rounds = usize::from(chain.last().map_or(0, |link| link.round));
    let mut text = format!(
        "Step {number} is a `{}`: {} fails after {} in {}, so {}.",
        step.technique,
        place(*cell, *assumed),
        counted(length, "deduction"),
        counted(rounds, "round"),
        shown_all(&step.actions),
    );
    // What a reader has to see at the end counts in the length as well.
    if chain_length(chain, contradiction) > length {
        text += &format!(
            " What it ends in counts one more: the length is {}.",
            chain_length(chain, contradiction)
        );
    }
    text += "\n\n";
    for deduction in deductions(chain) {
        let actions: Vec<Action> = deduction.iter().map(|link| link.action).collect();
        text += &format!(
            "- round {}, `{}`: {}\n",
            deduction[0].round,
            technique_of(&deduction[0].reason),
            shown_all(&actions),
        );
    }
    text += &format!("- contradiction: {}\n", end(chain, contradiction));
    Some(text)
}

/// A number with the word for what is counted.
fn counted(count: usize, one: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {one}{plural}")
}

/// What a chain ends in, in words.
fn end(chain: &[Implication], contradiction: &Contradiction) -> String {
    match contradiction {
        Contradiction::Conflict { cell } => {
            // The chain puts two different hands into the cell.
            let actions = chain.iter().map(|link| link.action);
            let mut hands: Vec<Hand> = actions
                .filter(|action| action.cell() == *cell)
                .map(Action::hand)
                .collect();
            hands.sort_unstable();
            let places: Vec<String> = hands.into_iter().map(|hand| place(*cell, hand)).collect();
            format!("{} at once", enumerated(&places))
        }
        Contradiction::Rule { violation } => violation.to_string(),
        Contradiction::NoHand { cell, .. } => {
            let hands = Hand::ALL.map(|hand| {
                let action = Action::Eliminate { cell: *cell, hand };
                shown(&action)
            });
            format!("no hand is left for a cell: {}", hands.join(" "))
        }
        Contradiction::NoPlace {
            line,
            hand,
            cells,
            blocked,
        } => {
            let line = match line {
                Line::Row(row) => format!("row {}", row + 1),
                Line::Col(col) => format!("column {}", col + 1),
            };
            let out: Vec<Action> = blocked
                .iter()
                .map(|excluded| Action::Eliminate {
                    cell: excluded.cell,
                    hand: excluded.hand,
                })
                .collect();
            let there = counted(cells.len(), "time");
            format!(
                "{line} holds {hand} {there} and has too few places for more: {}",
                shown_all(&out)
            )
        }
    }
}

/// A hand in a cell.
fn place(cell: Cell, hand: Hand) -> String {
    shown(&Action::Place { cell, hand })
}

/// An action as the command-line tool lists it, such as `r3c5=P` for a hand
/// that goes into a cell and `r3c5!=P` for one that is ruled out there, with
/// the row and the column counted from 1.
fn shown(action: &Action) -> String {
    let (cell, hand) = (action.cell(), action.hand());
    let relation = match action {
        Action::Place { .. } => "=",
        Action::Eliminate { .. } => "!=",
    };
    let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
    format!("r{row}c{col}{relation}{}", hand.letter())
}

/// Some actions, one after the other.
fn shown_all(actions: &[Action]) -> String {
    actions.iter().map(shown).collect::<Vec<_>>().join(" ")
}
