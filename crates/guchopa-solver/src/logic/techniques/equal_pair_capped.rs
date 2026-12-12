//! The technique `equal-pair-capped`: two empty cells joined by `=` beside
//! a placed cell take the other hand.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, bits, placing};
use crate::logic::state::{LineView, other};
use crate::logic::step::Reason;

/// Visits the slots of `view` that carry `=` between two empty cells and
/// have a placed cell, the *cap*, right before or right after the two, by
/// ascending position. The two cells take the other hand than the cap.
///
/// When both neighbours of the two cells are placed, the one before them is
/// the cap. If they hold different hands, which no line with a solution
/// does, the one after them makes a second instance.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    for pos in bits(view.same() & empty & (empty >> 1)) {
        let before = pos.checked_sub(1);
        let after = Some(pos + 2).filter(|&cap| cap < view.size());
        let mut capped = None;
        for cap in [before, after].into_iter().flatten() {
            let hand = view.hand(cap);
            if let Some(a) = hand.filter(|_| hand != capped) {
                let kind = Kind::EqualPairCapped { pos, cap };
                let pair = placing(other(a), 0b11 << pos);
                visit(&Instance::new(view, a, kind, pair, 1 << cap))?;
                capped = hand;
            }
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance at the slot `pos` whose cap at `cap` holds
/// `hand`.
pub(super) fn reason(view: &LineView, pos: u8, cap: u8, hand: Hand) -> Reason {
    let line = view.line();
    Reason::EqualPairCapped {
        line,
        edge: line.edge(pos),
        cap: line.cell(cap),
        hand,
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Line, Sign};

    use crate::logic::state::other;
    use crate::logic::step::{Reason, Step, Technique};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, down, place, right, steps,
    };

    #[test]
    fn an_equal_pair_after_a_rock_is_two_papers() {
        let found = steps(
            Technique::EqualPairCapped,
            "
            +-------------+
            | R .=. . . . |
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
            technique: Technique::EqualPairCapped,
            actions: vec![place(0, 1, P), place(0, 2, P)],
            reason: Reason::EqualPairCapped {
                line: Line::Row(0),
                edge: right(0, 1),
                cap: cell(0, 0),
                hand: R,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn an_equal_pair_above_a_paper_is_two_rocks() {
        let found = steps(
            Technique::EqualPairCapped,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |         =   |
            | . . . . . . |
            |             |
            | . . . . P . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let expected = Step {
            technique: Technique::EqualPairCapped,
            actions: vec![place(1, 4, R), place(2, 4, R)],
            reason: Reason::EqualPairCapped {
                line: Line::Col(4),
                edge: down(1, 4),
                cap: cell(3, 4),
                hand: P,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn of_two_caps_with_one_hand_the_first_is_named() {
        let found = steps(
            Technique::EqualPairCapped,
            "
            +-------------+
            | R .=. R . . |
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
            technique: Technique::EqualPairCapped,
            actions: vec![place(0, 1, P), place(0, 2, P)],
            reason: Reason::EqualPairCapped {
                line: Line::Row(0),
                edge: right(0, 1),
                cap: cell(0, 0),
                hand: R,
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn two_caps_with_different_hands_are_two_instances() {
        let found = steps(
            Technique::EqualPairCapped,
            "
            +-------------+
            | R .=. P . . |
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
        let capped = |cap, hand, actions| Step {
            technique: Technique::EqualPairCapped,
            actions,
            reason: Reason::EqualPairCapped {
                line: Line::Row(0),
                edge: right(0, 1),
                cap,
                hand,
            },
        };
        // The line has no solution; the instance of the cap before the pair
        // comes first.
        let expected = [
            capped(cell(0, 0), R, vec![place(0, 1, P), place(0, 2, P)]),
            capped(cell(0, 3), P, vec![place(0, 1, R), place(0, 2, R)]),
        ];
        assert_eq!(found, expected);

        // The order is the one of the positions and not of the hands: with
        // the paper before the pair, its instance comes first.
        let found = steps(
            Technique::EqualPairCapped,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . P .=. R |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let capped = |cap, hand, actions| Step {
            technique: Technique::EqualPairCapped,
            actions,
            reason: Reason::EqualPairCapped {
                line: Line::Row(2),
                edge: right(2, 3),
                cap,
                hand,
            },
        };
        let expected = [
            capped(cell(2, 2), P, vec![place(2, 3, R), place(2, 4, R)]),
            capped(cell(2, 5), R, vec![place(2, 3, P), place(2, 4, P)]),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_pair_without_a_cap_beside_it_or_with_a_placed_end_is_no_instance() {
        let found = steps(
            Technique::EqualPairCapped,
            "
            +-------------+
            | R . .=. . . |
            |             |
            | . . . . . . |
            |             |
            | R .x. . . . |
            |             |
            | . . . . . . |
            |             |
            | R .=P . . . |
            |             |
            | . .=. . . . |
            +-------------+",
        );
        // From the top: the rock is two cells away from the pair, the sign
        // is no `=`, one end of the pair is placed, nothing is placed.
        assert_eq!(found, []);
    }

    /// The technique as it is defined: the slot between
    /// `i` and `i + 1` carries `=`, both ends are empty, and the cell at
    /// `i - 1` or at `i + 2` is placed with A; both ends are B. If both
    /// neighbours are placed, the cell at `i - 1` is the cap, and the cell
    /// at `i + 2` makes a second instance when it holds the other hand.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for i in 0..sketch.len() - 1 {
            if !sketch.is_empty_pair(i, Sign::Same) {
                continue;
            }
            let before = i
                .checked_sub(1)
                .and_then(|at| Some((at, sketch.cells[at]?)));
            let after = sketch
                .cells
                .get(i + 2)
                .and_then(|&hand| Some((i + 2, hand?)));
            let caps = match (before, after) {
                (Some(first), Some(second)) if first.1 == second.1 => vec![first],
                _ => [before, after].into_iter().flatten().collect(),
            };
            for (cap, a) in caps {
                found.push(Expected {
                    step: Step {
                        technique: Technique::EqualPairCapped,
                        actions: vec![sketch.place(i, other(a)), sketch.place(i + 1, other(a))],
                        reason: Reason::EqualPairCapped {
                            line: sketch.line,
                            edge: sketch.edge(i),
                            cap: sketch.cell(cap),
                            hand: a,
                        },
                    },
                    premises: vec![sketch.cell(cap)],
                });
            }
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::EqualPairCapped, definition);
    }
}
