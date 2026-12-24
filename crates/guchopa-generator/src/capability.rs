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
    /// difficulty can have a rating that is not listed here: any other one
    /// with two hands, and one below the last of the list with three.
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

/// A line of the table for the three-hand game.
const fn three(size: u8, style: Style, difficulties: &'static [Difficulty]) -> Capability {
    Capability {
        rules: Rules {
            hands: Hands::Three,
        },
        size,
        style,
        difficulties,
    }
}

/// The table.
///
/// It is a decision of the project, and a rule is its reason: enough attempts
/// have to reach a difficulty, and a puzzle of it must not take too long to
/// find. The rule is one for both games. It is written down in
/// `docs/logic-solver-analysis.md`, with the numbers for every line and the
/// reasons why some lists have a gap or stop early. The README of this crate
/// has the rule as well, and the shares of the three-hand game. The command
/// `report yield --times` of `guchopa-analysis`, with `--hands 3` for the
/// three-hand game, measures both parts of the rule for every size, style and
/// tier and says where the rule and the table disagree. A measurement that
/// contradicts the table is a reason to look at both, and not by itself a
/// reason to change the table.
///
/// The three-hand game holds back the difficulty master, whatever its share
/// is, and the boards of 12x12, which come from a chain that is not proven to
/// reach every board. Without a sign no puzzle of that game is medium,
/// because every technique of that tier looks through one. The last
/// difficulty of a line of that game is also the cap of a request without a
/// difficulty: with another one, the seeds of these requests give other
/// puzzles, which is a new
/// [`GENERATOR_VERSION`](crate::GENERATOR_VERSION).
///
/// The boards of the two-hand game from 10x10 on come from a chain as well,
/// and it is not proven that it reaches every board either. That game offers
/// 10x10 and 12x12 all the same, as boards that are randomised and not proven
/// uniform, and holds 14x14 and 16x16 back.
const TABLE: [Capability; 21] = [
    two(4, Style::Mixed, &[Easy, Medium, Expert]),
    two(4, Style::SignHeavy, &[Easy, Medium, Expert]),
    two(4, Style::Classic, &[Easy]),
    two(6, Style::Mixed, &[Easy, Medium, Hard, Expert, Master]),
    two(6, Style::SignHeavy, &[Easy, Medium, Hard, Expert, Master]),
    two(6, Style::Classic, &[Easy, Medium]),
    two(8, Style::Mixed, &[Easy, Medium, Hard, Expert, Master]),
    two(8, Style::SignHeavy, &[Easy, Medium, Hard, Expert, Master]),
    two(8, Style::Classic, &[Easy, Medium, Expert]),
    two(10, Style::Mixed, &[Easy, Medium, Hard, Expert, Master]),
    two(10, Style::SignHeavy, &[Easy, Medium, Hard, Expert, Master]),
    two(10, Style::Classic, &[Easy, Medium, Hard, Expert, Master]),
    two(12, Style::Mixed, &[Easy, Medium, Hard, Expert, Master]),
    two(12, Style::SignHeavy, &[Easy, Medium, Hard, Expert, Master]),
    two(12, Style::Classic, &[Easy, Medium, Hard, Expert, Master]),
    three(6, Style::Mixed, &[Easy, Medium, Hard, Expert]),
    three(6, Style::SignHeavy, &[Easy, Medium, Hard, Expert]),
    three(6, Style::Classic, &[Easy]),
    three(9, Style::Mixed, &[Easy, Medium, Hard, Expert]),
    three(9, Style::SignHeavy, &[Easy, Medium, Hard, Expert]),
    three(9, Style::Classic, &[Easy, Hard, Expert]),
];

/// Everything that [`generate`](crate::generate) offers: one entry for
/// every game, board size and style that it makes puzzles of, with the
/// difficulties that can be asked for there. A request without a
/// difficulty is served wherever there is an entry.
///
/// The entries are ordered by the game, then by the size, then by the
/// style in the order of [`Style::ALL`]. A game, a size or a style that
/// reaches no difficulty has no entry. The boards of the two-hand game above
/// 12x12 and those of the three-hand game above 9x9 have none, although
/// [`sample_solution`](crate::sample_solution) draws them.
///
/// The three-hand game never lists [`Difficulty::Master`]: its master puzzles
/// are rated and explained, but not made.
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
/// // techniques for a harder puzzle to be offered. Larger boards have them.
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
        assert_eq!(capability(two, 14, Style::Mixed), None);
        assert_eq!(capability(two, 5, Style::Mixed), None);
        assert_eq!(capability(three, 8, Style::Mixed), None);
        assert_eq!(capability(three, 12, Style::Mixed), None);
    }

    #[test]
    fn the_three_hand_game_lists_no_master_puzzle_and_no_medium_one_without_signs() {
        for entry in TABLE
            .iter()
            .filter(|entry| entry.rules.hands == Hands::Three)
        {
            assert!(!entry.difficulties.contains(&Master), "{entry:?}");
            let medium = entry.difficulties.contains(&Medium);
            assert!(!(medium && entry.style == Style::Classic), "{entry:?}");
        }
    }
}
