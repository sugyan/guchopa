//! Rule sets and the board sizes they allow.

use std::fmt;

use crate::hand::Hands;

/// The largest board size that any rule set allows.
pub const MAX_SIZE: u8 = 16;

/// The board sizes of the two-hand game.
const TWO_HAND_SIZES: [u8; 7] = [4, 6, 8, 10, 12, 14, 16];

/// The board sizes of the three-hand game.
const THREE_HAND_SIZES: [u8; 3] = [6, 9, 12];

/// The rule set of a puzzle.
///
/// Every game is played on a square board and shares two rules: no three
/// equal hands are consecutive in a row or column, and every row and column
/// holds each hand in play equally often. The rule set chooses the hands in
/// play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Rules {
    /// The hands in play.
    pub hands: Hands,
}

impl Rules {
    /// The board sizes that these rules allow, in ascending order.
    ///
    /// A size has to be a multiple of the number of hands so that every hand
    /// can fill its share of a line. Two hands allow the even sizes from 4 to
    /// 16, three hands allow 6, 9 and 12; the upper limits keep the number of
    /// ways to fill a single line small enough to tabulate (1,296 and 21,084
    /// at the largest sizes).
    pub const fn sizes(self) -> &'static [u8] {
        match self.hands {
            Hands::Two => &TWO_HAND_SIZES,
            Hands::Three => &THREE_HAND_SIZES,
        }
    }

    /// Checks that these rules allow a board of `n` rows and `n` columns.
    ///
    /// # Errors
    ///
    /// Returns [`RulesError::UnsupportedSize`] when `n` is not one of
    /// [`Rules::sizes`].
    pub fn check_size(self, n: u8) -> Result<(), RulesError> {
        if self.sizes().contains(&n) {
            Ok(())
        } else {
            Err(RulesError::UnsupportedSize {
                rules: self,
                size: n,
            })
        }
    }

    /// How often every hand in play occurs in each row and column of a board
    /// of size `n`: `n` divided by the number of hands.
    pub const fn quota(self, n: u8) -> u8 {
        n / self.hands as u8
    }
}

/// The reason why a rule set cannot be used as requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RulesError {
    /// The rules do not allow a board of this size.
    UnsupportedSize {
        /// The rules that rejected the size.
        rules: Rules,
        /// The rejected number of rows and columns.
        size: u8,
    },
}

impl fmt::Display for RulesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            RulesError::UnsupportedSize { rules, size } => {
                write!(
                    f,
                    "board size {size} is not supported with {} hands (supported sizes:",
                    rules.hands
                )?;
                for (i, supported) in rules.sizes().iter().enumerate() {
                    let separator = if i == 0 { " " } else { ", " };
                    write!(f, "{separator}{supported}")?;
                }
                f.write_str(")")
            }
        }
    }
}

impl std::error::Error for RulesError {}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    #[test]
    fn two_hands_allow_even_sizes_from_4_to_16() {
        for n in 0..=u8::MAX {
            let allowed = n % 2 == 0 && (4..=16).contains(&n);
            let expected = if allowed {
                Ok(())
            } else {
                Err(RulesError::UnsupportedSize {
                    rules: TWO,
                    size: n,
                })
            };
            assert_eq!(TWO.check_size(n), expected, "size {n}");
        }
    }

    #[test]
    fn three_hands_allow_6_9_and_12() {
        for n in 0..=u8::MAX {
            let allowed = matches!(n, 6 | 9 | 12);
            let expected = if allowed {
                Ok(())
            } else {
                Err(RulesError::UnsupportedSize {
                    rules: THREE,
                    size: n,
                })
            };
            assert_eq!(THREE.check_size(n), expected, "size {n}");
        }
    }

    #[test]
    fn sizes_are_ascending_multiples_of_the_hand_count() {
        for rules in [TWO, THREE] {
            let sizes = rules.sizes();
            assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
            for &n in sizes {
                assert_eq!(usize::from(n) % rules.hands.count(), 0);
                assert!(n <= MAX_SIZE);
            }
        }
        let largest = [TWO, THREE]
            .iter()
            .flat_map(|rules| rules.sizes())
            .max()
            .copied();
        assert_eq!(largest, Some(MAX_SIZE));
    }

    #[test]
    fn quota_is_the_share_of_one_hand() {
        assert_eq!(TWO.quota(4), 2);
        assert_eq!(TWO.quota(6), 3);
        assert_eq!(TWO.quota(16), 8);
        assert_eq!(THREE.quota(6), 2);
        assert_eq!(THREE.quota(9), 3);
        assert_eq!(THREE.quota(12), 4);
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let filled = usize::from(rules.quota(n)) * rules.hands.count();
                assert_eq!(filled, usize::from(n));
            }
        }
    }

    #[test]
    fn error_message_names_the_size_and_the_alternatives() {
        let error = TWO.check_size(5).unwrap_err();
        assert_eq!(
            error.to_string(),
            "board size 5 is not supported with 2 hands \
             (supported sizes: 4, 6, 8, 10, 12, 14, 16)"
        );
        let error = THREE.check_size(8).unwrap_err();
        assert_eq!(
            error.to_string(),
            "board size 8 is not supported with 3 hands (supported sizes: 6, 9, 12)"
        );
    }
}
