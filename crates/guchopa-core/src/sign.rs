//! Signs: relations between the hands of two neighbouring cells.

use std::fmt;

use crate::hand::{Hand, Hands};

/// A sign on an edge, which relates the hands of its two cells.
///
/// Read the indices of the hands as elements of Z_k, where `k` is the number
/// of hands in play. A sign then constrains the difference
/// `d = (second - first) mod k` between the second and the first cell of the
/// edge:
///
/// | Sign | Condition | Meaning |
/// |---|---|---|
/// | `Same` | `d = 0` | both cells hold the same hand |
/// | `Differ` | `d != 0` | the cells hold different hands |
/// | `SecondWins` | `d = 1` | the hand of the second cell beats the first |
/// | `FirstWins` | `d = 2` | the hand of the first cell beats the second |
///
/// The two win signs exist only in the three-hand game. With two hands,
/// "different" already says which hand wins, so that game has `Same` and
/// `Differ` only; see [`Sign::valid_for`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum Sign {
    /// Both cells hold the same hand. Written `=`.
    Same,
    /// The cells hold different hands. Written `x`.
    Differ,
    /// The hand of the first cell beats the hand of the second cell. Written
    /// `>` between the cells of a row and `v` between the cells of a column.
    FirstWins,
    /// The hand of the second cell beats the hand of the first cell. Written
    /// `<` between the cells of a row and `^` between the cells of a column.
    SecondWins,
}

impl Sign {
    /// Every sign.
    pub const ALL: [Sign; 4] = [Sign::Same, Sign::Differ, Sign::FirstWins, Sign::SecondWins];

    /// Whether the sign exists in the game with the given hands in play.
    ///
    /// `Same` and `Differ` exist in both games, the win signs only with
    /// three hands.
    pub const fn valid_for(self, hands: Hands) -> bool {
        match self {
            Sign::Same | Sign::Differ => true,
            Sign::FirstWins | Sign::SecondWins => matches!(hands, Hands::Three),
        }
    }

    /// Whether the sign is satisfied when its first cell holds `first` and
    /// its second cell holds `second`.
    ///
    /// A sign that does not exist in the game is satisfied by nothing, so
    /// the win signs allow no pair of hands when two hands are in play.
    pub const fn allows(self, first: Hand, second: Hand, hands: Hands) -> bool {
        self.valid_for(hands)
            && match self {
                Sign::Same => first as u8 == second as u8,
                Sign::Differ => first as u8 != second as u8,
                Sign::FirstWins => first.beats(second),
                Sign::SecondWins => second.beats(first),
            }
    }

    /// The most informative sign of the game that is satisfied by `first`
    /// in the first cell and `second` in the second cell.
    ///
    /// Equal hands give `Same`. Different hands give `Differ` with two hands
    /// in play, and with three hands the win sign that names the winner. A
    /// generator derives the signs of a solved board with this function.
    pub const fn exact(first: Hand, second: Hand, hands: Hands) -> Sign {
        if first as u8 == second as u8 {
            Sign::Same
        } else {
            match hands {
                Hands::Two => Sign::Differ,
                Hands::Three if first.beats(second) => Sign::FirstWins,
                Hands::Three => Sign::SecondWins,
            }
        }
    }

    /// The same relation with the two cells swapped: the win signs trade
    /// places, `Same` and `Differ` stay as they are.
    ///
    /// `sign.allows(a, b, hands)` equals `sign.flipped().allows(b, a, hands)`.
    /// This is the sign to use when a line is read backwards.
    pub const fn flipped(self) -> Sign {
        match self {
            Sign::Same => Sign::Same,
            Sign::Differ => Sign::Differ,
            Sign::FirstWins => Sign::SecondWins,
            Sign::SecondWins => Sign::FirstWins,
        }
    }
}

/// Writes the name of the sign: `same`, `differ`, `first-wins` or
/// `second-wins`.
impl fmt::Display for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Sign::Same => "same",
            Sign::Differ => "differ",
            Sign::FirstWins => "first-wins",
            Sign::SecondWins => "second-wins",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Hand::{Paper as P, Rock as R, Scissors as S};

    /// The pairs of hands in play that `sign` allows, in ascending order.
    fn allowed(sign: Sign, hands: Hands) -> Vec<(Hand, Hand)> {
        let mut pairs = Vec::new();
        for first in hands {
            for second in hands {
                if sign.allows(first, second, hands) {
                    pairs.push((first, second));
                }
            }
        }
        pairs
    }

    #[test]
    fn win_signs_exist_only_with_three_hands() {
        assert!(Sign::Same.valid_for(Hands::Two));
        assert!(Sign::Differ.valid_for(Hands::Two));
        assert!(!Sign::FirstWins.valid_for(Hands::Two));
        assert!(!Sign::SecondWins.valid_for(Hands::Two));
        for sign in Sign::ALL {
            assert!(sign.valid_for(Hands::Three));
        }
    }

    #[test]
    fn truth_table_with_two_hands() {
        let hands = Hands::Two;
        assert_eq!(allowed(Sign::Same, hands), [(R, R), (P, P)]);
        assert_eq!(allowed(Sign::Differ, hands), [(R, P), (P, R)]);
        assert_eq!(allowed(Sign::FirstWins, hands), []);
        assert_eq!(allowed(Sign::SecondWins, hands), []);
    }

    #[test]
    fn truth_table_with_three_hands() {
        let hands = Hands::Three;
        assert_eq!(allowed(Sign::Same, hands), [(R, R), (P, P), (S, S)]);
        assert_eq!(
            allowed(Sign::Differ, hands),
            [(R, P), (R, S), (P, R), (P, S), (S, R), (S, P)]
        );
        // Rock beats scissors, paper beats rock, scissors beat paper.
        assert_eq!(allowed(Sign::FirstWins, hands), [(R, S), (P, R), (S, P)]);
        assert_eq!(allowed(Sign::SecondWins, hands), [(R, P), (P, S), (S, R)]);
    }

    #[test]
    fn signs_constrain_the_difference_modulo_the_hand_count() {
        for hands in Hands::ALL {
            let k = hands.count();
            for first in hands {
                for second in hands {
                    let d = (second.index() + k - first.index()) % k;
                    for sign in Sign::ALL {
                        let condition = match sign {
                            Sign::Same => d == 0,
                            Sign::Differ => d != 0,
                            Sign::SecondWins => d == 1,
                            Sign::FirstWins => d == 2,
                        };
                        assert_eq!(
                            sign.allows(first, second, hands),
                            sign.valid_for(hands) && condition,
                            "{sign:?} between {first} and {second} with {hands} hands"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn win_signs_agree_with_beats() {
        for first in Hand::ALL {
            for second in Hand::ALL {
                assert_eq!(
                    Sign::FirstWins.allows(first, second, Hands::Three),
                    first.beats(second)
                );
                assert_eq!(
                    Sign::SecondWins.allows(first, second, Hands::Three),
                    second.beats(first)
                );
            }
        }
    }

    #[test]
    fn exact_signs_with_two_hands() {
        let hands = Hands::Two;
        assert_eq!(Sign::exact(R, R, hands), Sign::Same);
        assert_eq!(Sign::exact(P, P, hands), Sign::Same);
        assert_eq!(Sign::exact(R, P, hands), Sign::Differ);
        assert_eq!(Sign::exact(P, R, hands), Sign::Differ);
    }

    #[test]
    fn exact_signs_with_three_hands() {
        let hands = Hands::Three;
        for hand in Hand::ALL {
            assert_eq!(Sign::exact(hand, hand, hands), Sign::Same);
        }
        assert_eq!(Sign::exact(P, R, hands), Sign::FirstWins);
        assert_eq!(Sign::exact(S, P, hands), Sign::FirstWins);
        assert_eq!(Sign::exact(R, S, hands), Sign::FirstWins);
        assert_eq!(Sign::exact(R, P, hands), Sign::SecondWins);
        assert_eq!(Sign::exact(P, S, hands), Sign::SecondWins);
        assert_eq!(Sign::exact(S, R, hands), Sign::SecondWins);
    }

    #[test]
    fn exact_sign_is_the_most_informative_one() {
        for hands in Hands::ALL {
            for first in hands {
                for second in hands {
                    let exact = Sign::exact(first, second, hands);
                    assert!(exact.valid_for(hands));
                    assert!(exact.allows(first, second, hands));
                    // No sign that holds for the pair allows fewer pairs.
                    let exact_pairs = allowed(exact, hands);
                    for sign in Sign::ALL {
                        if sign.allows(first, second, hands) {
                            let pairs = allowed(sign, hands);
                            assert!(exact_pairs.iter().all(|pair| pairs.contains(pair)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn flipped_swaps_the_ends() {
        assert_eq!(Sign::Same.flipped(), Sign::Same);
        assert_eq!(Sign::Differ.flipped(), Sign::Differ);
        assert_eq!(Sign::FirstWins.flipped(), Sign::SecondWins);
        assert_eq!(Sign::SecondWins.flipped(), Sign::FirstWins);
        for sign in Sign::ALL {
            assert_eq!(sign.flipped().flipped(), sign);
            for hands in Hands::ALL {
                assert_eq!(sign.flipped().valid_for(hands), sign.valid_for(hands));
                for first in Hand::ALL {
                    for second in Hand::ALL {
                        assert_eq!(
                            sign.allows(first, second, hands),
                            sign.flipped().allows(second, first, hands)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn display_is_the_name_of_the_sign() {
        let names: Vec<String> = Sign::ALL.iter().map(Sign::to_string).collect();
        assert_eq!(names, ["same", "differ", "first-wins", "second-wins"]);
    }

    #[test]
    fn exact_sign_of_a_swapped_pair_is_the_flipped_sign() {
        for hands in Hands::ALL {
            for first in hands {
                for second in hands {
                    assert_eq!(
                        Sign::exact(second, first, hands),
                        Sign::exact(first, second, hands).flipped()
                    );
                }
            }
        }
    }
}
