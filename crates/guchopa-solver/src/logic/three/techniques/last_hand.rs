//! The techniques `last-hand`, `linked-last-hand` and `chained-last-hand`:
//! an empty cell with a single candidate takes it.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Hand, Line};

use super::{Instance, Kind, Visit};
use crate::logic::step::Reason;
use crate::logic::three::cells::Cells;
use crate::logic::three::state::{PerHand, State};
use crate::logic::three::table::{Level, Table};

/// Visits the empty cells with exactly one candidate at `level` and two or
/// three at the level below, if there is one, in row-major order. The cell
/// takes the candidate.
pub(super) fn scan(
    state: &State,
    table: &mut Table,
    level: Level,
    visit: Visit<'_>,
) -> ControlFlow<()> {
    table.raise(state, level);
    let excluded = table.excluded(level);
    let mut single = with_one_candidate(excluded);
    if let Some(below) = level.below() {
        // A cell without a candidate at the level below has none at this
        // one, so what is left has two or three there.
        single = single.without(with_one_candidate(table.excluded(below)));
    }
    for cell in single.iter() {
        let hand = Hand::ALL
            .into_iter()
            .find(|hand| !excluded[hand.index()].contains(cell))
            .expect("the cell has a candidate");
        let kind = Kind::LastHand { level };
        visit(&Instance::new(
            kind,
            Line::Row(cell.row),
            hand,
            1 << cell.col,
        ))?;
    }
    ControlFlow::Continue(())
}

/// The cells in which exactly two of the three hands are excluded.
fn with_one_candidate(excluded: &PerHand) -> Cells {
    let [rock, paper, scissors] = *excluded;
    (rock & paper).without(scissors)
        | (rock & scissors).without(paper)
        | (paper & scissors).without(rock)
}

/// The reason of the instance that puts `hand` into `cell`.
pub(super) fn reason(state: &State, table: &Table, cell: Cell, hand: Hand) -> Reason {
    let others = match hand {
        Hand::Rock => [Hand::Paper, Hand::Scissors],
        Hand::Paper => [Hand::Rock, Hand::Scissors],
        Hand::Scissors => [Hand::Rock, Hand::Paper],
    };
    Reason::LastHand {
        cell,
        hand,
        excluded: others.map(|other| table.entry(state, cell, other)),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::Line;

    use crate::logic::step::{Excluded, Exclusion, Reason, Step, Technique};
    use crate::logic::three::testing::{
        cell, down, excluded, linked, place, quota, right, state, steps,
    };

    /// The three forms, from the lowest level to the highest.
    const FORMS: [Technique; 3] = [
        Technique::LastHand,
        Technique::LinkedLastHand,
        Technique::ChainedLastHand,
    ];

    /// The step that puts `hand` into the cell in the given row and column.
    fn last_hand(
        technique: Technique,
        (row, col): (u8, u8),
        hand: guchopa_core::Hand,
        excluded: [Excluded; 2],
    ) -> Step {
        Step {
            technique,
            actions: vec![place(row, col, hand)],
            reason: Reason::LastHand {
                cell: cell(row, col),
                hand,
                excluded,
            },
        }
    }

    #[test]
    fn two_hands_that_the_placed_cells_rule_out_leave_the_third() {
        let board = "+-------------+
             | . . S . . S |
             |             |
             | R . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . P . . |
             |             |
             | R . . P . . |
             |             |
             | . . . . . . |
             +-------------+";
        let expected = [
            last_hand(
                Technique::LastHand,
                (0, 0),
                P,
                [
                    excluded(0, 0, R, quota(Line::Col(0), &[1, 4])),
                    excluded(0, 0, S, quota(Line::Row(0), &[2, 5])),
                ],
            ),
            last_hand(
                Technique::LastHand,
                (0, 3),
                R,
                [
                    excluded(0, 3, P, quota(Line::Col(3), &[3, 4])),
                    excluded(0, 3, S, quota(Line::Row(0), &[2, 5])),
                ],
            ),
        ];
        assert_eq!(steps(FORMS[0], board, &[]), expected);
        // The two cells have one candidate at every level. They belong to
        // the lowest one that shows it.
        assert_eq!(steps(FORMS[1], board, &[]), []);
        assert_eq!(steps(FORMS[2], board, &[]), []);
    }

    #[test]
    fn one_look_through_a_sign_makes_the_linked_form() {
        // The row is full of scissors. Rock in the first cell would make
        // the second one scissors, and paper in the second one the first.
        let board = "+-------------+
             | .>. S . . S |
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
             +-------------+";
        let edge = right(0, 0);
        let full = quota(Line::Row(0), &[2, 5]);
        let through = |via| linked(edge, via, S, full.clone());
        let expected = [
            last_hand(
                FORMS[1],
                (0, 0),
                P,
                [
                    excluded(0, 0, R, through(cell(0, 1))),
                    excluded(0, 0, S, full.clone()),
                ],
            ),
            last_hand(
                FORMS[1],
                (0, 1),
                R,
                [
                    excluded(0, 1, P, through(cell(0, 0))),
                    excluded(0, 1, S, full.clone()),
                ],
            ),
        ];
        assert_eq!(steps(FORMS[0], board, &[]), []);
        assert_eq!(steps(FORMS[1], board, &[]), expected);
        assert_eq!(steps(FORMS[2], board, &[]), []);
    }

    #[test]
    fn a_cell_with_a_second_reason_in_reach_stays_a_last_hand() {
        // The look through the `>` would rule rock out in the first cell
        // and paper in the second one, but their columns do so already.
        let board = "+-------------+
             | .>. S . . S |
             |             |
             | R . . . . . |
             |             |
             | . P . . . . |
             |             |
             | R . . . . . |
             |             |
             | . P . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        assert_eq!(steps(FORMS[1], board, &[]), []);
        let direct = steps(FORMS[0], board, &[]);
        let filled: Vec<_> = direct.iter().map(|step| step.actions[0]).collect();
        assert_eq!(filled, [place(0, 0, P), place(0, 1, R)]);
    }

    #[test]
    fn a_longer_path_makes_the_chained_form() {
        // Rock in the first cell would run down three `=` into the full
        // third row.
        let board = "+-------------+
             | . . S . . S |
             | =           |
             | . . . . . . |
             | =           |
             | . . R . R . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        let full = quota(Line::Row(2), &[2, 4]);
        let near = linked(down(1, 0), cell(2, 0), R, full);
        let far = linked(down(0, 0), cell(1, 0), R, near);
        let expected = last_hand(
            Technique::ChainedLastHand,
            (0, 0),
            P,
            [
                excluded(0, 0, R, far),
                excluded(0, 0, S, quota(Line::Row(0), &[2, 5])),
            ],
        );
        // Scissors run down as well, so all three cells are left with paper,
        // and the last two of them within one look.
        let near = steps(FORMS[1], board, &[]);
        let filled: Vec<_> = near.iter().map(|step| step.actions[0]).collect();
        assert_eq!(filled, [place(1, 0, P)]);
        let chained = steps(FORMS[2], board, &[]);
        assert_eq!(chained.len(), 2);
        assert_eq!(chained[0], expected);
        assert_eq!(chained[1].actions, [place(2, 0, P)]);
        assert_eq!(steps(FORMS[0], board, &[]), []);
    }

    #[test]
    fn two_marks_leave_a_hand_and_three_leave_nothing_to_place() {
        let board = "+-------------+
             | . . . . . . |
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
             +-------------+";
        let at = cell(3, 4);
        let expected = last_hand(
            Technique::LastHand,
            (3, 4),
            R,
            [
                excluded(3, 4, P, Exclusion::Noted),
                excluded(3, 4, S, Exclusion::Noted),
            ],
        );
        assert_eq!(steps(FORMS[0], board, &[(at, P), (at, S)]), [expected]);
        assert_eq!(steps(FORMS[0], board, &[(at, P)]), []);
        for form in FORMS {
            assert_eq!(steps(form, board, &[(at, R), (at, P), (at, S)]), []);
        }
    }

    #[test]
    fn a_cell_without_a_hand_at_a_higher_level_belongs_to_no_higher_form() {
        // Two hands are ruled out in the cell, and the look through the `=`
        // rules the third one out: it is a `last-hand`, whatever the higher
        // levels say.
        let board = "+-------------+
             | .=. . . . . |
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
             +-------------+";
        let (first, second) = (cell(0, 0), cell(0, 1));
        let marked = [(first, R), (first, P), (second, S)];
        let found = steps(FORMS[0], board, &marked);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].actions, [place(0, 0, S)]);
        assert_eq!(steps(FORMS[1], board, &marked), []);
        assert_eq!(steps(FORMS[2], board, &marked), []);
        assert!(!state(board, &marked).is_full());
    }
}
