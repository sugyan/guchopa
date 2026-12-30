//! The technique `cross-pair-count`: every pair of empty cells joined by `x`
//! takes each hand once, which can use up a hand.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, cells, edges, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// Visits the hands, rock first, whose cells in `view` together with the
/// pairs of [`pairs`] add up to the quota while an empty cell lies outside
/// the pairs. Every such cell takes the other hand.
///
/// A line without a pair has no instance: there the count is the premise of
/// `quota-full`, and the step belongs to that technique alone.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let pairs = pairs(view);
    let outside = view.empty() & !(pairs | pairs << 1);
    if pairs == 0 || outside == 0 {
        return ControlFlow::Continue(());
    }
    for (a, b) in TWO_HANDS {
        if view.count(a) + pairs.count_ones() == view.quota() {
            let kind = Kind::CrossPairCount;
            visit(&Instance::new(
                view,
                a,
                kind,
                placing(b, outside),
                view.held(a),
            ))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand`.
pub(super) fn reason(view: &LineView, hand: Hand) -> Reason {
    let line = view.line();
    Reason::CrossPairCount {
        line,
        pairs: edges(line, pairs(view)),
        hand,
        cells: cells(line, view.held(hand)),
    }
}

/// The slots of the pairs that the technique counts: slots that carry `x`
/// between two empty cells, no two of which share a cell.
///
/// The slots are chosen from the start of the line: a slot is taken when it
/// qualifies and the slot before it was not taken. No choice has more
/// pairs.
pub(crate) fn pairs(view: &LineView) -> u16 {
    let empty = view.empty();
    let mut open = view.differ() & empty & (empty >> 1);
    let mut taken = 0;
    while open != 0 {
        let first = open & open.wrapping_neg();
        taken |= first;
        // The next slot shares a cell with this one.
        open &= !(first | first << 1);
    }
    taken
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Line, Sign};

    use crate::logic::state::TWO_HANDS;
    use crate::logic::step::{Reason, Step, Technique};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, down, place, right, steps,
    };

    #[test]
    fn a_cross_pair_holds_the_last_rock_of_a_row() {
        let found = steps(
            Technique::CrossPairCount,
            "
            +-------------+
            | .x. R R . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let expected = Step {
            technique: Technique::CrossPairCount,
            actions: vec![place(0, 4, P), place(0, 5, P)],
            reason: Reason::CrossPairCount {
                line: Line::Row(0),
                pairs: vec![right(0, 0)],
                hand: R,
                cells: vec![cell(0, 2), cell(0, 3)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_cross_pair_holds_the_last_paper_of_a_column() {
        let found = steps(
            Technique::CrossPairCount,
            "
            +---------+
            | . . . . |
            |   x     |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . P . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::CrossPairCount,
            actions: vec![place(2, 1, R)],
            reason: Reason::CrossPairCount {
                line: Line::Col(1),
                pairs: vec![down(0, 1)],
                hand: P,
                cells: vec![cell(3, 1)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn every_cross_pair_counts() {
        let found = steps(
            Technique::CrossPairCount,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | .x. .x. R . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let expected = Step {
            technique: Technique::CrossPairCount,
            actions: vec![place(2, 5, P)],
            reason: Reason::CrossPairCount {
                line: Line::Row(2),
                pairs: vec![right(2, 0), right(2, 2)],
                hand: R,
                cells: vec![cell(2, 4)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn of_two_crosses_that_share_a_cell_the_first_is_the_pair() {
        let found = steps(
            Technique::CrossPairCount,
            "
            +-----------------+
            | .x.x. R R . R . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        let expected = Step {
            technique: Technique::CrossPairCount,
            actions: vec![place(0, 2, P), place(0, 5, P), place(0, 7, P)],
            reason: Reason::CrossPairCount {
                line: Line::Row(0),
                pairs: vec![right(0, 0)],
                hand: R,
                cells: vec![cell(0, 3), cell(0, 4), cell(0, 6)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_line_without_a_pair_is_no_instance() {
        let board = "
            +---------+
            | R . R . |
            |         |
            | . . . . |
            |         |
            | Px. P . |
            |         |
            | . . . . |
            +---------+";
        // The first row holds both of its rock and the third both of its
        // paper, the premise of `quota-full`; no cross joins two empty
        // cells there.
        assert_eq!(steps(Technique::CrossPairCount, board), []);
        let full: Vec<_> = steps(Technique::QuotaFull, board)
            .into_iter()
            .map(|step| step.actions)
            .collect();
        assert_eq!(
            full,
            [
                vec![place(0, 1, P), place(0, 3, P)],
                vec![place(2, 1, R), place(2, 3, R)],
            ]
        );
    }

    #[test]
    fn a_count_that_is_one_short_is_no_instance() {
        let found = steps(
            Technique::CrossPairCount,
            "
            +-------------+
            | .x. R . . . |
            |             |
            | . . . . . . |
            |             |
            | Rx. R . . . |
            |             |
            | . . . . . . |
            |             |
            | .x.x. R . . |
            |             |
            | .=. . R R . |
            +-------------+",
        );
        // From the top: one pair and one rock are one short of three; a
        // cross with a placed end is no pair; two crosses that share a cell
        // are one pair; an equal pair is no cross pair.
        assert_eq!(found, []);
    }

    #[test]
    fn a_line_without_a_cell_outside_the_pairs_is_no_instance() {
        let found = steps(
            Technique::CrossPairCount,
            "
            +---------+
            | .x. R P |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        assert_eq!(found, []);
    }

    /// The technique as it is defined. The pairs: walk
    /// the positions from the start; at a slot that carries `x` between two
    /// empty cells, take it and go on two cells further, otherwise one. If
    /// there is a pair, the placed A and the pairs together are `h` and an
    /// empty cell lies outside the pairs, every such cell is B. A is rock
    /// first.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut pairs = Vec::new();
        let mut at = 0;
        while at + 1 < sketch.len() {
            if sketch.is_empty_pair(at, Sign::Differ) {
                pairs.push(at);
                at += 2;
            } else {
                at += 1;
            }
        }
        let outside: Vec<usize> = sketch
            .empty()
            .into_iter()
            .filter(|&pos| pairs.iter().all(|&pair| pos != pair && pos != pair + 1))
            .collect();

        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.cells_at(&sketch.holding(a));
            if pairs.is_empty()
                || holding.len() + pairs.len() != sketch.quota()
                || outside.is_empty()
            {
                continue;
            }
            found.push(Expected {
                step: Step {
                    technique: Technique::CrossPairCount,
                    actions: outside.iter().map(|&pos| sketch.place(pos, b)).collect(),
                    reason: Reason::CrossPairCount {
                        line: sketch.line,
                        pairs: pairs.iter().map(|&pair| sketch.edge(pair)).collect(),
                        hand: a,
                        cells: holding.clone(),
                    },
                },
                premises: holding,
            });
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::CrossPairCount, definition);
    }
}
