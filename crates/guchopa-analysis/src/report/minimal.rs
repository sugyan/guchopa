//! The ratings of minimal puzzles, with the limits of the solver and with
//! others.

use guchopa_generator::Style;
use guchopa_solver::logic::{Difficulty, LogicConfig};

use super::first_seed;
use crate::markdown::{Align, NOTHING, Table, board, enumerated, percent, wrapped};
use crate::samples::{Limit, Limits, Minimal, Samples, limits};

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
         the solver rates them. An unrated puzzle is beyond the techniques; the generator never \
         returns one, because its own removal asks the solver as well. The sample has {} in \
         every style. {}",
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
        for (index, limits) in limits().iter().enumerate() {
            let (mut rated, mut puzzles) = ([0; 6], 0);
            for minimal in samples.minimal().iter().filter(|group| group.size == size) {
                puzzles += minimal.puzzles;
                for (sum, count) in rated.iter_mut().zip(minimal.rated[index]) {
                    *sum += count;
                }
            }
            let mut row = vec![board(size), name_of(limits)];
            row.extend(rated.map(|count| percent(count, puzzles)));
            table.row(row);
        }
    }
    let styles = scope.styles.iter().map(Style::to_string);
    let text = wrapped(&format!(
        "The same minimal puzzles, those of the styles {} together ({} in every style, from the \
         seed {} on), rated with the limits of the solver as they are and with one of them \
         changed at a time. The limit `short_chain` separates expert from master and \
         `long_chain` master from unrated, and a line with more completions than \
         `max_completions` is left to a what-if. The largest value that a limit can have, {}, \
         stands for no limit.",
        enumerated(&styles.collect::<Vec<String>>()),
        scope.amounts.minimal.describe(&scope.sizes, "puzzles"),
        scope.first_seed,
        u8::MAX,
    ));
    format!(
        "### Ratings under other limits\n\n{text}\n{table}\n{}",
        chains(samples.minimal())
    )
}

/// The lengths of the chains in the minimal puzzles when no limit ends
/// them.
fn chains(all: &[Minimal]) -> String {
    let limits = LogicConfig::default();
    let (short, long) = (
        usize::from(limits.short_chain),
        usize::from(limits.long_chain),
    );
    let mut table = Table::new(
        [
            (String::from("Size"), Align::Left),
            (String::from("Style"), Align::Left),
            (String::from("Steps"), Align::Right),
            (format!("Above {short}"), Align::Right),
        ]
        .into_iter()
        .chain((1..=long).map(|length| (length.to_string(), Align::Right)))
        .chain(["More", "Longest"].map(|name| (String::from(name), Align::Right))),
    );
    for minimal in all {
        let beyond = |length: usize| minimal.chains.iter().skip(length + 1).sum::<u64>();
        let steps: u64 = minimal.chains.iter().sum();
        let mut row = vec![board(minimal.size), minimal.style.to_string()];
        row.push(steps.to_string());
        row.push(percent(beyond(short), steps));
        row.extend((1..=long).map(|length| {
            let count = minimal.chains.get(length).copied();
            count.unwrap_or(0).to_string()
        }));
        row.push(beyond(long).to_string());
        // The list ends with the longest chain.
        row.push(match minimal.chains.len().checked_sub(1) {
            Some(longest) => longest.to_string(),
            None => String::from(NOTHING),
        });
        table.row(row);
    }
    let text = wrapped(&format!(
        "The what-if steps of the same puzzles by the number of deductions in their chains, for a \
         solver that follows a chain of any length. No limit has shaped these lengths, neither \
         one of the removal nor one of the solver. *Above {short}* is the share of the \
         steps with a chain of more than {short} deductions."
    ));
    format!("{text}\n{table}")
}

/// How a set of limits is named in the table.
fn name_of(limits: &Limits) -> String {
    match limits.changed {
        None => String::from("as they are"),
        Some(Limit::ShortChain(value)) => format!("`short_chain` {value}"),
        Some(Limit::LongChain(value)) => format!("`long_chain` {value}"),
        Some(Limit::MaxCompletions(value)) => format!("`max_completions` {value}"),
    }
}
