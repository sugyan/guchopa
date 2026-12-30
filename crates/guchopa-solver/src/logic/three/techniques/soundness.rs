//! The soundness of the table and of the techniques inside one line:
//! whatever they say holds in every valid completion of the line.
//!
//! The test takes a line with some of its cells placed and some of its
//! slots signed on a board that is empty otherwise, with and without marks,
//! and keeps it when a valid line completes it. No completion may have a
//! hand that the table excludes, and every completion has to agree with
//! every action of every instance of every technique of [`ON_BOARD`]. A new
//! technique joins the test by joining that list.
//!
//! The rules live inside the lines, so this covers what one line can teach.
//! What the table carries from one line to another through a sign is held to
//! the solutions of whole boards in the tests of `logic::three`.

use std::ops::ControlFlow;

use guchopa_core::{Hand, HandSet, Sign};

use super::{Limits, ON_BOARD, scan};
use crate::logic::LogicConfig;
use crate::logic::step::Action;
use crate::logic::three::table::{Level, Table};
use crate::logic::three::testing::{LINKS, Sketch, every_line, sampled_lines};
use crate::testing::Lcg;

/// What a test has seen.
#[derive(Debug, Default, PartialEq, Eq)]
struct Tally {
    /// The lines with a completion and at least one empty cell.
    lines: usize,
    /// The hands that the table excludes in their empty cells.
    exclusions: usize,
    /// The instances by the technique, in the order of [`ON_BOARD`].
    instances: [usize; ON_BOARD.len()],
}

impl Tally {
    /// Checks everything that the solver says about the line of `sketch`.
    fn check(&mut self, sketch: &Sketch) {
        if sketch.cells.iter().all(Option::is_some) {
            return;
        }
        let completions = sketch.completions();
        if completions.is_empty() {
            return;
        }
        self.lines += 1;
        // The rest of the board is bare, so nothing is said about it.
        let there = |cell| {
            let pos = sketch.line.position(cell).expect("a cell of the line");
            assert_eq!(sketch.cells[usize::from(pos)], None);
            completions.candidates(pos)
        };
        let state = sketch.state();
        let mut table = Table::default();
        table.raise(&state, Level::Full);
        for hand in Hand::ALL {
            for cell in table.excluded(Level::Full)[hand.index()].iter() {
                assert!(!there(cell).contains(hand), "{hand} {cell:?} {sketch:?}");
                self.exclusions += 1;
            }
        }
        let limits = Limits::of(&LogicConfig::default());
        for (technique, count) in ON_BOARD.into_iter().zip(&mut self.instances) {
            let _ = scan(technique, &state, &mut table, limits, &mut |instance| {
                for action in instance.actions() {
                    let left = there(action.cell());
                    let holds = match action {
                        Action::Place { hand, .. } => left == HandSet::only(hand),
                        Action::Eliminate { hand, .. } => !left.contains(hand),
                    };
                    assert!(holds, "{action:?} of {instance:?} in {sketch:?}");
                }
                *count += 1;
                ControlFlow::Continue(())
            });
        }
    }
}

/// Checks every `stride`-th line of six cells with `signs`.
fn check_every_line(signs: &[Sign], stride: usize) -> Tally {
    let mut tally = Tally::default();
    every_line(signs, stride, &mut |sketch| tally.check(sketch));
    tally
}

/// Checks `count` random lines of size `n`.
fn check_sampled_lines(rng: &mut Lcg, n: u8, count: usize) -> Tally {
    let mut tally = Tally::default();
    sampled_lines(rng, n, count, &mut |sketch| tally.check(sketch));
    tally
}

#[test]
fn what_is_said_about_a_line_of_six_holds_in_every_completion() {
    let tally = check_every_line(&Sign::ALL, 101);
    assert!(tally.lines > 5_000, "{tally:?}");
    assert!(tally.instances.iter().all(|&count| count > 50), "{tally:?}");
}

#[test]
#[ignore = "slow without optimization: every line of six cells with every sign"]
fn what_is_said_about_every_line_of_six_holds_in_every_completion() {
    // The numbers are those of an exhaustive count, so a change to what
    // the table or a technique finds in a line shows here.
    let expected = Tally {
        lines: 145_702,
        exclusions: 347_160,
        instances: [
            209_100, 34_560, 25_920, 65_016, 30_906, 4_344, 4_176, 56_976, 55_308, 138_888, 774,
        ],
    };
    assert_eq!(check_every_line(&LINKS, 1), expected);
    let expected = Tally {
        lines: 725_292,
        exclusions: 1_895_820,
        instances: [
            776_196, 273_780, 188_082, 241_572, 126_678, 12_324, 10_260, 290_256, 287_328, 672_546,
            7_320,
        ],
    };
    assert_eq!(check_every_line(&Sign::ALL, 1), expected);
}

#[test]
fn what_is_said_about_a_longer_or_a_marked_line_holds_in_every_completion() {
    let mut rng = Lcg(71);
    for (n, count) in [(6, 4_000), (9, 3_000), (12, 600)] {
        let tally = check_sampled_lines(&mut rng, n, count);
        assert!(
            tally.instances.iter().all(|&count| count > 20),
            "{n}: {tally:?}"
        );
    }
}

#[test]
#[ignore = "slow without optimization: many lines of nine and twelve cells"]
fn what_is_said_about_many_longer_lines_holds_in_every_completion() {
    let mut rng = Lcg(72);
    for (n, count) in [(6, 400_000), (9, 400_000), (12, 60_000)] {
        let tally = check_sampled_lines(&mut rng, n, count);
        assert!(
            tally.instances.iter().all(|&count| count > 2_000),
            "{n}: {tally:?}"
        );
    }
}
