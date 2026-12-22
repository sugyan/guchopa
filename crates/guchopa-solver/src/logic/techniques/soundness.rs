//! The soundness of the techniques inside one line: whatever a technique
//! concludes holds in every valid completion of the line.
//!
//! The test walks through the lines of a size, cells and signs alike, and
//! keeps those that at least one valid line completes. In each it runs
//! every technique of [`IN_LINE`] and checks every instance twice: against
//! the completions of the line as it is, and against the completions of
//! the line with nothing placed but the premises of the instance, which
//! are all that a conclusion may rely on.

use guchopa_core::HandSet;

use super::IN_LINE;
use super::testing::{Sketch, every_line, instances, sampled_lines};
use crate::logic::step::Technique;
use crate::testing::Lcg;

/// How often each technique of [`IN_LINE`] was checked.
type Tally = [usize; IN_LINE.len()];

/// Checks every instance of every technique in the line of `sketch`, if the
/// line has a completion.
fn check(sketch: &Sketch, tally: &mut Tally) {
    let completions = sketch.completions();
    if completions.is_empty() {
        return;
    }
    let view = sketch.view();
    for (index, technique) in IN_LINE.into_iter().enumerate() {
        for instance in instances(technique, &view) {
            assert_eq!(instance.technique(), technique);
            let position = |cell| sketch.line.position(cell).expect("a cell of the line");

            // Only the premises stay placed.
            let mut bare = sketch.clone();
            for (pos, hand) in (0..).zip(&mut bare.cells) {
                if instance.premises >> pos & 1 == 0 {
                    *hand = None;
                }
            }
            let from_premises = bare.completions();

            let mut filled = 0;
            for (cell, hand) in instance.placements() {
                let pos = position(cell);
                assert_eq!(sketch.cells[usize::from(pos)], None, "{instance:?}");
                let forced = HandSet::only(hand);
                assert_eq!(completions.candidates(pos), forced, "{instance:?}");
                assert_eq!(from_premises.candidates(pos), forced, "{instance:?}");
                filled += 1;
            }
            assert!(filled > 0, "{instance:?}");
            tally[index] += 1;
        }
    }
}

#[test]
fn every_conclusion_holds_in_every_completion_of_a_small_line() {
    for n in [4, 6] {
        let mut tally = Tally::default();
        every_line(n, &mut |sketch| check(sketch, &mut tally));
        // Every technique had something to say, except that a line of four
        // cells has no room for a cell beside a block, nor for one beside a
        // group of `group-count` and a cell that holds the hand, and none
        // for a `last-pair`: it lacks a hand twice while it holds none of
        // it. If one of its completions has the other hand in the pair,
        // the hand is in the two other cells, so the whole line is empty,
        // and with the two hands swapped the completion is the one that
        // the technique tries.
        for (technique, checked) in IN_LINE.into_iter().zip(tally) {
            let cramped = n == 4
                && matches!(
                    technique,
                    Technique::LastPair | Technique::GroupCount | Technique::BalancedBlock
                );
            assert_eq!(checked == 0, cramped, "{n}: {technique}");
        }
    }
}

#[test]
fn every_conclusion_holds_in_every_completion_of_a_sampled_line() {
    let mut rng = Lcg(2);
    for n in [8, 10, 16] {
        let mut tally = Tally::default();
        sampled_lines(n, 20_000, &mut rng, &mut |sketch| check(sketch, &mut tally));
        assert!(tally.iter().all(|&checked| checked > 0), "{n}: {tally:?}");
    }
}

#[test]
fn the_techniques_are_listed_in_the_order_of_the_ladder() {
    assert_eq!(IN_LINE, Technique::LADDER[..IN_LINE.len()]);
}
