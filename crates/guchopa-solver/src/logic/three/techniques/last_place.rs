//! The techniques `last-place`, `linked-last-place` and
//! `chained-last-place`: a hand that has only as many places left in a line
//! as the line needs goes into all of them.

use std::ops::ControlFlow;

use guchopa_core::{Hand, Line};

use super::{Instance, Kind, Visit};
use crate::logic::step::Reason;
use crate::logic::techniques::{bits, cells};
use crate::logic::three::cells::Cells;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};

/// Visits the lines, rows first, and in each line the hands, rock first,
/// that the line needs as many times more as it has *free* cells: empty
/// cells with the hand as a candidate at `level`. At the level below, if
/// there is one, the line has to have more free cells than it needs. Every
/// free cell takes the hand. A line that does not need the hand any more is
/// no instance.
pub(super) fn scan(
    state: &State,
    table: &mut Table,
    level: Level,
    visit: Visit<'_>,
) -> ControlFlow<()> {
    table.raise(state, level);
    let free = |level: Level| -> [Cells; 3] {
        table
            .excluded(level)
            .map(|cells| state.empty().without(cells))
    };
    let (here, below) = (free(level), level.below().map(free));
    for line in Line::all(state.size()) {
        for hand in Hand::ALL {
            let Some(need) = state.quota().checked_sub(state.count(line, hand)) else {
                continue;
            };
            let free = here[hand.index()].line(line);
            if need == 0 || free.count_ones() != u32::from(need) {
                continue;
            }
            if let Some(below) = below {
                let free = below[hand.index()].line(line);
                if free.count_ones() == u32::from(need) {
                    continue;
                }
            }
            let kind = Kind::LastPlace { level, hand };
            visit(&Instance::new(kind, line, hand, free))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand` in `line` whose free cells are at
/// the positions `free`.
pub(super) fn reason(state: &State, table: &Table, line: Line, hand: Hand, free: u16) -> Reason {
    let blocked = state.empty().line(line) & !free;
    Reason::LastPlace {
        line,
        hand,
        cells: cells(line, state.held(hand).line(line)),
        blocked: bits(blocked)
            .map(|pos| table.entry(state, line.cell(pos), hand))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Hand, Line};

    use crate::logic::step::{Action, Excluded, Exclusion, Reason, Step, Technique};
    use crate::logic::three::testing::{cell, down, excluded, linked, place, quota, steps};

    /// The three forms, from the lowest level to the highest.
    const FORMS: [Technique; 3] = [
        Technique::LastPlace,
        Technique::LinkedLastPlace,
        Technique::ChainedLastPlace,
    ];

    /// The step that puts `hand` into the cells of `actions`. The line holds
    /// it at `positions`.
    fn last_place(
        technique: Technique,
        line: Line,
        hand: Hand,
        positions: &[u8],
        blocked: Vec<Excluded>,
        actions: Vec<Action>,
    ) -> Step {
        let cells = positions.iter().map(|&pos| line.cell(pos)).collect();
        Step {
            technique,
            actions,
            reason: Reason::LastPlace {
                line,
                hand,
                cells,
                blocked,
            },
        }
    }

    #[test]
    fn a_hand_goes_into_all_the_places_that_are_left() {
        // The last row has no rock yet, and the columns of two of its cells
        // are full of it. The two others take one each.
        let board = "+-------------+
             | . . R . . . |
             |             |
             | . . R . . . |
             |             |
             | . . . . . R |
             |             |
             | . . . . . R |
             |             |
             | . . . . . . |
             |             |
             | . P . . S . |
             +-------------+";
        let row = Line::Row(5);
        let expected = last_place(
            Technique::LastPlace,
            row,
            R,
            &[],
            vec![
                excluded(5, 2, R, quota(Line::Col(2), &[0, 1])),
                excluded(5, 5, R, quota(Line::Col(5), &[2, 3])),
            ],
            vec![place(5, 0, R), place(5, 3, R)],
        );
        assert_eq!(steps(FORMS[0], board, &[]), [expected]);
        assert_eq!(steps(FORMS[1], board, &[]), []);
        assert_eq!(steps(FORMS[2], board, &[]), []);
    }

    #[test]
    fn the_last_empty_cells_need_no_blocked_one() {
        // The row needs one paper and has one empty cell.
        let board = "+-------------+
             | . . . . . . |
             |             |
             | R S . P S R |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        let row = Line::Row(1);
        let actions = vec![place(1, 2, P)];
        let expected = last_place(FORMS[0], row, P, &[3], vec![], actions);
        assert_eq!(steps(FORMS[0], board, &[]), [expected]);
    }

    #[test]
    fn a_line_with_a_place_too_many_or_too_few_is_no_instance() {
        let board = "+-------------+
             | . R . . P P |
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
        // Three cells for one rock and two scissors.
        let (first, third, fourth) = (cell(0, 0), cell(0, 2), cell(0, 3));
        assert_eq!(steps(FORMS[0], board, &[]), []);
        // Two places for one rock are one too many.
        assert_eq!(steps(FORMS[0], board, &[(first, R)]), []);
        // One mark more and one is left.
        let found = steps(FORMS[0], board, &[(first, R), (fourth, R)]);
        let blocked = vec![
            excluded(0, 0, R, Exclusion::Noted),
            excluded(0, 3, R, Exclusion::Noted),
        ];
        let actions = vec![place(0, 2, R)];
        let expected = last_place(FORMS[0], Line::Row(0), R, &[1], blocked, actions);
        assert_eq!(found, [expected]);
        // Without any place there is nothing to fill, and one place for two
        // scissors is as wrong.
        let marked = [(first, R), (third, R), (fourth, R)];
        assert_eq!(steps(FORMS[0], board, &marked), []);
        assert_eq!(steps(FORMS[0], board, &[(first, S), (third, S)]), []);
        // Paper is not needed any more, also where no cell could hold it.
        let marked = [(first, P), (third, P), (fourth, P)];
        assert_eq!(steps(FORMS[0], board, &marked), []);
    }

    #[test]
    fn a_blocked_cell_behind_a_sign_makes_the_linked_and_the_chained_form() {
        // Rock has three places left in the first row beside the full
        // columns. A `=` leads from the first cell down to a row that is
        // full of rock, one step away or two.
        let near = "+-------------+
             | . . . R P . |
             | =     x     |
             | . . R . . R |
             |             |
             | . . . . . . |
             |             |
             | . R . . . . |
             |             |
             | . R . . . . |
             |             |
             | . . . . . R |
             +-------------+";
        let far = "+-------------+
             | . . . R P . |
             | =     x     |
             | . . R . . . |
             | =           |
             | . . R . . R |
             |             |
             | . R . . . . |
             |             |
             | . R . . . . |
             |             |
             | . . . . . R |
             +-------------+";
        let row = Line::Row(0);
        let full = quota(Line::Row(1), &[2, 5]);
        let first = linked(down(0, 0), cell(1, 0), R, full);
        let blocked = |first| {
            vec![
                excluded(0, 0, R, first),
                excluded(0, 1, R, quota(Line::Col(1), &[3, 4])),
                excluded(0, 5, R, quota(Line::Col(5), &[1, 5])),
            ]
        };
        let actions = vec![place(0, 2, R)];
        let expected = last_place(FORMS[1], row, R, &[3], blocked(first), actions.clone());
        let of_row = |technique, board| -> Vec<Step> {
            let mut found = steps(technique, board, &[]);
            found.retain(|step| {
                matches!(step.reason, Reason::LastPlace { line, hand, .. }
                    if (line, hand) == (row, R))
            });
            found
        };
        assert_eq!(of_row(FORMS[0], near), []);
        assert_eq!(of_row(FORMS[1], near), [expected]);
        assert_eq!(of_row(FORMS[2], near), []);

        let full = quota(Line::Row(2), &[2, 5]);
        let first = linked(down(1, 0), cell(2, 0), R, full);
        let first = linked(down(0, 0), cell(1, 0), R, first);
        let mut blocked = blocked(first);
        blocked[2] = excluded(0, 5, R, quota(Line::Col(5), &[2, 5]));
        let expected = last_place(FORMS[2], row, R, &[3], blocked, actions);
        // Two rocks in column 3 block its first cell now, so it cannot be
        // the place that is left.
        let far = far.replacen("| . . R . . . |", "| . . . . . . |", 1);
        assert_eq!(of_row(FORMS[0], &far), []);
        assert_eq!(of_row(FORMS[1], &far), []);
        assert_eq!(of_row(FORMS[2], &far), [expected]);
    }

    #[test]
    fn the_instances_come_by_line_and_then_by_hand() {
        // The second row has one empty cell for its second paper. The third
        // row has two for its second rock and its second scissors: column 5
        // is full of rock and column 6 of scissors. Paper is ruled out in
        // both, so these two columns have two places left for it.
        let board = "+-------------+
             | . . . . R S |
             |             |
             | R . P S S R |
             |             |
             | P R P S . . |
             |             |
             | . . . . R S |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        let found = steps(FORMS[0], board, &[]);
        let told: Vec<(Line, Hand, Vec<Action>)> = found
            .into_iter()
            .map(|step| match step.reason {
                Reason::LastPlace { line, hand, .. } => (line, hand, step.actions),
                reason => panic!("{reason:?}"),
            })
            .collect();
        let expected = [
            (Line::Row(1), P, vec![place(1, 1, P)]),
            (Line::Row(2), R, vec![place(2, 5, R)]),
            (Line::Row(2), S, vec![place(2, 4, S)]),
            (Line::Col(4), P, vec![place(4, 4, P), place(5, 4, P)]),
            (Line::Col(5), P, vec![place(4, 5, P), place(5, 5, P)]),
        ];
        assert_eq!(told, expected);
    }
}
