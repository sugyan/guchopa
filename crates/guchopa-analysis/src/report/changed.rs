//! What the generator would make of the three-hand game with other limits:
//! its hard puzzles with other limits on the lists of a step, its expert
//! puzzles with others on the number and on the length of the what-ifs, and
//! the master puzzles that it holds back.

use guchopa_generator::MAX_WHAT_IF_STEPS;
use guchopa_solver::logic::{LogicConfig, StepCounts, Technique};

use super::minimal::name_of;
use super::shown;
use crate::limits::Limit;
use crate::markdown::{Align, NOTHING, Table, board, mean, percent, wrapped};
use crate::samples::{Changed, Samples};

/// The techniques of the hard tier that look at a line as a whole.
const OF_A_LINE: [Technique; 3] = [Technique::LineCount, Technique::HandFit, Technique::LineFit];

/// The numbers of what-ifs in a puzzle that have a column of their own. The
/// last column counts the puzzles with more.
const COUNTED: u32 = 5;

/// Makes the four tables.
pub fn part(samples: &Samples<'_>) -> String {
    let what_ifs = samples.with_other_what_ifs();
    [
        lists(samples),
        number_of_what_ifs(&what_ifs),
        length_of_what_ifs(&what_ifs),
        held_back(samples),
    ]
    .join("\n")
}

/// The columns of the size, the style and the share of the attempts that
/// reach the difficulty.
fn reached(changed: &Changed) -> (Vec<String>, String) {
    let request = &changed.request;
    let names = vec![board(request.size), request.style.to_string()];
    let share = percent(changed.reached.len() as u64, changed.attempts);
    (names, share)
}

/// The hard puzzles under other limits on the lists.
fn lists(samples: &Samples<'_>) -> String {
    let names = ["Size", "Style", "Limits"].map(|name| (String::from(name), Align::Left));
    let numbers = OF_A_LINE.map(|technique| (format!("`{technique}`"), Align::Right));
    let share = (String::from("Reached"), Align::Right);
    let mut table = Table::new(names.into_iter().chain([share]).chain(numbers));
    for changed in samples.with_other_lists() {
        let (mut row, share) = reached(&changed);
        let limit = changed.limit.map(name_of);
        row.push(limit.unwrap_or_else(|| String::from("as they are")));
        row.push(share);
        let puzzles = changed.reached.len() as u64;
        row.extend(OF_A_LINE.map(|technique| {
            let steps = changed.reached.iter().map(|counts| counts.of(technique));
            let used = steps.clone().filter(|&steps| steps > 0).count() as u64;
            if used == 0 {
                return String::from(NOTHING);
            }
            let steps = steps.map(u64::from).sum();
            format!("{} ({})", mean(steps, puzzles), percent(used, puzzles))
        }));
        table.row(row);
    }
    let scope = samples.scope;
    let text = wrapped(&format!(
        "A limit on a list also decides which technique makes the step. The next table is about \
         attempts for hard puzzles whose removal and whose rating use the limits of the line, for \
         the first {}: the share that is rated hard, and for the techniques that look at a line \
         as a whole the average number of steps in such a puzzle and, in brackets, the share of \
         the puzzles in which the technique makes a step at all. With `max_fits` 0 there is no \
         `{}` and with `max_completions` 0 no `{}`.",
        scope.amounts.puzzles.describe(&scope.sizes, "seeds"),
        Technique::HandFit,
        Technique::LineFit,
    ));
    format!("{text}\n{}", shown(&table))
}

/// The expert puzzles by the number of what-ifs that the removal allows.
fn number_of_what_ifs(all: &[Changed]) -> String {
    let names = ["Size", "Style", "What-ifs"].map(|name| (String::from(name), Align::Left));
    let numbers = ["Reached", "Mean", "Most"].map(|name| (String::from(name), Align::Right));
    let counted = (1..=COUNTED).map(|number| (number.to_string(), Align::Right));
    let mut table = Table::new(
        names
            .into_iter()
            .chain(numbers)
            .chain(counted)
            .chain([(String::from("More"), Align::Right)]),
    );
    let what_ifs = |counts: &StepCounts| counts.of(Technique::WhatIfShort);
    for changed in all {
        let allowed = match changed.limit {
            None => Some(MAX_WHAT_IF_STEPS),
            Some(Limit::WhatIfs(allowed)) => allowed,
            Some(_) => continue,
        };
        let (mut row, share) = reached(changed);
        row.push(allowed.map_or_else(
            || String::from("any number"),
            |allowed| format!("at most {allowed}"),
        ));
        row.push(share);
        let puzzles = changed.reached.len() as u64;
        let numbers = changed.reached.iter().map(what_ifs);
        row.push(mean(numbers.clone().map(u64::from).sum(), puzzles));
        let most = numbers.clone().max();
        row.push(most.map_or_else(|| String::from(NOTHING), |most| most.to_string()));
        let having = |chosen: &dyn Fn(u32) -> bool| {
            let having = numbers.clone().filter(|&number| chosen(number));
            percent(having.count() as u64, puzzles)
        };
        row.extend((1..=COUNTED).map(|counted| having(&|number| number == counted)));
        row.push(having(&|number| number > COUNTED));
        table.row(row);
    }
    let text = wrapped(&format!(
        "The generator allows at most {MAX_WHAT_IF_STEPS} what-ifs on the way of the solver \
         through an expert puzzle. This table shows attempts under the cap expert, from the same \
         number of seeds, with other limits on that number and with none: the share that is rated \
         expert, and for these puzzles the average and the largest number of what-ifs and the \
         shares of the puzzles with one to {COUNTED} and with more."
    ));
    format!("{text}\n{}", shown(&table))
}

/// The share of the expert puzzles by the longest what-if that counts as
/// short.
fn length_of_what_ifs(all: &[Changed]) -> String {
    let default = LogicConfig::default().short_chain;
    let limit_of = |changed: &Changed| match changed.limit {
        None => Some(default),
        Some(Limit::ShortChain(limit)) => Some(limit),
        Some(_) => None,
    };
    let mut limits: Vec<u8> = all.iter().filter_map(limit_of).collect();
    limits.sort_unstable();
    limits.dedup();
    let names = ["Size", "Style"].map(|name| (String::from(name), Align::Left));
    let columns = limits
        .iter()
        .map(|&limit| (name_of(Limit::ShortChain(limit)), Align::Right));
    let mut table = Table::new(names.into_iter().chain(columns));
    for group in all.chunk_by(|a, b| a.request == b.request) {
        let (mut row, _) = reached(&group[0]);
        row.extend(limits.iter().map(|&limit| {
            let changed = group
                .iter()
                .find(|changed| limit_of(changed) == Some(limit));
            reached(changed.expect("every request has every limit")).1
        }));
        table.row(row);
    }
    let text = wrapped(&format!(
        "The limit `short_chain`, which is {default} now, says how long a what-if of an expert \
         puzzle can be. This table shows the share of the attempts under the cap expert that are \
         rated expert when the removal and the rating use another value, with at most \
         {MAX_WHAT_IF_STEPS} what-ifs as before."
    ));
    format!("{text}\n{}", shown(&table))
}

/// The master puzzles, which the generator does not make, by the number of
/// their what-ifs.
fn held_back(samples: &Samples<'_>) -> String {
    let short = LogicConfig::default().short_chain;
    let names = ["Size", "Style"].map(|name| (String::from(name), Align::Left));
    let numbers = [
        String::from("Reached"),
        String::from("Mean"),
        String::from("Most"),
        format!("Longer than {short}"),
        format!("At most {MAX_WHAT_IF_STEPS}"),
    ];
    let numbers = numbers.map(|name| (name, Align::Right));
    let mut table = Table::new(names.into_iter().chain(numbers));
    for changed in samples.held_back() {
        let (mut row, share) = reached(&changed);
        row.push(share);
        let puzzles = changed.reached.len() as u64;
        let long = |counts: &StepCounts| counts.of(Technique::WhatIfLong);
        let all = |counts: &StepCounts| counts.of(Technique::WhatIfShort) + long(counts);
        let average = |number: &dyn Fn(&StepCounts) -> u32| {
            let numbers = changed.reached.iter().map(number);
            mean(numbers.map(u64::from).sum(), puzzles)
        };
        row.push(average(&all));
        let most = changed.reached.iter().map(all).max();
        row.push(most.map_or_else(|| String::from(NOTHING), |most| most.to_string()));
        row.push(average(&long));
        let few = changed.reached.iter().map(all);
        let few = few.filter(|&number| number <= MAX_WHAT_IF_STEPS).count();
        row.push(percent(few as u64, puzzles));
        table.row(row);
    }
    let text = wrapped(&format!(
        "The generator makes no master puzzle of this game. This table shows attempts under the \
         cap master, again from the same number of seeds, which may need any number of what-ifs: \
         the share that is rated master, and for these puzzles the average and the largest \
         number of what-ifs of any length, the average number of those that are longer than \
         {short}, and the share of the puzzles with at most {MAX_WHAT_IF_STEPS} what-ifs."
    ));
    format!("{text}\n{}", shown(&table))
}
