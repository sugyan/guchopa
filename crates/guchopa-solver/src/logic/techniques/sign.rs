//! The technique `sign`: a sign with one placed end fills the other end.

use std::ops::ControlFlow;

use guchopa_core::{Hand, Sign};

use super::{Instance, Kind, Visit, bits, placing};
use crate::logic::state::{LineView, other};
use crate::logic::step::Reason;

/// Visits the signed slots of `view` with exactly one placed end, by
/// ascending position. The empty end takes the hand of the placed end under
/// `=` and the other hand under `x`.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let placed = view.placed();
    let half_placed = (placed ^ placed >> 1) & (view.same() | view.differ());
    for pos in bits(half_placed) {
        // Exactly one of the two ends holds a hand.
        for (from, to) in [(pos, pos + 1), (pos + 1, pos)] {
            if let Some(hand) = view.hand(from) {
                let taken = match sign_at(view, pos) {
                    Sign::Same => hand,
                    _ => other(hand),
                };
                let kind = Kind::Sign { pos, from };
                visit(&Instance::new(
                    view,
                    hand,
                    kind,
                    placing(taken, 1 << to),
                    1 << from,
                ))?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance at the slot `pos`, whose end at `from` holds
/// `hand`.
pub(super) fn reason(view: &LineView, pos: u8, from: u8, hand: Hand) -> Reason {
    let line = view.line();
    Reason::Sign {
        edge: line.edge(pos),
        sign: sign_at(view, pos),
        from: line.cell(from),
        hand,
    }
}

/// The sign on the signed slot `pos`.
fn sign_at(view: &LineView, pos: u8) -> Sign {
    if view.same() >> pos & 1 != 0 {
        Sign::Same
    } else {
        Sign::Differ
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::Sign;

    use crate::logic::state::other;
    use crate::logic::step::{Reason, Step, Technique};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, down, place, right, steps,
    };

    #[test]
    fn an_equal_sign_passes_the_hand_on() {
        let found = steps(
            Technique::Sign,
            "
            +---------+
            | R=. . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Sign,
            actions: vec![place(0, 1, R)],
            reason: Reason::Sign {
                edge: right(0, 0),
                sign: Sign::Same,
                from: cell(0, 0),
                hand: R,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_cross_turns_the_hand_of_the_lower_end_around() {
        let found = steps(
            Technique::Sign,
            "
            +---------+
            | . . . . |
            |     x   |
            | . . P . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let expected = Step {
            technique: Technique::Sign,
            actions: vec![place(0, 2, R)],
            reason: Reason::Sign {
                edge: down(0, 2),
                sign: Sign::Differ,
                from: cell(1, 2),
                hand: P,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_sign_between_two_placed_or_two_empty_cells_says_nothing() {
        let found = steps(
            Technique::Sign,
            "
            +---------+
            | R=R . . |
            |         |
            | .x. . . |
            |         |
            | PxP . . |
            |         |
            | R . . . |
            +---------+",
        );
        // The signs of the first and of the third row have two placed ends,
        // whether they hold or not; the last row has a placed cell but no
        // sign.
        assert_eq!(found, []);
    }

    #[test]
    fn the_signs_come_by_line_and_by_position() {
        let found = steps(
            Technique::Sign,
            "
            +---------+
            | . . . . |
            |         |
            | .xR=. . |
            |         |
            | . . . P |
            |       = |
            | . . . . |
            +---------+",
        );
        let sign = |edge, sign, from, hand, action| Step {
            technique: Technique::Sign,
            actions: vec![action],
            reason: Reason::Sign {
                edge,
                sign,
                from,
                hand,
            },
        };
        let expected = [
            sign(right(1, 0), Sign::Differ, cell(1, 1), R, place(1, 0, P)),
            sign(right(1, 1), Sign::Same, cell(1, 1), R, place(1, 2, R)),
            sign(down(2, 3), Sign::Same, cell(2, 3), P, place(3, 3, P)),
        ];
        assert_eq!(found, expected);
    }

    /// The technique as it is defined: a signed slot has
    /// exactly one placed end, and the other end takes the same hand for
    /// `=` and the other hand for `x`.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for i in 0..sketch.len() - 1 {
            let Some(sign) = sketch.signs[i] else {
                continue;
            };
            let (from, to, hand) = match (sketch.cells[i], sketch.cells[i + 1]) {
                (Some(hand), None) => (i, i + 1, hand),
                (None, Some(hand)) => (i + 1, i, hand),
                _ => continue,
            };
            let taken = if sign == Sign::Same {
                hand
            } else {
                other(hand)
            };
            found.push(Expected {
                step: Step {
                    technique: Technique::Sign,
                    actions: vec![sketch.place(to, taken)],
                    reason: Reason::Sign {
                        edge: sketch.edge(i),
                        sign,
                        from: sketch.cell(from),
                        hand,
                    },
                },
                premises: vec![sketch.cell(from)],
            });
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::Sign, definition);
    }
}
