//! The rule behind the capability table of the generator.
//!
//! The table is a decision, and this rule is its reason: a difficulty is
//! listed for a size and a style when enough attempts reach it and a puzzle
//! of it does not take too long. The comment of the table in the generator
//! tells more.

/// The share of the attempts under the cap of a difficulty, in percent,
/// that have to be rated with it.
pub const SHARE: u64 = 5;

/// The time in milliseconds that a puzzle may take on average: the mean
/// time of an attempt divided by the share.
pub const TIME: f64 = 50.0;

/// The times in milliseconds between which the rule leaves the decision to
/// the table, because a time depends on the machine.
pub const MARGIN: (f64, f64) = (40.0, 60.0);

/// Whether enough attempts reach a difficulty. This is the part of the
/// rule that does not depend on the machine.
pub fn is_enough(reached: u64, attempts: u64) -> bool {
    100 * reached >= SHARE * attempts
}

/// What the whole rule says about a difficulty that `reached` of
/// `attempts` attempts are rated with, when a puzzle of it takes `time`
/// milliseconds: whether it is listed, or `None` when enough attempts
/// reach it and the time lies within the margin.
pub fn is_to_be_listed(reached: u64, attempts: u64, time: f64) -> Option<bool> {
    if !is_enough(reached, attempts) || time > MARGIN.1 {
        Some(false)
    } else if time < MARGIN.0 {
        Some(true)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use guchopa_generator::{GeneratorParams, Style, supported_sizes};
    use guchopa_solver::logic::Difficulty;

    use super::*;
    use crate::making::TWO;
    use crate::samples::Samples;
    use crate::scope::{Amounts, PerSize, Scope};

    #[test]
    fn a_difficulty_is_listed_for_its_share_and_its_time() {
        assert!(is_enough(5, 100));
        assert!(!is_enough(49, 1000));
        assert_eq!(is_to_be_listed(5, 100, 39.9), Some(true));
        assert_eq!(is_to_be_listed(5, 100, 40.0), None);
        assert_eq!(is_to_be_listed(5, 100, 60.0), None);
        assert_eq!(is_to_be_listed(5, 100, 60.1), Some(false));
        assert_eq!(is_to_be_listed(4, 100, 0.1), Some(false));
        // A difficulty that no attempt reaches has no time either.
        assert_eq!(is_to_be_listed(0, 100, f64::INFINITY), Some(false));
        assert!(MARGIN.0 < TIME && TIME < MARGIN.1);
    }

    /// The combinations that enough attempts reach and that the table
    /// leaves out all the same, because a puzzle takes too long to find.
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

    /// The capability table against the part of its rule that does not
    /// depend on the machine, on the seeds from 0 on: 3,000 attempts at
    /// 4x4 and 6x6 and 1,000 at 8x8 for every style and difficulty.
    ///
    /// When this test fails, a change to the generator or to the solver has
    /// moved what an attempt gives, and the table has to be looked at. The
    /// command `report yield --times` shows both parts of the rule. The
    /// table is a decision: the disagreement is reported and decided, and
    /// neither the table nor [`TOO_SLOW`] is changed to make the test pass.
    #[test]
    #[ignore = "makes a hundred thousand attempts: two or three minutes in release mode"]
    fn the_capability_table_keeps_its_rule() {
        let scope = Scope {
            sizes: supported_sizes(TWO).to_vec(),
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
            let too_slow = TOO_SLOW.contains(&(size, style, cap));
            let listed = attempts.request.is_offered();
            if let Some(objection) = objection(is_enough(reached, all), listed, too_slow) {
                wrong.push(format!(
                    "size {size}, {style}, {cap} {objection}: {reached} of {all}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
