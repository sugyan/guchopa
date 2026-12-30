//! The limits of the logic solver and of the removal, and the other values
//! that the tables compare with those of today. On the what-ifs there is no
//! limit today, neither on their length nor on their number, so the tables
//! show what one would do.

use guchopa_core::{Hands, Rules};
use guchopa_solver::logic::LogicConfig;

use crate::making::Demands;

/// A limit with a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// `long_chain` of [`LogicConfig`], which is no limit by default.
    LongChain(u8),
    /// `max_completions` of [`LogicConfig`].
    MaxCompletions(u8),
    /// `max_long_completions` of [`LogicConfig`], which only the three-hand
    /// game reads.
    MaxLongCompletions(u8),
    /// `max_fits` of [`LogicConfig`], which only the three-hand game reads.
    MaxFits(u8),
    /// The number of what-ifs that the removal allows in a master puzzle, each
    /// of any length.
    WhatIfs(u32),
    /// The number of what-ifs that the removal allows in a master puzzle when
    /// it allows short ones alone.
    ShortWhatIfs(u32),
}

impl Limit {
    /// Puts the limit in the place of the one that `demands` has.
    pub fn set(self, demands: &mut Demands) {
        let config = &mut demands.config;
        match self {
            Limit::LongChain(limit) => config.long_chain = Some(limit),
            Limit::MaxCompletions(limit) => config.max_completions = limit,
            Limit::MaxLongCompletions(limit) => config.max_long_completions = limit,
            Limit::MaxFits(limit) => config.max_fits = limit,
            Limit::WhatIfs(limit) => demands.what_ifs = Some(limit),
            Limit::ShortWhatIfs(limit) => {
                config.long_chain = Some(config.short_chain);
                demands.what_ifs = Some(limit);
            }
        }
    }
}

/// The lengths of a what-if that the tables set as a limit, next to none. A
/// table that counts the what-ifs by their length has a column up to each of
/// them. The first one is that of the longest short what-if.
pub const LENGTHS: [u8; 5] = [4, 8, 12, 20, 40];

/// The numbers of what-ifs in a puzzle that have a column up to each of them,
/// and that the tables set as a limit, next to none.
pub const NUMBERS: [u8; 5] = [1, 2, 3, 6, 12];

/// Limits of the logic solver under which the minimal puzzles are rated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The limit that differs from its default, or `None` when none does.
    pub changed: Option<Limit>,
    /// All limits.
    pub config: LogicConfig,
}

/// The default limits of the solver, followed by those that differ from
/// them in one limit that the game reads and that says something about a
/// rating. A limit on a list has a lower or a higher value there or, with the
/// largest one that it can have, is no limit any more. A what-if has no limit
/// by default, so every one of the [`LENGTHS`] takes some away.
///
/// `short_chain` is not among them: both what-if techniques are of one tier,
/// so it decides about their names and not about a rating. The lowest value of
/// `long_chain` is that limit, which leaves the short what-ifs alone.
pub fn limits(rules: Rules) -> Vec<Limits> {
    let default = LogicConfig::default();
    let lists = [1, 2, 3, 4, u8::MAX];
    let mut values: Vec<Limit> = Vec::new();
    values.extend(LENGTHS.map(Limit::LongChain));
    values.extend(lists.map(Limit::MaxCompletions));
    if rules.hands == Hands::Three {
        let long_lists = [default.max_completions, 4, 5, 6, 7, 8, u8::MAX];
        values.extend(long_lists.map(Limit::MaxLongCompletions));
        values.extend(lists.map(Limit::MaxFits));
    }
    let changed = values.into_iter().map(|limit| {
        let mut demands = Demands {
            config: default,
            what_ifs: None,
            comfort: false,
        };
        limit.set(&mut demands);
        Limits {
            changed: Some(limit),
            config: demands.config,
        }
    });
    let unchanged = Limits {
        changed: None,
        config: default,
    };
    std::iter::once(unchanged)
        .chain(changed.filter(|limits| limits.config != default))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shortest_limit_on_a_length_is_that_of_a_short_what_if() {
        let default = LogicConfig::default();
        assert_eq!(LENGTHS[0], default.short_chain);
        assert_eq!(default.long_chain, None);
    }
}
