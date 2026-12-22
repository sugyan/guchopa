//! The what-if steps: the lengths of their chains and their number.

use guchopa_solver::logic::{Difficulty, LogicConfig};

use super::{first_seed, request_cells, shown};
use crate::markdown::{Align, NOTHING, Table, mean, percent, wrapped};
use crate::samples::{Generated, Samples};

/// The numbers of what-if steps in a puzzle that have a column of their
/// own. The last column counts the puzzles with more.
const COUNTED: usize = 5;

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let limits = LogicConfig::default();
    // The requests whose puzzles can need a what-if.
    let requests: Vec<&Generated> = samples
        .generated()
        .iter()
        .filter(|made| {
            let difficulty = made.request.difficulty;
            difficulty.is_none_or(|difficulty| difficulty >= Difficulty::Expert)
        })
        .collect();

    let names = [
        (String::from("Size"), Align::Left),
        (String::from("Style"), Align::Left),
        (String::from("Difficulty"), Align::Left),
    ];
    let lengths = 1..=u64::from(limits.long_chain);
    let mut chains = Table::new(
        names
            .clone()
            .into_iter()
            .chain([(String::from("Steps"), Align::Right)])
            .chain(
                lengths
                    .clone()
                    .map(|length| (length.to_string(), Align::Right)),
            ),
    );
    let mut numbers = Table::new(
        names
            .into_iter()
            .chain(["Mean", "Most", "Longest", "None"].map(|name| (name.into(), Align::Right)))
            .chain((1..=COUNTED).map(|number| (number.to_string(), Align::Right)))
            .chain([(String::from("More"), Align::Right)]),
    );
    for made in requests {
        let all = || made.puzzles.iter().flat_map(|(_, profile)| &profile.chains);
        let mut row = request_cells(&made.request);
        row.push(all().count().to_string());
        row.extend(lengths.clone().map(|length| {
            let count = all().filter(|&&chain| chain == length).count();
            count.to_string()
        }));
        chains.row(row);

        let mut row = request_cells(&made.request);
        row.push(mean(all().count() as u64, made.count()));
        let or_nothing = |number: Option<u64>| {
            number.map_or_else(|| String::from(NOTHING), |number| number.to_string())
        };
        let most = made
            .puzzles
            .iter()
            .map(|(_, profile)| profile.chains.len() as u64);
        row.push(or_nothing(most.max()));
        row.push(or_nothing(all().max().copied()));
        for number in 0..=COUNTED {
            let having = made.having(|profile| profile.chains.len() == number);
            row.push(percent(having, made.count()));
        }
        let more = made.having(|profile| profile.chains.len() > COUNTED);
        row.push(percent(more, made.count()));
        numbers.row(row);
    }

    let text = wrapped(&format!(
        "The what-if steps of the solver on the puzzles of `generate`, by the number of \
         deductions in their chains. The lines for *any* difficulty are about puzzles that were \
         made without one, and show which lengths turn up when nobody asks for them. The other \
         lines are shaped by the ratings: no chain of an expert puzzle has more than {} \
         deductions, and a master puzzle has at least one longer chain. The sample has {} for \
         every line. {}",
        limits.short_chain,
        scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    ));
    let more = wrapped(&format!(
        "The same puzzles by the number of their what-if steps: the average and the largest \
         number in a puzzle, the longest chain in deductions, and the shares of the puzzles \
         without such a step, with one to {COUNTED} and with more."
    ));
    format!(
        "### What-ifs\n\n{text}\n{}\n{more}\n{}",
        shown(&chains),
        shown(&numbers)
    )
}
