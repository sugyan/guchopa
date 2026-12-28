//! What the generator would make with other limits: hard and expert puzzles
//! with other limits on the lists of a step, and master puzzles with others on
//! the number and on the length of the what-ifs.

use guchopa_core::Hands;
use guchopa_generator::MAX_WHAT_IF_STEPS;
use guchopa_solver::logic::{LogicConfig, StepCounts, Technique};

use super::minimal::name_of;
use super::shown;
use crate::limits::Limit;
use crate::markdown::{Align, NOTHING, Table, board, mean, percent, wrapped};
use crate::samples::{Changed, Samples};

/// The numbers of what-ifs in a puzzle that have a column of their own. The
/// last column counts the puzzles with more.
const COUNTED: u32 = 5;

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

/// The master puzzles by the number of what-ifs that the removal allows.
fn number_of_what_ifs(samples: &Samples<'_>, all: &[Changed]) -> String {
    let names = ["Size", "Style", "What-ifs"].map(|name| (String::from(name), Align::Left));
    let numbers = ["Reached", "Mean", "Most"].map(|name| (String::from(name), Align::Right));
    let counted = (1..=COUNTED).map(|number| (number.to_string(), Align::Right));
    let mut table = Table::new(
        names
            .into_iter()
            .chain(numbers)
            .chain(counted)
            .chain(["More", "Long"].map(|name| (String::from(name), Align::Right))),
    );
    let long = |counts: &StepCounts| counts.of(Technique::WhatIfLong);
    let what_ifs = |counts: &StepCounts| counts.of(Technique::WhatIfShort) + long(counts);
    for changed in all {
        let limit = match changed.limit {
            None => Limit::WhatIfs(Some(MAX_WHAT_IF_STEPS)),
            Some(limit @ (Limit::WhatIfs(_) | Limit::AnyWhatIfs)) => limit,
            Some(_) => continue,
        };
        let (mut row, share) = reached(changed);
        row.push(name_of(limit));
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
        let with_long = changed.reached.iter().filter(|&counts| long(counts) > 0);
        row.push(percent(with_long.count() as u64, puzzles));
        table.row(row);
    }
    let LogicConfig {
        short_chain,
        long_chain,
        ..
    } = LogicConfig::default();
    let scope = samples.scope;
    let text = wrapped(&format!(
        "The generator allows at most {MAX_WHAT_IF_STEPS} what-ifs on the way of the solver \
         through a master puzzle, none of them longer than {short_chain}. This table shows \
         attempts under the cap master, for the first {}, with other limits on that number and \
         with none, and in the lines *{}* without the limit on the length as well, so that a \
         what-if can be as long as {long_chain}: the share that is rated master, and for these \
         puzzles the average and the largest number of what-ifs, the shares of the puzzles with \
         one to {COUNTED} and with more, and the share of those with one that is longer than \
         {short_chain}.",
        scope.amounts.puzzles.describe(&scope.sizes, "seeds"),
        name_of(Limit::AnyWhatIfs),
    ));
    format!("{text}\n{}", shown(&table))
}

/// The share of the master puzzles by the longest what-if that the removal
/// allows.
fn length_of_what_ifs(all: &[Changed]) -> String {
    let default = LogicConfig::default().short_chain;
    let limit_of = |changed: &Changed| match changed.limit {
        None => Some(default),
        Some(Limit::WhatIfsUpTo(limit)) => Some(limit),
        Some(_) => None,
    };
    let mut limits: Vec<u8> = all.iter().filter_map(limit_of).collect();
    limits.sort_unstable();
    limits.dedup();
    let names = ["Size", "Style"].map(|name| (String::from(name), Align::Left));
    let columns = limits
        .iter()
        .map(|&limit| (format!("Up to {limit}"), Align::Right));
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
        "The limit `short_chain`, which is {default} now, also says how long a what-if of a \
         master puzzle can be. This table shows the share of the same attempts under the cap \
         master that are rated master when the removal allows what-ifs up to another length, with \
         at most {MAX_WHAT_IF_STEPS} of them as before."
    ));
    format!("{text}\n{}", shown(&table))
}
