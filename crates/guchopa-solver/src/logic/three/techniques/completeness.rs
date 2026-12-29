//! The completeness of the techniques inside one line: where the line says
//! something new about a cell, one of them finds something.
//!
//! A line *says something new* when an empty cell has a candidate, a hand
//! that the exclusion table does not exclude there at any reach, which the
//! cell holds in no valid completion of the line. A hand that the table
//! excludes does not count: the table has said it, and no technique has to
//! say it again.
//!
//! Without a limit on the completions that a `line-fit` lists, no such line
//! may be *silent*, which means without an instance. With the limits of the
//! solver, those of `long-line-fit` included, a line of six cells is silent
//! at most when it has marks, and few longer ones are. The tests count them.
//! They are left to the what-if, or to what the rest of the board says about
//! the line.
//!
//! The tests also count the lines on which a `long-line-fit` is the only
//! technique with an instance. A line of six cells without marks has to have
//! an `x` for that. What the README of the crate and the record of the
//! calibration say about the `x` comes from this count.

use std::ops::ControlFlow;

use guchopa_core::{Hand, Sign};

use super::{Limits, ON_BOARD, scan};
use crate::logic::LogicConfig;
use crate::logic::step::Technique;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};
use crate::logic::three::testing::{LINKS, Sketch, every_line, sampled_lines};
use crate::testing::Lcg;

/// What a test has seen.
#[derive(Debug, Default, PartialEq, Eq)]
struct Tally {
    /// The lines with a completion and at least one empty cell.
    lines: usize,
    /// Those that say something new.
    telling: usize,
    /// Those of them on which `long-line-fit` has an instance and none of
    /// the techniques before it has one, which are those up to the hard tier.
    only_long: usize,
    /// Those of them without an instance under the limits of the solver.
    silent: usize,
}

impl Tally {
    /// Looks at the line of `sketch`.
    ///
    /// # Panics
    ///
    /// Panics if the line says something new and no technique finds
    /// anything, however many completions a `line-fit` may list.
    fn check(&mut self, sketch: &Sketch) {
        if sketch.cells.iter().all(Option::is_some) {
            return;
        }
        let completions = sketch.completions();
        if completions.is_empty() {
            return;
        }
        self.lines += 1;
        let state = sketch.state();
        let mut table = Table::default();
        table.raise(&state, Level::Full);
        let excluded = table.excluded(Level::Full);
        let is_new = |hand: Hand| {
            let mut empty = sketch.line.cells(state.size());
            empty.any(|cell| {
                let pos = sketch.line.position(cell).expect("a cell of the line");
                state.get(cell).is_none()
                    && !excluded[hand.index()].contains(cell)
                    && !completions.candidates(pos).contains(hand)
            })
        };
        if !Hand::ALL.into_iter().any(is_new) {
            return;
        }
        self.telling += 1;
        let limits = Limits::of(&LogicConfig::default());
        match cheapest(&state, &mut table, limits) {
            Some(Technique::LongLineFit) => self.only_long += 1,
            Some(_) => {}
            None => {
                self.silent += 1;
                let without_limit = Limits {
                    completions: usize::MAX,
                    ..limits
                };
                let found = cheapest(&state, &mut table, without_limit);
                assert!(found.is_some(), "{sketch:?}");
            }
        }
    }
}

/// The first technique of the ladder that has an instance on the board.
fn cheapest(state: &State, table: &mut Table, limits: Limits) -> Option<Technique> {
    ON_BOARD.into_iter().find(|&technique| {
        let flow = scan(technique, state, table, limits, &mut |_| {
            ControlFlow::Break(())
        });
        flow.is_break()
    })
}

/// Looks at every `stride`-th line of six cells with `signs`.
fn count_every_line(signs: &[Sign], stride: usize) -> Tally {
    let mut tally = Tally::default();
    every_line(signs, stride, &mut |sketch| tally.check(sketch));
    tally
}

/// Looks at `count` random lines of size `n`.
fn count_sampled_lines(rng: &mut Lcg, n: u8, count: usize) -> Tally {
    let mut tally = Tally::default();
    sampled_lines(rng, n, count, &mut |sketch| tally.check(sketch));
    tally
}

#[test]
fn a_line_of_six_that_says_something_new_has_an_instance() {
    let tally = count_every_line(&LINKS, 13);
    assert!(tally.telling > 5_000, "{tally:?}");
    assert_eq!([tally.only_long, tally.silent], [0, 0], "{tally:?}");
    let tally = count_every_line(&Sign::ALL, 101);
    assert!(tally.telling > 3_000, "{tally:?}");
    assert!(tally.only_long > 0, "{tally:?}");
    assert_eq!(tally.silent, 0, "{tally:?}");
}

/// Prints the tallies; `--nocapture` shows them.
#[test]
#[ignore = "slow without optimization: every line of six cells with every sign"]
fn every_line_of_six_that_says_something_new_has_an_instance() {
    let tally = count_every_line(&LINKS, 1);
    println!("lines of six cells with links: {tally:?}");
    let expected = Tally {
        lines: 145_702,
        telling: 104_712,
        only_long: 0,
        silent: 0,
    };
    assert_eq!(tally, expected);

    // A `differ` ties no unit together, so the techniques know less about
    // it: on one of the telling lines in 378 those up to the hard tier find
    // nothing, and a `long-line-fit` does.
    let tally = count_every_line(&Sign::ALL, 1);
    println!("lines of six cells with every sign: {tally:?}");
    let expected = Tally {
        lines: 725_292,
        telling: 494_718,
        only_long: 1_308,
        silent: 0,
    };
    assert_eq!(tally, expected);
}

#[test]
fn a_longer_or_a_marked_line_that_says_something_new_has_an_instance() {
    let mut rng = Lcg(73);
    for (n, count) in [(6, 3_000), (9, 1_000), (12, 150)] {
        let tally = count_sampled_lines(&mut rng, n, count);
        assert!(tally.telling > count / 5, "{n}: {tally:?}");
    }
}

/// Prints the tallies; `--nocapture` shows them.
#[test]
#[ignore = "slow without optimization: many lines of nine and twelve cells"]
fn many_longer_lines_that_say_something_new_have_an_instance() {
    let mut rng = Lcg(74);
    for (n, count) in [(6, 200_000), (9, 200_000), (12, 40_000)] {
        let tally = count_sampled_lines(&mut rng, n, count);
        println!("random lines of {n} cells: {tally:?}");
        assert!(tally.telling > count / 5, "{n}: {tally:?}");
        assert!(tally.silent < tally.telling / 500, "{n}: {tally:?}");
    }
}
