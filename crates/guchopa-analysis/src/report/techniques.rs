//! How often each technique makes a step in the puzzles of the generator.

use guchopa_core::Hands;
use guchopa_generator::Style;
use guchopa_solver::logic::{Difficulty, Technique};

use super::{NOT_OFFERED, first_seed, rungs};
use crate::markdown::{Align, NOTHING, Table, board, mean, percent, wrapped};
use crate::profile::ladder;
use crate::samples::{Generated, Samples};

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let sizes = scope.sizes.iter();
    let mut all = sizes.flat_map(|&size| groups(samples.generated(), size));
    let of_one_style = if all.any(|group| group.style().is_some_and(has_signs)) {
        "; a difficulty that only one of the two has at a size stands in a column with the name of \
         that style"
    } else {
        ""
    };
    let mut part = format!(
        "### Use of the techniques\n\n{}",
        wrapped(&format!(
            "The steps of the solver on the puzzles of `generate`: for every technique the \
             average number of its steps in a puzzle and, in brackets, the share of the puzzles \
             in which it makes a step at all. The styles `mixed` and `sign-heavy` share the \
             columns that name a difficulty alone, with the same number of puzzles\
             {of_one_style}. Without signs, the techniques that rest on one never apply, so the \
             style `classic` has columns of its own. The sample has {} for every style and \
             difficulty that is offered. {}",
            scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
            first_seed(scope),
        ))
    );
    if samples.generated().is_empty() {
        part += &format!("\n{NOT_OFFERED}");
    }
    for &size in &scope.sizes {
        let groups = groups(samples.generated(), size);
        if groups.is_empty() {
            continue;
        }
        let mut columns = vec![
            (String::from("Technique"), Align::Left),
            (String::from("Tier"), Align::Left),
        ];
        columns.extend(groups.iter().map(|group| (group.name(), Align::Right)));
        let mut table = Table::new(columns);
        for &technique in ladder(scope.rules) {
            let mut row = vec![format!("`{technique}`"), technique.difficulty().to_string()];
            row.extend(groups.iter().map(|group| group.cell(technique)));
            table.row(row);
        }
        part += &format!("\nAt {}:\n\n{table}", board(size));
    }
    if scope.rules.hands == Hands::Three {
        part += &format!("\n{}", rungs::part(samples));
    }
    part
}

/// Whether the puzzles of a style can have signs.
fn has_signs(style: Style) -> bool {
    style != Style::Classic
}

/// The puzzles behind a column of a table.
struct Group<'a> {
    difficulty: Difficulty,
    /// The puzzles of the styles that offer the difficulty.
    made: Vec<&'a Generated>,
}

impl Group<'_> {
    /// The style of the puzzles, or `None` when they are of two.
    fn style(&self) -> Option<Style> {
        match self.made[..] {
            [made] => Some(made.request.style),
            _ => None,
        }
    }

    /// The head of the column, which names the style when it is only one.
    fn name(&self) -> String {
        match self.style() {
            Some(style) => format!("{style} {}", self.difficulty),
            None => self.difficulty.to_string(),
        }
    }

    /// The use of a technique: `1.23 (45.6 %)`.
    fn cell(&self, technique: Technique) -> String {
        let sum = |number: &dyn Fn(&Generated) -> u64| -> u64 {
            self.made.iter().map(|made| number(made)).sum()
        };
        let steps = sum(&|made| made.sum(|profile| profile.steps_by(technique)));
        if steps == 0 {
            return String::from(NOTHING);
        }
        let puzzles = sum(&Generated::count);
        let used = sum(&|made| made.having(|profile| profile.steps_by(technique) > 0));
        format!("{} ({})", mean(steps, puzzles), percent(used, puzzles))
    }
}

/// The columns for the boards of a size: the difficulties of the puzzles
/// with signs and then those of the puzzles without.
fn groups(all: &[Generated], size: u8) -> Vec<Group<'_>> {
    let mut groups = Vec::new();
    for with_signs in [true, false] {
        for difficulty in Difficulty::ALL {
            let made: Vec<&Generated> = all
                .iter()
                .filter(|made| {
                    let request = made.request;
                    request.size == size
                        && request.difficulty == Some(difficulty)
                        && has_signs(request.style) == with_signs
                })
                .collect();
            if !made.is_empty() {
                groups.push(Group { difficulty, made });
            }
        }
    }
    groups
}
