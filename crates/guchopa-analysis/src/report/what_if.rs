//! The what-if steps: the lengths of their chains, their number, and what
//! the deductions of a chain are.

use guchopa_solver::logic::{Difficulty, LogicConfig, Technique};

use super::{first_seed, request_cells, shown};
use crate::markdown::{Align, NOTHING, Table, board, mean, percent, wrapped};
use crate::profile::Chain;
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
            .chain([
                (String::from("Steps"), Align::Right),
                (format!("Above {}", limits.short_chain), Align::Right),
            ])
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
    for &made in &requests {
        let all = || chains_of(made);
        let mut row = request_cells(&made.request);
        row.push(all().count().to_string());
        let long = all().filter(|chain| chain.length() > u64::from(limits.short_chain));
        row.push(percent(long.count() as u64, all().count() as u64));
        row.extend(lengths.clone().map(|length| {
            let count = all().filter(|chain| chain.length() == length).count();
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
        row.push(or_nothing(all().map(Chain::length).max()));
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
         deductions in their chains, and the share of the steps with a chain of more than {} \
         deductions. The lines for *any* difficulty are about puzzles that were made without \
         one: nobody asked for a rating, but the removal still allows every chain of up to {} \
         deductions and none beyond. The other lines are shaped by the ratings as well: no chain \
         of an expert puzzle has more than {} deductions, and a master puzzle has at least one \
         longer chain. The sample has {} for every line. {}",
        limits.short_chain,
        limits.long_chain,
        limits.short_chain,
        scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    ));
    let more = wrapped(&format!(
        "The same puzzles by the number of their what-if steps: the average and the largest \
         number in a puzzle, the longest chain in deductions, and the shares of the puzzles \
         without such a step, with one to {COUNTED} and with more."
    ));
    let mut part = format!(
        "### What-ifs\n\n{text}\n{}\n{more}\n{}",
        shown(&chains),
        shown(&numbers)
    );
    if !requests.is_empty() {
        part += &format!("\n{}", beside_a_line(&requests, limits.max_completions));
        part += &format!("\n{}", inside(&requests, limits.long_chain));
    }
    part
}

/// The what-if steps on boards where a single line forces a cell, but has
/// more completions than a `line-enumeration` lists.
fn beside_a_line(requests: &[&Generated], max_completions: u8) -> String {
    let mut table = Table::new([
        ("Size", Align::Left),
        ("Style", Align::Left),
        ("Difficulty", Align::Left),
        ("Steps", Align::Right),
        ("A line decides", Align::Right),
        ("Share", Align::Right),
        ("Puzzles", Align::Right),
        ("In every step", Align::Right),
    ]);
    for &made in requests {
        let steps = chains_of(made).count() as u64;
        let beside = chains_of(made).filter(|chain| chain.line_decides).count() as u64;
        let puzzles = made.having(|profile| !profile.chains.is_empty());
        let every = made.having(|profile| {
            let mut chains = profile.chains.iter();
            !profile.chains.is_empty() && chains.all(|chain| chain.line_decides)
        });
        let mut row = request_cells(&made.request);
        row.extend([
            steps.to_string(),
            beside.to_string(),
            percent(beside, steps),
            puzzles.to_string(),
            percent(every, puzzles),
        ]);
        table.row(row);
    }
    let text = wrapped(&format!(
        "A line with more than {max_completions} completions is left to the what-if, also where \
         all of them agree on a cell. This table counts the what-if steps on such boards: a \
         single line decides a cell there, but its completions are too many to list. The last \
         two columns are the number of the puzzles with a what-if, and the share of them in \
         which every what-if stands on such a board."
    ));
    format!("{text}\n{table}")
}

/// The chains of the what-if steps in the puzzles of a request.
fn chains_of(made: &Generated) -> impl Iterator<Item = &Chain> {
    made.puzzles.iter().flat_map(|(_, profile)| &profile.chains)
}

/// Two tables on the deductions of the chains, with a column for every
/// board size: how many cells they fill, and which techniques they are.
fn inside(requests: &[&Generated], long_chain: u8) -> String {
    let mut sizes: Vec<u8> = requests.iter().map(|made| made.request.size).collect();
    sizes.dedup();
    let chains: Vec<Vec<&Chain>> = sizes
        .iter()
        .map(|&size| {
            let made = requests.iter().filter(|made| made.request.size == size);
            made.flat_map(|made| chains_of(made)).collect()
        })
        .collect();
    let table = |name: &str| {
        let boards = sizes.iter().map(|&size| (board(size), Align::Right));
        Table::new(
            [(String::from(name), Align::Left)]
                .into_iter()
                .chain(boards),
        )
    };

    let mut cells = table("Deductions");
    for length in 1..=u64::from(long_chain) {
        let mut row = vec![length.to_string()];
        row.extend(chains.iter().map(|chains| {
            let filled = chains.iter().filter(|chain| chain.length() == length);
            let filled: Vec<u64> = filled.map(|chain| chain.cells).collect();
            match (filled.iter().min(), filled.iter().max()) {
                (Some(least), Some(most)) => {
                    let mean = mean(filled.iter().sum(), filled.len() as u64);
                    format!("{mean} ({least}–{most})")
                }
                _ => String::from(NOTHING),
            }
        }));
        cells.row(row);
    }

    let mut techniques = table("Technique");
    let followed = Technique::LADDER.into_iter();
    for technique in followed.filter(|technique| technique.is_followed()) {
        let mut row = vec![format!("`{technique}`")];
        row.extend(chains.iter().map(|chains| {
            let all = || chains.iter().flat_map(|chain| &chain.deductions);
            let of_it = all().filter(|&&deduction| deduction == technique);
            percent(of_it.count() as u64, all().count() as u64)
        }));
        techniques.row(row);
    }

    let text = wrapped(
        "The chains of all these lines together, by their length: how many cells the deductions \
         of a chain fill, on average and with the smallest and the largest number. A deduction \
         counts once, however many cells of the chain it fills.",
    );
    let more = wrapped(
        "The deductions of the same chains by their technique, as shares of all deductions at \
         the size.",
    );
    format!("{text}\n{cells}\n{more}\n{techniques}")
}
