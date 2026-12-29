//! The what-if steps: the lengths of their chains, their number, and what
//! the deductions of a chain are.

use guchopa_core::Hands;
use guchopa_generator::{GeneratorParams, MAX_WHAT_IF_STEPS};
use guchopa_solver::logic::{Difficulty, LogicConfig, Technique};

use super::{first_seed, request_cells, shown};
use crate::markdown::{Align, NOTHING, Table, board, mean, percent, wrapped};
use crate::profile::{Chain, End, ladder};
use crate::samples::{Generated, Samples};
use crate::scope::Scope;

/// The largest length of a what-if in a puzzle of the generator, whose removal
/// follows short ones alone.
fn longest() -> u64 {
    u64::from(LogicConfig::default().short_chain)
}

/// Whether a puzzle of the request can need a what-if, which is a question of
/// the cap under which it is made: only a master puzzle needs one. The cap of
/// a request without a difficulty is master with two hands. With three it is
/// the last difficulty that is offered, and so master where that is.
fn may_need_one(made: &Generated) -> bool {
    let request = &made.request;
    let master = GeneratorParams {
        difficulty: Some(Difficulty::Master),
        ..*request
    };
    match request.difficulty {
        Some(difficulty) => difficulty == Difficulty::Master,
        None => request.rules.hands == Hands::Two || master.is_offered(),
    }
}

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let hands = scope.rules.hands;
    let requests: Vec<&Generated> = samples
        .generated()
        .iter()
        .filter(|made| may_need_one(made))
        .collect();

    let mut part = format!(
        "### What-ifs\n\n{}\n{}\n{}\n{}",
        wrapped(&about_lengths(scope)),
        shown(&lengths(&requests)),
        wrapped(&about_numbers(hands)),
        shown(&numbers(&requests))
    );
    if !requests.is_empty() {
        part += &format!("\n{}", beside_a_line(&requests, hands));
        part += &format!("\n{}", inside(&requests, scope));
        if hands == Hands::Three {
            part += &format!("\n{}", ends(&requests));
        }
    }
    part
}

/// What the first table shows.
fn about_lengths(scope: &Scope) -> String {
    let (by, longest_one, cap) = match scope.rules.hands {
        Hands::Two => (
            "the number of deductions in their chains",
            format!("no chain here has more than {} deductions", longest()),
            "the cap master",
        ),
        Hands::Three => (
            "their length",
            format!("no what-if here is longer than {}", longest()),
            "the last difficulty of its line in the capability table as the cap, and is shown \
             where that is master",
        ),
    };
    format!(
        "The what-if steps of the solver on the puzzles of `generate`, by {by}. Only a puzzle that \
         is made under the cap master can need one. The removal allows it at most \
         {MAX_WHAT_IF_STEPS} of them and none that is a `{}`, so {longest_one}. The lengths that \
         no limit has shaped are those of the minimal puzzles. The lines for *any* difficulty are \
         about puzzles that were made without one: such a puzzle is made under {cap}. The sample \
         has {} for every line. {}",
        Technique::WhatIfLong,
        scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    )
}

/// The what-if steps of every request by the lengths of their chains.
fn lengths(requests: &[&Generated]) -> Table {
    let mut columns = vec![(String::from("Steps"), Align::Right)];
    columns.extend((1..=longest()).map(|length| (length.to_string(), Align::Right)));
    let mut table = Table::new(names().into_iter().chain(columns));
    for &made in requests {
        let mut row = request_cells(&made.request);
        row.push(chains_of(made).count().to_string());
        row.extend((1..=longest()).map(|length| {
            let count = chains_of(made).filter(|chain| chain.length == length);
            count.count().to_string()
        }));
        table.row(row);
    }
    table
}

/// What the second table shows.
fn about_numbers(hands: Hands) -> String {
    let longest = match hands {
        Hands::Two => "the longest chain in deductions",
        Hands::Three => "the length of the longest one",
    };
    format!(
        "The same puzzles by the number of their what-if steps: the average and the largest \
         number in a puzzle, {longest}, and the shares of the puzzles without such a step and \
         with one to {MAX_WHAT_IF_STEPS}."
    )
}

/// The puzzles of every request by the number of their what-if steps.
fn numbers(requests: &[&Generated]) -> Table {
    let mut columns = ["Mean", "Most", "Longest", "None"]
        .map(String::from)
        .to_vec();
    columns.extend((1..=MAX_WHAT_IF_STEPS).map(|number| number.to_string()));
    let columns = columns.into_iter().map(|name| (name, Align::Right));
    let mut table = Table::new(names().into_iter().chain(columns));
    for &made in requests {
        let mut row = request_cells(&made.request);
        row.push(mean(chains_of(made).count() as u64, made.count()));
        let or_nothing = |number: Option<u64>| {
            number.map_or_else(|| String::from(NOTHING), |number| number.to_string())
        };
        let most = made.profiles().map(|profile| profile.chains.len() as u64);
        row.push(or_nothing(most.max()));
        row.push(or_nothing(chains_of(made).map(|chain| chain.length).max()));
        for number in 0..=MAX_WHAT_IF_STEPS as usize {
            let having = made.having(|profile| profile.chains.len() == number);
            row.push(percent(having, made.count()));
        }
        table.row(row);
    }
    table
}

/// The columns that name a request.
fn names() -> [(String, Align); 3] {
    ["Size", "Style", "Difficulty"].map(|name| (String::from(name), Align::Left))
}

/// The what-if steps on boards where a single line has something to say, but
/// in more ways than a step lists.
fn beside_a_line(requests: &[&Generated], hands: Hands) -> String {
    let limits = LogicConfig::default();
    let (says, text) = match hands {
        Hands::Two => (
            "A line decides",
            format!(
                "A what-if comes only where no other technique has a step. A single line can \
                 decide a cell even there: all of its completions agree on it, but they are more \
                 than the {} that a step lists. This table counts the what-if steps on such \
                 boards.",
                limits.max_completions
            ),
        ),
        Hands::Three => (
            "A line tells more",
            format!(
                "A what-if comes only where no other technique has a step. A single line can tell \
                 more even there: all of its completions, or all the ways to put a hand into it, \
                 agree that a cell does not hold a hand, but they are more than a step lists, \
                 which is {} completions or {} ways to put a hand into the line. This table counts \
                 the what-if steps on such boards. Of a line with more than {} completions only \
                 the ways to put a hand into it are looked at.",
                limits.max_long_completions,
                limits.max_fits,
                u8::MAX
            ),
        ),
    };
    let mut table = Table::new([
        ("Size", Align::Left),
        ("Style", Align::Left),
        ("Difficulty", Align::Left),
        ("Steps", Align::Right),
        (says, Align::Right),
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
        "{text} The last two columns are the number of the puzzles with a what-if, and the share \
         of them in which every what-if stands on such a board."
    ));
    format!("{text}\n{table}")
}

/// The chains of the what-if steps in the puzzles of a request.
fn chains_of(made: &Generated) -> impl Iterator<Item = &Chain> {
    made.profiles().flat_map(|profile| &profile.chains)
}

/// The board sizes of some requests, each with the chains of their puzzles.
fn by_size<'a>(requests: &[&'a Generated]) -> Vec<(u8, Vec<&'a Chain>)> {
    let same_size = |a: &&Generated, b: &&Generated| a.request.size == b.request.size;
    let groups = requests.chunk_by(same_size);
    groups
        .map(|made| {
            let chains = made.iter().flat_map(|&made| chains_of(made));
            (made[0].request.size, chains.collect())
        })
        .collect()
}

/// Two tables on the deductions of the chains, with a column for every
/// board size: how many cells they fill, and which techniques they are.
fn inside(requests: &[&Generated], scope: &Scope) -> String {
    let sizes = by_size(requests);
    let table = |name: &str| {
        let boards = sizes.iter().map(|(size, _)| (board(*size), Align::Right));
        Table::new(
            [(String::from(name), Align::Left)]
                .into_iter()
                .chain(boards),
        )
    };
    let (by_length, more) = match scope.rules.hands {
        Hands::Two => ("Deductions", ""),
        Hands::Three => (
            "Length",
            " A what-if of the length 1 that ends in a cell without a hand or in a line without \
             enough places has no deduction and fills nothing.",
        ),
    };

    let mut cells = table(by_length);
    for length in 1..=longest() {
        let mut row = vec![length.to_string()];
        row.extend(sizes.iter().map(|(_, chains)| {
            let filled = chains.iter().filter(|chain| chain.length == length);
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
    let followed = ladder(scope.rules).iter();
    for technique in followed.filter(|technique| technique.is_followed()) {
        let mut row = vec![format!("`{technique}`")];
        row.extend(sizes.iter().map(|(_, chains)| {
            let all = || chains.iter().flat_map(|chain| &chain.deductions);
            let of_it = all().filter(|&deduction| deduction == technique);
            percent(of_it.count() as u64, all().count() as u64)
        }));
        techniques.row(row);
    }

    let text = wrapped(&format!(
        "The chains of all these lines together, by their length: how many cells the deductions \
         of a chain fill, on average and with the smallest and the largest number. A deduction \
         counts once, however many cells of the chain it fills.{more}"
    ));
    let more = wrapped(
        "The deductions of the same chains by their technique, as shares of all deductions at \
         the size.",
    );
    format!("{text}\n{cells}\n{more}\n{techniques}")
}

/// What the what-ifs of the three-hand game end in, by their lengths.
fn ends(requests: &[&Generated]) -> String {
    let mut columns = vec![
        (String::from("Size"), Align::Left),
        (String::from("End"), Align::Left),
        (String::from("Steps"), Align::Right),
        (String::from("Share"), Align::Right),
    ];
    columns.extend((1..=longest()).map(|length| (length.to_string(), Align::Right)));
    let mut table = Table::new(columns);
    for (size, chains) in by_size(requests) {
        for end in End::ALL {
            let name = match end {
                End::Conflict => "different hands for one cell",
                End::Rule => "a broken rule",
                End::NoHand => "a cell without a hand",
                End::NoPlace => "a line without enough places",
            };
            let of_it = || chains.iter().filter(|chain| chain.end == end);
            let steps = of_it().count() as u64;
            let mut row = vec![
                board(size),
                String::from(name),
                steps.to_string(),
                percent(steps, chains.len() as u64),
            ];
            row.extend((1..=longest()).map(|length| {
                let count = of_it().filter(|chain| chain.length == length).count();
                count.to_string()
            }));
            table.row(row);
        }
    }
    let text = wrapped(
        "The same what-ifs by what they end in and by their length. The first two ends stand on \
         the board. For the other two a reader has to see that nothing is left, which counts one \
         more in the length.",
    );
    format!("{text}\n{table}")
}
