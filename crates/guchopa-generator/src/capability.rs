//! What the generator offers: the capability table.

use guchopa_core::{Hands, Rules};
use guchopa_solver::logic::Difficulty;
use guchopa_solver::logic::Difficulty::{Easy, Expert, Hard, Master, Medium};

use crate::Style;

/// One line of the [capability table](capabilities): the difficulties that
/// [`generate`](crate::generate) offers for a game, a board size and a
/// style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Capability {
    /// The rules of the game.
    pub rules: Rules,
    /// The number of rows and columns of the board.
    pub size: u8,
    /// Which clues the puzzle keeps.
    pub style: Style,
    /// The difficulties that can be asked for, from the easiest to the
    /// hardest. There is at least one. A puzzle that is made without a
    /// difficulty can have any rating, also one that is not listed here.
    pub difficulties: &'static [Difficulty],
}

/// A line of the table for the two-hand game.
const fn two(size: u8, style: Style, difficulties: &'static [Difficulty]) -> Capability {
    Capability {
        rules: Rules { hands: Hands::Two },
        size,
        style,
        difficulties,
    }
}

/// The table.
///
/// It is a decision of the project, and a rule is its reason: a
/// difficulty is listed for a size and a style when at least five
/// attempts in a hundred under that cap are rated with it and a puzzle of
/// it takes at most 50 milliseconds on average, which is the mean time of
/// an attempt divided by the share of the attempts that reach the
/// difficulty. The time depends on the machine, so the rule has
/// a margin: below 40 milliseconds a difficulty is listed, above 60 it is
/// not, and between the two this table decides. The command
/// `report yield --times` of `guchopa-analysis` measures both numbers for
/// every size, style and tier and says where the rule and the table
/// disagree. A measurement that contradicts the table is a reason to look
/// at both, and not by itself a reason to change the table.
///
/// Some lists have a gap or stop early. At size 4, no attempt is rated
/// hard, while some need a what-if, and a long what-if is too rare to ask
/// for. Without signs, the techniques of the tier hard and the what-if
/// are needed by too few attempts at 6x6, and at 8x8 by so few that a
/// puzzle of these difficulties takes too long to find.
const TABLE: [Capability; 9] = [
    two(4, Style::Mixed, &[Easy, Medium, Expert]),
    two(4, Style::SignHeavy, &[Easy, Medium, Expert]),
    two(4, Style::Classic, &[Easy]),
    two(6, Style::Mixed, &[Easy, Medium, Hard, Expert, Master]),
    two(6, Style::SignHeavy, &[Easy, Medium, Hard, Expert, Master]),
    two(6, Style::Classic, &[Easy, Medium]),
    two(8, Style::Mixed, &[Easy, Medium, Hard, Expert, Master]),
    two(8, Style::SignHeavy, &[Easy, Medium, Hard, Expert, Master]),
    two(8, Style::Classic, &[Easy, Medium]),
];

/// Everything that [`generate`](crate::generate) offers: one entry for
/// every game, board size and style that it makes puzzles of, with the
/// difficulties that can be asked for there. A request without a
/// difficulty is served wherever there is an entry.
///
/// The entries are ordered by the game, then by the size, then by the
/// style in the order of [`Style::ALL`]. A game, a size or a style that
/// reaches no difficulty has no entry. The three-hand game has none yet,
/// because the logic solver cannot rate it. The boards above 8x8 have none
/// yet either, although [`sample_solution`](crate::sample_solution) draws
/// them.
///
/// ```
/// use guchopa_generator::{Style, capabilities};
/// use guchopa_solver::logic::Difficulty;
///
/// let classic = capabilities()
///     .iter()
///     .find(|entry| entry.size == 6 && entry.style == Style::Classic)
///     .expect("the generator makes classic puzzles of size 6");
/// // Without signs, too few boards of this size need more than the medium
/// // techniques for a harder puzzle to be offered.
/// assert_eq!(classic.difficulties, [Difficulty::Easy, Difficulty::Medium]);
/// ```
pub const fn capabilities() -> &'static [Capability] {
    &TABLE
}

/// The entry of the table for a game, a size and a style, if the generator
/// offers them.
pub(crate) fn capability(rules: Rules, size: u8, style: Style) -> Option<&'static Capability> {
    TABLE
        .iter()
        .find(|entry| entry.rules == rules && entry.size == size && entry.style == style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sampled_sizes, supported_sizes};

    #[test]
    fn the_table_is_ordered_and_has_no_empty_entry() {
        let position = |style| Style::ALL.iter().position(|&other| other == style);
        let keys: Vec<_> = TABLE
            .iter()
            .map(|entry| (entry.rules.hands, entry.size, position(entry.style)))
            .collect();
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]), "{keys:?}");
        for entry in &TABLE {
            assert!(!entry.difficulties.is_empty(), "{entry:?}");
            let ascending = entry.difficulties.windows(2).all(|pair| pair[0] < pair[1]);
            assert!(ascending, "{entry:?}");
        }
    }

    #[test]
    fn every_entry_is_a_size_whose_boards_can_be_drawn() {
        for entry in &TABLE {
            assert!(entry.rules.check_size(entry.size).is_ok(), "{entry:?}");
            assert!(sampled_sizes(entry.rules).contains(&entry.size));
        }
    }

    #[test]
    fn the_supported_sizes_are_the_sizes_of_the_table() {
        for hands in [Hands::Two, Hands::Three] {
            let rules = Rules { hands };
            let mut sizes: Vec<u8> = TABLE
                .iter()
                .filter(|entry| entry.rules == rules)
                .map(|entry| entry.size)
                .collect();
            sizes.dedup();
            assert_eq!(supported_sizes(rules), sizes);
        }
    }

    #[test]
    fn an_entry_is_found_by_its_game_size_and_style() {
        for entry in &TABLE {
            let found = capability(entry.rules, entry.size, entry.style);
            assert_eq!(found, Some(entry));
        }
        let two = Rules { hands: Hands::Two };
        let three = Rules {
            hands: Hands::Three,
        };
        assert_eq!(capability(two, 10, Style::Mixed), None);
        assert_eq!(capability(two, 5, Style::Mixed), None);
        assert_eq!(capability(three, 6, Style::Mixed), None);
    }
}
