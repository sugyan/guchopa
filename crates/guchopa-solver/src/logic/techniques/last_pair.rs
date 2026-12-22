//! The technique `last-pair`: two empty cells joined by `=` cannot take the
//! last two of a hand when the rest of the line then breaks a rule.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Flaw, Instance, Kind, Visit, bits, cells, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// Visits, for every hand that `view` lacks exactly twice, rock first, the
/// slots that carry `=` between two empty cells and cannot take the hand,
/// by ascending position: the hand in both cells and the other hand in
/// every other empty cell break a rule. The two cells take the other hand.
///
/// The step relies on the cells that hold the hand and on the placed cells
/// among those that show what breaks.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    let pairs = view.same() & empty & (empty >> 1);
    for (a, b) in TWO_HANDS {
        if view.count(a) + 2 != view.quota() {
            continue;
        }
        for pos in bits(pairs) {
            let pair = 0b11 << pos;
            if let Some(flaw) = Flaw::first(view, a, view.held(a) | pair) {
                let kind = Kind::LastPair { pos, flaw };
                let premises = view.held(a) | (view.placed() & flaw.positions());
                visit(&Instance::new(view, a, kind, placing(b, pair), premises))?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand` at the slot `pos`, where the hand
/// in both cells makes `flaw`.
pub(super) fn reason(view: &LineView, pos: u8, flaw: Flaw, hand: Hand) -> Reason {
    let line = view.line();
    Reason::LastPair {
        line,
        edge: line.edge(pos),
        hand,
        cells: cells(line, view.held(hand)),
        witness: flaw.witness(line),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Hand, Hands, Line, Sign};

    use crate::logic::state::TWO_HANDS;
    use crate::logic::step::{Reason, Step, Technique, Witness};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, down, place, right, steps,
    };

    /// The witness of three equal hands that start at the given cell of a
    /// row.
    fn row_triple(row: u8, col: u8, hand: Hand) -> Witness {
        let cells = [cell(row, col), cell(row, col + 1), cell(row, col + 2)];
        Witness::Triple { cells, hand }
    }

    /// The step that fills the two cells of row `row` from the column `col`
    /// on with the other hand than `hand`.
    fn in_row(row: u8, col: u8, hand: Hand, held: &[u8], witness: Witness) -> Step {
        let other = if hand == R { P } else { R };
        Step {
            technique: Technique::LastPair,
            actions: vec![place(row, col, other), place(row, col + 1, other)],
            reason: Reason::LastPair {
                line: Line::Row(row),
                edge: right(row, col),
                hand,
                cells: held.iter().map(|&at| cell(row, at)).collect(),
                witness,
            },
        }
    }

    #[test]
    fn the_last_two_rocks_do_not_fit_into_an_equal_pair() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | .=. . . PxR |
            |             |
            | . . . . . . |
            +-------------+",
        );
        // Two rocks at the start leave paper for the third and the fourth
        // cell, next to the paper in the fifth.
        let expected = in_row(4, 0, R, &[5], row_triple(4, 2, P));
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_broken_sign_rules_a_pair_out_in_a_column() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | . . . . . . |
            |     =       |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . P . . . |
            |             |
            | . . . . . . |
            |     x       |
            | . . . . . . |
            +-------------+",
        );
        // Paper in the first two cells of the column makes it R R below
        // the placed paper, which the sign there forbids, and no three
        // equal hands.
        let expected = Step {
            technique: Technique::LastPair,
            actions: vec![place(0, 2, R), place(1, 2, R)],
            reason: Reason::LastPair {
                line: Line::Col(2),
                edge: down(0, 2),
                hand: P,
                cells: vec![cell(3, 2)],
                witness: Witness::Sign { edge: down(4, 2) },
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn the_pair_itself_can_be_part_of_the_three_in_a_row() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | . .=. R . . |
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
        let expected = in_row(0, 1, R, &[3], row_triple(0, 1, R));
        assert_eq!(found, [expected]);
    }

    #[test]
    fn three_in_a_row_come_before_a_broken_sign_as_the_witness() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | .x. R .=. . |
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
        // Two rocks in the pair also leave paper on both sides of the `x`
        // at the start of the row, which comes earlier in the row and
        // later as a witness.
        let expected = in_row(0, 3, R, &[2], row_triple(0, 2, R));
        assert_eq!(found, [expected]);
    }

    #[test]
    fn the_slots_of_a_hand_come_in_the_order_of_their_positions() {
        let found = steps(
            Technique::LastPair,
            "
            +-----------------+
            | . . . . . . . . |
            |                 |
            | .=. . R .=. . R |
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
        // The row is P P R R P P R R. With the rocks in the second pair it
        // has three papers at its start and three rocks in its middle; the
        // first of them is the witness.
        let expected = [
            in_row(1, 0, R, &[3, 7], row_triple(1, 4, P)),
            in_row(1, 4, R, &[3, 7], row_triple(1, 0, P)),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn the_instances_for_rock_come_before_those_for_paper() {
        let found = steps(
            Technique::LastPair,
            "
            +-----------------+
            | .=. P R P R .=. |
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
        // The row is R R P R P R P P: the rocks fit into the first pair
        // and the papers into the second, and not the other way round.
        let expected = [
            in_row(0, 6, R, &[3, 5], row_triple(0, 0, P)),
            in_row(0, 0, P, &[2, 4], row_triple(0, 0, P)),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_pair_that_is_all_that_is_empty_is_an_instance() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | P P R .=. P |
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
        // The row has no solution: it holds its three papers, and two more
        // rocks make three in a row. `quota-full` puts the rocks there.
        let expected = in_row(0, 3, R, &[2], row_triple(0, 2, R));
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_pair_that_can_take_the_hand_is_no_instance() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | .=. . P . . |
            |             |
            | R . . .=. . |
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
        // P P R P R R and R P P R R P keep every rule.
        assert_eq!(found, []);
    }

    #[test]
    fn a_line_that_does_not_lack_the_hand_twice_is_no_instance() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | .=. . . . . |
            |             |
            | .=. . . R R |
            |             |
            | .=. P P R R |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        // The first row lacks each hand three times. The second lacks rock
        // once and paper three times, and the third each hand once.
        assert_eq!(found, []);
    }

    #[test]
    fn a_pair_with_a_placed_cell_or_with_another_sign_is_no_instance() {
        let found = steps(
            Technique::LastPair,
            "
            +-------------+
            | .x. . . P R |
            |             |
            | . . . . P R |
            |             |
            | R=. . . P . |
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

    /// The first flaw of the line of `sketch` when the two empty cells from
    /// `pos` on take `a` and every other empty cell takes `b`, with the
    /// positions of the cells that show it: three equal hands by their
    /// start, then a broken sign by its position.
    fn flaw(sketch: &Sketch, a: Hand, b: Hand, pos: usize) -> Option<(Witness, Vec<usize>)> {
        let filled: Vec<Hand> = (0..sketch.len())
            .map(|at| {
                let taken = if at == pos || at == pos + 1 { a } else { b };
                sketch.cells[at].unwrap_or(taken)
            })
            .collect();
        for start in 0..sketch.len() - 2 {
            let hand = filled[start];
            if filled[start + 1] == hand && filled[start + 2] == hand {
                let shown = vec![start, start + 1, start + 2];
                let cells = [start, start + 1, start + 2].map(|at| sketch.cell(at));
                return Some((Witness::Triple { cells, hand }, shown));
            }
        }
        for slot in 0..sketch.len() - 1 {
            let kept = sketch.signs[slot]
                .is_none_or(|sign| sign.allows(filled[slot], filled[slot + 1], Hands::Two));
            if !kept {
                let edge = sketch.edge(slot);
                return Some((Witness::Sign { edge }, vec![slot, slot + 1]));
            }
        }
        None
    }

    /// The technique as it is defined: the line has exactly `h - 2` placed
    /// A, a slot carries `=` between two empty cells, and A in both of them
    /// with B in every other empty cell breaks a rule. The two cells are B.
    /// A is rock first, and the slots of a hand come in their order. The
    /// step relies on the cells that hold A and on the placed cells among
    /// those of its witness.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.holding(a);
            if holding.len() + 2 != sketch.quota() {
                continue;
            }
            for pos in 0..sketch.len() - 1 {
                if !sketch.is_empty_pair(pos, Sign::Same) {
                    continue;
                }
                let Some((witness, shown)) = flaw(sketch, a, b, pos) else {
                    continue;
                };
                let premises: Vec<usize> = (0..sketch.len())
                    .filter(|at| sketch.cells[*at].is_some())
                    .filter(|at| holding.contains(at) || shown.contains(at))
                    .collect();
                found.push(Expected {
                    step: Step {
                        technique: Technique::LastPair,
                        actions: vec![sketch.place(pos, b), sketch.place(pos + 1, b)],
                        reason: Reason::LastPair {
                            line: sketch.line,
                            edge: sketch.edge(pos),
                            hand: a,
                            cells: sketch.cells_at(&holding),
                            witness,
                        },
                    },
                    premises: sketch.cells_at(&premises),
                });
            }
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::LastPair, definition);
    }
}
