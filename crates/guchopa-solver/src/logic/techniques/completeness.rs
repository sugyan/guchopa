//! The completeness of the techniques inside one line: together they find
//! every cell that the line forces.
//!
//! A cell of a line is *forced* when it is empty and holds the same hand
//! in every valid completion of the line. The test walks through the
//! lines of a size, keeps those that at least one valid line completes,
//! and climbs the ladder in each of them the way the solver does: it
//! applies the first instance of the cheapest technique and starts over,
//! until no technique has an instance. With every technique of
//! [`IN_LINE`], and no limit on the completions that `line-enumeration`
//! lists, no forced cell may be left. Without `line-enumeration` some
//! are, and the test counts them: these are the lines that a person has
//! to think through as a whole.

use std::ops::ControlFlow;

use guchopa_core::{Hand, HandSet};

use super::testing::{Sketch, every_line, sampled_lines};
use super::{IN_LINE, Instance, scan_line};
use crate::logic::step::{Difficulty, Technique};
use crate::testing::Lcg;

/// The line of `sketch` after the first `rungs` techniques of the ladder
/// have filled what they can: the first instance of the cheapest technique
/// is applied, and the climb starts over, until none of them has an
/// instance.
fn climb(sketch: &Sketch, rungs: usize) -> Sketch {
    let mut sketch = sketch.clone();
    while let Some(instance) = first_instance(&sketch, rungs) {
        for (cell, hand) in instance.placements() {
            let pos = sketch.line.position(cell).expect("a cell of the line");
            assert_eq!(sketch.cells[usize::from(pos)], None, "{instance:?}");
            sketch.cells[usize::from(pos)] = Some(hand);
        }
    }
    sketch
}

/// The first instance in the line of `sketch` among the first `rungs`
/// techniques of the ladder, the cheapest technique first.
fn first_instance(sketch: &Sketch, rungs: usize) -> Option<Instance> {
    let view = sketch.view();
    let mut first = None;
    for technique in &IN_LINE[..rungs] {
        let _ = scan_line(*technique, &view, usize::MAX, &mut |instance| {
            first = Some(*instance);
            ControlFlow::Break(())
        });
        if first.is_some() {
            break;
        }
    }
    first
}

/// The forced cells of the line of `sketch`, by their positions, each
/// with its hand.
fn forced(sketch: &Sketch) -> Vec<(usize, Hand)> {
    let completions = sketch.completions();
    let mut forced = Vec::new();
    for pos in sketch.empty() {
        let candidates = completions.candidates(u8::try_from(pos).unwrap());
        let mut hands = candidates.iter();
        if let (Some(hand), None) = (hands.next(), hands.next()) {
            assert_eq!(candidates, HandSet::only(hand));
            forced.push((pos, hand));
        }
    }
    forced
}

/// What the climbs of the lines of one size found.
#[derive(Debug, Default, PartialEq, Eq)]
struct Tally {
    /// The lines with a completion.
    lines: usize,
    /// The lines with a forced cell, and those cells.
    forcing: usize,
    forced: usize,
    /// The lines in which the techniques below `line-enumeration` leave a
    /// forced cell empty, and those cells.
    missing: usize,
    missed: usize,
}

/// Climbs the ladder in the line of `sketch`, if the line has a
/// completion, and adds what happens to `tally`.
///
/// # Panics
///
/// Panics if the whole ladder leaves a forced cell empty or fills a cell
/// that is not forced.
fn check(sketch: &Sketch, tally: &mut Tally) {
    if sketch.completions().is_empty() {
        return;
    }
    let forced = forced(sketch);
    tally.lines += 1;
    tally.forcing += usize::from(!forced.is_empty());
    tally.forced += forced.len();

    // With every technique, the forced cells are filled and nothing else.
    let full = climb(sketch, IN_LINE.len());
    let mut expected = sketch.cells.clone();
    for &(pos, hand) in &forced {
        expected[pos] = Some(hand);
    }
    assert_eq!(full.cells, expected, "{sketch:?}");

    // Without the last technique, the rest fills only forced cells.
    let partial = climb(sketch, IN_LINE.len() - 1);
    let missed = forced
        .iter()
        .filter(|&&(pos, _)| partial.cells[pos].is_none())
        .count();
    for (pos, hand) in partial.cells.iter().enumerate() {
        assert!(hand.is_none() || *hand == expected[pos], "{sketch:?}");
    }
    tally.missing += usize::from(missed > 0);
    tally.missed += missed;
}

#[test]
fn the_last_technique_of_a_line_is_line_enumeration() {
    assert_eq!(IN_LINE.last(), Some(&Technique::LineEnumeration));
}

#[test]
fn the_ladder_finds_every_forced_cell_of_a_small_line() {
    let mut tally = Tally::default();
    every_line(4, &mut |sketch| check(sketch, &mut tally));
    // On a line of four cells the cheaper techniques find everything.
    let expected = Tally {
        lines: 662,
        forcing: 560,
        forced: 1_000,
        missing: 0,
        missed: 0,
    };
    assert_eq!(tally, expected);

    let mut tally = Tally::default();
    every_line(6, &mut |sketch| check(sketch, &mut tally));
    // The cheaper techniques leave a forced cell in 16 of the 22,748
    // lines that have one, a single cell in each. All of them are one
    // line seen from both ends and with the hands swapped: `=` joins the
    // first two cells, the fourth or the fifth cell holds a hand, and the
    // slot behind the pair carries `x` or nothing. The line has two
    // completions, one for each hand in the pair, and they agree on the
    // other one of the fourth and the fifth cell.
    let expected = Tally {
        lines: 24_054,
        forcing: 22_748,
        forced: 58_536,
        missing: 16,
        missed: 16,
    };
    assert_eq!(tally, expected);
}

/// The techniques of the tier hard have nothing to do in a line of four
/// cells, nor in one of six cells without a sign: the easier ones find
/// every forced cell there. This is why no puzzle of 4x4 and no puzzle of
/// 6x6 without signs is rated hard.
#[test]
fn a_line_of_four_and_one_of_six_without_signs_need_no_hard_technique() {
    let easier = |technique: &&Technique| technique.difficulty() <= Difficulty::Medium;
    let rungs = IN_LINE.iter().take_while(easier).count();
    assert!(!IN_LINE[rungs..].iter().any(|technique| easier(&technique)));

    let mut lines = 0;
    let mut check = |sketch: &Sketch| {
        if sketch.completions().is_empty() {
            return;
        }
        let easier = climb(sketch, rungs);
        let all = climb(sketch, IN_LINE.len());
        assert_eq!(easier.cells, all.cells, "{sketch:?}");
        lines += 1;
    };
    every_line(4, &mut check);
    every_line(6, &mut |sketch| {
        if sketch.signs.iter().all(Option::is_none) {
            check(sketch);
        }
    });
    assert!(lines > 662, "{lines} lines");
}

/// Prints the tally of the sampled lines of each size; `--nocapture` shows
/// it.
#[test]
fn the_ladder_finds_every_forced_cell_of_a_sampled_line() {
    let mut rng = Lcg(3);
    for n in [8, 10, 16] {
        let mut tally = Tally::default();
        sampled_lines(n, 20_000, &mut rng, &mut |sketch| check(sketch, &mut tally));
        println!("lines of size {n}: {tally:?}");
        // The longer a line, the more often it takes the last technique.
        assert!(0 < tally.missing && tally.missing < tally.forcing, "{n}");
    }
}
