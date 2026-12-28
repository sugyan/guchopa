//! The ladder of the techniques, from the constants of the solver.

use guchopa_core::{Hands, Rules};
use guchopa_solver::logic::{LogicConfig, Technique};

use super::yes_or_no;
use crate::markdown::{Align, Table, wrapped};
use crate::profile::ladder;

/// Makes the part of the report.
pub fn part(rules: Rules) -> String {
    let mut table = Table::new([
        ("#", Align::Right),
        ("Technique", Align::Left),
        ("Tier", Align::Left),
        ("Followed inside a what-if", Align::Left),
    ]);
    for (rung, technique) in ladder(rules).iter().enumerate() {
        table.row(vec![
            (rung + 1).to_string(),
            format!("`{technique}`"),
            technique.difficulty().to_string(),
            yes_or_no(technique.is_followed()),
        ]);
    }
    let text = wrapped(&match rules.hands {
        Hands::Two => two_hands(),
        Hands::Three => three_hands(),
    });
    format!("### The ladder\n\n{text}\n{table}")
}

/// What the table does not say of the ladder of the two-hand game.
fn two_hands() -> String {
    let LogicConfig {
        short_chain,
        long_chain,
        max_completions,
        ..
    } = LogicConfig::default();
    format!(
        "The techniques in the order in which the solver tries them. A puzzle has the highest \
         tier among the techniques of its steps as its rating. A `{}` has a chain of at most \
         {short_chain} deductions and a `{}` one of at most {long_chain}. A `{}` lists at most \
         {max_completions} completions of the line. A `{}` lists at most as many of every line of \
         which it lists some: of the line that it fills, and of a side that rests on such a list.",
        Technique::WhatIfShort,
        Technique::WhatIfLong,
        Technique::LineEnumeration,
        Technique::Rectangle,
    )
}

/// The same for the ladder of the three-hand game.
fn three_hands() -> String {
    let LogicConfig {
        short_chain,
        long_chain,
        max_completions,
        max_long_completions,
        max_fits,
        ..
    } = LogicConfig::default();
    format!(
        "The techniques in the order in which the solver tries them. A puzzle has the highest \
         tier among the techniques of its steps as its rating. The plain forms of `{}` and `{}` \
         rest on what the filled cells and the earlier steps say of a cell itself, the `linked-` \
         forms look through one sign at most, and the `chained-` forms through two or more. A \
         `{}` lists at most {max_fits} ways to put a hand into the line, a `{}` at most \
         {max_completions} completions of it, and a `{}` more than these and at most \
         {max_long_completions}. A `{}` has a length of at most {short_chain} and a `{}` one of at \
         most {long_chain}. The length is the number of the deductions, and one more when the \
         what-if ends in a cell without a hand or in a line without enough places for one. The \
         techniques up to `{}` fill cells. Those from `{}` to `{}` can also rule a hand out in a \
         cell and leave it empty, and a what-if never does more than that.",
        Technique::LastHand,
        Technique::LastPlace,
        Technique::HandFit,
        Technique::LineFit,
        Technique::LongLineFit,
        Technique::WhatIfShort,
        Technique::WhatIfLong,
        Technique::ChainedLastPlace,
        Technique::LineCount,
        Technique::LongLineFit,
    )
}
