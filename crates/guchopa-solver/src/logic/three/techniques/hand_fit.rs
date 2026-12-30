//! The technique `hand-fit`: the ways to put the missing hands of one kind
//! into a line are few enough to list, and a state that agrees with none of
//! them is impossible.

use std::cmp::Reverse;
use std::ops::ControlFlow;

use guchopa_core::{Hand, Line};

use super::units::{MAX_UNITS, Units};
use super::{Instance, Kind, Visit};
use crate::logic::step::Reason;
use crate::logic::techniques::cells;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};

/// For every unit of a line, by its index, whether each of its states agrees
/// with one of the fits.
type Agreeing = [[bool; 3]; MAX_UNITS];

/// The fits of a hand in a line.
///
/// A *fit* is a set of empty cells for the hand: as many as the line still
/// needs, inside every unit the cells that hold the hand under one of its
/// live states, and with the placed cells no three in a row.
struct Fits<'a> {
    units: &'a Units,
    hand: Hand,
    need: u32,
    /// The least and the most cells of a fit in the units from each number
    /// on, up to the number behind the last unit.
    rest: [(u32, u32); MAX_UNITS + 1],
}

impl Fits<'_> {
    fn of(units: &Units, hand: Hand, need: u8) -> Fits<'_> {
        let mut rest = [(0, 0); MAX_UNITS + 1];
        for (index, unit) in units.as_slice().iter().enumerate().rev() {
            let (least, most) = unit.bounds(hand);
            let behind = rest[index + 1];
            rest[index] = (least + behind.0, most + behind.1);
        }
        Fits {
            units,
            hand,
            need: u32::from(need),
            rest,
        }
    }

    /// Visits every fit beside the placed cells at `held` once.
    fn each(&self, held: u16, mut visit: impl FnMut(u16) -> ControlFlow<()>) -> ControlFlow<()> {
        self.extend(0, held, 0, &mut visit)
    }

    /// Visits the fits that hold `chosen` in the units before the number
    /// `index`.
    fn extend(
        &self,
        index: usize,
        held: u16,
        chosen: u16,
        visit: &mut impl FnMut(u16) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let (least, most) = self.rest[index];
        let count = chosen.count_ones();
        if count + least > self.need || count + most < self.need {
            return ControlFlow::Continue(());
        }
        let Some(unit) = self.units.as_slice().get(index) else {
            return visit(chosen);
        };
        let mut without = false;
        for state in unit.live() {
            let part = unit.holding(state, self.hand);
            // Only the empty part can be that of two states.
            if part == 0 && std::mem::replace(&mut without, true) {
                continue;
            }
            let chosen = chosen | part;
            let all = held | chosen;
            if all & all >> 1 & all >> 2 == 0 {
                self.extend(index + 1, held, chosen, visit)?;
            }
        }
        ControlFlow::Continue(())
    }

    /// Adds to `agreeing` the states that agree with `fit`: inside the
    /// unit, the fit has the cells that hold the hand under the state.
    fn agree(&self, fit: u16, agreeing: &mut Agreeing) {
        for (agreeing, unit) in agreeing.iter_mut().zip(self.units.as_slice()) {
            for state in unit.live() {
                agreeing[state] |= fit & unit.cells() == unit.holding(state, self.hand);
            }
        }
    }
}

/// Visits the lines, rows first, and in each line the hands, rock first,
/// that the line still needs and that have at least one fit there and at
/// most `max_fits`, when a live state of a unit agrees with none of them. A
/// line without an empty cell, or with a unit that has no live state, is no
/// instance.
pub(super) fn scan(
    state: &State,
    table: &mut Table,
    max_fits: usize,
    visit: Visit<'_>,
) -> ControlFlow<()> {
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
            let fits = Fits::of(&units, hand, need);
            let mut agreeing = Agreeing::default();
            let mut found = 0;
            let flow = fits.each(state.held(hand).line(line), |fit| {
                if found == max_fits {
                    return ControlFlow::Break(());
                }
                found += 1;
                fits.agree(fit, &mut agreeing);
                ControlFlow::Continue(())
            });
            if flow.is_break() || found == 0 {
                continue;
            }
            // Every unit agrees with a fit in one of its live states, so no
            // unit is left without a state.
            if let Some(effect) = units.conclude(|index, state| !agreeing[index][state]) {
                let kind = Kind::HandFit { hand };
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
    let held = state.held(hand).line(line);
    let fits = Fits::of(&units, hand, need);
    let mut agreeing = Agreeing::default();
    let mut found = Vec::new();
    let _ = fits.each(held, |fit| {
        fits.agree(fit, &mut agreeing);
        found.push(fit);
        ControlFlow::Continue(())
    });
    // The fits have equally many cells, so of two lists of positions the one
    // that has the first position in which they differ comes first.
    found.sort_unstable_by_key(|fit| Reverse(fit.reverse_bits()));
    Reason::HandFit {
        line,
        hand,
        need,
        cells: cells(line, held),
        units: units.written(state, table, hand, |index, state| !agreeing[index][state]),
        fits: found.into_iter().map(|fit| cells(line, fit)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Cell, Hand, Line};

    use crate::logic::step::UnitStatus::{Kept, Refuted};
    use crate::logic::step::{Action, Reason, Step, Technique};
    use crate::logic::three::techniques::Limits;
    use crate::logic::three::testing::{cell, eliminate, place, steps, steps_within, unit};

    /// The steps of the technique with the fits of `line` and `hand`, each
    /// as the positions of its cells, and its actions.
    fn told(
        max_fits: usize,
        board: &str,
        marked: &[(Cell, Hand)],
        (line, hand): (Line, Hand),
    ) -> Option<(Vec<Vec<u8>>, Vec<Action>)> {
        let limits = Limits {
            completions: 0,
            long_completions: 0,
            fits: max_fits,
        };
        let found = steps_within(limits, Technique::HandFit, board, marked);
        let mut found = found.into_iter().filter_map(|step| match step.reason {
            Reason::HandFit {
                line: about,
                hand: counted,
                fits,
                ..
            } if (about, counted) == (line, hand) => Some((fits, step.actions)),
            _ => None,
        });
        let (fits, actions) = found.next()?;
        assert_eq!(found.next(), None, "one instance for a line and a hand");
        let positions = |fit: Vec<Cell>| -> Vec<u8> {
            fit.iter()
                .map(|&cell| line.position(cell).unwrap())
                .collect()
        };
        Some((fits.into_iter().map(positions).collect(), actions))
    }

    #[test]
    fn a_state_that_no_fit_agrees_with_is_refuted() {
        // The columns 3 to 5 are full of scissors. The pair has both
        // scissors of the first row, because the last cell alone is one too
        // few, and so the last cell has none.
        let board = "+-------------+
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
        let found = steps(Technique::HandFit, board, &[]);
        let Some(Step {
            technique,
            actions,
            reason:
                Reason::HandFit {
                    line,
                    hand,
                    need,
                    cells,
                    units,
                    fits,
                },
        }) = found.first()
        else {
            panic!("{found:?}");
        };
        assert_eq!(*technique, Technique::HandFit);
        assert_eq!((*line, *hand, *need), (Line::Row(0), S, 2));
        assert_eq!(*cells, []);
        assert_eq!(*fits, [[cell(0, 0), cell(0, 1)]]);
        let expected = [place(0, 0, S), place(0, 1, S), eliminate(0, 5, S)];
        assert_eq!(*actions, expected);
        let pair = unit(
            [cell(0, 0), cell(0, 1)],
            [
                ([R, R], 0, Refuted),
                ([P, P], 0, Refuted),
                ([S, S], 2, Kept),
            ],
        );
        let last = unit(
            [cell(0, 5)],
            [([R], 0, Kept), ([P], 0, Kept), ([S], 1, Refuted)],
        );
        assert_eq!((&units[0], &units[4]), (&pair, &last));
        assert_eq!(units.len(), 5);
    }

    /// A row that needs three scissors. Its last four cells take none, and
    /// the two before them only the first of the two.
    const NO_THREE: &str = "+-------------------+
         | .=. . . . . . . . |
         |                   |
         | . . . S . S S . . |
         |                   |
         | . . . . . . . S S |
         |                   |
         | . . . S . S S . . |
         |                   |
         | . . . . . . . S S |
         |                   |
         | . . . S . S S . . |
         |                   |
         | . . . . . . . S S |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         +-------------------+";

    #[test]
    fn a_fit_has_no_three_in_a_row() {
        // The third cell would make three with the pair, which the row
        // cannot do without.
        let row = (Line::Row(0), S);
        let pair = [place(0, 0, S), place(0, 1, S)];
        let fits = vec![vec![0, 1, 4]];
        let actions = [pair.as_slice(), &[eliminate(0, 2, S), place(0, 4, S)]].concat();
        assert_eq!(told(3, NO_THREE, &[], row), Some((fits, actions)));
        // A placed cell counts as well. The pair would make three with it,
        // which the table knows, so the pair has no scissors.
        let board = NO_THREE.replacen(".=. . . .", ".=. S . .", 1);
        assert_eq!(told(3, &board, &[], row), None);
    }

    #[test]
    fn a_line_with_too_many_fits_is_no_instance() {
        // Two pairs of tied cells have one paper each, wherever it is. That
        // makes four ways, and all of them leave the two other cells
        // without one.
        let board = "+-------------+
             | .<. . .<. . |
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
        // With a scissors ruled out in each first cell, a pair is RP or PS.
        let marked = [(cell(0, 0), S), (cell(0, 3), S)];
        let row = (Line::Row(0), P);
        let fits = vec![vec![0, 3], vec![0, 4], vec![1, 3], vec![1, 4]];
        let actions = vec![eliminate(0, 2, P), eliminate(0, 5, P)];
        assert_eq!(told(3, board, &marked, row), None);
        assert_eq!(told(4, board, &marked, row), Some((fits, actions.clone())));
        // The count needs no list.
        let counted = steps(Technique::LineCount, board, &marked);
        assert_eq!(counted[0].actions, actions);
        // Three are few enough: the second pair is RP now.
        let marked = [marked[0], marked[1], (cell(0, 3), P)];
        let fits = vec![vec![0, 4], vec![1, 4]];
        assert_eq!(told(2, board, &marked, row), Some((fits, actions)));
        assert_eq!(told(1, board, &marked, row), None);
    }

    #[test]
    fn the_fits_come_in_the_order_of_their_positions() {
        // The first state of the three tied cells has its scissors last, and
        // the last state has it first.
        let board = "+-------------+
             | .<.<. . . S |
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
        let fits = vec![vec![0], vec![1], vec![2]];
        let actions = vec![eliminate(0, 3, S), eliminate(0, 4, S)];
        let row = (Line::Row(0), S);
        assert_eq!(told(3, board, &[], row), Some((fits, actions)));
    }

    #[test]
    fn a_hand_without_a_fit_and_one_without_news_are_no_instances() {
        // The two scissors of the first row have two places, side by side.
        let board = "+-------------+
             | . . . . . . |
             |             |
             | . . S S . . |
             |             |
             | . . . . S S |
             |             |
             | . . S S . . |
             |             |
             | . . . . S S |
             |             |
             | . . . . . . |
             +-------------+";
        let row = (Line::Row(0), S);
        let actions = vec![place(0, 0, S), place(0, 1, S)];
        assert_eq!(told(3, board, &[], row), Some((vec![vec![0, 1]], actions)));
        // Every state agrees with a fit once the two cells are tied and
        // hold nothing but scissors.
        let first = cell(0, 0);
        let tied = board.replacen(". . . . . .", ".=. . . . .", 1);
        assert_eq!(told(3, &tied, &[(first, R), (first, P)], row), None);
        // With one place there is no way to put two.
        assert_eq!(told(3, board, &[(first, S)], row), None);
        // No list at all is allowed.
        assert_eq!(told(0, board, &[], row), None);
    }
}
