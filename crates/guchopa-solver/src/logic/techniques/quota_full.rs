//! The technique `quota-full`: a line that holds all of one hand takes the
//! other hand everywhere else.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, cells, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// Visits the hands that `view` holds as often as a line may while it still
/// has empty cells, rock first. The empty cells take the other hand.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    for (a, b) in TWO_HANDS {
        if view.count(a) == view.quota() && empty != 0 {
            let kind = Kind::QuotaFull;
            visit(&Instance::new(
                view,
                a,
                kind,
                placing(b, empty),
                view.held(a),
            ))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand`.
pub(super) fn reason(view: &LineView, hand: Hand) -> Reason {
    let line = view.line();
    Reason::QuotaFull {
        line,
        hand,
        cells: cells(line, view.held(hand)),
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
    fn a_row_with_all_its_rocks_takes_paper_everywhere_else() {
        let found = steps(
            Technique::QuotaFull,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | R . R P . R |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let expected = Step {
            technique: Technique::QuotaFull,
            actions: vec![place(2, 1, P), place(2, 4, P)],
            reason: Reason::QuotaFull {
                line: Line::Row(2),
                hand: R,
                cells: vec![cell(2, 0), cell(2, 2), cell(2, 5)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_column_with_all_its_papers_takes_rock_everywhere_else() {
        let found = steps(
            Technique::QuotaFull,
            "
            +---------+
            | . P . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . P . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::QuotaFull,
            actions: vec![place(1, 1, R), place(2, 1, R)],
            reason: Reason::QuotaFull {
                line: Line::Col(1),
                hand: P,
                cells: vec![cell(0, 1), cell(3, 1)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_line_that_lacks_a_hand_or_has_no_empty_cell_is_no_instance() {
        let found = steps(
            Technique::QuotaFull,
            "
            +---------+
            | R R P P |
            |         |
            | . . . . |
            |         |
            | . P . . |
            |         |
            | . . . . |
            +---------+",
        );
        assert_eq!(found, []);
    }

    #[test]
    fn the_full_lines_come_rows_first() {
        let found = steps(
            Technique::QuotaFull,
            "
            +---------+
            | R . R . |
            |         |
            | . . . . |
            |         |
            | P . . . |
            |         |
            | P . . . |
            +---------+",
        );
        let full = |line, hand, cells, actions| Step {
            technique: Technique::QuotaFull,
            actions,
            reason: Reason::QuotaFull { line, hand, cells },
        };
        let expected = [
            full(
                Line::Row(0),
                R,
                vec![cell(0, 0), cell(0, 2)],
                vec![place(0, 1, P), place(0, 3, P)],
            ),
            full(
                Line::Col(0),
                P,
                vec![cell(2, 0), cell(3, 0)],
                vec![place(1, 0, R)],
            ),
        ];
        assert_eq!(found, expected);
    }

    /// The technique as it is defined: the line holds `h`
    /// placed A and at least one empty cell, and every empty cell is B.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.cells_at(&sketch.holding(a));
            let empty = sketch.empty();
            if holding.len() != sketch.quota() || empty.is_empty() {
                continue;
            }
            found.push(Expected {
                step: Step {
                    technique: Technique::QuotaFull,
                    actions: empty.iter().map(|&at| sketch.place(at, b)).collect(),
                    reason: Reason::QuotaFull {
                        line: sketch.line,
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
        assert_scan_follows(Technique::QuotaFull, definition);
    }
}
