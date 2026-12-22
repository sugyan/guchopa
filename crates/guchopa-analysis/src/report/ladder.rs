//! The ladder of the techniques, from the constants of the solver.

use guchopa_solver::logic::{LogicConfig, Technique};

use super::yes_or_no;
use crate::markdown::{Align, Table, wrapped};

/// Makes the part of the report.
pub fn part() -> String {
    let LogicConfig {
        short_chain,
        long_chain,
        max_completions,
        ..
    } = LogicConfig::default();
    let mut table = Table::new([
        ("#", Align::Right),
        ("Technique", Align::Left),
        ("Tier", Align::Left),
        ("Followed inside a what-if", Align::Left),
    ]);
    for (rung, technique) in Technique::LADDER.into_iter().enumerate() {
        table.row(vec![
            (rung + 1).to_string(),
            format!("`{technique}`"),
            technique.difficulty().to_string(),
            yes_or_no(technique.is_followed()),
        ]);
    }
    let text = wrapped(&format!(
        "The techniques in the order in which the solver tries them. A puzzle has the highest \
         tier among the techniques of its steps as its rating. A `{}` has a chain of at most \
         {short_chain} deductions and a `{}` one of at most {long_chain}. A `{}` lists at most \
         {max_completions} completions of the line.",
        Technique::WhatIfShort,
        Technique::WhatIfLong,
        Technique::LineEnumeration,
    ));
    format!("### The ladder\n\n{text}\n{table}")
}
