//! The measurements of a single puzzle, for a look at one case.

use guchopa_core::{Hand, Puzzle};
use guchopa_solver::logic::{
    Action, Contradiction, LogicSolver, Reason, Step, Technique, deductions,
};

use crate::markdown::{Align, Table, board, mean};
use crate::profile::Profile;
use crate::report::texture;

/// Describes a puzzle of the two-hand game in Markdown: the numbers that
/// the report averages over many puzzles, the steps of each technique, and
/// every what-if step with its chain.
pub fn describe(puzzle: &Puzzle) -> String {
    let profile = Profile::of(puzzle);
    let rating = profile.rating.map_or("unrated", |rating| rating.name());

    let mut table = texture::table(["Size", "Rating"]);
    let path = &profile.path;
    table.row(vec![
        board(puzzle.size()),
        String::from(rating),
        profile.givens.to_string(),
        profile.signs.to_string(),
        profile.all_steps().to_string(),
        profile.steps_of_the_tier().to_string(),
        path.first.to_string(),
        mean(path.widths, path.boards),
        path.least.to_string(),
        path.single.to_string(),
    ]);

    let mut techniques = Table::new([
        ("Technique", Align::Left),
        ("Tier", Align::Left),
        ("Steps", Align::Right),
    ]);
    for (technique, steps) in Technique::LADDER.into_iter().zip(profile.steps) {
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
        .expect("a puzzle of the two-hand game")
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
    let action = |cell, hand| shown(&Action::Place { cell, hand });
    let length = deductions(chain).count();
    let rounds = chain.last().map_or(0, |link| link.round);
    let deductions_word = if length == 1 {
        "deduction"
    } else {
        "deductions"
    };
    let rounds_word = if rounds == 1 { "round" } else { "rounds" };
    let mut text = format!(
        "Step {number} is a `{}`: {} fails after {length} {deductions_word} in {rounds} \
         {rounds_word}, so {}.\n\n",
        step.technique,
        action(*cell, *assumed),
        shown_all(&step.actions),
    );
    for deduction in deductions(chain) {
        let actions: Vec<Action> = deduction.iter().map(|link| link.action).collect();
        text += &format!(
            "- round {}, `{}`: {}\n",
            deduction[0].round,
            technique_of(&deduction[0].reason),
            shown_all(&actions),
        );
    }
    let contradiction = match contradiction {
        Contradiction::Conflict { cell } => format!(
            "{} and {} at once",
            action(*cell, Hand::Rock),
            action(*cell, Hand::Paper)
        ),
        Contradiction::Rule { violation } => violation.to_string(),
    };
    text += &format!("- contradiction: {contradiction}\n");
    Some(text)
}

/// An action as the command-line tool lists it, such as `r3c5=P`, with the
/// row and the column counted from 1.
fn shown(action: &Action) -> String {
    let (cell, hand) = (action.cell(), action.hand());
    let relation = match action {
        Action::Place { .. } => '=',
        Action::Eliminate { .. } => '!',
    };
    let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
    format!("r{row}c{col}{relation}{}", hand.letter())
}

/// Some actions, one after the other.
fn shown_all(actions: &[Action]) -> String {
    actions.iter().map(shown).collect::<Vec<_>>().join(" ")
}

/// The technique whose reason `reason` is. The two what-if techniques
/// share one; a deduction of a chain is never of that kind.
fn technique_of(reason: &Reason) -> Technique {
    match reason {
        Reason::Pair { .. } => Technique::Pair,
        Reason::Sandwich { .. } => Technique::Sandwich,
        Reason::Sign { .. } => Technique::Sign,
        Reason::QuotaFull { .. } => Technique::QuotaFull,
        Reason::EqualPairCapped { .. } => Technique::EqualPairCapped,
        Reason::EqualPairQuota { .. } => Technique::EqualPairQuota,
        Reason::CrossPairCount { .. } => Technique::CrossPairCount,
        Reason::LastOne { .. } => Technique::LastOne,
        Reason::LastPair { .. } => Technique::LastPair,
        Reason::GroupCount { .. } => Technique::GroupCount,
        Reason::BalancedBlock { .. } => Technique::BalancedBlock,
        Reason::LineEnumeration { .. } => Technique::LineEnumeration,
        Reason::WhatIf { .. } => Technique::WhatIfShort,
    }
}
