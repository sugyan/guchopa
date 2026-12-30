//! The techniques that look at a single line, and what they find there.
//!
//! Every technique is a function that *scans* one line: it reports each
//! *instance* of the technique in that line, which is one premise together
//! with every cell that follows from it, in a fixed order. The solver takes
//! the first instance of the cheapest technique that has one; a caller that
//! lets the scans run on gets all of them.
//!
//! The technique `rectangle`, which looks at four lines, is in a module of
//! its own next to this one. What it asks of a single line is here.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Edge, Hand, Line};

use super::LogicConfig;
use super::state::{LineView, State, other};
use super::step::{Action, Reason, Step, Technique, Witness};

mod balanced_block;
#[cfg(test)]
mod completeness;
mod cross_pair_count;
mod equal_pair_capped;
mod equal_pair_quota;
mod group_count;
mod last_one;
mod last_pair;
mod line_enumeration;
mod pair;
mod quota_full;
mod sandwich;
mod sign;
#[cfg(test)]
mod soundness;
#[cfg(test)]
pub(crate) mod testing;

pub(crate) use cross_pair_count::pairs as cross_pairs;
pub(crate) use line_enumeration::Completions;

/// What a scan calls with every instance that it finds. A scan stops as soon
/// as the call returns [`ControlFlow::Break`].
pub(crate) type Visit<'a> = &'a mut dyn FnMut(&Instance) -> ControlFlow<()>;

/// The techniques that look at one line, in the order of the ladder.
pub(crate) const IN_LINE: [Technique; 12] = [
    Technique::Pair,
    Technique::Sandwich,
    Technique::Sign,
    Technique::QuotaFull,
    Technique::EqualPairCapped,
    Technique::EqualPairQuota,
    Technique::CrossPairCount,
    Technique::LastOne,
    Technique::LastPair,
    Technique::GroupCount,
    Technique::BalancedBlock,
    Technique::LineEnumeration,
];

/// The techniques that a what-if follows after its assumption: those of
/// [`IN_LINE`] up to `last-pair`. Each of them concludes from a few placed
/// cells and signs that a reader can check at a glance, which is what a
/// deduction of a chain has to be.
pub(crate) const IN_CHAIN: &[Technique] = IN_LINE.split_at(9).0;

/// Visits the instances of `technique` in the line of `view`, in the order
/// that the technique defines, and returns [`ControlFlow::Break`] when the
/// visitor ended the scan.
///
/// `max_completions` is the largest number of completions of a line that
/// `line-enumeration` lists; no other technique looks at it. A technique
/// that is not in [`IN_LINE`] has no instance inside a line.
pub(crate) fn scan_line(
    technique: Technique,
    view: &LineView,
    max_completions: usize,
    visit: Visit<'_>,
) -> ControlFlow<()> {
    match technique {
        Technique::Pair => pair::scan(view, visit),
        Technique::Sandwich => sandwich::scan(view, visit),
        Technique::Sign => sign::scan(view, visit),
        Technique::QuotaFull => quota_full::scan(view, visit),
        Technique::EqualPairCapped => equal_pair_capped::scan(view, visit),
        Technique::EqualPairQuota => equal_pair_quota::scan(view, visit),
        Technique::CrossPairCount => cross_pair_count::scan(view, visit),
        Technique::LastOne => last_one::scan(view, visit),
        Technique::LastPair => last_pair::scan(view, visit),
        Technique::GroupCount => group_count::scan(view, visit),
        Technique::BalancedBlock => balanced_block::scan(view, visit),
        Technique::LineEnumeration => line_enumeration::scan(view, max_completions, visit),
        // The techniques that look at more than one line.
        Technique::Rectangle | Technique::WhatIfShort | Technique::WhatIfLong => {
            ControlFlow::Continue(())
        }
        // The techniques of the three-hand game.
        Technique::LastHand
        | Technique::LastPlace
        | Technique::LinkedLastHand
        | Technique::LinkedLastPlace
        | Technique::ChainedLastHand
        | Technique::ChainedLastPlace
        | Technique::LineCount
        | Technique::HandFit
        | Technique::LineFit
        | Technique::LongLineFit => ControlFlow::Continue(()),
    }
}

/// Visits the instances of the techniques of [`IN_LINE`] that `config`
/// allows on the whole board, in the order of the solver: by technique in
/// the order of the ladder, then by line, the rows before the columns, then
/// in the order of the scan of the technique.
pub(crate) fn scan(state: &State, config: &LogicConfig, visit: Visit<'_>) -> ControlFlow<()> {
    let max_completions = usize::from(config.max_completions);
    for technique in IN_LINE {
        if technique.difficulty() <= config.max_tier {
            for view in state.lines() {
                scan_line(technique, &view, max_completions, visit)?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// One instance of a technique: a premise in a line and the cells that
/// follow from it.
///
/// An instance is a small value without a pointer. It keeps the view of
/// the line as the scan saw it, so the step with its reason can be built
/// from it later, also after the board has moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instance {
    /// The line at the time of the scan.
    view: LineView,
    /// The hand A of the premise, or rock when the technique has no such
    /// hand.
    hand: Hand,
    /// The technique, with what tells its instances in one line apart.
    kind: Kind,
    /// The positions that take rock and the positions that take paper. All
    /// of them are empty, and there is at least one.
    place: [u16; 2],
    /// The positions of the placed cells that the conclusion relies on: it
    /// holds on every board that has these cells and the signs of the line.
    premises: u16,
}

/// The technique of an instance and the place of the instance in its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The cells at `pos` and `pos + 1` hold the hand.
    Pair { pos: u8 },
    /// The cells at `pos` and `pos + 2` hold the hand.
    Sandwich { pos: u8 },
    /// The slot at `pos` is signed, and of its two ends the one at `from`
    /// is placed.
    Sign { pos: u8, from: u8 },
    /// The line holds the hand as often as it may.
    QuotaFull,
    /// The slot at `pos` carries `=` between two empty cells, and the cell
    /// at `cap` next to them holds the hand.
    EqualPairCapped { pos: u8, cap: u8 },
    /// The slot at `pos` carries `=` between two empty cells, and the line
    /// lacks the hand once.
    EqualPairQuota { pos: u8 },
    /// The pairs of `x` and the cells that hold the hand fill its quota.
    CrossPairCount,
    /// The line lacks the hand once, and some cells cannot take it.
    LastOne,
    /// The slot at `pos` carries `=` between two empty cells, and the line
    /// lacks the hand twice. With the hand in both cells the line shows
    /// `flaw`.
    LastPair { pos: u8, flaw: Flaw },
    /// The groups of empty cells that each hold the hand at least once and
    /// the cells that hold it fill its quota.
    GroupCount,
    /// The blocks around `=`, the pairs of `x` and the cells that hold the
    /// hand fill its quota.
    BalancedBlock,
    /// Some cells hold the same hand in every completion of the line.
    LineEnumeration,
}

impl Instance {
    /// The instance of `kind` for the hand `hand` in the line of `view`,
    /// which puts the hands of `place` into the line and relies on the
    /// cells at `premises`.
    fn new(view: &LineView, hand: Hand, kind: Kind, place: [u16; 2], premises: u16) -> Instance {
        let instance = Instance {
            view: *view,
            hand,
            kind,
            place,
            premises,
        };
        debug_assert!(instance.is_well_formed(), "{instance:?}");
        instance
    }

    /// Whether the instance fills empty cells only, and at least one, each
    /// with one hand, and relies on placed cells only.
    fn is_well_formed(&self) -> bool {
        let [rock, paper] = self.place;
        rock | paper != 0
            && rock & paper == 0
            && (rock | paper) & !self.view.empty() == 0
            && self.premises & !self.view.placed() == 0
    }

    /// The line of the instance.
    pub(crate) fn line(&self) -> Line {
        self.view.line()
    }

    /// The positions of the placed cells that the conclusion relies on: it
    /// holds on every board that has these cells and the signs of the
    /// line.
    pub(crate) fn premises(&self) -> u16 {
        self.premises
    }

    /// The positions that the instance fills with rock and those that it
    /// fills with paper.
    pub(crate) fn places(&self) -> [u16; 2] {
        self.place
    }

    /// The technique that the instance belongs to.
    pub(crate) fn technique(&self) -> Technique {
        match self.kind {
            Kind::Pair { .. } => Technique::Pair,
            Kind::Sandwich { .. } => Technique::Sandwich,
            Kind::Sign { .. } => Technique::Sign,
            Kind::QuotaFull => Technique::QuotaFull,
            Kind::EqualPairCapped { .. } => Technique::EqualPairCapped,
            Kind::EqualPairQuota { .. } => Technique::EqualPairQuota,
            Kind::CrossPairCount => Technique::CrossPairCount,
            Kind::LastOne => Technique::LastOne,
            Kind::LastPair { .. } => Technique::LastPair,
            Kind::GroupCount => Technique::GroupCount,
            Kind::BalancedBlock => Technique::BalancedBlock,
            Kind::LineEnumeration => Technique::LineEnumeration,
        }
    }

    /// Iterates over the cells that the instance fills, with their hands,
    /// in the order of their positions in the line.
    pub(crate) fn placements(&self) -> impl Iterator<Item = (Cell, Hand)> + use<> {
        placements(self.view.line(), self.place)
    }

    /// Why the cells of the instance hold their hands, in the terms of the
    /// line at the time of the scan.
    pub(crate) fn reason(&self) -> Reason {
        let (view, hand) = (&self.view, self.hand);
        match self.kind {
            Kind::Pair { pos } => pair::reason(view, pos, hand),
            Kind::Sandwich { pos } => sandwich::reason(view, pos, hand),
            Kind::Sign { pos, from } => sign::reason(view, pos, from, hand),
            Kind::QuotaFull => quota_full::reason(view, hand),
            Kind::EqualPairCapped { pos, cap } => equal_pair_capped::reason(view, pos, cap, hand),
            Kind::EqualPairQuota { pos } => equal_pair_quota::reason(view, pos, hand),
            Kind::CrossPairCount => cross_pair_count::reason(view, hand),
            Kind::LastOne => last_one::reason(view, hand),
            Kind::LastPair { pos, flaw } => last_pair::reason(view, pos, flaw, hand),
            Kind::GroupCount => group_count::reason(view, hand),
            Kind::BalancedBlock => balanced_block::reason(view, hand),
            Kind::LineEnumeration => line_enumeration::reason(view),
        }
    }

    /// The instance as a step of a solution.
    pub(crate) fn step(&self) -> Step {
        Step {
            technique: self.technique(),
            actions: self
                .placements()
                .map(|(cell, hand)| Action::Place { cell, hand })
                .collect(),
            reason: self.reason(),
        }
    }
}

/// What breaks a rule in a line whose cells are all filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flaw {
    /// The three cells from the position `start` on hold `hand`.
    Triple { start: u8, hand: Hand },
    /// The two ends of the slot at `pos` do not hold what its sign asks
    /// for.
    Sign { pos: u8 },
}

impl Flaw {
    /// What breaks first when the cells of `view` at `with_a` hold the hand
    /// `a` and every other cell of the line holds the other hand, or `None`
    /// when the line then has no three equal hands in a row and keeps its
    /// signs. The quota is not looked at.
    ///
    /// Three equal hands in a row come first, by their start, and then the
    /// broken signs, by their position.
    fn first(view: &LineView, a: Hand, with_a: u16) -> Option<Flaw> {
        let with_b = view.all() & !with_a;
        let triples = [with_a, with_b].map(|held| held & (held >> 1) & (held >> 2));
        if let Some(start) = bits(triples[0] | triples[1]).next() {
            let hand = if triples[0] >> start & 1 != 0 {
                a
            } else {
                other(a)
            };
            return Some(Flaw::Triple { start, hand });
        }
        // The slots whose two ends hold different hands. The last position
        // has no slot.
        let unequal = (with_a ^ with_a >> 1) & (view.all() >> 1);
        let broken = (view.same() & unequal) | (view.differ() & !unequal);
        let pos = bits(broken).next()?;
        Some(Flaw::Sign { pos })
    }

    /// The positions of the cells that show the flaw: the three cells, or
    /// the two ends of the slot.
    fn positions(self) -> u16 {
        match self {
            Flaw::Triple { start, .. } => 0b111 << start,
            Flaw::Sign { pos } => 0b11 << pos,
        }
    }

    /// The flaw as the witness of a reason in `line`.
    fn witness(self, line: Line) -> Witness {
        match self {
            Flaw::Triple { start, hand } => {
                let cells = [start, start + 1, start + 2].map(|at| line.cell(at));
                Witness::Triple { cells, hand }
            }
            Flaw::Sign { pos } => {
                let edge = line.edge(pos);
                Witness::Sign { edge }
            }
        }
    }
}

/// The set of positions that puts `hand` into the cells at `positions` and
/// nothing anywhere else, as the field `place` of an instance.
fn placing(hand: Hand, positions: u16) -> [u16; 2] {
    if hand == Hand::Rock {
        [positions, 0]
    } else {
        [0, positions]
    }
}

/// Iterates over the cells of `line` that a set of positions with rock and
/// one with paper fill, with their hands, in the order of their positions.
pub(crate) fn placements(
    line: Line,
    [rock, paper]: [u16; 2],
) -> impl Iterator<Item = (Cell, Hand)> + use<> {
    bits(rock | paper).map(move |pos| {
        let hand = if rock >> pos & 1 != 0 {
            Hand::Rock
        } else {
            Hand::Paper
        };
        (line.cell(pos), hand)
    })
}

/// Iterates over the positions of a set in ascending order.
pub(crate) fn bits(set: u16) -> impl Iterator<Item = u8> {
    let mut rest = set;
    std::iter::from_fn(move || {
        (rest != 0).then(|| {
            let pos = rest.trailing_zeros() as u8;
            rest &= rest - 1;
            pos
        })
    })
}

/// The cells of `line` at the positions of a set, in ascending order.
pub(crate) fn cells(line: Line, positions: u16) -> Vec<Cell> {
    bits(positions).map(|pos| line.cell(pos)).collect()
}

/// The edges of `line` at the slots of a set, in ascending order.
pub(crate) fn edges(line: Line, slots: u16) -> Vec<Edge> {
    bits(slots).map(|pos| line.edge(pos)).collect()
}
