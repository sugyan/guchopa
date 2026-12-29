//! The limits of the logic solver and of the removal, and the other values
//! that the tables compare with those of today.

use guchopa_core::{Hands, Rules};
use guchopa_solver::logic::LogicConfig;

use crate::making::Demands;

/// The bound on the what-ifs of a master puzzle that the tables start from:
/// the generator had it up to its version 4, and none of them could be longer
/// than a short one.
pub const MAX_WHAT_IF_STEPS: u32 = 3;

/// A limit with a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// `long_chain` of [`LogicConfig`].
    LongChain(u8),
    /// `max_completions` of [`LogicConfig`].
    MaxCompletions(u8),
    /// `max_long_completions` of [`LogicConfig`], which only the three-hand
    /// game reads.
    MaxLongCompletions(u8),
    /// `max_fits` of [`LogicConfig`], which only the three-hand game reads.
    MaxFits(u8),
    /// The number of what-ifs that the removal allows in a master puzzle, or
    /// `None` for any number.
    WhatIfs(Option<u32>),
    /// The largest length of these what-ifs. All of them count as short.
    WhatIfsUpTo(u8),
    /// No limit of the removal on the what-ifs: any number of them, each as
    /// long as the solver follows one with its default limits.
    AnyWhatIfs,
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
            Limit::WhatIfs(limit) => {
                config.long_chain = Some(config.short_chain);
                demands.what_ifs = limit;
            }
            Limit::WhatIfsUpTo(limit) => {
                (config.short_chain, config.long_chain) = (limit, Some(limit));
                demands.what_ifs = Some(MAX_WHAT_IF_STEPS);
            }
            Limit::AnyWhatIfs => {
                demands.what_ifs = None;
                config.long_chain = LogicConfig::default().long_chain;
            }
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
/// them in one limit that the game reads and that says something about a
/// rating. The other value is lower or higher or, with the largest one that
/// it can have, no limit any more.
///
/// `short_chain` is not among them: both what-if techniques are of one tier,
/// so it decides about their names and not about a rating. The lowest value of
/// `long_chain` is that limit, which leaves the short what-ifs alone.
pub fn limits(rules: Rules) -> Vec<Limits> {
    let default = LogicConfig::default();
    let lists = [1, 2, 3, 4, u8::MAX];
    let mut values: Vec<Limit> = Vec::new();
    let lengths = [default.short_chain, 6, 8, 10, 12, 14, u8::MAX];
    values.extend(lengths.map(Limit::LongChain));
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
