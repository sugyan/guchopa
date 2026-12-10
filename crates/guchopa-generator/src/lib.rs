//! Seeded generator of guchopa logic puzzles.

mod reduce;
mod rng;
mod sample;
#[cfg(test)]
mod testing;

use std::fmt;

use guchopa_core::Rules;

pub use reduce::reduce;
pub use rng::{Draw, GameRng};
pub use sample::{sample_solution, sampled_sizes};

/// Which clues a puzzle keeps: the order in which [`reduce`] tries to take
/// the clues of a full board away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    /// Hands and signs are tried in one random order. A puzzle keeps some
    /// of both.
    #[default]
    Mixed,
    /// All hands are tried before the signs. A puzzle keeps few hands and
    /// many signs.
    SignHeavy,
    /// All signs are removed first. A puzzle has given hands only.
    Classic,
}

impl Style {
    /// Every style.
    pub const ALL: [Style; 3] = [Style::Mixed, Style::SignHeavy, Style::Classic];

    /// The name of the style in data and on a command line: `mixed`,
    /// `sign-heavy` or `classic`.
    pub const fn name(self) -> &'static str {
        match self {
            Style::Mixed => "mixed",
            Style::SignHeavy => "sign-heavy",
            Style::Classic => "classic",
        }
    }

    /// The style with the given [name](Style::name), or `None` when there
    /// is no such style.
    pub fn from_name(name: &str) -> Option<Style> {
        Style::ALL.into_iter().find(|style| style.name() == name)
    }
}

/// Writes the [name](Style::name) of the style.
impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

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
