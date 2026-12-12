//! The what-if as it is defined, written down with nothing clever, and the
//! comparison of the search with it.
//!
//! The reference builds the board anew for every round, scans every line
//! of it, keeps a round as a plain list of moves and asks the core for the
//! broken rules after every round. The search has to find the same chain
//! for every assumption on every board, also on boards that no solver
//! arrives at: boards where cheaper techniques still apply, and boards
//! with a mistake.

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use guchopa_core::{Cell, Grid, Hand, Puzzle, Violation, violations};

use super::Search;
use crate::logic::state::{State, other};
use crate::logic::step::{Action, Contradiction, Implication, Reason, Step, Technique};
use crate::logic::techniques::{IN_CHAIN, Instance, bits, scan_line};
use crate::logic::{LogicConfig, LogicSolver};
use crate::testing::{Lcg, cut, full_board, minimal_puzzle};

/// One forced move of a propagation.
#[derive(Clone, Copy)]
struct Move {
    round: u16,
    cell: Cell,
    hand: Hand,
    instance: Instance,
}

/// The moves of `log` that the moves at `seeds` rest on, themselves
/// included: a move rests on the moves that filled its premises.
fn slice(log: &[Move], seeds: &[usize]) -> BTreeSet<usize> {
    let mut chain = BTreeSet::new();
    let mut pending = seeds.to_vec();
    while let Some(at) = pending.pop() {
        if chain.insert(at) {
            let instance = log[at].instance;
            for pos in bits(instance.premises()) {
                let premise = instance.line().cell(pos);
                // A premise was placed before the round of the move, so at
                // most one move filled it.
                pending.extend(log.iter().position(|earlier| earlier.cell == premise));
            }
        }
    }
    chain
}

/// Why the empty cell `cell` cannot hold `assumed` on the board of `puzzle`
/// with the cells of `placed`, or `None` when the forced moves lead to no
/// contradiction.
pub(super) fn explain(puzzle: &Puzzle, placed: &Grid, cell: Cell, assumed: Hand) -> Option<Reason> {
    let n = puzzle.size();
    assert_eq!(placed.get(cell), None);
    let mut cells = placed.clone();
    cells.set(cell, Some(assumed));
    let mut log: Vec<Move> = Vec::new();
    for round in 1..=2 * u16::from(n) * u16::from(n) {
        // Every move that a technique forces on the board as it is, in the
        // order of the solver, without the moves that came up before.
        let state = State::new(puzzle, &cells);
        let mut moves: Vec<Move> = Vec::new();
        for &technique in IN_CHAIN {
            for view in state.lines() {
                let flow = scan_line(technique, &view, 0, &mut |instance| {
                    for (cell, hand) in instance.placements() {
                        let known = moves.iter().any(|m| m.cell == cell && m.hand == hand);
                        if !known {
                            moves.push(Move {
                                round,
                                cell,
                                hand,
                                instance: *instance,
                            });
                        }
                    }
                    ControlFlow::Continue(())
                });
                assert_eq!(flow, ControlFlow::Continue(()));
            }
        }
        let conflicts: Vec<Cell> = Cell::all(n)
            .filter(|&cell| moves.iter().filter(|m| m.cell == cell).count() > 1)
            .collect();
        for m in &moves {
            if !conflicts.contains(&m.cell) {
                assert_eq!(cells.get(m.cell), None);
                cells.set(m.cell, Some(m.hand));
            }
        }
        let start = log.len();
        log.extend(moves);

        // The contradictions of the round, each with its chain.
        let filled_by = |cell: Cell| log.iter().position(|m| m.cell == cell);
        let mut dead_ends: Vec<(Contradiction, BTreeSet<usize>)> = Vec::new();
        for &cell in &conflicts {
            let seeds: Vec<usize> = (start..log.len())
                .filter(|&at| log[at].cell == cell)
                .collect();
            assert_eq!(seeds.len(), 2);
            dead_ends.push((Contradiction::Conflict { cell }, slice(&log, &seeds)));
        }
        for violation in violations(puzzle, &cells) {
            let involved: Vec<Cell> = match violation {
                Violation::Triple { line, start, .. } => {
                    (start..start + 3).map(|pos| line.cell(pos)).collect()
                }
                Violation::Quota { line, hand, .. } => line
                    .cells(n)
                    .filter(|&cell| cells.get(cell) == Some(hand))
                    .collect(),
                Violation::Sign { edge } => vec![edge.first(), edge.second()],
            };
            let seeds: Vec<usize> = involved.into_iter().filter_map(filled_by).collect();
            dead_ends.push((Contradiction::Rule { violation }, slice(&log, &seeds)));
        }

        // The shortest chain, and of several the first one.
        let mut best: Option<(Contradiction, BTreeSet<usize>)> = None;
        for dead_end in dead_ends {
            if best
                .as_ref()
                .is_none_or(|best| dead_end.1.len() < best.1.len())
            {
                best = Some(dead_end);
            }
        }
        if let Some((contradiction, chain)) = best {
            let chain = chain
                .into_iter()
                .map(|at| Implication {
                    round: log[at].round,
                    action: Action::Place {
                        cell: log[at].cell,
                        hand: log[at].hand,
                    },
                    reason: log[at].instance.reason(),
                })
                .collect();
            return Some(Reason::WhatIf {
                cell,
                assumed,
                chain,
                contradiction,
            });
        }
        if log.len() == start {
            return None;
        }
    }
    None
}

/// The number of forced moves in the chain of a what-if.
fn length(reason: &Reason) -> usize {
    match reason {
        Reason::WhatIf { chain, .. } => chain.len(),
        other => panic!("not a what-if: {other:?}"),
    }
}

/// The what-if of the board: of the assumptions with a chain of at most
/// `limit` moves the one with the shortest chain, and of several the first
/// in row-major order, rock before paper.
fn shortest(puzzle: &Puzzle, placed: &Grid, limit: usize) -> Option<Reason> {
    let mut best: Option<Reason> = None;
    for cell in Cell::all(puzzle.size()) {
        for assumed in [Hand::Rock, Hand::Paper] {
            if placed.get(cell).is_some() {
                continue;
            }
            if let Some(reason) = explain(puzzle, placed, cell, assumed) {
                let bound = best.as_ref().map_or(limit + 1, length);
                if length(&reason) < bound {
                    best = Some(reason);
                }
            }
        }
    }
    best
}

/// Compares the search with the reference for every assumption on the
/// board, and for the what-if of the board under a few limits. Returns the
/// number of assumptions that end in a contradiction.
fn compare(puzzle: &Puzzle, placed: &Grid) -> usize {
    let state = State::new(puzzle, placed);
    let mut search = Search::new(puzzle);
    let mut refuted = 0;
    for cell in Cell::all(puzzle.size()) {
        for assumed in [Hand::Rock, Hand::Paper] {
            if placed.get(cell).is_some() {
                continue;
            }
            let expected = explain(puzzle, placed, cell, assumed);
            let found = search.explain(&state, cell, assumed);
            assert_eq!(
                found, expected,
                "{cell:?} {assumed:?}\n{puzzle}\n{placed:?}"
            );
            refuted += usize::from(expected.is_some());
        }
    }
    for limit in [0, 2, 4, 12, usize::MAX - 1] {
        let expected = shortest(puzzle, placed, limit);
        let found = search.shortest(&state, limit).map(|refutation| {
            let reason = search.reason(&state, &refutation);
            assert_eq!(length(&reason), refutation.length);
            reason
        });
        assert_eq!(found, expected, "{limit}\n{puzzle}\n{placed:?}");
    }
    refuted
}

/// Puts the hands of `step` into `placed`.
fn apply(placed: &mut Grid, step: &Step) {
    for action in &step.actions {
        placed.set(action.cell(), Some(action.hand()));
    }
}

#[test]
fn the_search_agrees_with_the_definition_where_the_solver_needs_a_what_if() {
    let solver = LogicSolver::default();
    let limit = usize::from(LogicConfig::default().long_chain);
    let mut rng = Lcg(21);
    let (mut short, mut long) = (0, 0);
    for (n, puzzles) in [(4, 20), (6, 100), (8, 12)] {
        for _ in 0..puzzles {
            let solution = full_board(&mut rng, n);
            let puzzle = minimal_puzzle(&mut rng, &solution);
            let mut placed = puzzle.givens().clone();
            while let Some(step) = solver.next_step(&puzzle, &placed).unwrap() {
                if let Reason::WhatIf { cell, assumed, .. } = &step.reason {
                    // The step is the what-if of the definition.
                    assert_eq!(
                        shortest(&puzzle, &placed, limit).as_ref(),
                        Some(&step.reason)
                    );
                    let place = Action::Place {
                        cell: *cell,
                        hand: other(*assumed),
                    };
                    assert_eq!(step.actions, [place]);
                    let is_short = length(&step.reason) <= 4;
                    let technique = if is_short {
                        Technique::WhatIfShort
                    } else {
                        Technique::WhatIfLong
                    };
                    assert_eq!(step.technique, technique);
                    short += usize::from(is_short);
                    long += usize::from(!is_short);
                }
                apply(&mut placed, &step);
            }
            if !placed.is_full() {
                // Where the solver gives up, the definition has no what-if
                // within the limit either.
                assert_eq!(shortest(&puzzle, &placed, limit), None);
            }
        }
    }
    assert!(short > 20 && long > 10, "{short} {long}");
}

#[test]
fn the_search_agrees_with_the_definition_for_every_assumption() {
    let mut rng = Lcg(22);
    let mut refuted = 0;
    for (n, boards) in [(4, 20), (6, 30), (8, 4), (10, 1)] {
        for _ in 0..boards {
            // A part of a solution: cheaper techniques apply all over it.
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (rng.below(40), rng.below(60));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            refuted += compare(&puzzle, puzzle.givens());
        }
    }
    assert!(refuted > 500, "{refuted}");
}

#[test]
fn the_search_agrees_with_the_definition_on_boards_with_mistakes() {
    let mut rng = Lcg(23);
    let mut refuted = 0;
    for (n, boards) in [(4, 20), (6, 40), (8, 8)] {
        for _ in 0..boards {
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (rng.below(40), rng.below(60));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            // A few cells hold the hand that the solution does not have
            // there. Some of these boards break a rule from the start.
            let mut placed = puzzle.givens().clone();
            for _ in 0..1 + rng.below(3) {
                let cell = Cell::from_index(rng.below(Cell::count(n)), n);
                placed.set(cell, Some(other(solution.get(cell))));
            }
            refuted += compare(&puzzle, &placed);
        }
    }
    assert!(refuted > 1_000, "{refuted}");
}

#[test]
fn the_search_agrees_with_the_definition_on_the_way_through_a_puzzle() {
    let solver = LogicSolver::default();
    let mut rng = Lcg(24);
    let mut refuted = 0;
    for _ in 0..3 {
        let solution = full_board(&mut rng, 6);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        let mut placed = puzzle.givens().clone();
        while let Some(step) = solver.next_step(&puzzle, &placed).unwrap() {
            refuted += compare(&puzzle, &placed);
            apply(&mut placed, &step);
        }
    }
    assert!(refuted > 500, "{refuted}");
}
