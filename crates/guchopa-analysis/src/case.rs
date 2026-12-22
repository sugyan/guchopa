//! The measurements of a single puzzle, for a look at one case.

use guchopa_core::{Hand, Puzzle};
use guchopa_solver::logic::{
    Action, Contradiction, LogicSolver, Reason, Step, Technique, deductions,
};

use crate::markdown::{Align, Table, board, mean};
use crate::profile::{Profile, technique_of};
use crate::report::texture;

/// Describes a puzzle of the two-hand game in Markdown: the numbers that
/// the report averages over many puzzles, the steps of each technique, and
/// every what-if step with its chain.
///
/// # Panics
///
/// Panics if the puzzle is one of the three-hand game.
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
        Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => {
            panic!("a contradiction of the three-hand game")
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "a puzzle of the two-hand game")]
    fn a_puzzle_of_the_three_hand_game_is_not_described() {
        // The technique `sign` alone solves this one, and both games have
        // it: no step would give the other game away.
        let puzzle: Puzzle = "hands=3
            +-------------+
            | R=.<.=.<.=. |
            | v           |
            | .=.<.=.<.=. |
            | v           |
            | .=.<.=.<.=. |
            | v           |
            | .=.<.=.<.=. |
            | v           |
            | .=.<.=.<.=. |
            | v           |
            | .=.<.=.<.=. |
            +-------------+"
            .parse()
            .expect("the text draws a puzzle");
        let result = LogicSolver::default().solve_with_difficulty(&puzzle);
        let result = result.expect("the solver knows the game");
        assert!(result.difficulty.is_some(), "the solver rates the puzzle");
        let signs = |step: &Step| step.technique == Technique::Sign;
        assert!(result.steps.iter().all(signs), "only `sign` is used");
        describe(&puzzle);
    }
}
