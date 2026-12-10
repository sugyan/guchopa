//! The technique `pair`: two equal neighbours close the cells beside them.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, bits, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// Visits the pairs of neighbouring cells of `view` that hold the same hand
/// and have an empty cell next to them in the line, by ascending position.
/// The empty cells next to a pair take the other hand.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    // The slots with an empty cell right before or right after their two
    // cells.
    let open = empty << 1 | empty >> 2;
    let pairs = TWO_HANDS.map(|(a, _)| view.held(a) & (view.held(a) >> 1) & open);
    for pos in bits(pairs[0] | pairs[1]) {
        let (a, b) = TWO_HANDS[usize::from(pairs[0] >> pos & 1 == 0)];
        let pair = 0b11 << pos;
        let beside = (pair << 1 | pair >> 1) & empty;
        let kind = Kind::Pair { pos };
        visit(&Instance::new(view, a, kind, placing(b, beside), pair))?;
    }
    ControlFlow::Continue(())
}

/// The reason of the instance whose pair starts at `pos` and holds `hand`.
pub(super) fn reason(view: &LineView, pos: u8, hand: Hand) -> Reason {
    let line = view.line();
    Reason::Pair {
        line,
        cells: [line.cell(pos), line.cell(pos + 1)],
        hand,
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::Line;

    use crate::logic::state::TWO_HANDS;
    use crate::logic::step::{Reason, Step, Technique};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, place, steps,
    };

    #[test]
    fn a_pair_closes_the_cells_on_both_sides() {
        let found = steps(
            Technique::Pair,
            "
            +---------+
            | . R R . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Pair,
            actions: vec![place(0, 0, P), place(0, 3, P)],
            reason: Reason::Pair {
                line: Line::Row(0),
                cells: [cell(0, 1), cell(0, 2)],
                hand: R,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_pair_at_the_border_closes_one_cell() {
        let found = steps(
            Technique::Pair,
            "
            +---------+
            | . . P . |
            |         |
            | . . P . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Pair,
            actions: vec![place(2, 2, R)],
            reason: Reason::Pair {
                line: Line::Col(2),
                cells: [cell(0, 2), cell(1, 2)],
                hand: P,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_placed_neighbour_of_a_pair_is_no_action() {
        let found = steps(
            Technique::Pair,
            "
            +---------+
            | P R R . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Pair,
            actions: vec![place(0, 3, P)],
            reason: Reason::Pair {
                line: Line::Row(0),
                cells: [cell(0, 1), cell(0, 2)],
                hand: R,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_pair_between_placed_cells_is_no_instance() {
        let found = steps(
            Technique::Pair,
            "
            +---------+
            | P R R P |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . R P P |
            +---------+",
        );
        // The pair of the last row has a placed cell before it and no cell
        // after it; the equal hands in the columns do not touch.
        assert_eq!(found, []);
    }

    #[test]
    fn two_cells_that_differ_or_do_not_touch_are_no_pair() {
        let found = steps(
            Technique::Pair,
            "
            +---------+
            | R . R . |
            |         |
            | . . . . |
            |         |
            | R P . . |
            |         |
            | . . . . |
            +---------+",
        );
        assert_eq!(found, []);
    }

    #[test]
    fn the_pairs_come_by_line_and_by_position() {
        let found = steps(
            Technique::Pair,
            "
            +-------------+
            | R R . . P P |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | P . . . . . |
            |             |
            | P . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let pair = |line: Line, pos, hand, actions| Step {
            technique: Technique::Pair,
            actions,
            reason: Reason::Pair {
                line,
                cells: [line.cell(pos), line.cell(pos + 1)],
                hand,
            },
        };
        let expected = [
            pair(Line::Row(0), 0, R, vec![place(0, 2, P)]),
            pair(Line::Row(0), 4, P, vec![place(0, 3, R)]),
            pair(Line::Col(0), 3, P, vec![place(2, 0, R), place(5, 0, R)]),
        ];
        assert_eq!(found, expected);
    }

    /// The technique as it is defined: the cells at `i`
    /// and `i + 1` are placed with A, and every empty one of the cells at
    /// `i - 1` and `i + 2` is B.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for i in 0..sketch.len() - 1 {
            for (a, b) in TWO_HANDS {
                if sketch.cells[i] != Some(a) || sketch.cells[i + 1] != Some(a) {
                    continue;
                }
                let beside = [
                    i.checked_sub(1),
                    Some(i + 2).filter(|&at| at < sketch.len()),
                ];
                let actions: Vec<_> = beside
                    .into_iter()
                    .flatten()
                    .filter(|&at| sketch.cells[at].is_none())
                    .map(|at| sketch.place(at, b))
                    .collect();
                if actions.is_empty() {
                    continue;
                }
                let cells = [sketch.cell(i), sketch.cell(i + 1)];
                let line = sketch.line;
                found.push(Expected {
                    step: Step {
                        technique: Technique::Pair,
                        actions,
                        reason: Reason::Pair {
                            line,
                            cells,
                            hand: a,
                        },
                    },
                    premises: cells.to_vec(),
                });
            }
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::Pair, definition);
    }
}
