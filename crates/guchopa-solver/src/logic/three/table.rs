//! The exclusion table: which hands the empty cells of a board cannot hold,
//! and why.
//!
//! A cell of the three-hand game that does not hold a hand still has two
//! left, so most of what a player sees on a board is not yet a hand for a
//! cell. The table is the bookkeeping of it. It says for every empty cell
//! and every hand whether the hand is *excluded* there, and it keeps one
//! derivation of that, the *certificate* ([`Exclusion`]), with its *reach*,
//! the number of signs that the derivation looks through. Making the table
//! is no step of a solution, and what a technique may use of it is limited
//! by the [`Level`] of the technique.
//!
//! # Definition
//!
//! The table is made in rounds from the placed cells, the marks and the
//! signs. What a round finds is added at its end, and a cell and a hand
//! that are excluded already are not looked at again, so an exclusion keeps
//! the first derivation, in the order below, of the smallest reach. The
//! neighbours of a cell are visited in the order left, right, up, down, and
//! `q` is how often a full line holds each hand.
//!
//! Round 0 (reach 0) takes the first of these that applies to an empty cell
//! and a hand:
//!
//! 1. `noted`: an earlier step has ruled the hand out in the cell;
//! 2. `quota`: the row of the cell holds the hand `q` times or more, or else
//!    its column does;
//! 3. `triple`: in the row and then in the column, the two cells before the
//!    cell, or the one before and the one behind it, or the two behind it,
//!    in this order, hold the hand;
//! 4. `differ`: the edge to a neighbour carries `differ` and the neighbour
//!    holds the hand.
//!
//! Round 1 (reach 1) takes the first of these, each of which is tried with
//! all four neighbours before the next one is:
//!
//! 5. `pair-quota`: the edge to a neighbour carries `=`, the neighbour is
//!    empty, and the line of the edge holds the hand `q - 1` times: both
//!    cells would hold it, which is once too often;
//! 6. `pair-capped`: the edge to a neighbour carries `=`, the neighbour is
//!    empty, and the cell before the two in the line of the edge holds the
//!    hand, or else the one behind them does: there would be three in a row;
//! 7. `linked`: the edge to a neighbour is a *link*, which is an `=` or a
//!    sign that names the winner, the neighbour is empty, and the hand that
//!    it would have to hold is excluded there with reach 0.
//!
//! Round `r` from 2 on (reach `r`) has `linked` alone, with a hand that is
//! excluded in the neighbour with the reach `r - 1` exactly. The first round
//! after round 0 that finds nothing ends the table. Round 1 is made in any
//! case: the pairs look at placed cells and need no exclusion before them.
//!
//! A link with a placed end excludes nothing: it is an instance of the
//! technique `sign`. A `differ` is never a link.
//!
//! Every exclusion is sound: where the placed cells and the marks agree with
//! a solution, that solution does not have the hand in the cell.
//!
//! # How it is made
//!
//! Which hands are excluded, and in which round, does not depend on the
//! order of the kinds or of the neighbours. The table therefore finds the
//! exclusions of a round for all cells at once, with a few operations on
//! sets of cells, and keeps the set of every round. The order only decides
//! between derivations of the same reach, so it is followed when a
//! certificate is asked for, for that one cell and hand, on the same state.
//!
//! A table is made as far as a technique needs it: [`Table::raise`] adds the
//! rounds of a level when a level is first asked for. The exclusions of the
//! lower levels do not depend on whether the rounds after them were made.
//!
//! An exclusion has no history. A placed cell or a new mark can give a cell
//! and a hand a certificate of another kind or of a smaller reach, so a
//! table belongs to one state, and the next state gets a new one.

use guchopa_core::{Cell, Edge, Hand, Line, Sign};

use super::cells::{Cells, Side};
use super::lines::{Lines, Tally};
use super::state::{PerHand, State, across};
use crate::logic::step::{Excluded, Exclusion, NEAR_REACH};
use crate::logic::techniques::cells;

/// How far a technique looks: which exclusions of the table count for it.
///
/// The *candidates* of an empty cell at a level are the hands that are not
/// excluded there at that level. A hand that is only excluded with a larger
/// reach is still a candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
    /// The exclusions of reach 0: what the placed cells and the marks say
    /// about the cell itself.
    Direct,
    /// The exclusions of reach [`NEAR_REACH`] at most: one look through a
    /// sign at an empty neighbour.
    Near,
    /// Every exclusion.
    Full,
}

impl Level {
    /// The level below this one.
    pub(crate) fn below(self) -> Option<Level> {
        match self {
            Level::Direct => None,
            Level::Near => Some(Level::Direct),
            Level::Full => Some(Level::Near),
        }
    }
}

/// The exclusions of one state; the [module](self) has the definition.
#[derive(Debug, Clone, Default)]
pub(crate) struct Table {
    /// The highest level that the table has been made for.
    level: Option<Level>,
    /// For every hand, the cells in which it is excluded, at each level up
    /// to the one that the table has been made for.
    direct: PerHand,
    near: PerHand,
    full: PerHand,
    /// What the rounds after [`NEAR_REACH`] have found, one entry for each.
    far: Vec<PerHand>,
    /// What [`Table::places`] has answered for each level.
    places: [Option<Places>; 3],
}

/// The lines in which a hand has no place to spare at a level.
///
/// A cell has a place for a hand when it holds the hand, or when it is empty
/// and has the hand as a candidate. A full line holds every hand `q` times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Places {
    /// For every hand, the lines with exactly `q` places for it, some of
    /// which are empty: it goes into all of them.
    pub(crate) tight: [Lines; 3],
    /// For every hand, the lines with fewer than `q` places for it: the board
    /// has no solution.
    pub(crate) short: [Lines; 3],
}

impl Table {
    /// Forgets everything, for another state.
    pub(crate) fn clear(&mut self) {
        self.level = None;
        self.far.clear();
        self.places = [None; 3];
    }

    /// Makes the rounds of the levels up to `level` that are still missing,
    /// on the state that the table was started on.
    pub(crate) fn raise(&mut self, state: &State, level: Level) {
        if self.level >= Some(level) {
            return;
        }
        let around = Around::of(state);
        if self.level.is_none() {
            self.direct = direct(state, &around);
            self.level = Some(Level::Direct);
        }
        if level >= Level::Near && self.level < Some(Level::Near) {
            let pairs = pairs(state, &around);
            let linked = linked(state, &self.direct);
            self.near = self.direct;
            for (hand, near) in self.near.iter_mut().enumerate() {
                *near |= (pairs[hand] | linked[hand]) & state.empty();
            }
            self.level = Some(Level::Near);
        }
        if level >= Level::Full && self.level < Some(Level::Full) {
            self.full = self.near;
            let mut round = self.round(NEAR_REACH);
            loop {
                let linked = linked(state, &round);
                for (hand, new) in round.iter_mut().enumerate() {
                    *new = (linked[hand] & state.empty()).without(self.full[hand]);
                }
                if round == [Cells::EMPTY; 3] {
                    break;
                }
                for (full, new) in self.full.iter_mut().zip(round) {
                    *full |= new;
                }
                self.far.push(round);
            }
            self.level = Some(Level::Full);
        }
    }

    /// For every hand, the empty cells in which it is excluded at `level`.
    ///
    /// The table has to be made for that level.
    pub(crate) fn excluded(&self, level: Level) -> &PerHand {
        debug_assert!(self.level >= Some(level), "the table ends below {level:?}");
        match level {
            Level::Direct => &self.direct,
            Level::Near => &self.near,
            Level::Full => &self.full,
        }
    }

    /// The lines in which a hand has no place to spare at `level`.
    ///
    /// The table has to be made for that level, on `state`.
    pub(crate) fn places(&mut self, state: &State, level: Level) -> Places {
        if let Some(places) = self.places[level as usize] {
            return places;
        }
        let excluded = self.excluded(level);
        let mut places = Places {
            tight: [Lines::default(); 3],
            short: [Lines::default(); 3],
        };
        for hand in Hand::ALL {
            let index = hand.index();
            let free = state.empty().without(excluded[index]);
            let tally = Tally::of(state.held(hand) | free);
            // A line that has its quota has no empty place left.
            places.tight[index] = tally.exactly(state.quota()).without(state.full(hand));
            places.short[index] = tally.fewer_than(state.quota()) & Lines::all(state.size());
        }
        self.places[level as usize] = Some(places);
        places
    }

    /// What the round `reach` has found.
    fn round(&self, reach: usize) -> PerHand {
        if reach == 0 {
            self.direct
        } else if reach == NEAR_REACH {
            let mut round = self.near;
            for (new, direct) in round.iter_mut().zip(self.direct) {
                *new = new.without(direct);
            }
            round
        } else {
            self.far[reach - NEAR_REACH - 1]
        }
    }

    /// The reach of the exclusion of `hand` in `cell`, or `None` when the
    /// table, as far as it is made, does not exclude the hand there.
    fn reach(&self, cell: Cell, hand: Hand) -> Option<usize> {
        let among = |sets: &PerHand| sets[hand.index()].contains(cell);
        if among(self.excluded(Level::Direct)) {
            Some(0)
        } else if self.level >= Some(Level::Near) && among(&self.near) {
            Some(NEAR_REACH)
        } else {
            let round = self.far.iter().position(among)?;
            Some(NEAR_REACH + 1 + round)
        }
    }

    /// The hand `hand` of the empty cell `cell` with the certificate that
    /// the definition keeps for it. The table has to exclude the hand
    /// there, and `state` has to be the one that the table was made on.
    pub(crate) fn entry(&self, state: &State, cell: Cell, hand: Hand) -> Excluded {
        let why = self.why(state, cell, hand);
        Excluded { cell, hand, why }
    }

    /// The certificate for `hand` in `cell`, with the one that it rests on
    /// written out in it.
    fn why(&self, state: &State, cell: Cell, hand: Hand) -> Exclusion {
        let holders = |line: Line, hand| cells(line, state.held(hand).line(line));
        match self.derivation(state, cell, hand) {
            Derivation::Noted => Exclusion::Noted,
            Derivation::Quota { line } => Exclusion::Quota {
                line,
                cells: holders(line, hand),
            },
            Derivation::Triple { cells } => Exclusion::Triple { cells },
            Derivation::Differ { edge } => Exclusion::Differ { edge },
            Derivation::PairQuota { edge } => Exclusion::PairQuota {
                edge,
                line: edge.line(),
                cells: holders(edge.line(), hand),
            },
            Derivation::PairCapped { edge, cap } => Exclusion::PairCapped { edge, cap },
            Derivation::Linked { edge, via, hand } => Exclusion::Linked {
                edge,
                via,
                hand,
                why: Box::new(self.why(state, via, hand)),
            },
        }
    }

    /// The placed cells that the certificate for `hand` in `cell` names. The
    /// table has to exclude the hand there.
    pub(crate) fn named(&self, state: &State, cell: Cell, hand: Hand) -> Cells {
        let holders = |line: Line| state.held(hand) & Cells::of_line(line);
        let mut cells = Cells::EMPTY;
        match self.derivation(state, cell, hand) {
            Derivation::Noted => {}
            Derivation::Quota { line } => cells = holders(line),
            Derivation::Triple {
                cells: [one, other],
            } => {
                cells.insert(one);
                cells.insert(other);
            }
            Derivation::Differ { edge } => cells.insert(across(edge, cell)),
            Derivation::PairQuota { edge } => cells = holders(edge.line()),
            Derivation::PairCapped { cap, .. } => cells.insert(cap),
            Derivation::Linked { via, hand, .. } => cells = self.named(state, via, hand),
        }
        cells
    }

    /// The first derivation of the exclusion of `hand` in `cell` among
    /// those of its reach, in the order of the definition.
    fn derivation(&self, state: &State, cell: Cell, hand: Hand) -> Derivation {
        let reach = self
            .reach(cell, hand)
            .expect("a certificate is asked for an excluded hand only");
        let found = match reach {
            0 => direct_derivation(state, cell, hand),
            NEAR_REACH => pair_derivation(state, cell, hand)
                .or_else(|| linked_derivation(state, cell, hand, &self.round(0))),
            _ => linked_derivation(state, cell, hand, &self.round(reach - 1)),
        };
        found.expect("the round of the exclusion has a derivation of it")
    }
}

/// One derivation of an exclusion, without what it rests on: the choice
/// that the definition makes between the derivations of the same reach.
#[derive(Debug, Clone, Copy)]
enum Derivation {
    /// An earlier step has ruled the hand out.
    Noted,
    /// The line of the cell is full of the hand.
    Quota { line: Line },
    /// The two cells hold the hand and make three in a row with the cell.
    Triple { cells: [Cell; 2] },
    /// The other end of the `differ` holds the hand.
    Differ { edge: Edge },
    /// The line of the `=` has room for one more of the hand.
    PairQuota { edge: Edge },
    /// The cell next to the pair of the `=` holds the hand.
    PairCapped { edge: Edge, cap: Cell },
    /// The link would put `hand` into `via`, which cannot hold it.
    Linked { edge: Edge, via: Cell, hand: Hand },
}

/// Where the placed cells lie around every cell.
struct Around {
    /// For every hand and every side, the cells whose neighbour on that side
    /// holds the hand.
    next: [[Cells; 4]; 3],
    /// The same for the cell behind that neighbour.
    behind: [[Cells; 4]; 3],
}

impl Around {
    fn of(state: &State) -> Around {
        let mut next = [[Cells::EMPTY; 4]; 3];
        for hand in Hand::ALL {
            for side in Side::ALL {
                next[hand.index()][side as usize] = state.held(hand).beside(side);
            }
        }
        let mut behind = next;
        for cells in &mut behind {
            for side in Side::ALL {
                cells[side as usize] = cells[side as usize].beside(side);
            }
        }
        Around { next, behind }
    }
}

/// For every hand, the empty cells in which it is excluded with reach 0.
fn direct(state: &State, around: &Around) -> PerHand {
    let mut found = [Cells::EMPTY; 3];
    for hand in Hand::ALL {
        let [left, right, up, down] = around.next[hand.index()];
        let behind = around.behind[hand.index()];
        let triple = behind[Side::Left as usize] & left
            | left & right
            | right & behind[Side::Right as usize]
            | behind[Side::Up as usize] & up
            | up & down
            | down & behind[Side::Down as usize];
        let differ = state.differ(Side::Left) & left
            | state.differ(Side::Right) & right
            | state.differ(Side::Up) & up
            | state.differ(Side::Down) & down;
        let full = state.full(hand);
        let quota = full.rows() | full.cols();
        found[hand.index()] = (state.marked(hand) | quota | triple | differ) & state.empty();
    }
    found
}

/// For every hand, the cells in which `pair-quota` or `pair-capped` excludes
/// it, whether or not something of reach 0 does as well.
fn pairs(state: &State, around: &Around) -> PerHand {
    // The pair is the cell and its empty neighbour on the side.
    let mut pairs = [Cells::EMPTY; 4];
    for side in Side::ALL {
        pairs[side as usize] = state.links(side, 0) & state.empty().beside(side);
    }
    let mut excluded = [Cells::EMPTY; 3];
    for hand in Hand::ALL {
        let lacking = state.lacking(hand);
        let (rows, cols) = (lacking.rows(), lacking.cols());
        let (next, behind) = (&around.next[hand.index()], &around.behind[hand.index()]);
        let mut found = Cells::EMPTY;
        for side in Side::ALL {
            // The cells next to the two are the one across the cell and the
            // one two steps away on the side.
            let lacking = if side.is_in_row() { rows } else { cols };
            let capped = next[side.opposite() as usize] | behind[side as usize];
            found |= pairs[side as usize] & (lacking | capped);
        }
        excluded[hand.index()] = found;
    }
    excluded
}

/// For every hand, the cells in which a link excludes it because the hand
/// that it forces in the neighbour is in `round`, which holds excluded hands
/// of empty cells.
fn linked(state: &State, round: &PerHand) -> PerHand {
    let mut found = [Cells::EMPTY; 3];
    for side in Side::ALL {
        let mut excluded = *round;
        for cells in &mut excluded {
            *cells = cells.beside(side);
        }
        for steps in 0..3 {
            let links = state.links(side, steps);
            for (hand, found) in found.iter_mut().enumerate() {
                *found |= links & excluded[(hand + steps) % 3];
            }
        }
    }
    found
}

/// The first derivation of reach 0 for `hand` in the empty cell `cell`.
fn direct_derivation(state: &State, cell: Cell, hand: Hand) -> Option<Derivation> {
    if state.marked(hand).contains(cell) {
        return Some(Derivation::Noted);
    }
    let holds = |cell: Cell| state.held(hand).contains(cell);
    let lines = cell.lines();
    let full = state.full(hand);
    if let Some(line) = lines.into_iter().find(|&line| full.contains(line)) {
        return Some(Derivation::Quota { line });
    }
    for line in lines {
        let pos = line.position(cell).expect("the line of the cell");
        for (before, behind) in [(2, 0), (1, 1), (0, 2)] {
            // The window of three that has as many cells before the cell.
            if pos < before || pos + behind >= state.size() {
                continue;
            }
            let window = [0, 1, 2].map(|step| line.cell(pos - before + step));
            let others = match before {
                0 => [window[1], window[2]],
                1 => [window[0], window[2]],
                _ => [window[0], window[1]],
            };
            if others.into_iter().all(holds) {
                return Some(Derivation::Triple { cells: others });
            }
        }
    }
    cell.edges(state.size())
        .find(|&edge| state.sign(edge) == Some(Sign::Differ) && holds(across(edge, cell)))
        .map(|edge| Derivation::Differ { edge })
}

/// The first derivation for `hand` in the empty cell `cell` that takes the
/// cell and an empty neighbour behind an `=` as a pair.
fn pair_derivation(state: &State, cell: Cell, hand: Hand) -> Option<Derivation> {
    let pairs = cell.edges(state.size()).filter(|&edge| {
        state.sign(edge) == Some(Sign::Same) && state.empty().contains(across(edge, cell))
    });
    let lacking = state.lacking(hand);
    let has_room_for_one = |edge: &Edge| lacking.contains(edge.line());
    if let Some(edge) = pairs.clone().find(has_room_for_one) {
        return Some(Derivation::PairQuota { edge });
    }
    pairs.into_iter().find_map(|edge| {
        let (line, pos) = (edge.line(), edge.position());
        let before = pos.checked_sub(1);
        let behind = Some(pos + 2).filter(|&pos| pos < state.size());
        let caps = [before, behind].into_iter().flatten();
        let cap = caps
            .map(|pos| line.cell(pos))
            .find(|&cap| state.held(hand).contains(cap))?;
        Some(Derivation::PairCapped { edge, cap })
    })
}

/// The first link of the empty cell `cell` that forces, with `hand` in the
/// cell, a hand in the neighbour that is in `round`.
fn linked_derivation(state: &State, cell: Cell, hand: Hand, round: &PerHand) -> Option<Derivation> {
    cell.edges(state.size()).find_map(|edge| {
        let via = across(edge, cell);
        let hand = state.forced(edge, cell, hand)?;
        round[hand.index()]
            .contains(via)
            .then_some(Derivation::Linked { edge, via, hand })
    })
}

#[cfg(test)]
mod tests;
