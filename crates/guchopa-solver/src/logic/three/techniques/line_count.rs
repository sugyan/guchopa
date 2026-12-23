//! The technique `line-count`: what is left for the units of a line is
//! counted, and a state with too many or too few cells of a hand is
//! impossible.

use std::ops::ControlFlow;

use guchopa_core::{Hand, Line};

use super::units::{MAX_UNITS, Units};
use super::{Instance, Kind, Visit};
use crate::logic::step::Reason;
use crate::logic::techniques::cells;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};

/// How often the units of a line can hold one hand.
struct Count<'a> {
    units: &'a Units,
    hand: Hand,
    /// How often they hold it together.
    need: u32,
    /// The least and the most that every unit holds over its live states.
    bounds: [(u32, u32); MAX_UNITS],
    /// The sums of these.
    least: u32,
    most: u32,
}

impl Count<'_> {
    fn of(units: &Units, hand: Hand, need: u8) -> Count<'_> {
        let mut count = Count {
            units,
            hand,
            need: u32::from(need),
            bounds: [(0, 0); MAX_UNITS],
            least: 0,
            most: 0,
        };
        for (bounds, unit) in count.bounds.iter_mut().zip(units.as_slice()) {
            *bounds = unit.bounds(hand);
            count.least += bounds.0;
            count.most += bounds.1;
        }
        count
    }

    /// Whether the unit with the number `index` cannot be in its live state
    /// `state`: whatever the other units hold, the line then has the hand
    /// too often or not often enough.
    fn refutes(&self, index: usize, state: usize) -> bool {
        let held = self.units.as_slice()[index].count(state, self.hand);
        let (least, most) = self.bounds[index];
        held + self.least - least > self.need || held + self.most - most < self.need
    }
}

/// Visits the lines, rows first, and in each line the hands, rock first,
/// that the line still needs, when the count of the hand refutes a live
/// state of a unit and leaves every unit one. A line without an empty cell,
/// or with a unit that has no live state, is no instance.
pub(super) fn scan(state: &State, table: &mut Table, visit: Visit<'_>) -> ControlFlow<()> {
    table.raise(state, Level::Full);
    for line in Line::all(state.size()) {
        let Some(units) = Units::of(state, table, line) else {
            continue;
        };
        for hand in Hand::ALL {
            let need = state.need(line, hand);
            if need == 0 {
                continue;
            }
            let count = Count::of(&units, hand, need);
            if let Some(effect) = units.conclude(|index, state| count.refutes(index, state)) {
                let kind = Kind::LineCount { hand };
                visit(&Instance { kind, line, effect })?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand` in `line`.
pub(super) fn reason(state: &State, table: &Table, line: Line, hand: Hand) -> Reason {
    let units = Units::of(state, table, line).expect("the line has an instance");
    let need = state.need(line, hand);
    let count = Count::of(&units, hand, need);
    Reason::LineCount {
        line,
        hand,
        need,
        cells: cells(line, state.held(hand).line(line)),
        units: units.written(state, table, hand, |index, state| {
            count.refutes(index, state)
        }),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Hand, Line};

    use crate::logic::step::UnitStatus::{Kept, Refuted};
    use crate::logic::step::{Action, Reason, Step, Technique};
    use crate::logic::three::testing::{cell, eliminate, place, steps, unit};

    /// The step about `hand` in `line`, which holds it at `positions`.
    fn line_count(
        line: Line,
        hand: Hand,
        need: u8,
        positions: &[u8],
        units: Vec<crate::logic::step::Unit>,
        actions: Vec<Action>,
    ) -> Step {
        Step {
            technique: Technique::LineCount,
            actions,
            reason: Reason::LineCount {
                line,
                hand,
                need,
                cells: positions.iter().map(|&pos| line.cell(pos)).collect(),
                units,
            },
        }
    }

    #[test]
    fn a_unit_that_holds_the_last_hand_in_every_state_takes_it_from_the_others() {
        // The three tied cells hold one of each hand, whatever they are.
        let board = "+-------------+
             | P .<.<. . . |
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
        let expected = line_count(
            Line::Row(0),
            P,
            1,
            &[0],
            vec![
                unit(
                    [cell(0, 1), cell(0, 2), cell(0, 3)],
                    [
                        ([R, P, S], 1, Kept),
                        ([P, S, R], 1, Kept),
                        ([S, R, P], 1, Kept),
                    ],
                ),
                unit(
                    [cell(0, 4)],
                    [([R], 0, Kept), ([P], 1, Refuted), ([S], 0, Kept)],
                ),
                unit(
                    [cell(0, 5)],
                    [([R], 0, Kept), ([P], 1, Refuted), ([S], 0, Kept)],
                ),
            ],
            vec![eliminate(0, 4, P), eliminate(0, 5, P)],
        );
        assert_eq!(steps(Technique::LineCount, board, &[]), [expected]);
    }

    /// The columns 3 to 5 are full of scissors, so the first row has room
    /// for them in the pair and in the last cell only.
    const FEW_PLACES: &str = "+-------------+
         | .=. . . . . |
         |             |
         | . . S S . . |
         |             |
         | . . . . S . |
         |             |
         | . . S S . . |
         |             |
         | . . . . S . |
         |             |
         | . . . . . . |
         +-------------+";

    /// What the technique does about scissors in the first row.
    fn in_first_row(board: &str, marked: &[(guchopa_core::Cell, Hand)]) -> Vec<Vec<Action>> {
        let mut found = steps(Technique::LineCount, board, marked);
        found.retain(|step| {
            matches!(step.reason, Reason::LineCount { line, hand, .. }
                if (line, hand) == (Line::Row(0), S))
        });
        found.into_iter().map(|step| step.actions).collect()
    }

    #[test]
    fn a_unit_without_which_the_line_falls_short_takes_the_hand() {
        // Without the pair the row gets one of its two scissors at most.
        let both = vec![place(0, 0, S), place(0, 1, S)];
        assert_eq!(in_first_row(FEW_PLACES, &[]), [both]);
        // With one more place it can do without the pair.
        let board = FEW_PLACES.replacen(". . . . S .", ". . . . . .", 1);
        assert_eq!(in_first_row(&board, &[]), Vec::<Vec<Action>>::new());
        // When one of the two states without the hand was dead before, the
        // other one still has to go.
        let both = vec![place(0, 0, S), place(0, 1, S)];
        assert_eq!(in_first_row(FEW_PLACES, &[(cell(0, 1), R)]), [both]);
    }

    #[test]
    fn a_line_in_which_a_unit_would_lose_every_state_is_no_instance() {
        // The pair cannot be scissors, and without it the row falls short:
        // the board has no solution.
        let marked = [(cell(0, 0), S)];
        assert_eq!(in_first_row(FEW_PLACES, &marked), Vec::<Vec<Action>>::new());
        // The same count with a unit that had no state from the start.
        let marked = [(cell(0, 5), R), (cell(0, 5), P), (cell(0, 5), S)];
        assert_eq!(in_first_row(FEW_PLACES, &marked), Vec::<Vec<Action>>::new());
    }

    #[test]
    fn a_state_that_passes_both_sums_is_not_refuted() {
        // The last cell cannot be scissors, because the pair has both of
        // them or none. Each sum alone allows it: one beside nothing is not
        // too often, and one beside the pair not too rare.
        let found = steps(Technique::LineCount, FEW_PLACES, &[]);
        let Reason::LineCount { units, need, .. } = &found[0].reason else {
            panic!("{found:?}");
        };
        assert_eq!(*need, 2);
        assert_eq!(units[4].cells, [cell(0, 5)]);
        assert_eq!(units[4].states[2].status, Kept);
        // The places of the hand tell more.
        let found = steps(Technique::HandFit, FEW_PLACES, &[]);
        let actions = vec![place(0, 0, S), place(0, 1, S), eliminate(0, 5, S)];
        assert_eq!(found[0].actions, actions);
    }

    #[test]
    fn a_hand_that_the_line_needs_no_more_is_not_counted() {
        // The row is full of rock. Paper and scissors have two cells each.
        let board = "+-------------+
             | R R . . . . |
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
        assert_eq!(steps(Technique::LineCount, board, &[]), []);
        // A third rock changes nothing about that.
        let board = board.replacen("R R . . . .", "R R . R . .", 1);
        assert_eq!(in_first_row(&board, &[]), Vec::<Vec<Action>>::new());
    }

    #[test]
    fn the_instances_come_by_line_and_then_by_hand() {
        // Three tied cells in the second row have one of each hand, which
        // are the last rock and the last paper: each of the three hands
        // tells something about the last cell. The first column has three
        // such cells as well.
        let board = "+-------------+
             | . . . . . . |
             |             |
             | P R .<.<. . |
             |             |
             | . . . . . . |
             | v           |
             | . . . . . . |
             | v           |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        let found = steps(Technique::LineCount, board, &[]);
        let told: Vec<(Line, Hand, Vec<Action>)> = found
            .into_iter()
            .map(|step| match step.reason {
                Reason::LineCount { line, hand, .. } => (line, hand, step.actions),
                reason => panic!("{reason:?}"),
            })
            .collect();
        let expected = [
            (Line::Row(1), R, vec![eliminate(1, 5, R)]),
            (Line::Row(1), P, vec![eliminate(1, 5, P)]),
            (Line::Row(1), S, vec![place(1, 5, S)]),
            (
                Line::Col(0),
                P,
                vec![eliminate(0, 0, P), eliminate(5, 0, P)],
            ),
        ];
        assert_eq!(told, expected);
    }
}
