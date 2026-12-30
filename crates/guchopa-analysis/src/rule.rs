//! The rule behind the capability table of the generator.
//!
//! The table is a decision, and this rule is its reason: a difficulty is
//! listed for a size and a style when enough attempts reach it and a puzzle
//! of it does not take too long. The comment of the table in the generator
//! tells more. The rule is the same in both games.

use guchopa_core::{Hands, Rules};

/// The share of the attempts under the cap of a difficulty, in percent,
/// that have to be rated with it.
pub const SHARE: u64 = 5;

/// The time in milliseconds that a puzzle may take on average, which is less
/// than a second in a browser on the same machine: the mean time of an attempt
/// divided by the share.
pub const TIME: f64 = 400.0;

/// The times in milliseconds between which the rule looks at the share once
/// more, because a time depends on the machine: below the first one a
/// difficulty is listed, and above the second one it is not.
pub const MARGIN: (f64, f64) = (320.0, 480.0);

/// The share of the attempts, in percent, from which a difficulty is listed
/// whose time lies within the margin.
pub const SHARE_WITHIN: u64 = 10;

/// Whether the game holds the boards of a size back, whatever the rule would
/// say about their puzzles: those of 14x14 and 16x16 with two hands, and those
/// of 12x12 with three. They are drawn by a chain of random moves that is not
/// proven to reach every board. The two-hand game offers the boards of 10x10
/// and 12x12 all the same, which come from such a chain as well.
pub fn is_held_back(rules: Rules, size: u8) -> bool {
    size > match rules.hands {
        Hands::Two => 12,
        Hands::Three => 9,
    }
}

/// Whether enough attempts reach a difficulty. This is the part of the
/// rule that does not depend on the machine.
pub fn is_enough(reached: u64, attempts: u64) -> bool {
    has_share(SHARE, reached, attempts)
}

/// Whether `reached` of `attempts` attempts are `percent` in a hundred or
/// more.
fn has_share(percent: u64, reached: u64, attempts: u64) -> bool {
    100 * reached >= percent * attempts
}

/// Whether the whole rule lists a difficulty that `reached` of `attempts`
/// attempts are rated with, when a puzzle of it takes `time` milliseconds.
pub fn is_to_be_listed(reached: u64, attempts: u64, time: f64) -> bool {
    let share = if time < MARGIN.0 { SHARE } else { SHARE_WITHIN };
    time <= MARGIN.1 && has_share(share, reached, attempts)
}

#[cfg(test)]
mod tests {
    use std::thread;

    use guchopa_generator::{GeneratorParams, Style, sampled_sizes, supported_sizes};
    use guchopa_solver::logic::Difficulty;

    use super::*;
    use crate::making::{THREE, TWO};
    use crate::samples::Samples;
    use crate::scope::{Amounts, PerSize, Scope};

    #[test]
    fn a_difficulty_is_listed_for_its_share_and_its_time() {
        assert!(is_enough(5, 100));
        assert!(!is_enough(49, 1000));
        let listed = |reached, time| is_to_be_listed(reached, 100, time);
        assert!(listed(5, 319.9));
        assert!(!listed(4, 319.9));
        assert!(!listed(4, 0.1));
        // Within the margin a larger share decides.
        assert!(!listed(9, 320.0));
        assert!(listed(10, 320.0));
        assert!(!listed(9, 480.0));
        assert!(listed(10, 480.0));
        assert!(!listed(90, 480.1));
        // A difficulty that no attempt reaches has no time either.
        assert!(!listed(0, f64::INFINITY));
    }

    #[test]
    fn the_time_lies_within_its_margin() {
        const { assert!(MARGIN.0 < TIME && TIME < MARGIN.1) }
        const { assert!(SHARE < SHARE_WITHIN) }
    }

    #[test]
    fn what_is_held_back_are_the_sizes_that_are_drawn_and_not_offered() {
        for (rules, expected) in [(TWO, vec![14, 16]), (THREE, vec![12])] {
            let sizes = sampled_sizes(rules).iter().copied();
            let (held_back, offered): (Vec<u8>, Vec<u8>) =
                sizes.partition(|&size| is_held_back(rules, size));
            assert_eq!(held_back, expected);
            assert_eq!(offered, supported_sizes(rules));
        }
    }

    /// The combinations that enough attempts reach and that the table leaves
    /// out all the same, because a puzzle takes too long to find. Neither game
    /// has one at the sizes that it offers.
    const TOO_SLOW: [(Rules, u8, Style, Difficulty); 0] = [];

    /// What is wrong with a line of the capability table, if anything:
    /// whether enough attempts reach the difficulty, whether the table
    /// lists it, and whether it is one of [`TOO_SLOW`].
    fn objection(enough: bool, listed: bool, too_slow: bool) -> Option<&'static str> {
        match (enough, listed, too_slow) {
            (true, true, false) | (false, false, false) | (true, false, true) => None,
            (false, true, _) => Some("is listed, and too few attempts reach it"),
            (true, false, false) => Some("is not listed, and enough attempts reach it"),
            (true, true, true) => Some("is listed, and named here as left out for its time"),
            (false, false, true) => Some("is named here as left out for its time, and too rare"),
        }
    }

    #[test]
    fn a_line_is_fine_when_it_is_listed_for_its_share_or_named_for_its_time() {
        let fine = [true, false].map(|enough| {
            [true, false].map(|listed| {
                [true, false].map(|too_slow| objection(enough, listed, too_slow).is_none())
            })
        });
        assert_eq!(
            fine,
            [
                [[false, true], [true, false]],
                [[false, false], [false, true]]
            ]
        );
    }

    /// Holds the capability table of a game against the part of its rule
    /// that does not depend on the machine, on the seeds from 0 on: 3,000
    /// attempts at 4x4 and 6x6, 1,000 at 8x8 and 300 on every larger board,
    /// for every style and difficulty.
    ///
    /// When this fails, a change to the generator or to the solver has moved
    /// what an attempt gives, and the table has to be looked at. The command
    /// `report yield --times`, with `--hands 3` for the three-hand game,
    /// shows both parts of the rule. The table is a decision: the
    /// disagreement is reported and decided, and neither the table nor
    /// [`TOO_SLOW`] is changed to make the test pass.
    fn check_the_table(rules: Rules) {
        let scope = Scope {
            rules,
            sizes: supported_sizes(rules).to_vec(),
            styles: Style::ALL.to_vec(),
            first_seed: 0,
            threads: thread::available_parallelism().map_or(1, usize::from),
            amounts: Amounts {
                attempts: PerSize([3000, 1000, 300]),
                ..Amounts::FULL
            },
        };
        let samples = Samples::new(&scope);
        assert_eq!(samples.attempts().len(), 15 * scope.sizes.len());
        let mut wrong = Vec::new();
        for attempts in samples.attempts() {
            let GeneratorParams { size, style, .. } = attempts.request;
            let (cap, reached, all) = (attempts.cap, attempts.reached(), attempts.all());
            let listed = attempts.request.is_offered();
            let too_slow = TOO_SLOW.contains(&(rules, size, style, cap));
            if let Some(objection) = objection(is_enough(reached, all), listed, too_slow) {
                wrong.push(format!(
                    "size {size}, {style}, {cap} {objection}: {reached} of {all}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    #[ignore = "makes a hundred thousand attempts, also at 12x12: minutes in release mode"]
    fn the_capability_table_of_two_hands_keeps_its_rule() {
        check_the_table(TWO);
    }

    #[test]
    #[ignore = "makes fifty thousand attempts: one to four minutes in release mode"]
    fn the_capability_table_of_three_hands_keeps_its_rule() {
        check_the_table(THREE);
    }
}
