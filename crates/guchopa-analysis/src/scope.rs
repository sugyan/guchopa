//! What a report covers: the boards, the seeds and how many of them.

use std::fmt;
use std::str::FromStr;

use guchopa_core::{Hands, Rules};
use guchopa_generator::{Style, sampled_sizes, supported_sizes};

use crate::markdown::{board, enumerated, grouped};

/// What the tables of a report are about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    /// The rules of the game.
    pub rules: Rules,
    /// The board sizes, in ascending order.
    pub sizes: Vec<u8>,
    /// The styles, in the order of [`Style::ALL`].
    pub styles: Vec<Style>,
    /// The first seed of every sample. The others follow it one by one.
    pub first_seed: u64,
    /// The number of threads that share the work. No table shows it.
    pub threads: usize,
    /// The sizes of the samples.
    pub amounts: Amounts,
}

/// How many puzzles the samples behind the tables hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amounts {
    /// The minimal puzzles of every size and style.
    pub minimal: PerSize,
    /// The attempts of every size, style and difficulty.
    pub attempts: PerSize,
    /// The puzzles of every request that the generator offers.
    pub puzzles: PerSize,
    /// The puzzles that are played in random orders, for every size and
    /// style and with and without comfort.
    pub played: PerSize,
    /// The random orders of play on each of these puzzles.
    pub orders: u64,
    /// The seeds that are timed.
    pub timed: PerSize,
}

impl Amounts {
    /// The samples of the full report.
    pub const FULL: Amounts = Amounts {
        minimal: PerSize([3000, 1000, 100]),
        attempts: PerSize([5000, 1000, 300]),
        puzzles: PerSize([1000, 300, 100]),
        played: PerSize([500, 300, 50]),
        orders: 20,
        timed: PerSize([200, 100, 20]),
    };

    /// The samples of the quick report, which are only good for a look at
    /// its form.
    pub const QUICK: Amounts = Amounts {
        minimal: PerSize([6, 1, 1]),
        attempts: PerSize([6, 1, 1]),
        puzzles: PerSize([3, 1, 1]),
        played: PerSize([3, 1, 1]),
        orders: 2,
        timed: PerSize([2, 1, 1]),
    };
}

/// A number of puzzles that depends on the size of the board, because the
/// work for one puzzle grows fast with it: the number up to 6x6, the one
/// at 8x8 and the one for every larger board.
///
/// It is read from a list such as `10000,3000,300`. A shorter list stands
/// for one whose last number is repeated, so a single number holds for
/// every size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerSize(pub [u64; 3]);

impl PerSize {
    /// The number at boards of size `size`.
    pub fn at(self, size: u8) -> u64 {
        let [small, middle, large] = self.0;
        match size {
            0..=6 => small,
            7..=8 => middle,
            _ => large,
        }
    }

    /// The smaller one of two numbers at every size.
    pub fn min(self, other: PerSize) -> PerSize {
        let [a, b] = [self, other].map(|PerSize(numbers)| numbers);
        PerSize([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])])
    }

    /// The numbers at `sizes` as a part of a sentence, with the word for
    /// what is counted: `3,000 puzzles at 4x4 and 6x6 and 1,000 at 8x8`.
    pub fn describe(self, sizes: &[u8], counted: &str) -> String {
        let mut parts: Vec<String> = Vec::new();
        for equal in sizes.chunk_by(|&a, &b| self.at(a) == self.at(b)) {
            let boards: Vec<String> = equal.iter().map(|&size| board(size)).collect();
            let number = grouped(self.at(equal[0]));
            let counted = if parts.is_empty() {
                format!(" {counted}")
            } else {
                String::new()
            };
            parts.push(format!("{number}{counted} at {}", enumerated(&boards)));
        }
        enumerated(&parts)
    }
}

/// Writes the shortest list that is read as these numbers.
impl fmt::Display for PerSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [small, middle, large] = self.0;
        write!(f, "{small}")?;
        if (middle, large) != (small, small) {
            write!(f, ",{middle}")?;
        }
        if large != middle {
            write!(f, ",{large}")?;
        }
        Ok(())
    }
}

impl FromStr for PerSize {
    type Err = String;

    fn from_str(text: &str) -> Result<PerSize, String> {
        let numbers: Vec<u64> = text
            .split(',')
            .map(|number| number.trim().parse::<u64>())
            .collect::<Result<_, _>>()
            .map_err(|error| error.to_string())?;
        if numbers.contains(&0) {
            return Err(String::from("a sample needs at least one puzzle"));
        }
        match numbers[..] {
            [all] => Ok(PerSize([all; 3])),
            [small, other] => Ok(PerSize([small, other, other])),
            [small, middle, large] => Ok(PerSize([small, middle, large])),
            _ => Err(String::from(
                "at most three numbers: up to 6x6, at 8x8 and above",
            )),
        }
    }
}

/// The sizes that a report on a game covers unless it is told otherwise:
/// those of the capability table.
pub fn default_sizes(rules: Rules) -> &'static [u8] {
    supported_sizes(rules)
}

/// Whether full boards of a size can be drawn in a game, so that the size
/// can be measured.
pub fn is_measured(rules: Rules, size: u8) -> bool {
    sampled_sizes(rules).contains(&size)
}

/// The board sizes that can be measured in a game, in words: `6, 9 and 12
/// with 3 hands`.
pub fn sizes_in_words(hands: Hands) -> String {
    let sizes = sampled_sizes(Rules { hands });
    let sizes: Vec<String> = sizes.iter().map(u8::to_string).collect();
    format!("{} with {hands} hands", enumerated(&sizes))
}

/// Reads a board size that can be measured in at least one game. Whether it
/// is one of the game of the report is looked at when the whole command line
/// is known.
pub fn parse_size(text: &str) -> Result<u8, String> {
    let games = [Hands::Two, Hands::Three];
    let is_a_size = |&size: &u8| {
        games
            .iter()
            .any(|&hands| is_measured(Rules { hands }, size))
    };
    let size = text.parse().ok().filter(is_a_size);
    size.ok_or_else(|| {
        let sizes = games.map(sizes_in_words).join(", and ");
        format!("the sizes are {sizes}")
    })
}

/// Reads the name of a style.
pub fn parse_style(text: &str) -> Result<Style, String> {
    Style::from_name(text).ok_or_else(|| {
        let styles = Style::ALL.map(Style::name);
        format!("the styles are {}", enumerated(&styles))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::making::{THREE, TWO};

    #[test]
    fn a_number_per_size_is_read_from_a_list() {
        assert_eq!("7".parse(), Ok(PerSize([7, 7, 7])));
        assert_eq!("7,5".parse(), Ok(PerSize([7, 5, 5])));
        assert_eq!("7, 5, 3".parse(), Ok(PerSize([7, 5, 3])));
        for text in ["", "a", "7,", "1,2,3,4", "7,0", "-1"] {
            assert!(text.parse::<PerSize>().is_err(), "{text:?}");
        }
    }

    #[test]
    fn a_number_per_size_is_written_as_it_is_read() {
        for text in ["7", "7,5", "7,5,3", "7,7,3", "7,5,7"] {
            let amount: PerSize = text.parse().unwrap();
            assert_eq!(amount.to_string(), text);
        }
    }

    #[test]
    fn a_number_per_size_depends_on_the_size_alone() {
        let amount = PerSize([30, 20, 10]);
        let numbers = [4, 6, 8, 10, 16].map(|size| amount.at(size));
        assert_eq!(numbers, [30, 30, 20, 10, 10]);
    }

    #[test]
    fn a_number_per_size_is_told_in_a_sentence() {
        let amount = PerSize([3000, 1000, 1000]);
        let told = |sizes: &[u8]| amount.describe(sizes, "puzzles");
        assert_eq!(told(&[6]), "3,000 puzzles at 6x6");
        assert_eq!(
            told(&[4, 6, 8, 10]),
            "3,000 puzzles at 4x4 and 6x6 and 1,000 at 8x8 and 10x10"
        );
    }

    #[test]
    fn a_size_that_a_game_does_not_offer_can_be_measured() {
        for (rules, larger) in [(TWO, 10), (THREE, 12)] {
            for &size in default_sizes(rules) {
                assert!(is_measured(rules, size));
            }
            assert!(is_measured(rules, larger));
            assert!(!default_sizes(rules).contains(&larger));
            assert!(!is_measured(rules, 5));
        }
        assert!(!is_measured(TWO, 9));
        assert!(!is_measured(THREE, 8));
    }

    #[test]
    fn a_size_is_read_when_one_of_the_games_has_it() {
        for size in 0..=u8::MAX {
            let measured = is_measured(TWO, size) || is_measured(THREE, size);
            assert_eq!(parse_size(&size.to_string()).is_ok(), measured, "{size}");
        }
        assert_eq!(parse_size("9"), Ok(9));
        // Whatever is wrong with the text, the answer tells the sizes.
        let sizes = "the sizes are 4, 6, 8, 10, 12, 14 and 16 with 2 hands, and 6, 9 and 12 with \
                     3 hands";
        for text in ["5", "300", "-6", "abc", "6x6", ""] {
            assert_eq!(parse_size(text), Err(String::from(sizes)), "{text:?}");
        }
    }

    #[test]
    fn a_style_is_read_by_its_name() {
        assert_eq!(parse_style("sign-heavy"), Ok(Style::SignHeavy));
        assert_eq!(
            parse_style("tango"),
            Err(String::from("the styles are mixed, sign-heavy and classic"))
        );
    }
}
