//! The vocabulary of a logic solver: the steps of a solution that a person
//! can follow, and how hard they are.
//!
//! A logic solver fills a board the way a person does, one explained step
//! after the other. It knows a ladder of *techniques*, each a piece of
//! reasoning that a person can follow, from the cheapest to the most
//! demanding; see [`Technique`]. Every [`Step`] names the technique that
//! found it and carries a [`Reason`] that is enough to check it. The
//! [`Difficulty`] of a puzzle is the highest tier among the techniques that
//! its solution needs.
//!
//! The module has these types and the configuration of a solver. The solver
//! itself is not part of the crate yet.

#[cfg(test)]
mod state;
mod step;

pub use step::{
    Action, Blocked, Contradiction, Difficulty, Implication, Reason, Step, Technique, Witness,
};

/// What a logic solver is allowed to do.
///
/// The default configuration uses every technique:
///
/// ```
/// use guchopa_solver::logic::{Difficulty, LogicConfig};
///
/// let config = LogicConfig::default();
/// assert_eq!(config.max_tier, Difficulty::Master);
/// assert_eq!((config.short_chain, config.long_chain), (4, 12));
/// assert_eq!(config.max_completions, 8);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LogicConfig {
    /// The highest tier whose techniques the solver uses. A solver with a
    /// lower limit gives up where a harder technique would be needed.
    pub max_tier: Difficulty,
    /// The longest chain of forced moves that makes a step of
    /// [`Technique::WhatIfShort`].
    pub short_chain: u8,
    /// The longest chain of forced moves that makes a step of
    /// [`Technique::WhatIfLong`]. A longer chain makes no step at all.
    pub long_chain: u8,
    /// The largest number of completions of a line that a step of
    /// [`Technique::LineEnumeration`] lists. A line with more completions
    /// makes no such step.
    pub max_completions: u8,
}

impl Default for LogicConfig {
    fn default() -> LogicConfig {
        LogicConfig {
            max_tier: Difficulty::Master,
            short_chain: step::SHORT_CHAIN,
            long_chain: step::LONG_CHAIN,
            max_completions: step::MAX_COMPLETIONS,
        }
    }
}
