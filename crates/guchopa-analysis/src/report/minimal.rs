//! The ratings of minimal puzzles, with the limits of the solver and with
//! others.

use guchopa_core::Hands;
use guchopa_generator::Style;
use guchopa_solver::logic::{Difficulty, LogicConfig, Technique};

use super::{changed, first_seed};
use crate::limits::{LENGTHS, Limit, limits};
use crate::markdown::{Align, Group, NOTHING, Table, board, enumerated, percent, wrapped};
use crate::samples::{Minimal, Samples};

/// Two columns with the given names and the columns of the ratings.
fn columns(first: &str, second: &str) -> Vec<(String, Align)> {
    let mut columns = vec![
        (String::from(first), Align::Left),
        (String::from(second), Align::Left),
    ];
    columns.extend(Difficulty::ALL.map(|tier| (tier.to_string(), Align::Right)));
    columns.push((String::from("unrated"), Align::Right));
    columns
}

/// Makes the part of the report on the ratings.
pub fn ratings(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let mut table = Table::new(columns("Size", "Style"));
    for minimal in samples.minimal() {
        let mut row = vec![board(minimal.size), minimal.style.to_string()];
        let rated = minimal.rated[0];
        row.extend(rated.map(|count| percent(count, minimal.puzzles)));
        table.row(row);
    }
    let text = wrapped(&format!(
        "Puzzles that were made without asking the solver: the removal (`reduce`) takes away \
         every clue that the puzzle does not need for its single solution. The table shows how \
         the solver rates them. An unrated puzzle is beyond the techniques, a what-if of any \
         length among them; the generator never returns one, because its own removal asks the \
         solver as well. The sample has {} in every style. {}",
        scope.amounts.minimal.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    ));
    format!("### Minimal puzzles\n\n{text}\n{table}")
}

/// Makes the part of the report on the limits.
pub fn other_limits(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let mut table = Table::new(columns("Size", "Limits"));
    for &size in &scope.sizes {
        for (index, limits) in limits(scope.rules).iter().enumerate() {
            let (mut rated, mut puzzles) = ([0; 6], 0);
            for minimal in samples.minimal().iter().filter(|group| group.size == size) {
                puzzles += minimal.puzzles;
                for (sum, count) in rated.iter_mut().zip(minimal.rated[index]) {
                    *sum += count;
                }
            }
            let name = limits.changed.map(name_of);
            let name = name.unwrap_or_else(|| String::from("as they are"));
            let mut row = vec![board(size), name];
            row.extend(rated.map(|count| percent(count, puzzles)));
            table.row(row);
        }
    }
    let styles = scope.styles.iter().map(Style::to_string);
    let (lists, more_than_all) = match scope.rules.hands {
        Hands::Two => (
            "`max_completions` ends the lists of a `line-enumeration` and of a `rectangle`, \
             beyond which a board is left to the what-if",
            "",
        ),
        Hands::Three => (
            "`max_fits` ends the list of a `hand-fit` and `max_completions` that of a `line-fit`, \
             which is hard; a line with more completions than that is one for the \
             `long-line-fit`, which is expert, up to `max_long_completions`, and beyond that it \
             is left to the what-if",
            ", although a line of nine cells can have more completions than that",
        ),
    };
    let text = wrapped(&format!(
        "The same minimal puzzles, those of the styles {} together ({} in every style, from the \
         seed {} on), rated with the limits of the solver as they are and with one of them \
         changed at a time. As they are, a what-if can have any length. With a value of \
         `long_chain`, a puzzle that needs a longer one is unrated, and with the value {}, which \
         is that of `short_chain`, only the short what-ifs are left. And {lists}. The largest \
         value that a limit on a list can have, {}, stands for no limit{more_than_all}.",
        enumerated(&styles.collect::<Vec<String>>()),
        scope.amounts.minimal.describe(&scope.sizes, "puzzles"),
        scope.first_seed,
        LogicConfig::default().short_chain,
        u8::MAX,
    ));
    format!(
        "### Ratings under other limits\n\n{text}\n{table}\n{}\n{}",
        chains(samples.minimal(), scope.rules.hands),
        changed::part(samples)
    )
}

/// The lengths of the chains in the minimal puzzles.
fn chains(all: &[Minimal], hands: Hands) -> String {
    let short = usize::from(LogicConfig::default().short_chain);
    let groups = Group::up_to_each(&LENGTHS);
    let mut table = Table::new(
        [
            (String::from("Size"), Align::Left),
            (String::from("Style"), Align::Left),
            (String::from("Steps"), Align::Right),
            (format!("Above {short}"), Align::Right),
        ]
        .into_iter()
        .chain(Group::columns(&groups))
        .chain([(String::from("Longest"), Align::Right)]),
    );
    for minimal in all {
        let steps: u64 = minimal.chains.iter().sum();
        let long: u64 = minimal.chains.iter().skip(short + 1).sum();
        let mut row = vec![board(minimal.size), minimal.style.to_string()];
        row.push(steps.to_string());
        row.push(percent(long, steps));
        row.extend(groups.iter().map(|group| {
            let of_it = (0..).zip(&minimal.chains);
            let of_it = of_it.filter(|&(length, _)| group.contains(length));
            of_it.map(|(_, count)| count).sum::<u64>().to_string()
        }));
        // The list ends with the longest chain.
        row.push(match minimal.chains.len().checked_sub(1) {
            Some(longest) => longest.to_string(),
            None => String::from(NOTHING),
        });
        table.row(row);
    }
    let (by, longer) = match hands {
        Hands::Two => (
            "the number of deductions in their chains",
            format!("with a chain of more than {short} deductions"),
        ),
        Hands::Three => ("their length", format!("that are longer than {short}")),
    };
    let text = wrapped(&format!(
        "The what-if steps of the same puzzles by {by}, with the limits as they are. Of an unrated \
         puzzle, these are the steps up to where the solver gives up. *Above {short}* is the share \
         of the steps {longer}, which are those of `{}`.",
        Technique::WhatIfLong,
    ));
    format!("{text}\n{table}")
}

/// How a limit is named in a table.
pub fn name_of(limit: Limit) -> String {
    match limit {
        Limit::LongChain(value) => format!("`long_chain` {value}"),
        Limit::MaxCompletions(value) => format!("`max_completions` {value}"),
        Limit::MaxLongCompletions(value) => format!("`max_long_completions` {value}"),
        Limit::MaxFits(value) => format!("`max_fits` {value}"),
        Limit::WhatIfs(value) => format!("at most {value}"),
        Limit::ShortWhatIfs(value) => format!("at most {value} short ones"),
    }
}
