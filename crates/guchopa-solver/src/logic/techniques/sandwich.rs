//! The technique `sandwich`: a cell between two equal hands takes the other
//! hand.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, bits, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// Visits the empty cells of `view` whose two neighbours in the line hold
/// the same hand, by ascending position. Such a cell takes the other hand.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let between = view.empty() >> 1;
    let ends = TWO_HANDS.map(|(a, _)| view.held(a) & (view.held(a) >> 2) & between);
    for pos in bits(ends[0] | ends[1]) {
        let (a, b) = TWO_HANDS[usize::from(ends[0] >> pos & 1 == 0)];
        let kind = Kind::Sandwich { pos };
        let (middle, outside) = (0b010 << pos, 0b101 << pos);
        visit(&Instance::new(view, a, kind, placing(b, middle), outside))?;
    }
    ControlFlow::Continue(())
}

/// The reason of the instance whose first cell is at `pos` and holds
/// `hand`.
pub(super) fn reason(view: &LineView, pos: u8, hand: Hand) -> Reason {
    let line = view.line();
    Reason::Sandwich {
        line,
        cells: [line.cell(pos), line.cell(pos + 2)],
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
    fn the_cell_between_two_equal_hands_takes_the_other_hand() {
        let found = steps(
            Technique::Sandwich,
            "
            +---------+
            | R . R . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Sandwich,
            actions: vec![place(0, 1, P)],
            reason: Reason::Sandwich {
                line: Line::Row(0),
                cells: [cell(0, 0), cell(0, 2)],
                hand: R,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_sandwich_in_a_column() {
        let found = steps(
            Technique::Sandwich,
            "
            +---------+
            | . . . . |
            |         |
            | . . . P |
            |         |
            | . . . . |
            |         |
            | . . . P |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Sandwich,
            actions: vec![place(2, 3, R)],
            reason: Reason::Sandwich {
                line: Line::Col(3),
                cells: [cell(1, 3), cell(3, 3)],
                hand: P,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_filled_middle_other_hands_or_a_wider_gap_are_no_sandwich() {
        let found = steps(
            Technique::Sandwich,
            "
            +---------+
            | R P R . |
            |         |
            | R . P . |
            |         |
            | . . . . |
            |         |
            | P . . P |
            +---------+",
        );
        assert_eq!(found, []);
    }

    #[test]
    fn the_sandwiches_come_by_line_and_by_position() {
        let found = steps(
            Technique::Sandwich,
            "
            +-------------+
            | R . R . R . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . P |
            |             |
            | . . . . . . |
            |             |
            | . . . . . P |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let sandwich = |line: Line, pos, hand, action| Step {
            technique: Technique::Sandwich,
            actions: vec![action],
            reason: Reason::Sandwich {
                line,
                cells: [line.cell(pos), line.cell(pos + 2)],
                hand,
            },
        };
        let expected = [
            sandwich(Line::Row(0), 0, R, place(0, 1, P)),
            sandwich(Line::Row(0), 2, R, place(0, 3, P)),
            sandwich(Line::Col(5), 2, P, place(3, 5, R)),
        ];
        assert_eq!(found, expected);
    }

    /// The technique as it is defined: the cells at `i`
    /// and `i + 2` are placed with A and the cell at `i + 1` is empty; it
    /// is B.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for i in 0..sketch.len() - 2 {
            for (a, b) in TWO_HANDS {
                let ends = [sketch.cells[i], sketch.cells[i + 2]];
                if ends != [Some(a); 2] || sketch.cells[i + 1].is_some() {
                    continue;
                }
                let cells = [sketch.cell(i), sketch.cell(i + 2)];
                let line = sketch.line;
                found.push(Expected {
                    step: Step {
                        technique: Technique::Sandwich,
                        actions: vec![sketch.place(i + 1, b)],
                        reason: Reason::Sandwich {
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
        assert_scan_follows(Technique::Sandwich, definition);
    }
}
