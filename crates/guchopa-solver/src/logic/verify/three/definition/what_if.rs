//! The what-if of the definition, with nothing left out: every candidate of
//! every empty cell is followed to its end, whether or not it can matter, on
//! boards that are read anew after every round.
//!
//! 1. The assumptions are the candidates of the empty cells, by every
//!    exclusion of the table: the cells in row-major order, and for each cell
//!    rock before paper before scissors.
//! 2. Round 0 is the board with the assumed hand. The marks stay in force in
//!    every round, and the table is made anew for each.
//! 3. A round keeps every instance of the first five techniques of the
//!    ladder on the board that the round before left. Their placements are
//!    made together; a cell that takes two or three different hands stays
//!    empty. A cell and a hand that a round gives are *derived* in it.
//! 4. At the end of every round, round 0 included, the contradictions are
//!    listed: the cells with several hands, the broken rules, the empty
//!    cells without a hand and the lines without enough places for a hand,
//!    the last two by exclusions of reach 1 at most. A round without an
//!    instance ends the search for the assumption.
//! 5. The chain of a contradiction is built from its end. Needed at first is
//!    what the contradiction rests on, as far as it is derived. From the last
//!    round to the first, while something derived in the round is needed, the
//!    instance that gives the most of it is taken, the first of several. Its
//!    needed placements are settled, and its premises are needed in turn:
//!    the placed end of a sign, the placed cells that the certificates of a
//!    `last-hand` name, and for a `last-place` those and every placed cell of
//!    the line.
//! 6. The first round with a contradiction decides. Its shortest chain counts,
//!    and of several the one of the first contradiction.
//! 7. The what-if of the board is the assumption with the shortest one, and
//!    of several the first.

use std::collections::{BTreeMap, BTreeSet};

use guchopa_core::{Cell, Hand, Line, Violation, violations};

use super::{FULL, Known, NEAR, Table};
use crate::logic::LogicConfig;
use crate::logic::step::{Action, Contradiction, Excluded, Exclusion, Implication, Reason};

/// How many techniques of the ladder a round follows.
const FOLLOWED: usize = 5;

/// A hand that a cell cannot hold, because it leads to a contradiction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::logic) struct Refuted {
    pub(in crate::logic) cell: Cell,
    pub(in crate::logic) assumed: Hand,
    /// The length of the what-if.
    pub(in crate::logic) length: usize,
    /// The round whose end shows the contradiction.
    pub(in crate::logic) round: u16,
    /// The [`Reason::WhatIf`].
    pub(in crate::logic) reason: Reason,
}

/// A cell with a hand that a round gives it.
type Pair = (Cell, Hand);

/// A deduction of a chain: the place of its instance in the log, and what
/// the chain takes from it.
type Deduction = (usize, Vec<Pair>);

/// One instance of a round.
struct Instance {
    round: u16,
    reason: Reason,
    actions: Vec<Pair>,
    /// The placed cells that the instance rests on.
    premises: Vec<Cell>,
}

/// The placed cells that the certificate against a hand in `cell` names.
fn named(cell: Cell, why: &Exclusion) -> Vec<Cell> {
    match why {
        Exclusion::Noted => vec![],
        Exclusion::Quota { cells, .. } | Exclusion::PairQuota { cells, .. } => cells.clone(),
        Exclusion::Triple { cells } => cells.to_vec(),
        Exclusion::Differ { edge } => {
            let ends = [edge.first(), edge.second()];
            ends.into_iter().filter(|&end| end != cell).collect()
        }
        Exclusion::PairCapped { cap, .. } => vec![*cap],
        Exclusion::Linked { via, why, .. } => named(*via, why),
    }
}

/// The placed cells that the certificates of `entries` name.
fn named_by(entries: &[Excluded]) -> Vec<Cell> {
    let cells = entries.iter().map(|entry| named(entry.cell, &entry.why));
    cells.flatten().collect()
}

impl Known<'_> {
    /// Every assumption that leads to a contradiction, in the order in which
    /// the assumptions are tried.
    pub(in crate::logic) fn refuted(&self) -> Vec<Refuted> {
        let table = self.table();
        let mut found = Vec::new();
        for cell in self.empty_cells() {
            for hand in Hand::ALL {
                if !table.excludes(cell, hand, FULL.reach) {
                    found.extend(self.refute(cell, hand));
                }
            }
        }
        found
    }

    /// Follows the assumption that the empty cell `cell` holds `assumed`.
    fn refute(&self, cell: Cell, assumed: Hand) -> Option<Refuted> {
        let n = u16::from(self.puzzle.size());
        let mut board = self.placed.clone();
        board.set(cell, Some(assumed));
        let mut log: Vec<Instance> = Vec::new();
        let mut derived: BTreeMap<Pair, u16> = BTreeMap::new();
        // The instances of the coming round, on the board as the last one
        // left it.
        let mut instances: Vec<Instance> = Vec::new();
        for round in 0..=2 * n * n {
            // The hands that the round gives every cell.
            let mut given: BTreeMap<Cell, BTreeSet<Hand>> = BTreeMap::new();
            if round > 0 {
                if instances.is_empty() {
                    return None;
                }
                for &(cell, hand) in instances.iter().flat_map(|instance| &instance.actions) {
                    given.entry(cell).or_default().insert(hand);
                    derived.insert((cell, hand), round);
                }
                log.append(&mut instances);
                for (&cell, hands) in &given {
                    if hands.len() == 1 {
                        board.set(cell, hands.first().copied());
                    }
                }
            }
            given.retain(|_, hands| hands.len() > 1);

            let known = Known {
                placed: &board,
                ..*self
            };
            let table = known.table();
            let mut best: Option<(usize, Vec<Deduction>, Contradiction)> = None;
            for (contradiction, needed) in known.contradictions(&table, &given) {
                let needed = needed.into_iter().filter(|pair| derived.contains_key(pair));
                let chain = chain(&log, &derived, round, needed.collect());
                let last = match contradiction {
                    Contradiction::Conflict { .. } | Contradiction::Rule { .. } => 0,
                    Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => 1,
                };
                let length = chain.len() + last;
                if best.as_ref().is_none_or(|(least, _, _)| length < *least) {
                    best = Some((length, chain, contradiction));
                }
            }
            if let Some((length, chain, contradiction)) = best {
                return Some(Refuted {
                    cell,
                    assumed,
                    length,
                    round,
                    reason: Reason::WhatIf {
                        cell,
                        assumed,
                        chain: written(&log, chain),
                        contradiction,
                    },
                });
            }
            instances = known.followed(&table, round + 1);
        }
        None
    }

    /// Every instance of the followed techniques on the board, as instances
    /// of the round `round`. `table` is the exclusion table of the board.
    fn followed(&self, table: &Table, round: u16) -> Vec<Instance> {
        let mut found = Vec::new();
        for (_, scan) in super::ON_BOARD.into_iter().take(FOLLOWED) {
            // The limits of a configuration are about later techniques.
            for reason in self.reasons(table, scan, &LogicConfig::default()) {
                let conclusion = self
                    .conclude(&reason)
                    .unwrap_or_else(|error| panic!("{reason:?} is no certificate: {error}"));
                let pair = |action: &Action| (action.cell(), action.hand());
                found.push(Instance {
                    round,
                    actions: conclusion.actions.iter().map(pair).collect(),
                    premises: self.premises(&reason),
                    reason,
                });
            }
        }
        found
    }

    /// The placed cells that an instance with this reason rests on.
    fn premises(&self, reason: &Reason) -> Vec<Cell> {
        match reason {
            Reason::Sign { from, .. } => vec![*from],
            Reason::LastHand { excluded, .. } => named_by(excluded),
            Reason::LastPlace { line, blocked, .. } => {
                let mut cells = self.placed_in(*line);
                cells.extend(named_by(blocked));
                cells
            }
            reason => panic!("a what-if does not follow {reason:?}"),
        }
    }

    /// The placed cells of `line`.
    fn placed_in(&self, line: Line) -> Vec<Cell> {
        line.cells(self.puzzle.size())
            .filter(|&cell| self.placed.get(cell).is_some())
            .collect()
    }

    /// The contradictions of the board at the end of a round that gives the
    /// cells of `disputed` more than one hand each. Every one comes with the
    /// cells and the hands that it rests on. `table` is the exclusion table
    /// of the board.
    fn contradictions(
        &self,
        table: &Table,
        disputed: &BTreeMap<Cell, BTreeSet<Hand>>,
    ) -> Vec<(Contradiction, Vec<Pair>)> {
        let n = self.puzzle.size();
        let held = |cells: Vec<Cell>| -> Vec<Pair> {
            let holds = |cell: Cell| Some((cell, self.placed.get(cell)?));
            cells.into_iter().filter_map(holds).collect()
        };
        let mut found = Vec::new();
        for (&cell, hands) in disputed {
            // The two lowest hands show it.
            let needed = hands.iter().take(2).map(|&hand| (cell, hand)).collect();
            found.push((Contradiction::Conflict { cell }, needed));
        }
        for violation in violations(self.puzzle, self.placed) {
            let involved = match violation {
                Violation::Triple { line, start, .. } => {
                    (start..start + 3).map(|pos| line.cell(pos)).collect()
                }
                Violation::Sign { edge } => vec![edge.first(), edge.second()],
                Violation::Quota { line, hand, .. } => self.holders(line, hand),
            };
            found.push((Contradiction::Rule { violation }, held(involved)));
        }
        for cell in self.empty_cells() {
            let excluded = |hand: Hand| table.excludes(cell, hand, NEAR.reach);
            if !disputed.contains_key(&cell) && Hand::ALL.into_iter().all(excluded) {
                let excluded = Hand::ALL.map(|hand| table.entry(cell, hand));
                let needed = held(named_by(&excluded));
                found.push((Contradiction::NoHand { cell, excluded }, needed));
            }
        }
        for line in Line::all(n) {
            for hand in Hand::ALL {
                let cells = self.holders(line, hand);
                let empty = line
                    .cells(n)
                    .filter(|&cell| self.placed.get(cell).is_none());
                let (closed, free): (Vec<Cell>, Vec<Cell>) =
                    empty.partition(|&cell| table.excludes(cell, hand, NEAR.reach));
                if cells.len() >= self.quota() || cells.len() + free.len() >= self.quota() {
                    continue;
                }
                let entry = |cell| table.entry(cell, hand);
                let blocked: Vec<Excluded> = closed.into_iter().map(entry).collect();
                let mut involved = self.placed_in(line);
                involved.extend(named_by(&blocked));
                let contradiction = Contradiction::NoPlace {
                    line,
                    hand,
                    cells,
                    blocked,
                };
                found.push((contradiction, held(involved)));
            }
        }
        found
    }

    /// The empty cells of the board in row-major order.
    fn empty_cells(&self) -> impl Iterator<Item = Cell> {
        Cell::all(self.puzzle.size()).filter(|&cell| self.placed.get(cell).is_none())
    }
}

/// The deductions of a contradiction at the end of the round `last` that
/// rests on the derived pairs `needed`, in the order in which the chain takes
/// them.
fn chain(
    log: &[Instance],
    derived: &BTreeMap<Pair, u16>,
    last: u16,
    mut needed: BTreeSet<Pair>,
) -> Vec<Deduction> {
    let mut taken = Vec::new();
    for round in (1..=last).rev() {
        while needed.iter().any(|pair| derived[pair] == round) {
            let gives = |instance: &Instance| -> Vec<Pair> {
                let wanted = |pair: &&Pair| needed.contains(*pair);
                instance.actions.iter().filter(wanted).copied().collect()
            };
            let mut most: Deduction = (0, Vec::new());
            for (at, instance) in log.iter().enumerate() {
                let given = gives(instance);
                if instance.round == round && given.len() > most.1.len() {
                    most = (at, given);
                }
            }
            let (at, given) = most;
            assert!(!given.is_empty(), "an instance of the round gives it");
            needed.retain(|pair| !given.contains(pair));
            for premise in &log[at].premises {
                let mut before = derived.iter().filter(|((cell, _), _)| cell == premise);
                needed.extend(before.next().map(|(&pair, _)| pair));
            }
            taken.push((at, given));
        }
    }
    assert!(needed.is_empty(), "everything that is needed has a round");
    taken
}

/// The deductions of a chain as a reason lists them: by the rounds and
/// within a round in the order of the solver, which is the order of the log,
/// with one implication for everything that the chain takes.
fn written(log: &[Instance], mut taken: Vec<Deduction>) -> Vec<Implication> {
    taken.sort_by_key(|&(at, _)| at);
    let implications = |(at, given): Deduction| {
        let Instance { round, reason, .. } = &log[at];
        given.into_iter().map(|(cell, hand)| Implication {
            round: *round,
            action: Action::Place { cell, hand },
            reason: reason.clone(),
        })
    };
    taken.into_iter().flat_map(implications).collect()
}

#[cfg(test)]
mod tests;
