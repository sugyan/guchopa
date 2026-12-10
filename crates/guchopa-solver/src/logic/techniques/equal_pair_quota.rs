//! The technique `equal-pair-quota`: two empty cells joined by `=` cannot
//! take a hand that the line lacks only once.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, bits, cells, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// Visits, for every hand that `view` lacks exactly once, rock first, the
/// slots that carry `=` between two empty cells, by ascending position. The
/// two cells take the other hand.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    let pairs = view.same() & empty & (empty >> 1);
    for (a, b) in TWO_HANDS {
        if view.count(a) + 1 == view.quota() {
            for pos in bits(pairs) {
                let kind = Kind::EqualPairQuota { pos };
                let pair = placing(b, 0b11 << pos);
                visit(&Instance::new(view, a, kind, pair, view.held(a)))?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand` at the slot `pos`.
pub(super) fn reason(view: &LineView, pos: u8, hand: Hand) -> Reason {
    let line = view.line();
    Reason::EqualPairQuota {
        line,
        edge: line.edge(pos),
        hand,
        cells: cells(line, view.held(hand)),
    }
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
    fn an_equal_pair_cannot_hold_the_last_rock_of_a_row() {
        let found = steps(
            Technique::EqualPairQuota,
            "
            +-------------+
            | . . . . . . |
            |             |
            | R . R .=. . |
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
            technique: Technique::EqualPairQuota,
            actions: vec![place(1, 3, P), place(1, 4, P)],
            reason: Reason::EqualPairQuota {
                line: Line::Row(1),
                edge: right(1, 3),
                hand: R,
                cells: vec![cell(1, 0), cell(1, 2)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn an_equal_pair_cannot_hold_the_last_paper_of_a_column() {
        let found = steps(
            Technique::EqualPairQuota,
            "
            +---------+
            | . . P . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |     =   |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::EqualPairQuota,
            actions: vec![place(2, 2, R), place(3, 2, R)],
            reason: Reason::EqualPairQuota {
                line: Line::Col(2),
                edge: down(2, 2),
                hand: P,
                cells: vec![cell(0, 2)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_line_that_lacks_two_or_a_pair_that_is_not_empty_is_no_instance() {
        let found = steps(
            Technique::EqualPairQuota,
            "
            +-------------+
            | R . . .=. . |
            |             |
            | . . . . . . |
            |             |
            | R . R .x. . |
            |             |
            | . . . . . . |
            |             |
            | R . R .=P . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        // From the top: the row lacks two rocks, the sign is no `=`, one
        // end of the pair is placed.
        assert_eq!(found, []);
    }

    #[test]
    fn the_instances_come_by_line_by_hand_and_by_position() {
        let found = steps(
            Technique::EqualPairQuota,
            "
            +-------------+
            | R R P P .=. |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | P P .=. .=. |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let quota = |line: Line, pos, hand, cells, actions| Step {
            technique: Technique::EqualPairQuota,
            actions,
            reason: Reason::EqualPairQuota {
                line,
                edge: line.edge(pos),
                hand,
                cells,
            },
        };
        // Neither row has a solution. In the first one both hands are
        // short by one, and rock comes first.
        let expected = [
            quota(
                Line::Row(0),
                4,
                R,
                vec![cell(0, 0), cell(0, 1)],
                vec![place(0, 4, P), place(0, 5, P)],
            ),
            quota(
                Line::Row(0),
                4,
                P,
                vec![cell(0, 2), cell(0, 3)],
                vec![place(0, 4, R), place(0, 5, R)],
            ),
            quota(
                Line::Row(3),
                2,
                P,
                vec![cell(3, 0), cell(3, 1)],
                vec![place(3, 2, R), place(3, 3, R)],
            ),
            quota(
                Line::Row(3),
                4,
                P,
                vec![cell(3, 0), cell(3, 1)],
                vec![place(3, 4, R), place(3, 5, R)],
            ),
        ];
        assert_eq!(found, expected);
    }

    /// The technique as it is defined: the slot between
    /// `i` and `i + 1` carries `=`, both ends are empty and the line has
    /// exactly `h - 1` placed A; both ends are B. A is rock first, and the
    /// slots are scanned for each hand.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.cells_at(&sketch.holding(a));
            if holding.len() + 1 != sketch.quota() {
                continue;
            }
            for i in 0..sketch.len() - 1 {
                if !sketch.is_empty_pair(i, Sign::Same) {
                    continue;
                }
                found.push(Expected {
                    step: Step {
                        technique: Technique::EqualPairQuota,
                        actions: vec![sketch.place(i, b), sketch.place(i + 1, b)],
                        reason: Reason::EqualPairQuota {
                            line: sketch.line,
                            edge: sketch.edge(i),
                            hand: a,
                            cells: holding.clone(),
                        },
                    },
                    premises: holding.clone(),
                });
            }
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::EqualPairQuota, definition);
    }
}
