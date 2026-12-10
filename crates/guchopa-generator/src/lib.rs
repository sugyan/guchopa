//! Seeded generator of guchopa logic puzzles.

mod rng;
mod sample;
#[cfg(test)]
mod testing;

use std::fmt;

use guchopa_core::Rules;

pub use rng::{Draw, GameRng};
pub use sample::{sample_solution, sampled_sizes};

/// The reason why the generator did not make a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenerateError {
    /// The generator does not offer boards of this size for these rules.
    Unsupported {
        /// The rules that were asked for.
        rules: Rules,
        /// The number of rows and columns that was asked for.
        size: u8,
    },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            GenerateError::Unsupported { rules, size } => write!(
                f,
                "boards of size {size} with {} hands are not offered",
                rules.hands
            ),
        }
    }
}

impl std::error::Error for GenerateError {}
