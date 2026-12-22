#![doc = include_str!("../README.md")]

mod exact;
pub mod logic;
mod patterns;
#[cfg(test)]
mod testing;

use guchopa_core::{Puzzle, Solution};

pub use exact::{ExactSolver, Uniqueness};
pub use patterns::{LineTable, PatternSet};

/// A solver that finds solutions of a puzzle.
pub trait Solver {
    /// Returns up to `limit` solutions of `puzzle` and stops searching as
    /// soon as it has found that many.
    ///
    /// A puzzle has exactly one solution when a call with a limit of 2
    /// returns one.
    fn solve(&self, puzzle: &Puzzle, limit: usize) -> Vec<Solution>;
}
