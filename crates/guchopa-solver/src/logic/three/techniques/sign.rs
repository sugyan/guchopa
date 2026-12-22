//! The technique `sign`: a link with one placed end fills the other end.

use std::ops::ControlFlow;

use guchopa_core::Line;

use super::{Instance, Kind, Visit};
use crate::logic::step::Reason;
use crate::logic::techniques::bits;
use crate::logic::three::cells::Side;
use crate::logic::three::state::State;

/// Visits the slots with a link of which exactly one end is placed, by line
/// with the rows first and then by position. The empty end takes the hand
/// that the link forces. The exclusion table plays no part: the hand is
/// placed also where the table excludes it.
pub(super) fn scan(state: &State, visit: Visit<'_>) -> ControlFlow<()> {
    // The first cells of the edges that point right, and of those that
    // point down, whose ends are not both placed or both empty.
    let empty = state.empty();
    let [rows, cols] = [Side::Right, Side::Down].map(|side| {
        let links = state.links(side, 0) | state.links(side, 1) | state.links(side, 2);
        links & (empty ^ empty.beside(side))
    });
    for line in Line::all(state.size()) {
        let half_placed = match line {
            Line::Row(_) => rows,
            Line::Col(_) => cols,
        };
        if half_placed.is_empty() {
            continue;
        }
        for slot in bits(half_placed.line(line)) {
            for (from, to) in [(slot, slot + 1), (slot + 1, slot)] {
                let cell = line.cell(from);
                if let Some(hand) = state.get(cell) {
                    let forced = state
                        .forced(line.edge(slot), cell, hand)
                        .expect("the slot has a link");
                    let kind = Kind::Sign { slot, from };
                    visit(&Instance::new(kind, line, forced, 1 << to))?;
                }
            }
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance at `slot` of `line` whose placed end is at
/// `from`.
pub(super) fn reason(state: &State, line: Line, slot: u8, from: u8) -> Reason {
    let (edge, from) = (line.edge(slot), line.cell(from));
    Reason::Sign {
        edge,
        sign: state.sign(edge).expect("the slot has a sign"),
        from,
        hand: state.get(from).expect("the end is placed"),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Cell, Edge, Hand, Sign};

    use crate::logic::step::{Action, Reason, Step, Technique};
    use crate::logic::three::testing::{cell, down, place, right, steps};

    fn sign(edge: Edge, sign: Sign, from: Cell, hand: Hand, action: Action) -> Step {
        Step {
            technique: Technique::Sign,
            actions: vec![action],
            reason: Reason::Sign {
                edge,
                sign,
                from,
                hand,
            },
        }
    }

    #[test]
    fn every_link_fills_either_end_by_line_and_position() {
        let found = steps(
            Technique::Sign,
            "+-------------+
             | S=. . . . . |
             | v           |
             | . . .>P . . |
             |             |
             | . R<. . . . |
             |             |
             | . . . . . . |
             |         ^   |
             | . . . . P . |
             |             |
             | . . . . . . |
             +-------------+",
            &[],
        );
        use Sign::{FirstWins, Same, SecondWins};
        let expected = [
            sign(right(0, 0), Same, cell(0, 0), S, place(0, 1, S)),
            // Scissors beat paper, on the left and above.
            sign(right(1, 2), FirstWins, cell(1, 3), P, place(1, 2, S)),
            sign(right(2, 1), SecondWins, cell(2, 1), R, place(2, 2, P)),
            // The columns come after all rows.
            sign(down(0, 0), FirstWins, cell(0, 0), S, place(1, 0, P)),
            sign(down(3, 4), SecondWins, cell(4, 4), P, place(3, 4, R)),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_differ_a_plain_edge_and_two_equal_ends_say_nothing() {
        let found = steps(
            Technique::Sign,
            "+-------------+
             | Rx. . . . . |
             | x           |
             | . . . . . . |
             |             |
             | .=. . P . . |
             |             |
             | R>S . P>P . |
             |   x     v   |
             | . . . . R . |
             |             |
             | . . . . . . |
             +-------------+",
            &[],
        );
        // A `differ` leaves two hands for its other end. The signs of the
        // fourth row have two placed ends, whether they are kept or not.
        assert_eq!(found, []);
    }

    #[test]
    fn the_hand_is_forced_also_where_the_table_excludes_it() {
        // The first row is full of rock, and an earlier step has ruled rock
        // out in the cell as well.
        let found = steps(
            Technique::Sign,
            "+-------------+
             | R . R . . . |
             |   =         |
             | . R . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+",
            &[(cell(0, 1), R)],
        );
        let expected = sign(down(0, 1), Sign::Same, cell(1, 1), R, place(0, 1, R));
        assert_eq!(found, [expected]);
    }

    #[test]
    fn two_signs_on_one_cell_are_two_instances() {
        let found = steps(
            Technique::Sign,
            "+-------------+
             | . . . . . . |
             |             |
             | . R<.<S . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+",
            &[],
        );
        let filled: Vec<Vec<Action>> = found.into_iter().map(|step| step.actions).collect();
        assert_eq!(filled, [[place(1, 2, P)], [place(1, 2, P)]]);
    }
}
