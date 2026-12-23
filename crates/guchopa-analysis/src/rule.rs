//! The rule behind the capability table of the generator.
//!
//! The table is a decision, and this rule is its reason: a difficulty is
//! listed for a size and a style when enough attempts reach it and a puzzle
//! of it does not take too long. The comment of the table in the generator
//! tells more. The two games ask for the same share of the attempts;
//! [`limit`] has the time that each of them allows.

use guchopa_core::{Hands, Rules};
use guchopa_solver::logic::Difficulty;

/// The share of the attempts under the cap of a difficulty, in percent,
/// that have to be rated with it.
pub const SHARE: u64 = 5;

/// The time in milliseconds that a puzzle of the two-hand game may take on
/// average: the mean time of an attempt divided by the share.
pub const TIME: f64 = 50.0;

/// The times in milliseconds between which the rule of the two-hand game
/// leaves the decision to the table, because a time depends on the machine.
pub const MARGIN: (f64, f64) = (40.0, 60.0);

/// The time in milliseconds that a puzzle of the three-hand game may take
/// on average, which is about one second in a browser.
pub const THREE_HANDS_TIME: f64 = 400.0;

/// The times in milliseconds between which the rule of the three-hand game
/// looks at the share once more, because a time depends on the machine.
pub const THREE_HANDS_MARGIN: (f64, f64) = (320.0, 480.0);

/// The share of the attempts, in percent, from which the three-hand game
/// lists a difficulty whose time lies within the margin.
pub const THREE_HANDS_SHARE_WITHIN: u64 = 10;

/// What the rule of a game says about the time of a puzzle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limit {
    /// The time in milliseconds that a puzzle may take on average.
    pub time: f64,
    /// The margin around it: below the first time a difficulty is listed,
    /// and above the second one it is not.
    pub margin: (f64, f64),
    /// The share of the attempts, in percent, that decides within the
    /// margin, or `None` where the table does.
    pub share_within: Option<u64>,
}

/// The limit on the time in the game with the rules `rules`.
pub const fn limit(rules: Rules) -> Limit {
    match rules.hands {
        Hands::Two => Limit {
            time: TIME,
            margin: MARGIN,
            share_within: None,
        },
        Hands::Three => Limit {
            time: THREE_HANDS_TIME,
            margin: THREE_HANDS_MARGIN,
            share_within: Some(THREE_HANDS_SHARE_WITHIN),
        },
    }
}

/// Whether the game never lists a difficulty, whatever the rule would say
/// about it: the three-hand game makes no master puzzles.
pub fn is_held_back(rules: Rules, difficulty: Difficulty) -> bool {
    rules.hands == Hands::Three && difficulty == Difficulty::Master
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

/// What the whole rule says about a difficulty that `reached` of
/// `attempts` attempts are rated with, when a puzzle of it takes `time`
/// milliseconds and the game has the limit `limit`: whether it is listed,
/// or `None` when the rule leaves that to the table.
pub fn is_to_be_listed(limit: Limit, reached: u64, attempts: u64, time: f64) -> Option<bool> {
    if !is_enough(reached, attempts) || time > limit.margin.1 {
        Some(false)
    } else if time < limit.margin.0 {
        Some(true)
    } else {
        let decides = |percent| has_share(percent, reached, attempts);
        limit.share_within.map(decides)
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use guchopa_generator::{GeneratorParams, Style, supported_sizes};

    use super::*;
    use crate::making::{THREE, TWO};
    use crate::samples::Samples;
    use crate::scope::{Amounts, PerSize, Scope};

    #[test]
    fn a_difficulty_is_listed_for_its_share_and_its_time() {
        assert!(is_enough(5, 100));
        assert!(!is_enough(49, 1000));
        let two = |reached, time| is_to_be_listed(limit(TWO), reached, 100, time);
        assert_eq!(two(5, 39.9), Some(true));
        assert_eq!(two(5, 40.0), None);
        assert_eq!(two(90, 60.0), None);
        assert_eq!(two(5, 60.1), Some(false));
        assert_eq!(two(4, 0.1), Some(false));
        // A difficulty that no attempt reaches has no time either.
        assert_eq!(two(0, f64::INFINITY), Some(false));
    }

    #[test]
    fn the_share_decides_within_the_margin_of_the_three_hand_game() {
        let three = |reached, time| is_to_be_listed(limit(THREE), reached, 100, time);
        assert_eq!(three(5, 319.9), Some(true));
        assert_eq!(three(4, 319.9), Some(false));
        assert_eq!(three(9, 320.0), Some(false));
        assert_eq!(three(10, 320.0), Some(true));
        assert_eq!(three(9, 480.0), Some(false));
        assert_eq!(three(10, 480.0), Some(true));
        assert_eq!(three(90, 480.1), Some(false));
        assert_eq!(three(0, f64::INFINITY), Some(false));
    }

    #[test]
    fn the_time_of_a_game_lies_within_its_margin() {
        for rules in [TWO, THREE] {
            let Limit { time, margin, .. } = limit(rules);
            assert!(margin.0 < time && time < margin.1, "{rules:?}");
        }
    }

    #[test]
    fn only_the_master_puzzles_of_three_hands_are_held_back() {
        for difficulty in Difficulty::ALL {
            assert!(!is_held_back(TWO, difficulty));
            let master = difficulty == Difficulty::Master;
            assert_eq!(is_held_back(THREE, difficulty), master);
        }
    }

    /// The combinations of the two-hand game that enough attempts reach and
    /// that the table leaves out all the same, because a puzzle takes too
    /// long to find. The three-hand game has none.
    const TOO_SLOW: [(u8, Style, Difficulty); 1] = [(8, Style::Classic, Difficulty::Expert)];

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
    /// attempts at 4x4 and 6x6, 1,000 at 8x8 and 300 at 9x9 for every style
    /// and difficulty.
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
            if is_held_back(rules, cap) {
                assert!(!listed, "size {size}, {style}, {cap} is held back");
                continue;
            }
            let too_slow = rules == TWO && TOO_SLOW.contains(&(size, style, cap));
            if let Some(objection) = objection(is_enough(reached, all), listed, too_slow) {
                wrong.push(format!(
                    "size {size}, {style}, {cap} {objection}: {reached} of {all}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    #[ignore = "makes a hundred thousand attempts: one to four minutes in release mode"]
    fn the_capability_table_of_two_hands_keeps_its_rule() {
        check_the_table(TWO);
    }

    #[test]
    #[ignore = "makes fifty thousand attempts: one to four minutes in release mode"]
    fn the_capability_table_of_three_hands_keeps_its_rule() {
        check_the_table(THREE);
    }
}
