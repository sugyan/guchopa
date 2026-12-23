//! The limits of the logic solver and of the removal, and the other values
//! that the tables compare with those of today.

use guchopa_core::{Hands, Rules};
use guchopa_solver::logic::{Difficulty, LogicConfig};

use crate::making::Demands;

/// A limit with a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// `short_chain` of [`LogicConfig`].
    ShortChain(u8),
    /// `long_chain` of [`LogicConfig`].
    LongChain(u8),
    /// `max_completions` of [`LogicConfig`].
    MaxCompletions(u8),
    /// `max_fits` of [`LogicConfig`], which only the three-hand game reads.
    MaxFits(u8),
    /// The number of what-ifs that the removal allows in an expert puzzle of
    /// the three-hand game, or `None` for any number.
    WhatIfs(Option<u32>),
}

impl Limit {
    /// Puts the limit in the place of the one that `demands` has.
    pub fn set(self, demands: &mut Demands) {
        let config = &mut demands.config;
        match self {
            Limit::ShortChain(limit) => config.short_chain = limit,
            Limit::LongChain(limit) => config.long_chain = limit,
            Limit::MaxCompletions(limit) => config.max_completions = limit,
            Limit::MaxFits(limit) => config.max_fits = limit,
            Limit::WhatIfs(limit) => demands.what_ifs = limit,
        }
    }
}

/// Limits of the logic solver under which the minimal puzzles are rated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The limit that differs from its default, or `None` when none does.
    pub changed: Option<Limit>,
    /// All limits.
    pub config: LogicConfig,
}

/// The default limits of the solver, followed by those that differ from
/// them in one limit that the game reads, which is lower or higher or, with
/// the largest value that it can have, no limit any more.
pub fn limits(rules: Rules) -> Vec<Limits> {
    let lists = [1, 2, 3, 4, u8::MAX];
    let mut values: Vec<Limit> = [3, 4, 5, 6].map(Limit::ShortChain).to_vec();
    values.extend([8, 10, 12, 14, u8::MAX].map(Limit::LongChain));
    values.extend(lists.map(Limit::MaxCompletions));
    if rules.hands == Hands::Three {
        values.extend(lists.map(Limit::MaxFits));
    }
    let default = Demands::of_the_generator(rules, Difficulty::Master);
    let changed = values.into_iter().map(|limit| {
        let mut demands = default;
        limit.set(&mut demands);
        Limits {
            changed: Some(limit),
            config: demands.config,
        }
    });
    let unchanged = Limits {
        changed: None,
        config: default.config,
    };
    std::iter::once(unchanged)
        .chain(changed.filter(|limits| limits.config != default.config))
        .collect()
}
