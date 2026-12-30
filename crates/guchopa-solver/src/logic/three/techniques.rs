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
//!
//! `line-count`, `hand-fit`, `line-fit` and `long-line-fit` look at a line as
//! a whole and use every exclusion of the table. They do not only fill cells
//! but also rule hands out, which the solver carries along as marks. The
//! first two speak of the [`units`] of a line. The last two are the same scan
//! with lists of another length: a line whose list is short enough for
//! `line-fit` has no instance of `long-line-fit`.

use std::ops::ControlFlow;

use guchopa_core::{Hand, Line};

use super::cells::Cells;
use super::state::{PerHand, State};
use super::table::{Level, Table};
use crate::logic::LogicConfig;
use crate::logic::step::{Action, Reason, Step, Technique};
use crate::logic::techniques::bits;

#[cfg(test)]
mod completeness;
mod hand_fit;
mod last_hand;
mod last_place;
mod line_count;
mod line_fit;
mod sign;
#[cfg(test)]
mod soundness;
mod units;

/// What a scan calls with every instance that it finds. A scan stops as soon
/// as the call returns [`ControlFlow::Break`].
pub(crate) type Visit<'a> = &'a mut dyn FnMut(&Instance) -> ControlFlow<()>;

/// The techniques that conclude from the board as it is, in the order of the
/// ladder.
pub(crate) const ON_BOARD: [Technique; 11] = [
    Technique::Sign,
    Technique::LastHand,
    Technique::LastPlace,
    Technique::LinkedLastHand,
    Technique::LinkedLastPlace,
    Technique::ChainedLastHand,
    Technique::ChainedLastPlace,
    Technique::LineCount,
    Technique::HandFit,
    Technique::LineFit,
    Technique::LongLineFit,
];

/// The techniques that a what-if follows, in the order of the ladder.
pub(crate) const IN_CHAIN: [Technique; 5] = [
    Technique::Sign,
    Technique::LastHand,
    Technique::LastPlace,
    Technique::LinkedLastHand,
    Technique::LinkedLastPlace,
];

/// How long the lists of a reason may be. A technique leaves out an instance
/// that would need a longer one.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    /// The most completions of a line that a `line-fit` lists.
    pub(crate) completions: usize,
    /// The most completions of a line that a `long-line-fit` lists.
    pub(crate) long_completions: usize,
    /// The most fits of a hand in a line that a `hand-fit` lists.
    pub(crate) fits: usize,
}

impl Limits {
    /// The limits of `config`.
    pub(crate) fn of(config: &LogicConfig) -> Limits {
        Limits {
            completions: usize::from(config.max_completions),
            long_completions: usize::from(config.max_long_completions),
            fits: usize::from(config.max_fits),
        }
    }
}

/// Visits the instances of `technique` on the board, in the order that the
/// technique defines, and returns [`ControlFlow::Break`] when the visitor
/// ended the scan. The scan makes `table` as far as the technique looks.
///
/// A technique that is not in [`ON_BOARD`] has no instance.
pub(crate) fn scan(
    technique: Technique,
    state: &State,
    table: &mut Table,
    limits: Limits,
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
        Technique::LineCount => line_count::scan(state, table, visit),
        Technique::HandFit => hand_fit::scan(state, table, limits.fits, visit),
        Technique::LineFit => {
            let totals = 1..=limits.completions;
            line_fit::scan(state, table, Kind::LineFit, totals, visit)
        }
        Technique::LongLineFit => {
            let totals = limits.completions.saturating_add(1)..=limits.long_completions;
            line_fit::scan(state, table, Kind::LongLineFit, totals, visit)
        }
        _ => ControlFlow::Continue(()),
    }
}

/// One instance of a technique: a premise and what follows from it.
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
    /// What it does to the cells of the line.
    effect: Effect,
}

/// What an instance does to the empty cells of its line. At least one of
/// them takes a hand or loses a candidate. A cell that takes a hand loses
/// none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Effect {
    /// For every hand, by its index, the positions that take it.
    place: [u16; 3],
    /// For every hand, the positions in which it is ruled out.
    eliminate: [u16; 3],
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
    /// The count of `hand` in the line refutes a state of a unit.
    LineCount { hand: Hand },
    /// A state of a unit agrees with none of the few fits of `hand`.
    HandFit { hand: Hand },
    /// The few completions of the line have something in common.
    LineFit,
    /// The same of more completions than a `line-fit` lists.
    LongLineFit,
}

impl Instance {
    /// The instance of `kind` in `line` that puts `hand` into the cells at
    /// `positions`.
    fn new(kind: Kind, line: Line, hand: Hand, positions: u16) -> Instance {
        let mut effect = Effect::default();
        effect.place[hand.index()] = positions;
        Instance { kind, line, effect }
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
            Kind::LineCount { .. } => Technique::LineCount,
            Kind::HandFit { .. } => Technique::HandFit,
            Kind::LineFit => Technique::LineFit,
            Kind::LongLineFit => Technique::LongLineFit,
        }
    }

    /// The line of the instance.
    pub(crate) fn line(&self) -> Line {
        self.line
    }

    /// For every hand, the positions that take it from the instance and are
    /// in `needed` with that hand.
    pub(crate) fn given_of(&self, needed: &PerHand) -> [u16; 3] {
        std::array::from_fn(|hand| match self.effect.place[hand] {
            0 => 0,
            place => place & needed[hand].line(self.line),
        })
    }

    /// The cells to which the instance does something: those that take a hand
    /// and those that lose one.
    pub(crate) fn cells(&self) -> Cells {
        let Effect { place, eliminate } = self.effect;
        let changed = (place.iter().chain(&eliminate)).fold(0, |all, positions| all | positions);
        Cells::at(self.line, changed)
    }

    /// For every hand, the cells that take it from the instance.
    pub(crate) fn filled(&self) -> PerHand {
        self.effect
            .place
            .map(|positions| Cells::at(self.line, positions))
    }

    /// The placed cells that the instance rests on, if it is one of a
    /// technique of [`IN_CHAIN`].
    pub(crate) fn premises(&self, state: &State, table: &Table) -> Cells {
        let mut cells = Cells::EMPTY;
        match self.kind {
            Kind::Sign { from, .. } => cells.insert(self.line.cell(from)),
            Kind::LastHand { .. } => {
                let action = self.actions().next().expect("the instance fills a cell");
                for hand in Hand::ALL {
                    if hand != action.hand() {
                        cells |= table.named(state, action.cell(), hand);
                    }
                }
            }
            Kind::LastPlace { hand, .. } => {
                let line = Cells::of_line(self.line);
                cells = line.without(state.empty());
                let blocked = state.empty().line(self.line) & !self.effect.place[hand.index()];
                for pos in bits(blocked) {
                    cells |= table.named(state, self.line.cell(pos), hand);
                }
            }
            Kind::LineCount { .. } | Kind::HandFit { .. } | Kind::LineFit | Kind::LongLineFit => {}
        }
        cells
    }

    /// Iterates over the actions of the instance, in the order of the
    /// positions of their cells and, for one cell, of their hands.
    pub(crate) fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let Instance { line, effect, .. } = *self;
        let Effect { place, eliminate } = effect;
        let changed = (place.iter().chain(&eliminate)).fold(0, |all, positions| all | positions);
        bits(changed).flat_map(move |pos| {
            let cell = line.cell(pos);
            Hand::ALL.into_iter().filter_map(move |hand| {
                let has = |positions: [u16; 3]| positions[hand.index()] >> pos & 1 != 0;
                if has(place) {
                    Some(Action::Place { cell, hand })
                } else {
                    has(eliminate).then_some(Action::Eliminate { cell, hand })
                }
            })
        })
    }

    /// Does to `state`, the one that the instance was found on, what the
    /// actions say.
    pub(crate) fn apply(&self, state: &mut State) {
        let Effect { place, eliminate } = self.effect;
        for hand in Hand::ALL {
            for pos in bits(place[hand.index()]) {
                state.place(self.line.cell(pos), hand);
            }
            for pos in bits(eliminate[hand.index()]) {
                state.mark(self.line.cell(pos), hand);
            }
        }
    }

    /// The instance as a step of a solution, with the reason written out.
    /// `state` and `table` are the ones that the instance was found on.
    pub(crate) fn step(&self, state: &State, table: &Table) -> Step {
        Step {
            technique: self.technique(),
            actions: self.actions().collect(),
            reason: self.reason(state, table),
        }
    }

    /// Why the actions of the instance are right.
    pub(crate) fn reason(&self, state: &State, table: &Table) -> Reason {
        match self.kind {
            Kind::Sign { slot, from } => sign::reason(state, self.line, slot, from),
            Kind::LastHand { .. } => {
                let action = self.actions().next().expect("the instance fills a cell");
                last_hand::reason(state, table, action.cell(), action.hand())
            }
            Kind::LastPlace { hand, .. } => {
                let taking = self.effect.place[hand.index()];
                last_place::reason(state, table, self.line, hand, taking)
            }
            Kind::LineCount { hand } => line_count::reason(state, table, self.line, hand),
            Kind::HandFit { hand } => hand_fit::reason(state, table, self.line, hand),
            Kind::LineFit | Kind::LongLineFit => line_fit::reason(state, table, self.line),
        }
    }
}
