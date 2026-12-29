//! What the generator would make with other limits: hard and expert puzzles
//! with other limits on the lists of a step, and master puzzles with a limit on
//! the number or on the length of the what-ifs.

use guchopa_core::Hands;
use guchopa_solver::logic::{LogicConfig, StepCounts, Technique};

use super::minimal::name_of;
use super::shown;
use crate::limits::{LENGTHS, Limit, NUMBERS};
use crate::making::what_ifs;
use crate::markdown::{Align, Group, NOTHING, Table, board, mean, percent, wrapped};
use crate::samples::{Changed, Samples};

/// Makes the tables: two on what-ifs, after one on the lists of the expert
/// puzzles and, with three hands, one on those of the hard ones.
pub fn part(samples: &Samples<'_>) -> String {
    let hands = samples.scope.rules.hands;
    let what_ifs = samples.with_other_what_ifs();
    let mut parts = Vec::new();
    if hands == Hands::Three {
        parts.push(hard_lists(samples));
    }
    parts.push(expert_lists(samples));
    parts.push(number_of_what_ifs(samples, &what_ifs));
    parts.push(length_of_what_ifs(&what_ifs));
    parts.join("\n")
}

/// The columns of the size, the style and the share of the attempts that
/// reach the difficulty.
fn reached(changed: &Changed) -> (Vec<String>, String) {
    let request = &changed.request;
    let names = vec![board(request.size), request.style.to_string()];
    let share = percent(changed.reached.len() as u64, changed.attempts);
    (names, share)
}

/// The hard puzzles of the three-hand game under other limits on the lists.
fn hard_lists(samples: &Samples<'_>) -> String {
    let of_a_line = [Technique::LineCount, Technique::HandFit, Technique::LineFit];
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
    let table = lists(&samples.with_other_lists(), &of_a_line);
    format!("{text}\n{}", shown(&table))
}

/// The expert puzzles under other limits on the lists of the technique of
/// this tier.
fn expert_lists(samples: &Samples<'_>) -> String {
    let limits = LogicConfig::default();
    let (techniques, about): (&[Technique], String) = match samples.scope.rules.hands {
        Hands::Two => (
            &[Technique::LineEnumeration, Technique::Rectangle],
            format!(
                "The limit `max_completions`, which is {} now, is also the one on the lists of a \
                 `{}`.",
                limits.max_completions,
                Technique::Rectangle
            ),
        ),
        Hands::Three => (
            &[Technique::LineFit, Technique::LongLineFit],
            format!(
                "The limit `max_long_completions`, which is {} now, ends the list of a `{}`.",
                limits.max_long_completions,
                Technique::LongLineFit
            ),
        ),
    };
    let scope = samples.scope;
    let text = wrapped(&format!(
        "{about} This table is about attempts for expert puzzles whose removal and whose rating \
         use the limit of the line, for the first {}: the share that is rated expert, and for \
         the techniques that list the ways to fill a whole line the average number of steps in \
         such a puzzle and, in brackets, the share of the puzzles in which the technique makes a \
         step at all.",
        scope.amounts.puzzles.describe(&scope.sizes, "seeds"),
    ));
    let table = lists(&samples.with_other_expert_lists(), techniques);
    format!("{text}\n{}", shown(&table))
}

/// The attempts of a difficulty by the limits on the lists, with the use of
/// some techniques in the puzzles that reach it.
fn lists(all: &[Changed], techniques: &[Technique]) -> Table {
    let names = ["Size", "Style", "Limits"].map(|name| (String::from(name), Align::Left));
    let share = (String::from("Reached"), Align::Right);
    let numbers = techniques
        .iter()
        .map(|technique| (format!("`{technique}`"), Align::Right));
    let mut table = Table::new(names.into_iter().chain([share]).chain(numbers));
    for changed in all {
        let (mut row, share) = reached(changed);
        let limit = changed.limit.map(name_of);
        row.push(limit.unwrap_or_else(|| String::from("as they are")));
        row.push(share);
        let puzzles = changed.reached.len() as u64;
        row.extend(techniques.iter().map(|&technique| {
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
    table
}

/// The name of the line of the attempts as the generator makes them.
const NO_LIMIT: &str = "any number of any length";

/// The master puzzles by the number of what-ifs that the removal allows.
fn number_of_what_ifs(samples: &Samples<'_>, all: &[Changed]) -> String {
    let names = ["Size", "Style", "What-ifs"].map(|name| (String::from(name), Align::Left));
    let groups = Group::up_to_each(&NUMBERS);
    let numbers = ["Reached", "Mean", "Most"].map(|name| (String::from(name), Align::Right));
    let numbers = numbers.into_iter().chain(Group::columns(&groups));
    let numbers = numbers.chain([(String::from("Long"), Align::Right)]);
    let mut table = Table::new(names.into_iter().chain(numbers));
    for changed in all {
        let name = match changed.limit {
            None => String::from(NO_LIMIT),
            Some(limit @ (Limit::WhatIfs(_) | Limit::ShortWhatIfs(_))) => name_of(limit),
            Some(_) => continue,
        };
        let (mut row, share) = reached(changed);
        row.push(name);
        row.push(share);
        let puzzles = changed.reached.len() as u64;
        let numbers = changed.reached.iter().map(what_ifs).map(u64::from);
        row.push(mean(numbers.clone().sum(), puzzles));
        let most = numbers.clone().max();
        row.push(most.map_or_else(|| String::from(NOTHING), |most| most.to_string()));
        row.extend(groups.iter().map(|group| {
            let having = numbers.clone().filter(|&number| group.contains(number));
            percent(having.count() as u64, puzzles)
        }));
        let long = |counts: &&StepCounts| counts.of(Technique::WhatIfLong) > 0;
        let with_long = changed.reached.iter().filter(long).count() as u64;
        row.push(percent(with_long, puzzles));
        table.row(row);
    }
    let short_chain = LogicConfig::default().short_chain;
    let scope = samples.scope;
    let text = wrapped(&format!(
        "The generator limits neither the number of the what-ifs on the way of the solver \
         through a master puzzle nor their length. The next two tables show what a limit would \
         do. They are about attempts under the cap master, for the first {}. In this one, the \
         lines *{NO_LIMIT}* are the attempts of the generator. In the other lines the removal \
         keeps a clue when the solver would need more what-ifs without it than the line allows, \
         and in the lines with *short ones* also when it would need one that is longer than \
         {short_chain}. The table shows the share that is rated master, and for these puzzles the \
         average and the largest number of what-ifs, the shares of the puzzles by that number, \
         and the share of those with one that is longer than {short_chain}.",
        scope.amounts.puzzles.describe(&scope.sizes, "seeds"),
    ));
    format!("{text}\n{}", shown(&table))
}

/// The share of the master puzzles by the longest what-if that the removal
/// allows.
fn length_of_what_ifs(all: &[Changed]) -> String {
    let names = ["Size", "Style"].map(|name| (String::from(name), Align::Left));
    let limits = LENGTHS.map(|length| Some(Limit::LongChain(length)));
    let columns = LENGTHS.map(|length| format!("Up to {length}"));
    let columns = columns.into_iter().chain([String::from("Any")]);
    let columns = columns.map(|name| (name, Align::Right));
    let mut table = Table::new(names.into_iter().chain(columns));
    for group in all.chunk_by(|a, b| a.request == b.request) {
        let (mut row, _) = reached(&group[0]);
        row.extend(limits.into_iter().chain([None]).map(|limit| {
            let changed = group.iter().find(|changed| changed.limit == limit);
            reached(changed.expect("every request has every limit")).1
        }));
        table.row(row);
    }
    let text = wrapped(&format!(
        "This table shows the share of the same attempts that is rated master when the removal \
         allows any number of what-ifs up to a length. That of the longest short one is {}. The \
         last column has no limit, as in the generator.",
        LogicConfig::default().short_chain,
    ));
    format!("{text}\n{}", shown(&table))
}
