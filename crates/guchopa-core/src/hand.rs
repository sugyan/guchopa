//! Hands, sets of hands and the number of hands in play.

use std::fmt;
use std::iter::FusedIterator;

/// A janken hand, the value of a cell.
///
/// The discriminants are the elements of Z_3 that the rules compute with: the
/// hand with index `s + 1` (modulo three) beats the hand with index `s`. Paper
/// beats rock, scissors beat paper and rock beats scissors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Hand {
    /// The closed fist; index 0, written `R`.
    Rock = 0,
    /// The open hand; index 1, written `P`.
    Paper = 1,
    /// Two fingers; index 2, written `S`. Only in play with three hands.
    Scissors = 2,
}

impl Hand {
    /// Every hand, in index order.
    pub const ALL: [Hand; 3] = [Hand::Rock, Hand::Paper, Hand::Scissors];

    /// The index of the hand: 0 for rock, 1 for paper and 2 for scissors.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The hand with the given index, or `None` when there is no such hand.
    pub const fn from_index(index: usize) -> Option<Hand> {
        match index {
            0 => Some(Hand::Rock),
            1 => Some(Hand::Paper),
            2 => Some(Hand::Scissors),
            _ => None,
        }
    }

    /// Whether this hand beats `other`.
    ///
    /// Paper beats rock, scissors beat paper and rock beats scissors; a hand
    /// does not beat itself.
    pub const fn beats(self, other: Hand) -> bool {
        (self.index() + 3 - other.index()) % 3 == 1
    }

    /// The letter that stands for the hand in the text format: `R`, `P` or
    /// `S`.
    pub const fn letter(self) -> char {
        match self {
            Hand::Rock => 'R',
            Hand::Paper => 'P',
            Hand::Scissors => 'S',
        }
    }

    /// The hand that `letter` stands for in the text format, or `None` for
    /// any other character.
    pub const fn from_letter(letter: char) -> Option<Hand> {
        match letter {
            'R' => Some(Hand::Rock),
            'P' => Some(Hand::Paper),
            'S' => Some(Hand::Scissors),
            _ => None,
        }
    }
}

/// Writes the lower-case name of the hand: `rock`, `paper` or `scissors`.
impl fmt::Display for Hand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Hand::Rock => "rock",
            Hand::Paper => "paper",
            Hand::Scissors => "scissors",
        })
    }
}

/// A set of hands, stored as a bit mask.
///
/// Bit `i` is set when the hand with index `i` belongs to the set. Solvers
/// use it for the candidates of a cell, the player for pencil notes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HandSet(u8);

impl HandSet {
    /// The set without any hand.
    pub const EMPTY: HandSet = HandSet(0);

    /// The set of the hands that are in play with `hands`.
    pub const fn full(hands: Hands) -> HandSet {
        HandSet((1 << hands.count()) - 1)
    }

    /// The set that holds `hand` and nothing else.
    pub const fn only(hand: Hand) -> HandSet {
        HandSet(1 << hand.index())
    }

    /// The bit mask of the set: bit `i` stands for the hand with index `i`.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// The set with the given bit mask, or `None` when the mask has a bit
    /// that stands for no hand.
    pub const fn from_bits(bits: u8) -> Option<HandSet> {
        if bits < (1 << Hand::ALL.len()) {
            Some(HandSet(bits))
        } else {
            None
        }
    }

    /// Whether `hand` belongs to the set.
    pub const fn contains(self, hand: Hand) -> bool {
        self.0 & HandSet::only(hand).0 != 0
    }

    /// The number of hands in the set.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Whether the set holds no hand.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The only hand of the set, or `None` when the set holds no hand or
    /// more than one.
    pub const fn single(self) -> Option<Hand> {
        if self.0.is_power_of_two() {
            Hand::from_index(self.0.trailing_zeros() as usize)
        } else {
            None
        }
    }

    /// Adds `hand` to the set. Returns whether the set changed.
    pub fn insert(&mut self, hand: Hand) -> bool {
        let before = self.0;
        self.0 |= HandSet::only(hand).0;
        self.0 != before
    }

    /// Removes `hand` from the set. Returns whether the set changed.
    pub fn remove(&mut self, hand: Hand) -> bool {
        let before = self.0;
        self.0 &= !HandSet::only(hand).0;
        self.0 != before
    }

    /// The hands that belong to this set, to `other` or to both.
    pub const fn union(self, other: HandSet) -> HandSet {
        HandSet(self.0 | other.0)
    }

    /// The hands that belong to both this set and `other`.
    pub const fn intersection(self, other: HandSet) -> HandSet {
        HandSet(self.0 & other.0)
    }

    /// The hands that belong to this set but not to `other`.
    pub const fn difference(self, other: HandSet) -> HandSet {
        HandSet(self.0 & !other.0)
    }

    /// Whether every hand of this set also belongs to `other`.
    pub const fn is_subset(self, other: HandSet) -> bool {
        self.0 & !other.0 == 0
    }

    /// Iterates over the hands of the set in ascending index order.
    pub const fn iter(self) -> HandSetIter {
        HandSetIter(self.0)
    }
}

/// Formats the set like a standard set, for example `{Rock, Scissors}`.
impl fmt::Debug for HandSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl IntoIterator for HandSet {
    type Item = Hand;
    type IntoIter = HandSetIter;

    fn into_iter(self) -> HandSetIter {
        self.iter()
    }
}

impl FromIterator<Hand> for HandSet {
    fn from_iter<I: IntoIterator<Item = Hand>>(iter: I) -> HandSet {
        let mut set = HandSet::EMPTY;
        for hand in iter {
            set.insert(hand);
        }
        set
    }
}

/// Iterator over the hands of a [`HandSet`] in ascending index order.
#[derive(Debug, Clone)]
pub struct HandSetIter(u8);

impl Iterator for HandSetIter {
    type Item = Hand;

    fn next(&mut self) -> Option<Hand> {
        if self.0 == 0 {
            return None;
        }
        let index = self.0.trailing_zeros() as usize;
        self.0 &= self.0 - 1;
        Hand::from_index(index)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.count_ones() as usize;
        (len, Some(len))
    }
}

impl ExactSizeIterator for HandSetIter {}

impl FusedIterator for HandSetIter {}

/// The number of hands in play, which selects the game.
///
/// The hands in play are the first `count()` hands in index order: rock and
/// paper with two hands; rock, paper and scissors with three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Hands {
    /// The two-hand game: rock and paper.
    Two = 2,
    /// The three-hand game: rock, paper and scissors.
    Three = 3,
}

impl Hands {
    /// Both games, in ascending order of their hand count.
    pub const ALL: [Hands; 2] = [Hands::Two, Hands::Three];

    /// The number of hands in play: 2 or 3.
    pub const fn count(self) -> usize {
        self as usize
    }

    /// The game with `count` hands, or `None` when there is no such game.
    pub const fn from_count(count: usize) -> Option<Hands> {
        match count {
            2 => Some(Hands::Two),
            3 => Some(Hands::Three),
            _ => None,
        }
    }

    /// Whether `hand` is in play.
    pub const fn contains(self, hand: Hand) -> bool {
        hand.index() < self.count()
    }

    /// Iterates over the hands in play in ascending index order.
    pub const fn iter(self) -> HandSetIter {
        HandSet::full(self).iter()
    }
}

impl IntoIterator for Hands {
    type Item = Hand;
    type IntoIter = HandSetIter;

    fn into_iter(self) -> HandSetIter {
        self.iter()
    }
}

/// Writes the number of hands in play as a digit: `2` or `3`.
impl fmt::Display for Hands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Hands::Two => "2",
            Hands::Three => "3",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every set of hands, in ascending order of its bit mask.
    fn all_sets() -> Vec<HandSet> {
        (0..8)
            .map(|bits| HandSet::from_bits(bits).unwrap())
            .collect()
    }

    #[test]
    fn hand_indices_round_trip() {
        assert_eq!(Hand::Rock.index(), 0);
        assert_eq!(Hand::Paper.index(), 1);
        assert_eq!(Hand::Scissors.index(), 2);
        for (index, hand) in Hand::ALL.into_iter().enumerate() {
            assert_eq!(hand.index(), index);
            assert_eq!(Hand::from_index(index), Some(hand));
        }
        assert_eq!(Hand::from_index(3), None);
        assert_eq!(Hand::from_index(usize::MAX), None);
    }

    #[test]
    fn beats_follows_janken() {
        let wins = [
            (Hand::Paper, Hand::Rock),
            (Hand::Scissors, Hand::Paper),
            (Hand::Rock, Hand::Scissors),
        ];
        for a in Hand::ALL {
            for b in Hand::ALL {
                assert_eq!(a.beats(b), wins.contains(&(a, b)), "{a} against {b}");
            }
        }
    }

    #[test]
    fn beats_means_one_step_ahead_modulo_three() {
        for a in Hand::ALL {
            for b in Hand::ALL {
                let ahead = (a.index() + 3 - b.index()) % 3;
                assert_eq!(a.beats(b), ahead == 1);
                // Exactly one of: tie, a wins, b wins.
                let outcomes = [a == b, a.beats(b), b.beats(a)];
                assert_eq!(outcomes.iter().filter(|&&outcome| outcome).count(), 1);
            }
        }
    }

    #[test]
    fn hand_letters_round_trip() {
        assert_eq!(Hand::Rock.letter(), 'R');
        assert_eq!(Hand::Paper.letter(), 'P');
        assert_eq!(Hand::Scissors.letter(), 'S');
        for hand in Hand::ALL {
            assert_eq!(Hand::from_letter(hand.letter()), Some(hand));
        }
        for other in ['r', 'p', 's', '.', ' ', 'X', '0'] {
            assert_eq!(Hand::from_letter(other), None, "{other:?}");
        }
    }

    #[test]
    fn hand_display_is_the_lower_case_name() {
        assert_eq!(Hand::Rock.to_string(), "rock");
        assert_eq!(Hand::Paper.to_string(), "paper");
        assert_eq!(Hand::Scissors.to_string(), "scissors");
        assert_eq!(format!("{:>6}|", Hand::Rock), "  rock|");
    }

    #[test]
    fn hands_are_ordered_by_index() {
        assert!(Hand::Rock < Hand::Paper);
        assert!(Hand::Paper < Hand::Scissors);
    }

    #[test]
    fn set_constructors() {
        assert_eq!(HandSet::EMPTY.bits(), 0);
        assert_eq!(HandSet::default(), HandSet::EMPTY);
        assert_eq!(HandSet::full(Hands::Two).bits(), 0b011);
        assert_eq!(HandSet::full(Hands::Three).bits(), 0b111);
        assert_eq!(HandSet::only(Hand::Rock).bits(), 0b001);
        assert_eq!(HandSet::only(Hand::Paper).bits(), 0b010);
        assert_eq!(HandSet::only(Hand::Scissors).bits(), 0b100);
    }

    #[test]
    fn set_bits_round_trip() {
        for bits in 0..8 {
            assert_eq!(HandSet::from_bits(bits).map(HandSet::bits), Some(bits));
        }
        for bits in 8..=u8::MAX {
            assert_eq!(HandSet::from_bits(bits), None, "{bits:#b}");
        }
    }

    #[test]
    fn set_membership_and_size() {
        for set in all_sets() {
            let members: Vec<Hand> = Hand::ALL
                .into_iter()
                .filter(|hand| (set.bits() >> hand.index()) & 1 == 1)
                .collect();
            for hand in Hand::ALL {
                assert_eq!(set.contains(hand), members.contains(&hand));
            }
            assert_eq!(set.len(), members.len());
            assert_eq!(set.is_empty(), members.is_empty());
            let single = if members.len() == 1 {
                Some(members[0])
            } else {
                None
            };
            assert_eq!(set.single(), single);
        }
    }

    #[test]
    fn set_insert_and_remove_report_changes() {
        let mut set = HandSet::EMPTY;
        assert!(set.insert(Hand::Paper));
        assert!(!set.insert(Hand::Paper));
        assert!(set.insert(Hand::Scissors));
        assert_eq!(set.bits(), 0b110);
        assert!(!set.remove(Hand::Rock));
        assert!(set.remove(Hand::Paper));
        assert!(!set.remove(Hand::Paper));
        assert_eq!(set, HandSet::only(Hand::Scissors));
    }

    #[test]
    fn set_operations_match_their_definitions() {
        for a in all_sets() {
            for b in all_sets() {
                for hand in Hand::ALL {
                    let (in_a, in_b) = (a.contains(hand), b.contains(hand));
                    assert_eq!(a.union(b).contains(hand), in_a || in_b);
                    assert_eq!(a.intersection(b).contains(hand), in_a && in_b);
                    assert_eq!(a.difference(b).contains(hand), in_a && !in_b);
                }
                let subset = Hand::ALL
                    .into_iter()
                    .all(|hand| !a.contains(hand) || b.contains(hand));
                assert_eq!(a.is_subset(b), subset);
            }
        }
    }

    #[test]
    fn set_iterates_in_ascending_order() {
        for set in all_sets() {
            let expected: Vec<Hand> = Hand::ALL
                .into_iter()
                .filter(|&hand| set.contains(hand))
                .collect();
            assert_eq!(set.iter().collect::<Vec<_>>(), expected);
            assert_eq!(set.into_iter().collect::<Vec<_>>(), expected);
            assert_eq!(set.iter().len(), expected.len());
            assert_eq!(expected.into_iter().collect::<HandSet>(), set);
        }
    }

    #[test]
    fn set_iterator_stays_exhausted() {
        let mut iter = HandSet::only(Hand::Paper).iter();
        assert_eq!(iter.len(), 1);
        assert_eq!(iter.next(), Some(Hand::Paper));
        assert_eq!(iter.len(), 0);
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn set_collects_duplicates_once() {
        let set: HandSet = [Hand::Scissors, Hand::Rock, Hand::Scissors]
            .into_iter()
            .collect();
        assert_eq!(set.bits(), 0b101);
    }

    #[test]
    fn set_debug_lists_the_hands() {
        assert_eq!(format!("{:?}", HandSet::EMPTY), "{}");
        assert_eq!(
            format!("{:?}", HandSet::full(Hands::Three)),
            "{Rock, Paper, Scissors}"
        );
    }

    #[test]
    fn hands_counts_round_trip() {
        assert_eq!(Hands::Two.count(), 2);
        assert_eq!(Hands::Three.count(), 3);
        for hands in Hands::ALL {
            assert_eq!(Hands::from_count(hands.count()), Some(hands));
        }
        for count in [0, 1, 4, usize::MAX] {
            assert_eq!(Hands::from_count(count), None);
        }
    }

    #[test]
    fn hands_in_play() {
        assert!(Hands::Two.contains(Hand::Rock));
        assert!(Hands::Two.contains(Hand::Paper));
        assert!(!Hands::Two.contains(Hand::Scissors));
        for hand in Hand::ALL {
            assert!(Hands::Three.contains(hand));
        }
    }

    #[test]
    fn hands_iterate_over_the_hands_in_play() {
        assert_eq!(
            Hands::Two.iter().collect::<Vec<_>>(),
            [Hand::Rock, Hand::Paper]
        );
        assert_eq!(Hands::Three.iter().collect::<Vec<_>>(), Hand::ALL);
        for hands in Hands::ALL {
            let mut seen = Vec::new();
            for hand in hands {
                assert!(hands.contains(hand));
                seen.push(hand);
            }
            assert_eq!(seen.len(), hands.count());
            assert_eq!(hands.iter().len(), hands.count());
        }
    }

    #[test]
    fn hands_display_is_the_count() {
        assert_eq!(Hands::Two.to_string(), "2");
        assert_eq!(Hands::Three.to_string(), "3");
    }
}
