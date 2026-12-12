//! The definition of the solver, followed to the letter.
//!
//! [`first_step`] finds the step that a solver has to take first on a
//! board, in the plainest way: for every technique in the order of the
//! ladder and for every line, the rows before the columns, it writes down
//! the reason of every instance in the order in which the technique scans
//! the line, and it takes the first one that fills a cell. Where no
//! technique of a single line has anything to say, it follows every
//! assumption round by round, on a board that is read anew for every
//! round, down to the round that ends in a contradiction or brings nothing
//! new, and it takes the assumption with the shortest chain.
//!
//! Nothing here is clever, and nothing is shared with the solver. What an
//! instance concludes is what the reader of the certificates says that
//! follows from its reason, and a reason that this module writes down has
//! to pass that reader.

use guchopa_core::{Cell, Grid, Hand, Hands, Line, Puzzle, Sign, Violation, violations};

use super::{Groups, Reading, View, conclusions, relied_on};
use crate::logic::LogicConfig;
use crate::logic::step::{
    Action, Blocked, CappedPair, Contradiction, Implication, Reason, Step, Technique,
};

/// The techniques that look at a single line, in the order of the ladder.
const IN_LINE: [Technique; 12] = [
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

/// How many techniques of [`IN_LINE`] a what-if follows: those up to
/// `last-one`.
const IN_CHAIN: usize = 8;

/// The two hands, each with the other one, in the order in which a
/// technique tries them.
const HANDS: [(Hand, Hand); 2] = [(Hand::Rock, Hand::Paper), (Hand::Paper, Hand::Rock)];

/// The step that the definition of the solver puts first on the board of
/// `puzzle` when the cells of `placed` are known, for a solver with the
/// configuration `config`, or `None` when no technique that the
/// configuration allows applies.
///
/// The tests compare the steps of the solver with this one. It is slow: a
/// what-if follows every assumption on the board to its end.
///
/// # Panics
///
/// Panics if the puzzle is one of the three-hand game or if `placed` and
/// the puzzle differ in size.
pub fn first_step(puzzle: &Puzzle, placed: &Grid, config: &LogicConfig) -> Option<Step> {
    assert_eq!(
        puzzle.rules().hands,
        Hands::Two,
        "the definition is the one of the two-hand game"
    );
    assert_eq!(
        placed.size(),
        puzzle.size(),
        "the board and the puzzle differ in size"
    );
    let allowed = |technique: Technique| technique.difficulty() <= config.max_tier;
    for technique in IN_LINE {
        if !allowed(technique) {
            continue;
        }
        let first = Line::all(puzzle.size()).find_map(|line| {
            let found = instances(puzzle, placed, line, technique, config.max_completions);
            found.into_iter().next()
        });
        if let Some((reason, actions)) = first {
            return Some(Step {
                technique,
                actions,
                reason,
            });
        }
    }

    let (length, actions, reason) = shortest(puzzle, placed)?;
    let technique = if length <= usize::from(config.short_chain) {
        Technique::WhatIfShort
    } else if length <= usize::from(config.long_chain) {
        Technique::WhatIfLong
    } else {
        return None;
    };
    allowed(technique).then_some(Step {
        technique,
        actions,
        reason,
    })
}

/// The what-if of the board, however long its chain: of the assumptions
/// that end in a contradiction the one with the shortest chain, and of
/// several the first one, the cells in the order of the rows and rock
/// before paper. Returns the length of the chain, the action that puts
/// the other hand into the cell, and the reason.
fn shortest(puzzle: &Puzzle, placed: &Grid) -> Option<(usize, Vec<Action>, Reason)> {
    let mut best: Option<(usize, Vec<Action>, Reason)> = None;
    for cell in Cell::all(puzzle.size()) {
        if placed.get(cell).is_some() {
            continue;
        }
        for (assumed, rest) in HANDS {
            if let Some((length, reason)) = refute(puzzle, placed, cell, assumed) {
                if best.as_ref().is_none_or(|(least, _, _)| length < *least) {
                    let actions = vec![Action::Place { cell, hand: rest }];
                    best = Some((length, actions, reason));
                }
            }
        }
    }
    best
}

/// The instances of `technique` in `line` that fill a cell, in the order in
/// which the technique scans the line: the reason of each and the actions
/// that follow from it.
fn instances(
    puzzle: &Puzzle,
    placed: &Grid,
    line: Line,
    technique: Technique,
    max_completions: u8,
) -> Vec<(Reason, Vec<Action>)> {
    let view = View::read(puzzle, placed, line).expect("a line of the board");
    let mut found = Vec::new();
    for reason in reasons(&view, technique, max_completions) {
        let actions = conclusions(puzzle, placed, &reason, Reading::Step)
            .unwrap_or_else(|error| panic!("{reason:?} is no certificate: {error}"));
        if !actions.is_empty() {
            found.push((reason, actions));
        }
    }
    found
}

/// The reason of every instance of `technique` in the line of `view`, in
/// the order in which the technique scans the line. An instance whose
/// actions are all true already is among them.
fn reasons(view: &View, technique: Technique, max_completions: u8) -> Vec<Reason> {
    let line = view.line;
    let (n, quota) = (view.len(), view.quota());
    let held = |hand: Hand| -> Vec<Cell> {
        let positions = (0..n).filter(|&pos| view.cells[pos] == Some(hand));
        positions.map(|pos| view.cell(pos)).collect()
    };
    // Whether the slot carries the sign between two empty cells.
    let is_open = |slot: usize, sign: Sign| {
        view.signs[slot] == Some(sign)
            && view.cells[slot].is_none()
            && view.cells[slot + 1].is_none()
    };
    let edges = |slots: &[usize]| slots.iter().map(|&slot| view.edge(slot)).collect();

    let mut found = Vec::new();
    match technique {
        Technique::Pair => {
            for pos in 0..n - 1 {
                if let Some(hand) = view.cells[pos] {
                    if view.cells[pos + 1] == Some(hand) {
                        let cells = [view.cell(pos), view.cell(pos + 1)];
                        found.push(Reason::Pair { line, cells, hand });
                    }
                }
            }
        }
        Technique::Sandwich => {
            for pos in 0..n - 2 {
                if let Some(hand) = view.cells[pos] {
                    if view.cells[pos + 1].is_none() && view.cells[pos + 2] == Some(hand) {
                        let cells = [view.cell(pos), view.cell(pos + 2)];
                        found.push(Reason::Sandwich { line, cells, hand });
                    }
                }
            }
        }
        Technique::Sign => {
            for slot in 0..n - 1 {
                let Some(sign) = view.signs[slot] else {
                    continue;
                };
                let (from, hand) = match (view.cells[slot], view.cells[slot + 1]) {
                    (Some(hand), None) => (slot, hand),
                    (None, Some(hand)) => (slot + 1, hand),
                    _ => continue,
                };
                found.push(Reason::Sign {
                    edge: view.edge(slot),
                    sign,
                    from: view.cell(from),
                    hand,
                });
            }
        }
        Technique::QuotaFull => {
            for (hand, _) in HANDS {
                let cells = held(hand);
                if cells.len() == quota {
                    found.push(Reason::QuotaFull { line, hand, cells });
                }
            }
        }
        Technique::EqualPairCapped => {
            for slot in 0..n - 1 {
                if !is_open(slot, Sign::Same) {
                    continue;
                }
                let before = if slot > 0 { view.cells[slot - 1] } else { None };
                let behind = view.cells.get(slot + 2).copied().flatten();
                let edge = view.edge(slot);
                if let Some(hand) = before {
                    let cap = view.cell(slot - 1);
                    found.push(Reason::EqualPairCapped {
                        line,
                        edge,
                        cap,
                        hand,
                    });
                }
                // The cell behind the pair is the cap when the cell before
                // it does not hold the same hand.
                if let Some(hand) = behind {
                    if before != Some(hand) {
                        let cap = view.cell(slot + 2);
                        found.push(Reason::EqualPairCapped {
                            line,
                            edge,
                            cap,
                            hand,
                        });
                    }
                }
            }
        }
        Technique::EqualPairQuota => {
            for (hand, _) in HANDS {
                let cells = held(hand);
                if cells.len() + 1 != quota {
                    continue;
                }
                for slot in 0..n - 1 {
                    if is_open(slot, Sign::Same) {
                        found.push(Reason::EqualPairQuota {
                            line,
                            edge: view.edge(slot),
                            hand,
                            cells: cells.clone(),
                        });
                    }
                }
            }
        }
        Technique::CrossPairCount => {
            let matching = Groups::walk(view, false);
            for (hand, _) in HANDS {
                let cells = held(hand);
                if !matching.pairs.is_empty() && cells.len() + matching.pairs.len() == quota {
                    found.push(Reason::CrossPairCount {
                        line,
                        pairs: edges(&matching.pairs),
                        hand,
                        cells,
                    });
                }
            }
        }
        Technique::LastOne => {
            let open = view.open();
            for (hand, rest) in HANDS {
                let cells = held(hand);
                if cells.len() + 1 != quota || open.len() < 2 {
                    continue;
                }
                let (mut blocked, mut free) = (Vec::new(), Vec::new());
                for &pos in &open {
                    let cell = view.cell(pos);
                    let flaws = view.flaws(&view.with_one(pos, hand, rest));
                    match flaws.first() {
                        Some(&witness) => blocked.push(Blocked { cell, witness }),
                        None => free.push(cell),
                    }
                }
                found.push(Reason::LastOne {
                    line,
                    hand,
                    cells,
                    blocked,
                    free,
                });
            }
        }
        Technique::LastPair => {
            for (hand, rest) in HANDS {
                let cells = held(hand);
                if cells.len() + 2 != quota {
                    continue;
                }
                for slot in 0..n - 1 {
                    if !is_open(slot, Sign::Same) {
                        continue;
                    }
                    let flaws = view.flaws(&view.with_pair(slot, hand, rest));
                    if let Some(&witness) = flaws.first() {
                        found.push(Reason::LastPair {
                            line,
                            edge: view.edge(slot),
                            hand,
                            cells: cells.clone(),
                            witness,
                        });
                    }
                }
            }
        }
        Technique::GroupCount => {
            for (hand, rest) in HANDS {
                let is_empty = |pos: usize| pos < n && view.cells[pos].is_none();
                let holds_rest = |pos: usize| pos < n && view.cells[pos] == Some(rest);

                // The first walk takes the pairs: two empty neighbours that
                // `x` joins, or else that have a cell with the other hand
                // before them, or else behind them.
                let (mut pairs, mut capped) = (Vec::new(), Vec::new());
                let mut paired = vec![false; n];
                let mut pos = 0;
                while pos < n {
                    let open = is_empty(pos) && is_empty(pos + 1);
                    let cap = if pos > 0 && holds_rest(pos - 1) {
                        Some(pos - 1)
                    } else if holds_rest(pos + 2) {
                        Some(pos + 2)
                    } else {
                        None
                    };
                    if open && view.signs[pos] == Some(Sign::Differ) {
                        pairs.push(view.edge(pos));
                    } else if let (true, Some(cap)) = (open, cap) {
                        capped.push(CappedPair {
                            cells: [view.cell(pos), view.cell(pos + 1)],
                            cap: view.cell(cap),
                        });
                    } else {
                        pos += 1;
                        continue;
                    }
                    paired[pos] = true;
                    paired[pos + 1] = true;
                    pos += 2;
                }

                // The second walk takes the triples from the empty cells
                // that are in no pair.
                let mut triples = Vec::new();
                let mut pos = 0;
                while pos < n {
                    if (pos..pos + 3).all(|at| is_empty(at) && !paired[at]) {
                        triples.push([view.cell(pos), view.cell(pos + 1), view.cell(pos + 2)]);
                        pos += 3;
                    } else {
                        pos += 1;
                    }
                }

                let cells = held(hand);
                let groups = pairs.len() + capped.len() + triples.len();
                if cells.len() + groups == quota && capped.len() + triples.len() > 0 {
                    found.push(Reason::GroupCount {
                        line,
                        hand,
                        cells,
                        pairs,
                        capped,
                        triples,
                    });
                }
            }
        }
        Technique::BalancedBlock => {
            let matching = Groups::walk(view, true);
            let covered = 2 * matching.blocks.len() + matching.pairs.len();
            for (hand, _) in HANDS {
                let cells = held(hand);
                if !matching.blocks.is_empty() && cells.len() + covered == quota {
                    found.push(Reason::BalancedBlock {
                        line,
                        blocks: edges(&matching.blocks),
                        pairs: edges(&matching.pairs),
                        hand,
                        cells,
                    });
                }
            }
        }
        Technique::LineEnumeration => {
            let completions = view.completions();
            let total = completions.len();
            if (1..=usize::from(max_completions)).contains(&total) {
                found.push(Reason::LineEnumeration {
                    line,
                    total: u16::try_from(total).expect("a number of completions below 256"),
                    completions,
                });
            }
        }
        Technique::WhatIfShort | Technique::WhatIfLong => {}
    }
    found
}

/// One forced move of a what-if, with the placed cells that its reason
/// relies on.
struct Move {
    link: Implication,
    premises: Vec<Cell>,
}

/// Follows the assumption that the empty cell `cell` holds `assumed`. If
/// the forced moves end in a contradiction, the result is the number of
/// moves that the contradiction rests on and the reason that shows them.
fn refute(puzzle: &Puzzle, placed: &Grid, cell: Cell, assumed: Hand) -> Option<(usize, Reason)> {
    let n = puzzle.size();
    let mut state = placed.clone();
    state.set(cell, Some(assumed));
    let mut log: Vec<Move> = Vec::new();
    for round in 1..=2 * u16::from(n) * u16::from(n) {
        // Every move that a technique forces on the board of the round, in
        // the order of the solver. Of several ways to the same move the
        // first one counts.
        let start = log.len();
        for technique in &IN_LINE[..IN_CHAIN] {
            for line in Line::all(n) {
                for (reason, actions) in instances(puzzle, &state, line, *technique, 0) {
                    let premises = relied_on(puzzle, &state, &reason);
                    for action in actions {
                        if log[start..].iter().all(|known| known.link.action != action) {
                            log.push(Move {
                                link: Implication {
                                    round,
                                    action,
                                    reason: reason.clone(),
                                },
                                premises: premises.clone(),
                            });
                        }
                    }
                }
            }
        }

        // All moves of the round are applied together. A cell that two of
        // them fill with different hands stays empty.
        let moves = &log[start..];
        let sides = |cell: Cell| {
            (start..log.len())
                .filter(|&index| log[index].link.action.cell() == cell)
                .collect::<Vec<usize>>()
        };
        let conflicts: Vec<Cell> = Cell::all(n).filter(|&cell| sides(cell).len() > 1).collect();
        for made in moves {
            let action = made.link.action;
            if !conflicts.contains(&action.cell()) {
                state.set(action.cell(), Some(action.hand()));
            }
        }

        // The contradictions of the round, each with the moves that fill
        // the cells that it involves: the conflicts in the order of their
        // cells, then the broken rules in the order of the core.
        let filled_by = |cell: Cell| log.iter().position(|made| made.link.action.cell() == cell);
        let mut dead_ends: Vec<(Contradiction, Vec<usize>)> = Vec::new();
        for &cell in &conflicts {
            dead_ends.push((Contradiction::Conflict { cell }, sides(cell)));
        }
        for violation in violations(puzzle, &state) {
            let involved: Vec<Cell> = match violation {
                Violation::Triple { line, start, .. } => {
                    (start..start + 3).map(|pos| line.cell(pos)).collect()
                }
                Violation::Sign { edge } => vec![edge.first(), edge.second()],
                Violation::Quota { line, hand, .. } => line
                    .cells(n)
                    .filter(|&cell| state.get(cell) == Some(hand))
                    .collect(),
            };
            let seeds = involved.into_iter().filter_map(filled_by).collect();
            dead_ends.push((Contradiction::Rule { violation }, seeds));
        }

        // The chain of a contradiction: its moves and, again and again,
        // the moves that filled their premises. The shortest chain of the
        // round is the one of the assumption, and of several the first.
        let mut best: Option<(Contradiction, Vec<bool>)> = None;
        for (contradiction, mut pending) in dead_ends {
            let mut chain = vec![false; log.len()];
            while let Some(index) = pending.pop() {
                if !chain[index] {
                    chain[index] = true;
                    let premises = &log[index].premises;
                    pending.extend(premises.iter().filter_map(|&premise| filled_by(premise)));
                }
            }
            let length = |chain: &[bool]| chain.iter().filter(|&&part| part).count();
            if best
                .as_ref()
                .is_none_or(|(_, shortest)| length(&chain) < length(shortest))
            {
                best = Some((contradiction, chain));
            }
        }
        if let Some((contradiction, chain)) = best {
            let chain: Vec<Implication> = (0..log.len())
                .filter(|&index| chain[index])
                .map(|index| log[index].link.clone())
                .collect();
            let length = chain.len();
            let reason = Reason::WhatIf {
                cell,
                assumed,
                chain,
                contradiction,
            };
            return Some((length, reason));
        }
        if log.len() == start {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod lists;
#[cfg(test)]
mod tests;
