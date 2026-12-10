//! The technique `last-one`: where the last missing hand of a line cannot
//! go.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, bits, cells, placing};
use crate::logic::state::{LineView, TWO_HANDS, other};
use crate::logic::step::{Blocked, Reason, Witness};

/// Visits the hands, rock first, that `view` lacks exactly once while it
/// has at least two empty cells and the missing hand is *blocked* in at
/// least one of them: the hand there and the other hand in every other
/// empty cell break a rule. The blocked cells take the other hand, and if
/// exactly one empty cell is not blocked, it takes the missing hand.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    if empty.count_ones() < 2 {
        return ControlFlow::Continue(());
    }
    for (a, b) in TWO_HANDS {
        if view.count(a) + 1 != view.quota() {
            continue;
        }
        let blocked = bits(empty)
            .filter(|&pos| witness(view, a, pos).is_some())
            .fold(0, |blocked, pos| blocked | 1 << pos);
        if blocked != 0 {
            let free = empty & !blocked;
            let last = if free.count_ones() == 1 { free } else { 0 };
            let [taking_a, taking_b] = [placing(a, last), placing(b, blocked)];
            let place = [taking_a[0] | taking_b[0], taking_a[1] | taking_b[1]];
            // Whether a cell is free depends on every placed cell.
            visit(&Instance::new(view, a, Kind::LastOne, place, view.placed()))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand`.
pub(super) fn reason(view: &LineView, hand: Hand) -> Reason {
    let line = view.line();
    let mut blocked = Vec::new();
    let mut free = Vec::new();
    for pos in bits(view.empty()) {
        let cell = line.cell(pos);
        match witness(view, hand, pos) {
            Some(witness) => blocked.push(Blocked { cell, witness }),
            None => free.push(cell),
        }
    }
    Reason::LastOne {
        line,
        hand,
        cells: cells(line, view.held(hand)),
        blocked,
        free,
    }
}

/// What breaks first when the empty cell at `pos` takes the hand `a` and
/// every other empty cell of the line takes the other hand, or `None` when
/// the line is then valid as far as its own rules go.
///
/// Three equal hands in a row come first, by their start, and then the
/// broken signs, by their position. The line holds `a` often enough then,
/// so the quota is not in question.
fn witness(view: &LineView, a: Hand, pos: u8) -> Option<Witness> {
    let line = view.line();
    let with_a = view.held(a) | 1 << pos;
    let with_b = view.all() & !with_a;
    let triples = [with_a, with_b].map(|held| held & (held >> 1) & (held >> 2));
    if let Some(start) = bits(triples[0] | triples[1]).next() {
        let hand = if triples[0] >> start & 1 != 0 {
            a
        } else {
            other(a)
        };
        let cells = [start, start + 1, start + 2].map(|at| line.cell(at));
        return Some(Witness::Triple { cells, hand });
    }
    // The slots whose two ends hold different hands. The last position has
    // no slot.
    let unequal = (with_a ^ with_a >> 1) & (view.all() >> 1);
    let broken = (view.same() & unequal) | (view.differ() & !unequal);
    let edge = line.edge(bits(broken).next()?);
    Some(Witness::Sign { edge })
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Hand, Hands, Line};

    use crate::logic::state::TWO_HANDS;
    use crate::logic::step::{Blocked, Reason, Step, Technique, Witness};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, place, right, steps,
    };

    /// The witness of three equal hands that start at the given cell of a
    /// row.
    fn row_triple(row: u8, col: u8, hand: Hand) -> Witness {
        let cells = [cell(row, col), cell(row, col + 1), cell(row, col + 2)];
        Witness::Triple { cells, hand }
    }

    /// The witness of three equal hands that start at the given cell of a
    /// column.
    fn col_triple(row: u8, col: u8, hand: Hand) -> Witness {
        let cells = [cell(row, col), cell(row + 1, col), cell(row + 2, col)];
        Witness::Triple { cells, hand }
    }

    /// The witness of the broken sign to the right of the given cell.
    fn broken(row: u8, col: u8) -> Witness {
        let edge = right(row, col);
        Witness::Sign { edge }
    }

    fn blocked(row: u8, col: u8, witness: Witness) -> Blocked {
        let cell = cell(row, col);
        Blocked { cell, witness }
    }

    #[test]
    fn the_last_rock_goes_to_the_only_cell_that_makes_no_triple() {
        let found = steps(
            Technique::LastOne,
            "
            +-------------+
            | R R . . P . |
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
        // A rock in the third cell makes three rocks; a rock in the last
        // cell leaves three papers in the middle.
        let expected = Step {
            technique: Technique::LastOne,
            actions: vec![place(0, 2, P), place(0, 3, R), place(0, 5, P)],
            reason: Reason::LastOne {
                line: Line::Row(0),
                hand: R,
                cells: vec![cell(0, 0), cell(0, 1)],
                blocked: vec![
                    blocked(0, 2, row_triple(0, 0, R)),
                    blocked(0, 5, row_triple(0, 2, P)),
                ],
                free: vec![cell(0, 3)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_broken_sign_blocks_a_cell_and_a_triple_comes_before_it() {
        let found = steps(
            Technique::LastOne,
            "
            +-------------+
            | R R P . .=. |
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
        // A rock in the last cell breaks the sign too, but the three
        // papers before it are the witness.
        let expected = Step {
            technique: Technique::LastOne,
            actions: vec![place(0, 3, R), place(0, 4, P), place(0, 5, P)],
            reason: Reason::LastOne {
                line: Line::Row(0),
                hand: R,
                cells: vec![cell(0, 0), cell(0, 1)],
                blocked: vec![
                    blocked(0, 4, broken(0, 4)),
                    blocked(0, 5, row_triple(0, 2, P)),
                ],
                free: vec![cell(0, 3)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn with_two_free_cells_only_the_blocked_cells_are_filled() {
        let found = steps(
            Technique::LastOne,
            "
            +-----------------+
            | . R . . . . . . |
            |                 |
            | . R . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . R . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        let expected = Step {
            technique: Technique::LastOne,
            actions: vec![place(2, 1, P), place(6, 1, P), place(7, 1, P)],
            reason: Reason::LastOne {
                line: Line::Col(1),
                hand: R,
                cells: vec![cell(0, 1), cell(1, 1), cell(5, 1)],
                blocked: vec![
                    blocked(2, 1, col_triple(0, 1, R)),
                    blocked(6, 1, col_triple(2, 1, P)),
                    blocked(7, 1, col_triple(2, 1, P)),
                ],
                free: vec![cell(3, 1), cell(4, 1)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn of_two_broken_signs_the_first_is_the_witness() {
        let found = steps(
            Technique::LastOne,
            "
            +-------------+
            | R=. . R=. . |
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
        // The row has no solution: both signs ask for a rock, and one is
        // missing. A rock in the third or in the last cell breaks both
        // signs.
        let expected = Step {
            technique: Technique::LastOne,
            actions: vec![
                place(0, 1, P),
                place(0, 2, P),
                place(0, 4, P),
                place(0, 5, P),
            ],
            reason: Reason::LastOne {
                line: Line::Row(0),
                hand: R,
                cells: vec![cell(0, 0), cell(0, 3)],
                blocked: vec![
                    blocked(0, 1, broken(0, 3)),
                    blocked(0, 2, broken(0, 0)),
                    blocked(0, 4, broken(0, 0)),
                    blocked(0, 5, broken(0, 0)),
                ],
                free: vec![],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_line_that_lacks_each_hand_once_is_an_instance_for_rock_first() {
        let found = steps(
            Technique::LastOne,
            "
            +---------+
            | R .=. P |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        // The row has no solution, and every cell is blocked for both
        // hands.
        let last = |hand, cells, actions| Step {
            technique: Technique::LastOne,
            actions,
            reason: Reason::LastOne {
                line: Line::Row(0),
                hand,
                cells,
                blocked: vec![blocked(0, 1, broken(0, 1)), blocked(0, 2, broken(0, 1))],
                free: vec![],
            },
        };
        let expected = [
            last(R, vec![cell(0, 0)], vec![place(0, 1, P), place(0, 2, P)]),
            last(P, vec![cell(0, 3)], vec![place(0, 1, R), place(0, 2, R)]),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn the_instances_come_rows_first() {
        let found = steps(
            Technique::LastOne,
            "
            +-------------+
            | . . . P . . |
            |             |
            | R R . . P . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . P . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let expected = [
            Step {
                technique: Technique::LastOne,
                actions: vec![place(1, 2, P), place(1, 3, R), place(1, 5, P)],
                reason: Reason::LastOne {
                    line: Line::Row(1),
                    hand: R,
                    cells: vec![cell(1, 0), cell(1, 1)],
                    blocked: vec![
                        blocked(1, 2, row_triple(1, 0, R)),
                        blocked(1, 5, row_triple(1, 2, P)),
                    ],
                    free: vec![cell(1, 3)],
                },
            },
            Step {
                technique: Technique::LastOne,
                actions: vec![place(5, 3, R)],
                reason: Reason::LastOne {
                    line: Line::Col(3),
                    hand: P,
                    cells: vec![cell(0, 3), cell(4, 3)],
                    blocked: vec![blocked(5, 3, col_triple(1, 3, R))],
                    free: vec![cell(1, 3), cell(2, 3), cell(3, 3)],
                },
            },
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_line_without_a_blocked_cell_is_no_instance() {
        let found = steps(
            Technique::LastOne,
            "
            +---------+
            | R . . P |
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

    #[test]
    fn a_line_with_one_empty_cell_is_no_instance() {
        let found = steps(
            Technique::LastOne,
            "
            +---------+
            | Rx. P P |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        // The last rock would break the sign, but a single empty cell is
        // left to `quota-full`.
        assert_eq!(found, []);
    }

    #[test]
    fn a_line_that_lacks_the_hand_twice_or_not_at_all_is_no_instance() {
        let found = steps(
            Technique::LastOne,
            "
            +-------------+
            | R . . . . P |
            |             |
            | . . . . . . |
            |             |
            | . R R . R . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        assert_eq!(found, []);
    }

    /// The first flaw of the line of `sketch` when the empty cell at `pos`
    /// takes `a` and every other empty cell takes `b`: three equal hands by
    /// their start, then a broken sign by its position.
    fn flaw(sketch: &Sketch, a: Hand, b: Hand, pos: usize) -> Option<Witness> {
        let filled: Vec<Hand> = (0..sketch.len())
            .map(|at| sketch.cells[at].unwrap_or(if at == pos { a } else { b }))
            .collect();
        for start in 0..sketch.len() - 2 {
            let hand = filled[start];
            if filled[start + 1] == hand && filled[start + 2] == hand {
                let cells = [start, start + 1, start + 2].map(|at| sketch.cell(at));
                return Some(Witness::Triple { cells, hand });
            }
        }
        for slot in 0..sketch.len() - 1 {
            let kept = sketch.signs[slot]
                .is_none_or(|sign| sign.allows(filled[slot], filled[slot + 1], Hands::Two));
            if !kept {
                let edge = sketch.edge(slot);
                return Some(Witness::Sign { edge });
            }
        }
        None
    }

    /// The technique as it is defined: the line has
    /// exactly `h - 1` placed A and at least two empty cells, and A is
    /// blocked in at least one of them. Every blocked cell is B, and if
    /// exactly one cell is not blocked, it is A. A is rock first. The step
    /// relies on every placed cell of the line.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let empty = sketch.empty();
        let placed: Vec<usize> = (0..sketch.len())
            .filter(|&pos| sketch.cells[pos].is_some())
            .collect();
        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.cells_at(&sketch.holding(a));
            if holding.len() + 1 != sketch.quota() || empty.len() < 2 {
                continue;
            }
            let mut blocked = Vec::new();
            let mut free = Vec::new();
            for &pos in &empty {
                match flaw(sketch, a, b, pos) {
                    Some(witness) => blocked.push((pos, witness)),
                    None => free.push(pos),
                }
            }
            if blocked.is_empty() {
                continue;
            }
            let actions = empty
                .iter()
                .filter_map(|&pos| {
                    if free.contains(&pos) {
                        (free.len() == 1).then(|| sketch.place(pos, a))
                    } else {
                        Some(sketch.place(pos, b))
                    }
                })
                .collect();
            found.push(Expected {
                step: Step {
                    technique: Technique::LastOne,
                    actions,
                    reason: Reason::LastOne {
                        line: sketch.line,
                        hand: a,
                        cells: holding,
                        blocked: blocked
                            .into_iter()
                            .map(|(pos, witness)| Blocked {
                                cell: sketch.cell(pos),
                                witness,
                            })
                            .collect(),
                        free: sketch.cells_at(&free),
                    },
                },
                premises: sketch.cells_at(&placed),
            });
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::LastOne, definition);
    }
}
