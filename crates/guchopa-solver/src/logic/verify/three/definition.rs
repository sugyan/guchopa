//! The definition of the solver of the three-hand game, followed to the
//! letter: the exclusion table round by round, cell by cell and hand by
//! hand, and every instance of every technique read off it.
//!
//! Like the definition of the two-hand game this is slow, shares nothing
//! with the solver and exists to be compared with. What an instance
//! concludes is what the reader of the certificates says that follows from
//! its reason, and every reason that is written down here has to pass that
//! reader. The what-ifs are in a module of their own, [`what_if`].

use std::collections::BTreeMap;

use guchopa_core::{Cell, Dir, Edge, Hand, Line, Sign};

use super::units::{self, PerState, Run};
use super::{Known, View};
use crate::logic::LogicConfig;
use crate::logic::step::{Action, Excluded, Exclusion, Reason, Step, Technique, Unit, UnitStatus};

pub(in crate::logic) mod what_if;

/// The techniques that conclude from the board as it is, in the order of
/// the ladder. The two families of three are told apart by the largest
/// reach that each of them looks at.
const ON_BOARD: [(Technique, Scan); 11] = [
    (Technique::Sign, Scan::Sign),
    (Technique::LastHand, Scan::LastHand(DIRECT)),
    (Technique::LastPlace, Scan::LastPlace(DIRECT)),
    (Technique::LinkedLastHand, Scan::LastHand(NEAR)),
    (Technique::LinkedLastPlace, Scan::LastPlace(NEAR)),
    (Technique::ChainedLastHand, Scan::LastHand(FULL)),
    (Technique::ChainedLastPlace, Scan::LastPlace(FULL)),
    (Technique::LineCount, Scan::LineCount),
    (Technique::HandFit, Scan::HandFit),
    (Technique::LineFit, Scan::LineFit),
    (Technique::LongLineFit, Scan::LongLineFit),
];

/// How a technique goes through the board.
#[derive(Debug, Clone, Copy)]
enum Scan {
    Sign,
    LastHand(Level),
    LastPlace(Level),
    LineCount,
    HandFit,
    LineFit,
    LongLineFit,
}

/// A level of the table: the largest reach that counts, and the largest one
/// that counts at the level below.
#[derive(Debug, Clone, Copy)]
struct Level {
    reach: usize,
    below: Option<usize>,
}

const DIRECT: Level = Level {
    reach: 0,
    below: None,
};
const NEAR: Level = Level {
    reach: 1,
    below: Some(0),
};
const FULL: Level = Level {
    reach: usize::MAX,
    below: Some(1),
};

/// The exclusion table of a board: every excluded hand of every empty cell
/// with its reach and the certificate that is kept for it.
struct Table(BTreeMap<(Cell, usize), (usize, Exclusion)>);

impl Table {
    /// The reach and the certificate of the exclusion of `hand` in `cell`.
    fn get(&self, cell: Cell, hand: Hand) -> Option<&(usize, Exclusion)> {
        self.0.get(&(cell, hand.index()))
    }

    /// Whether `hand` is excluded in `cell` with a reach of `most` at most.
    fn excludes(&self, cell: Cell, hand: Hand, most: usize) -> bool {
        self.get(cell, hand)
            .is_some_and(|&(reach, _)| reach <= most)
    }

    /// The hand of the cell with its certificate, as a reason lists it.
    fn entry(&self, cell: Cell, hand: Hand) -> Excluded {
        let (_, why) = self.get(cell, hand).expect("the hand is excluded");
        Excluded {
            cell,
            hand,
            why: why.clone(),
        }
    }
}

/// Every instance of the techniques that `config` allows on the board, in
/// the order of the solver.
pub(in crate::logic::verify) fn instances(known: Known<'_>, config: &LogicConfig) -> Vec<Step> {
    let table = known.table();
    let mut steps = Vec::new();
    for (technique, scan) in ON_BOARD {
        if technique.difficulty() > config.max_tier {
            continue;
        }
        for reason in known.reasons(&table, scan, config) {
            let conclusion = known
                .conclude(&reason)
                .unwrap_or_else(|error| panic!("{reason:?} is no certificate: {error}"));
            steps.push(Step {
                technique,
                actions: conclusion.actions,
                reason,
            });
        }
    }
    steps
}

/// The step that comes first on the board, or `None` when no technique that
/// `config` allows applies: the first instance, or else the shortest
/// what-if, if it is no longer than `config` allows.
pub(in crate::logic::verify) fn first_step(known: Known<'_>, config: &LogicConfig) -> Option<Step> {
    let mut steps = instances(known, config);
    if !steps.is_empty() {
        return Some(steps.swap_remove(0));
    }
    // The two what-if techniques have the same tier.
    if Technique::WhatIfShort.difficulty() > config.max_tier {
        return None;
    }
    // Of several with the same length the first is kept.
    let shortest = known
        .refuted()
        .into_iter()
        .min_by_key(|what_if| what_if.length)?;
    let technique = if shortest.length <= usize::from(config.short_chain) {
        Technique::WhatIfShort
    } else if config
        .long_chain
        .is_none_or(|limit| shortest.length <= usize::from(limit))
    {
        Technique::WhatIfLong
    } else {
        return None;
    };
    Some(Step {
        technique,
        actions: vec![Action::Eliminate {
            cell: shortest.cell,
            hand: shortest.assumed,
        }],
        reason: shortest.reason,
    })
}

impl Known<'_> {
    /// The reason of every instance of the technique `scan`, in the order of
    /// its scan.
    fn reasons(&self, table: &Table, scan: Scan, config: &LogicConfig) -> Vec<Reason> {
        match scan {
            Scan::Sign => self.signs(),
            Scan::LastHand(level) => self.last_hands(table, level),
            Scan::LastPlace(level) => self.last_places(table, level),
            Scan::LineCount => self.line_counts(table),
            Scan::HandFit => self.hand_fits(table, usize::from(config.max_fits)),
            Scan::LineFit => self.line_fits(table, 1, config.max_completions),
            Scan::LongLineFit => {
                let least = usize::from(config.max_completions) + 1;
                self.line_fits(table, least, config.max_long_completions)
            }
        }
    }

    /// The table, made in rounds. What a round finds is added at its end,
    /// and the first round that finds nothing is the last.
    fn table(&self) -> Table {
        let mut table = Table(BTreeMap::new());
        for reach in 0.. {
            let mut found = Vec::new();
            for cell in Cell::all(self.puzzle.size()) {
                if self.placed.get(cell).is_some() {
                    continue;
                }
                for hand in Hand::ALL {
                    if table.get(cell, hand).is_some() {
                        continue;
                    }
                    let why = match reach {
                        0 => self.direct(cell, hand),
                        1 => self
                            .pair_quota(cell, hand)
                            .or_else(|| self.pair_capped(cell, hand))
                            .or_else(|| self.linked(cell, hand, &table, 0)),
                        _ => self.linked(cell, hand, &table, reach - 1),
                    };
                    found.extend(why.map(|why| ((cell, hand.index()), (reach, why))));
                }
            }
            // The pair kinds need no exclusion before them, so an empty
            // round 0 does not end the table.
            if found.is_empty() && reach > 0 {
                break;
            }
            table.0.extend(found);
        }
        table
    }

    /// The neighbours of `cell` with the edges to them: left, right, up,
    /// down, as far as they are on the board.
    fn neighbours(&self, cell: Cell) -> Vec<(Edge, Cell)> {
        let Cell { row, col } = cell;
        let last = self.puzzle.size() - 1;
        let mut found = Vec::new();
        if col > 0 {
            let left = Cell::new(row, col - 1);
            found.push((Edge::new(left, Dir::Right), left));
        }
        if col < last {
            found.push((Edge::new(cell, Dir::Right), Cell::new(row, col + 1)));
        }
        if row > 0 {
            let up = Cell::new(row - 1, col);
            found.push((Edge::new(up, Dir::Down), up));
        }
        if row < last {
            found.push((Edge::new(cell, Dir::Down), Cell::new(row + 1, col)));
        }
        found
    }

    /// The placed cells of `line` that hold `hand`.
    fn holders(&self, line: Line, hand: Hand) -> Vec<Cell> {
        line.cells(self.puzzle.size())
            .filter(|&cell| self.placed.get(cell) == Some(hand))
            .collect()
    }

    /// How often a full line holds each hand.
    fn quota(&self) -> usize {
        usize::from(self.puzzle.rules().quota(self.puzzle.size()))
    }

    /// `noted`, `quota`, `triple` and `differ`, in this order.
    fn direct(&self, cell: Cell, hand: Hand) -> Option<Exclusion> {
        if self.marks.contains(cell, hand) {
            return Some(Exclusion::Noted);
        }
        for line in [Line::Row(cell.row), Line::Col(cell.col)] {
            let cells = self.holders(line, hand);
            if cells.len() >= self.quota() {
                return Some(Exclusion::Quota { line, cells });
            }
        }
        for line in [Line::Row(cell.row), Line::Col(cell.col)] {
            let pos = i32::from(line.position(cell).expect("the line of the cell"));
            for pair in [(pos - 2, pos - 1), (pos - 1, pos + 1), (pos + 1, pos + 2)] {
                let cells = [pair.0, pair.1].map(|pos| {
                    let pos = u8::try_from(pos).ok()?;
                    (pos < self.puzzle.size()).then(|| line.cell(pos))
                });
                if let [Some(a), Some(b)] = cells {
                    if [a, b].map(|cell| self.placed.get(cell)) == [Some(hand); 2] {
                        return Some(Exclusion::Triple { cells: [a, b] });
                    }
                }
            }
        }
        self.neighbours(cell)
            .into_iter()
            .find(|&(edge, neighbour)| {
                self.puzzle.signs().get(edge) == Some(Sign::Differ)
                    && self.placed.get(neighbour) == Some(hand)
            })
            .map(|(edge, _)| Exclusion::Differ { edge })
    }

    /// The edges with an `=` from `cell` to an empty neighbour.
    fn open_pairs(&self, cell: Cell) -> Vec<Edge> {
        let mut pairs = self.neighbours(cell);
        pairs.retain(|&(edge, neighbour)| {
            self.puzzle.signs().get(edge) == Some(Sign::Same)
                && self.placed.get(neighbour).is_none()
        });
        pairs.into_iter().map(|(edge, _)| edge).collect()
    }

    fn pair_quota(&self, cell: Cell, hand: Hand) -> Option<Exclusion> {
        self.open_pairs(cell).into_iter().find_map(|edge| {
            let line = edge.line();
            let cells = self.holders(line, hand);
            (cells.len() + 1 == self.quota()).then_some(Exclusion::PairQuota { edge, line, cells })
        })
    }

    fn pair_capped(&self, cell: Cell, hand: Hand) -> Option<Exclusion> {
        self.open_pairs(cell).into_iter().find_map(|edge| {
            let first = i32::from(edge.position());
            [first - 1, first + 2].into_iter().find_map(|pos| {
                let pos = u8::try_from(pos).ok()?;
                let cap = (pos < self.puzzle.size()).then(|| edge.line().cell(pos))?;
                (self.placed.get(cap) == Some(hand)).then_some(Exclusion::PairCapped { edge, cap })
            })
        })
    }

    /// `linked` on an exclusion of the neighbour whose reach is `reach`
    /// exactly.
    fn linked(&self, cell: Cell, hand: Hand, table: &Table, reach: usize) -> Option<Exclusion> {
        self.neighbours(cell).into_iter().find_map(|(edge, via)| {
            // Only a sign that fixes the other hand is a link.
            let forced = self.forced(edge, cell, hand).ok()?;
            match table.get(via, forced) {
                Some((there, why)) if *there == reach => Some(Exclusion::Linked {
                    edge,
                    via,
                    hand: forced,
                    why: Box::new(why.clone()),
                }),
                _ => None,
            }
        })
    }

    /// `sign`: the lines in order, and in each line the slots with a link
    /// and exactly one placed end.
    fn signs(&self) -> Vec<Reason> {
        let mut found = Vec::new();
        for line in Line::all(self.puzzle.size()) {
            for edge in line.edges(self.puzzle.size()) {
                let Some(sign) = self.puzzle.signs().get(edge) else {
                    continue;
                };
                if sign == Sign::Differ {
                    continue;
                }
                let ends = [edge.first(), edge.second()];
                let (from, hand) = match ends.map(|end| self.placed.get(end)) {
                    [Some(hand), None] => (ends[0], hand),
                    [None, Some(hand)] => (ends[1], hand),
                    _ => continue,
                };
                found.push(Reason::Sign {
                    edge,
                    sign,
                    from,
                    hand,
                });
            }
        }
        found
    }

    /// The `last-hand` family: the empty cells in row-major order with one
    /// candidate at the level and two or more at the one below.
    fn last_hands(&self, table: &Table, level: Level) -> Vec<Reason> {
        let mut found = Vec::new();
        for cell in Cell::all(self.puzzle.size()) {
            if self.placed.get(cell).is_some() {
                continue;
            }
            let candidates = |most: usize| -> Vec<Hand> {
                let free = |hand: &Hand| !table.excludes(cell, *hand, most);
                Hand::ALL.into_iter().filter(free).collect()
            };
            let [hand] = candidates(level.reach)[..] else {
                continue;
            };
            if level.below.is_some_and(|most| candidates(most).len() < 2) {
                continue;
            }
            let mut others = Hand::ALL.into_iter().filter(|&other| other != hand);
            let excluded = [others.next(), others.next()]
                .map(|other| table.entry(cell, other.expect("a cell has two other hands")));
            found.push(Reason::LastHand {
                cell,
                hand,
                excluded,
            });
        }
        found
    }

    /// The `last-place` family: the lines in order, and in each line the
    /// hands that it needs as often as it has free cells at the level, but
    /// not at the one below.
    fn last_places(&self, table: &Table, level: Level) -> Vec<Reason> {
        let mut found = Vec::new();
        for line in Line::all(self.puzzle.size()) {
            for hand in Hand::ALL {
                let cells = self.holders(line, hand);
                if cells.len() >= self.quota() {
                    continue;
                }
                let need = self.quota() - cells.len();
                let empty: Vec<Cell> = line
                    .cells(self.puzzle.size())
                    .filter(|&cell| self.placed.get(cell).is_none())
                    .collect();
                let free = |most: usize| {
                    let open = empty.iter().filter(|&&x| !table.excludes(x, hand, most));
                    open.count()
                };
                if free(level.reach) != need || level.below.is_some_and(|most| free(most) <= need) {
                    continue;
                }
                let blocked = empty
                    .iter()
                    .filter(|&&cell| table.excludes(cell, hand, level.reach))
                    .map(|&cell| table.entry(cell, hand))
                    .collect();
                found.push(Reason::LastPlace {
                    line,
                    hand,
                    cells,
                    blocked,
                });
            }
        }
        found
    }

    /// What `line-count` and `hand-fit` start from: the lines in order, and
    /// in each line the hands that it still needs. A line without an empty
    /// cell is left out, and so is one with a unit that has no live state.
    fn drafts(&self, table: &Table) -> Vec<Draft> {
        let mut found = Vec::new();
        for line in Line::all(self.puzzle.size()) {
            for hand in Hand::ALL {
                let cells = self.holders(line, hand);
                let view = View::read(self.puzzle, self.placed, line).expect("a line of the board");
                let runs = self.runs(&view);
                if cells.len() >= self.quota() || runs.is_empty() {
                    continue;
                }
                // The first cell of the unit that cannot hold its hand.
                let dead_at = |run: &Run, state: usize| {
                    let mut hands = run.positions.iter().zip(&run.states[state]);
                    hands
                        .find(|&(&pos, &hand)| table.excludes(view.cell(pos), hand, FULL.reach))
                        .map(|(&pos, &hand)| table.entry(view.cell(pos), hand))
                };
                let dead: Vec<[Option<Excluded>; 3]> = runs
                    .iter()
                    .map(|run| [0, 1, 2].map(|state| dead_at(run, state)))
                    .collect();
                let alive = |dead: &[Option<Excluded>; 3]| {
                    [0, 1, 2].map(|state: usize| dead[state].is_none())
                };
                let live: PerState = dead.iter().map(alive).collect();
                if live.contains(&[false; 3]) {
                    continue;
                }
                found.push(Draft {
                    line,
                    hand,
                    need: self.quota() - cells.len(),
                    cells,
                    view,
                    runs,
                    dead,
                    live,
                });
            }
        }
        found
    }

    /// `line-count`: every line and hand whose count refutes a state.
    fn line_counts(&self, table: &Table) -> Vec<Reason> {
        let reason = |draft: Draft| {
            let refuted = units::refuted_by_count(&draft.runs, &draft.live, draft.hand, draft.need);
            let units = draft.written(&refuted)?;
            Some(Reason::LineCount {
                line: draft.line,
                hand: draft.hand,
                need: u8::try_from(draft.need).expect("a line is short"),
                cells: draft.cells,
                units,
            })
        };
        self.drafts(table).into_iter().filter_map(reason).collect()
    }

    /// `hand-fit`: every line and hand with at least one fit and at most
    /// `most` that agree with no fit in a state.
    fn hand_fits(&self, table: &Table, most: usize) -> Vec<Reason> {
        let reason = |draft: Draft| {
            let Draft {
                view,
                runs,
                live,
                hand,
                need,
                ..
            } = &draft;
            let fits = units::fits(view, runs, live, *hand, *need);
            if fits.is_empty() || fits.len() > most {
                return None;
            }
            let refuted = units::refuted_by_fits(runs, live, *hand, &fits);
            let units = draft.written(&refuted)?;
            let cells = |fit: &Vec<usize>| fit.iter().map(|&pos| view.cell(pos)).collect();
            Some(Reason::HandFit {
                line: draft.line,
                hand: *hand,
                need: u8::try_from(*need).expect("a line is short"),
                fits: fits.iter().map(cells).collect(),
                cells: draft.cells,
                units,
            })
        };
        self.drafts(table).into_iter().filter_map(reason).collect()
    }

    /// `line-fit` and `long-line-fit`: every line with an empty cell, at
    /// least `least` completions and at most `most`, and something that
    /// follows from them.
    fn line_fits(&self, table: &Table, least: usize, most: u8) -> Vec<Reason> {
        let most = usize::from(most);
        let mut found = Vec::new();
        for line in Line::all(self.puzzle.size()) {
            let view = View::read(self.puzzle, self.placed, line).expect("a line of the board");
            let of_cell = |pos: usize| -> Vec<Hand> {
                let excluded = |hand: &Hand| table.excludes(view.cell(pos), *hand, FULL.reach);
                Hand::ALL.into_iter().filter(excluded).collect()
            };
            let excluded: Vec<Vec<Hand>> = (0..view.len()).map(of_cell).collect();
            let completions = units::completions(&view, &excluded, most + 1);
            let few = (least..=most).contains(&completions.len());
            if view.open().is_empty() || !few {
                continue;
            }
            if units::fit_actions(&view, &excluded, &completions).is_empty() {
                continue;
            }
            let entries = (0..view.len()).flat_map(|pos| {
                let hands = excluded[pos].iter();
                hands.map(move |&hand| (pos, hand))
            });
            found.push(Reason::LineFit {
                line,
                total: u16::try_from(completions.len()).expect("a line has few patterns"),
                completions,
                excluded: entries
                    .map(|(pos, hand)| table.entry(view.cell(pos), hand))
                    .collect(),
            });
        }
        found
    }
}

/// A line and a hand that it still needs, with the units of the line.
struct Draft {
    line: Line,
    hand: Hand,
    need: usize,
    /// The placed cells of the line with the hand.
    cells: Vec<Cell>,
    view: View,
    runs: Vec<Run>,
    /// For every unit and every state the first of its hands that the table
    /// excludes in its cell.
    dead: Vec<[Option<Excluded>; 3]>,
    /// The states without such a hand.
    live: PerState,
}

impl Draft {
    /// The units with the states `refuted`, or `None` when nothing follows
    /// from that or when a unit would lose every state.
    fn written(&self, refuted: &PerState) -> Option<Vec<Unit>> {
        let Draft {
            view, runs, live, ..
        } = self;
        let actions = units::unit_actions(view, runs, live, refuted).ok()?;
        if actions.is_empty() {
            return None;
        }
        let unit = |(index, run): (usize, &Run)| {
            let status = [0, 1, 2].map(|state: usize| match &self.dead[index][state] {
                Some(entry) => UnitStatus::Dead(entry.clone()),
                None if refuted[index][state] => UnitStatus::Refuted,
                None => UnitStatus::Kept,
            });
            units::written(view, run, self.hand, status)
        };
        Some(runs.iter().enumerate().map(unit).collect())
    }
}

#[cfg(test)]
mod lists;
#[cfg(test)]
mod tests;
