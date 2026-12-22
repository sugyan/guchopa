//! The techniques of the three-hand game that conclude from the board as it
//! is, and what they find there.
//!
//! Every technique is a function that *scans* the whole board: it reports
//! each *instance* of the technique, which is one premise together with
//! every cell that follows from it, in a fixed order. The solver takes the
//! first instance of the cheapest technique that has one; a caller that
//! lets the scans run on gets all of them.
//!
//! `last-hand` and `last-place` are three techniques each, one for every
//! [`Level`] of the exclusion table. They are the same scan at another level,
//! which leaves out what the level below finds: an instance belongs to the
//! lowest level that shows it.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Hand, Line};

use super::state::State;
use super::table::{Level, Table};
use crate::logic::step::{Action, Reason, Step, Technique};
use crate::logic::techniques::bits;

mod last_hand;
mod last_place;
mod sign;
#[cfg(test)]
mod soundness;

/// What a scan calls with every instance that it finds. A scan stops as soon
/// as the call returns [`ControlFlow::Break`].
pub(crate) type Visit<'a> = &'a mut dyn FnMut(&Instance) -> ControlFlow<()>;

/// The techniques that conclude from the board as it is, in the order of the
/// ladder.
pub(crate) const ON_BOARD: [Technique; 7] = [
    Technique::Sign,
    Technique::LastHand,
    Technique::LastPlace,
    Technique::LinkedLastHand,
    Technique::LinkedLastPlace,
    Technique::ChainedLastHand,
    Technique::ChainedLastPlace,
];

/// Visits the instances of `technique` on the board, in the order that the
/// technique defines, and returns [`ControlFlow::Break`] when the visitor
/// ended the scan. The scan makes `table` as far as the technique looks.
///
/// A technique that is not in [`ON_BOARD`] has no instance.
pub(crate) fn scan(
    technique: Technique,
    state: &State,
    table: &mut Table,
    visit: Visit<'_>,
) -> ControlFlow<()> {
    match technique {
        Technique::Sign => sign::scan(state, visit),
        Technique::LastHand => last_hand::scan(state, table, Level::Direct, visit),
        Technique::LastPlace => last_place::scan(state, table, Level::Direct, visit),
        Technique::LinkedLastHand => last_hand::scan(state, table, Level::Near, visit),
        Technique::LinkedLastPlace => last_place::scan(state, table, Level::Near, visit),
        Technique::ChainedLastHand => last_hand::scan(state, table, Level::Full, visit),
        Technique::ChainedLastPlace => last_place::scan(state, table, Level::Full, visit),
        _ => ControlFlow::Continue(()),
    }
}

/// One instance of a technique: a premise and the cells that follow from it.
///
/// An instance is a small value without a pointer. It says which instance of
/// the state it is and what it does; the reason is written out from the
/// state and the table that the instance was found on, with
/// [`Instance::step`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instance {
    /// The technique, with what tells its instances in one line apart.
    kind: Kind,
    /// The line of the instance. A cell of its own, as in `last-hand`, is
    /// told by its row.
    line: Line,
    /// For every hand, by its index, the positions in the line that take
    /// it. All of them are empty, and there is at least one.
    place: [u16; 3],
}

/// The technique of an instance and what the instance looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The slot at `slot` has a link, and of its two ends the one at `from`
    /// is placed.
    Sign { slot: u8, from: u8 },
    /// The cell that is filled has one candidate at the level.
    LastHand { level: Level },
    /// The line needs `hand` as often as it has empty cells with the hand
    /// as a candidate at the level.
    LastPlace { level: Level, hand: Hand },
}

impl Instance {
    /// The instance of `kind` in `line` that puts `hand` into the cells at
    /// `positions`.
    fn new(kind: Kind, line: Line, hand: Hand, positions: u16) -> Instance {
        let mut place = [0; 3];
        place[hand.index()] = positions;
        Instance { kind, line, place }
    }

    /// The technique that the instance belongs to.
    pub(crate) fn technique(&self) -> Technique {
        match self.kind {
            Kind::Sign { .. } => Technique::Sign,
            Kind::LastHand { level } => match level {
                Level::Direct => Technique::LastHand,
                Level::Near => Technique::LinkedLastHand,
                Level::Full => Technique::ChainedLastHand,
            },
            Kind::LastPlace { level, .. } => match level {
                Level::Direct => Technique::LastPlace,
                Level::Near => Technique::LinkedLastPlace,
                Level::Full => Technique::ChainedLastPlace,
            },
        }
    }

    /// Iterates over the cells that the instance fills, with their hands,
    /// in the order of their positions in the line.
    pub(crate) fn placements(&self) -> impl Iterator<Item = (Cell, Hand)> + use<> {
        let Instance { line, place, .. } = *self;
        bits(place[0] | place[1] | place[2]).map(move |pos| {
            let hand = Hand::ALL
                .into_iter()
                .find(|hand| place[hand.index()] >> pos & 1 != 0)
                .expect("the position takes a hand");
            (line.cell(pos), hand)
        })
    }

    /// The instance as a step of a solution, with the reason written out.
    /// `state` and `table` are the ones that the instance was found on.
    pub(crate) fn step(&self, state: &State, table: &Table) -> Step {
        Step {
            technique: self.technique(),
            actions: self
                .placements()
                .map(|(cell, hand)| Action::Place { cell, hand })
                .collect(),
            reason: self.reason(state, table),
        }
    }

    /// Why the cells of the instance hold their hands.
    fn reason(&self, state: &State, table: &Table) -> Reason {
        match self.kind {
            Kind::Sign { slot, from } => sign::reason(state, self.line, slot, from),
            Kind::LastHand { .. } => {
                let (cell, hand) = self.placements().next().expect("an instance fills a cell");
                last_hand::reason(state, table, cell, hand)
            }
            Kind::LastPlace { hand, .. } => {
                let taking = self.place[hand.index()];
                last_place::reason(state, table, self.line, hand, taking)
            }
        }
    }
}
