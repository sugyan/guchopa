//! The units of a line: the empty cells that signs tie together, and what is
//! left for each of them.
//!
//! A *unit* is a run of consecutive empty cells, as long as possible, in
//! which a link joins every two neighbours. A placed cell, a slot without a
//! sign and a `differ` end a run. Every empty cell of a line belongs to
//! exactly one unit, which can be a single cell.
//!
//! The hand in the first cell of a unit fixes the hands of all others. So a
//! unit has three *states*, numbered like the hands: state `s` has the hand
//! with the index `s` in the first cell. A state is *live* when none of its
//! hands is excluded in its cell at the level [`Level::Full`], and *dead*
//! otherwise. That level is closed under the links, which carry an exclusion
//! from a cell to its neighbour: the hands of a cell under the live states
//! are its candidates, and a dead state is excluded in every one of its
//! cells.
//!
//! # What follows from a refuted state
//!
//! The techniques `line-count` and `hand-fit` look at one hand in a line and
//! show that some of the live states are impossible: they *refute* them.
//! What follows is decided unit by unit, for every unit with a refuted
//! state, from its live states that are not refuted:
//!
//! - One is left: every cell of the unit takes its hand under that state.
//! - Two are left: every cell loses its hand under the refuted state.
//! - None is left: the board has no solution, and the line is no instance
//!   for the hand.

use guchopa_core::{Hand, Line};

use super::Effect;
use crate::logic::step::{self, UnitState, UnitStatus};
use crate::logic::techniques::{bits, cells};
use crate::logic::three::cells::MAX_SIZE;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};

/// The largest number of units of a line.
pub(super) const MAX_UNITS: usize = MAX_SIZE as usize;

/// Empty cells of a line that links tie together, with the states that are
/// left for them.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Unit {
    /// The positions of the cells, by the number of steps that the links
    /// turn a hand on the way from the first cell of the unit.
    turned: [u16; 3],
    /// How many cells each of these sets has.
    counts: [u32; 3],
    /// Whether each state is live.
    live: [bool; 3],
}

/// The number of steps on the way from the first cell of a unit to the cells
/// that hold `hand` in the state `state`, which has the hand with that index
/// in the first cell.
fn steps_to(state: usize, hand: Hand) -> usize {
    (hand.index() + 3 - state) % 3
}

impl Unit {
    /// The positions of the cells.
    pub(super) fn cells(&self) -> u16 {
        self.turned[0] | self.turned[1] | self.turned[2]
    }

    /// The positions of the cells that hold `hand` in the state `state`.
    /// The three states have no such position in common.
    pub(super) fn holding(&self, state: usize, hand: Hand) -> u16 {
        self.turned[steps_to(state, hand)]
    }

    /// Iterates over the live states.
    pub(super) fn live(&self) -> impl Iterator<Item = usize> + use<> {
        let live = self.live;
        (0..3).filter(move |&state| live[state])
    }

    /// How many cells hold `hand` in the state `state`.
    pub(super) fn count(&self, state: usize, hand: Hand) -> u32 {
        self.counts[steps_to(state, hand)]
    }

    /// The least and the most cells that hold `hand` in a live state, of
    /// which there has to be one.
    pub(super) fn bounds(&self, hand: Hand) -> (u32, u32) {
        let least = self.live().map(|state| self.count(state, hand)).min();
        let most = self.live().map(|state| self.count(state, hand)).max();
        least.zip(most).expect("a unit of a line has a live state")
    }
}

/// The units of a line with an empty cell, each of which has a live state.
#[derive(Debug, Clone)]
pub(super) struct Units {
    line: Line,
    units: [Unit; MAX_UNITS],
    /// How many units there are.
    len: usize,
}

impl Units {
    /// The units of `line`, or `None` when the line has no empty cell or
    /// when one of them has no live state. The latter happens only on a
    /// board without a solution. The table has to be made for every level.
    pub(super) fn of(state: &State, table: &Table, line: Line) -> Option<Units> {
        let empty = state.empty().line(line);
        if empty == 0 {
            return None;
        }
        let links = state.link_slots(line);
        let mut units = [Unit::default(); MAX_UNITS];
        let mut len = 0;
        let mut turn = 0;
        for pos in bits(empty) {
            // The link to an empty cell before this one, by its steps.
            let slot = pos
                .checked_sub(1)
                .filter(|&before| empty >> before & 1 != 0);
            let link = slot.and_then(|slot| links.iter().position(|links| links >> slot & 1 != 0));
            match link {
                Some(steps) => turn = (turn + steps) % 3,
                None => {
                    turn = 0;
                    len += 1;
                }
            }
            units[len - 1].turned[turn] |= 1 << pos;
        }
        let excluded = table.excluded(Level::Full).map(|cells| cells.line(line));
        for unit in &mut units[..len] {
            unit.counts = unit.turned.map(u16::count_ones);
            for state in 0..3 {
                let fits = |hand: Hand| excluded[hand.index()] & unit.holding(state, hand) == 0;
                unit.live[state] = Hand::ALL.into_iter().all(fits);
            }
            if unit.live == [false; 3] {
                return None;
            }
        }
        Some(Units { line, units, len })
    }

    /// The units in the order of their positions.
    pub(super) fn as_slice(&self) -> &[Unit] {
        &self.units[..self.len]
    }

    /// What follows for the cells of the line when `refuted` tells of every
    /// unit, by its index, and of each of its live states whether that state
    /// is refuted. `None` when nothing does.
    pub(super) fn conclude(&self, refuted: impl Fn(usize, usize) -> bool) -> Option<Effect> {
        let mut effect = Effect::default();
        for (index, unit) in self.as_slice().iter().enumerate() {
            let is_refuted = |&state: &usize| refuted(index, state);
            let mut gone = unit.live().filter(is_refuted);
            let Some(first) = gone.next() else {
                continue;
            };
            let mut rest = unit.live().filter(|state| !is_refuted(state));
            let (state, change) = match (rest.next(), rest.next()) {
                (None, _) => return None,
                (Some(only), None) => (only, &mut effect.place),
                // Of three live states the first refuted one is the only.
                (Some(_), Some(_)) => (first, &mut effect.eliminate),
            };
            for hand in Hand::ALL {
                change[hand.index()] |= unit.holding(state, hand);
            }
        }
        (effect != Effect::default()).then_some(effect)
    }

    /// The units as a reason about `hand` lists them, with `refuted` as for
    /// [`Units::conclude`].
    pub(super) fn written(
        &self,
        state: &State,
        table: &Table,
        hand: Hand,
        refuted: impl Fn(usize, usize) -> bool,
    ) -> Vec<step::Unit> {
        let excluded = table
            .excluded(Level::Full)
            .map(|cells| cells.line(self.line));
        let units = self.as_slice().iter().enumerate();
        units
            .map(|(index, unit)| step::Unit {
                cells: cells(self.line, unit.cells()),
                states: [0, 1, 2].map(|number| {
                    let hand_at = |pos: u8| {
                        let holds = |&hand: &Hand| unit.holding(number, hand) >> pos & 1 != 0;
                        let hand = Hand::ALL.into_iter().find(holds);
                        hand.expect("a state gives every cell of the unit a hand")
                    };
                    let is_excluded = |&pos: &u8| excluded[hand_at(pos).index()] >> pos & 1 != 0;
                    let status = match bits(unit.cells()).find(is_excluded) {
                        Some(pos) => {
                            let cell = self.line.cell(pos);
                            UnitStatus::Dead(table.entry(state, cell, hand_at(pos)))
                        }
                        None if refuted(index, number) => UnitStatus::Refuted,
                        None => UnitStatus::Kept,
                    };
                    UnitState {
                        hands: bits(unit.cells()).map(hand_at).collect(),
                        count: unit.count(number, hand) as u8,
                        status,
                    }
                }),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Cell;
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};

    use super::*;
    use crate::logic::step::{Excluded, Exclusion};
    use crate::logic::three::testing::{cell, excluded, sampled_lines, state};
    use crate::testing::Lcg;

    /// The units of `line` on the board that `text` draws, with the hands of
    /// `marked` ruled out by earlier steps, as a reason about rock writes
    /// them when nothing is refuted.
    fn units(text: &str, marked: &[(Cell, Hand)], line: Line) -> Option<Vec<step::Unit>> {
        let state = state(text, marked);
        let mut table = Table::default();
        table.raise(&state, Level::Full);
        let units = Units::of(&state, &table, line)?;
        Some(units.written(&state, &table, R, |_, _| false))
    }

    /// The hands of the three states of `unit` as letters, a dead state in
    /// brackets.
    fn told(unit: &step::Unit) -> String {
        let states = unit.states.iter().map(|state| {
            let hands: String = state.hands.iter().map(|hand| hand.letter()).collect();
            let rocks = state.hands.iter().filter(|&&hand| hand == R).count();
            assert_eq!(usize::from(state.count), rocks);
            match state.status {
                UnitStatus::Kept => hands,
                UnitStatus::Dead(_) => format!("({hands})"),
                UnitStatus::Refuted => panic!("nothing is refuted"),
            }
        });
        let states: Vec<String> = states.collect();
        format!("{}: {}", unit.cells.len(), states.join(" "))
    }

    #[test]
    fn a_unit_ends_where_no_link_leads_on() {
        // A unit of four cells, a placed cell, which its `=` does not join
        // to the next one, a bare slot, and a `differ`.
        let board = "+-------------------------+
             | .<.=.>. R=. .x. .<.<. . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             |                         |
             | . . . . . . . . . . . . |
             +-------------------------+";
        let found = units(board, &[], Line::Row(0)).unwrap();
        // `<`: the right hand is the next one in the cycle, `>`: the one
        // after that.
        let expected = [
            "4: RPPR PSSP SRRS",
            "1: R P S",
            "1: R P S",
            "1: R P S",
            "3: RPS PSR SRP",
            "1: R P S",
        ];
        assert_eq!(found.iter().map(told).collect::<Vec<_>>(), expected);
        let cells: Vec<Cell> = found.into_iter().flat_map(|unit| unit.cells).collect();
        let empty: Vec<Cell> = (0..12)
            .filter(|&col| col != 4)
            .map(|col| cell(0, col))
            .collect();
        assert_eq!(cells, empty);
        // The slots of a column are its own.
        assert_eq!(units(board, &[], Line::Col(4)).unwrap().len(), 11);
    }

    #[test]
    fn a_dead_state_shows_its_first_hand_that_is_excluded() {
        // Column 3 is full of paper and column 2 of scissors. Paper in the
        // second cell puts paper into the third, and paper in the first one
        // scissors into the second.
        let board = "+-------------+
             | .<.<. . . . |
             |             |
             | . S P . . . |
             |             |
             | . . P . . . |
             |             |
             | . S . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        let found = units(board, &[], Line::Row(0)).unwrap();
        assert_eq!(told(&found[0]), "3: RPS (PSR) (SRP)");
        let dead = |found: &[step::Unit], state: usize| -> Excluded {
            match &found[0].states[state].status {
                UnitStatus::Dead(entry) => entry.clone(),
                status => panic!("{status:?}"),
            }
        };
        // Both states are dead in every cell. In the first cell the look
        // goes through one sign or two.
        let entry = dead(&found, 1);
        assert_eq!((entry.cell, entry.hand), (cell(0, 0), P));
        assert_eq!(entry.why.reach(), 1);
        let entry = dead(&found, 2);
        assert_eq!((entry.cell, entry.hand), (cell(0, 0), S));
        assert_eq!(entry.why.reach(), 2);
        // A mark in a later cell changes nothing about that.
        let found = units(board, &[(cell(0, 1), S)], Line::Row(0)).unwrap();
        assert_eq!(dead(&found, 1).cell, cell(0, 0));
        let found = units(board, &[(cell(0, 0), P)], Line::Row(0)).unwrap();
        assert_eq!(dead(&found, 1), excluded(0, 0, P, Exclusion::Noted));
    }

    #[test]
    fn a_line_without_an_empty_cell_or_a_state_has_no_units() {
        let board = "+-------------+
             | R P S R P S |
             |             |
             | .=. . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+";
        assert_eq!(units(board, &[], Line::Row(0)), None);
        // Each hand is ruled out in one of the two cells.
        let (first, second) = (cell(1, 0), cell(1, 1));
        let marked = [(first, R), (first, P), (second, S)];
        assert_eq!(units(board, &marked, Line::Row(1)), None);
        let found = units(board, &marked[..2], Line::Row(1)).unwrap();
        assert_eq!(told(&found[0]), "2: (RR) (PP) SS");
        assert_eq!(told(&found[1]), "1: R P S");
    }

    #[test]
    fn the_live_states_give_a_cell_its_candidates() {
        let mut rng = Lcg(21);
        for n in [6, 9, 12] {
            let mut seen = 0;
            sampled_lines(&mut rng, n, 400, &mut |sketch| {
                let state = sketch.state();
                let mut table = Table::default();
                table.raise(&state, Level::Full);
                let Some(units) = Units::of(&state, &table, sketch.line) else {
                    // The line has a completion, so no unit is without one.
                    assert!(sketch.cells.iter().all(Option::is_some));
                    return;
                };
                let excluded = table.excluded(Level::Full).map(|c| c.line(sketch.line));
                let mut covered = 0;
                for unit in units.as_slice() {
                    assert_eq!(covered & unit.cells(), 0);
                    covered |= unit.cells();
                    seen += 1;
                    for hand in Hand::ALL {
                        let live = unit.live().map(|state| unit.holding(state, hand));
                        let open = live.fold(0, |all, cells| all | cells);
                        let candidates = unit.cells() & !excluded[hand.index()];
                        assert_eq!(open, candidates, "{hand} {unit:?} {sketch:?}");
                    }
                }
                assert_eq!(covered, state.empty().line(sketch.line));
            });
            assert!(seen > 1_000, "{seen}");
        }
    }

    #[test]
    fn what_is_left_of_a_unit_decides_what_follows() {
        // Three units: a pair, a single cell that cannot be rock, and three
        // cells of which the first is no scissors.
        let board = "+-------------+
             | .=. .x.<.<. |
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
        let state = state(board, &[(cell(0, 2), R), (cell(0, 3), S)]);
        let mut table = Table::default();
        table.raise(&state, Level::Full);
        let units = Units::of(&state, &table, Line::Row(0)).unwrap();
        let live: Vec<Vec<usize>> = units
            .as_slice()
            .iter()
            .map(|unit| unit.live().collect())
            .collect();
        assert_eq!(live, [vec![0, 1, 2], vec![1, 2], vec![0, 1]]);
        let conclude = |refuted: &[(usize, usize)]| {
            units.conclude(|index, state| refuted.contains(&(index, state)))
        };

        assert_eq!(conclude(&[]), None);
        // Two of three states are left: the cells lose the third.
        let paper = Effect {
            place: [0; 3],
            eliminate: [0, 0b00_0011, 0],
        };
        assert_eq!(conclude(&[(0, 1)]), Some(paper));
        // One is left: they take it.
        let scissors = Effect {
            place: [0, 0, 0b00_0011],
            eliminate: [0; 3],
        };
        assert_eq!(conclude(&[(0, 0), (0, 1)]), Some(scissors));
        // A state that was dead before does not count as left.
        let follows = Effect {
            place: [0b10_0000, 0b00_1100, 0b01_0000],
            eliminate: [0b00_0011, 0, 0],
        };
        assert_eq!(conclude(&[(0, 0), (1, 2), (2, 0)]), Some(follows));
        // A unit without a state takes the whole line out.
        assert_eq!(conclude(&[(0, 1), (1, 1), (1, 2)]), None);
    }
}
