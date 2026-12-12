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

use super::{Search, is_steady};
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

/// What the comparisons of a test have seen.
#[derive(Debug, Default)]
struct Seen {
    /// The boards, and those of them on which the search may give up an
    /// assumption early.
    boards: usize,
    steady: usize,
    /// The assumptions that end in a contradiction.
    refuted: usize,
}

/// Compares the search with the reference for every assumption on the
/// board, and for the what-if of the board under a few limits.
fn compare(puzzle: &Puzzle, placed: &Grid, seen: &mut Seen) {
    let state = State::new(puzzle, placed);
    let steady = is_steady(&state);
    seen.boards += 1;
    seen.steady += usize::from(steady);
    let mut search = Search::new(puzzle);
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
            if let Some(Reason::WhatIf { chain, .. }) = &expected {
                seen.refuted += 1;
                // What lets the search give up early: the chain has a
                // link for every round up to its last one.
                let rounds = chain.last().map_or(0, |link| usize::from(link.round));
                assert!(!steady || chain.len() >= rounds, "{expected:?}\n{puzzle}");
            }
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
    let mut seen = Seen::default();
    for (n, boards) in [(4, 20), (6, 30), (8, 4), (10, 1)] {
        for _ in 0..boards {
            // A part of a solution: cheaper techniques apply all over it.
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (rng.below(40), rng.below(60));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            compare(&puzzle, puzzle.givens(), &mut seen);
        }
    }
    assert!(seen.refuted > 500, "{seen:?}");
}

#[test]
fn the_search_agrees_with_the_definition_on_boards_full_of_signs() {
    // With a sign on most edges some line has three `x` between six
    // cells, and the search follows every assumption to its end.
    let mut rng = Lcg(25);
    let mut seen = Seen::default();
    for (n, boards) in [(6, 24), (8, 4)] {
        for _ in 0..boards {
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (rng.below(10), 30 + rng.below(70));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            compare(&puzzle, puzzle.givens(), &mut seen);
        }
    }
    assert!(seen.steady > 5 && seen.boards - seen.steady > 5, "{seen:?}");
    assert!(seen.refuted > 500, "{seen:?}");
}

#[test]
fn one_search_serves_boards_that_have_nothing_in_common() {
    let mut rng = Lcg(26);
    let mut found = 0;
    for _ in 0..12 {
        let solution = full_board(&mut rng, 6);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        // The givens, the givens with a mistake, with the right hand in
        // the same cell, and the givens again: no solution of one board
        // may be taken for a solution of the next.
        let cell = Cell::from_index(rng.below(Cell::count(6)), 6);
        let mut wrong = puzzle.givens().clone();
        wrong.set(cell, Some(other(solution.get(cell))));
        let mut right = puzzle.givens().clone();
        right.set(cell, Some(solution.get(cell)));
        let mut search = Search::new(&puzzle);
        for placed in [puzzle.givens(), &wrong, &right, puzzle.givens()] {
            let state = State::new(&puzzle, placed);
            let expected = shortest(&puzzle, placed, 12);
            let refutation = search.shortest(&state, 12);
            let reason = refutation.map(|refutation| search.reason(&state, &refutation));
            assert_eq!(reason, expected, "{puzzle}\n{placed:?}");
            found += usize::from(expected.is_some());
        }
    }
    assert!(found > 20, "{found}");
}

#[test]
fn a_chain_can_be_shorter_than_its_rounds_on_a_board_that_is_not_steady() {
    // The third row holds three papers and three `x` between empty cells,
    // which makes six papers, and the last column three rocks and three
    // such pairs. No rule is broken yet and no technique says anything,
    // but the board has no solution: it is one with wrong entries. A paper
    // in the ninth cell of the first row makes the cell below it a paper,
    // and that one puts a rock into a pair of the row and a paper into a
    // pair of the column. Now both lines count their pairs anew and want
    // different hands in the cell where they cross.
    let puzzle: Puzzle = "
        +---------------------+
        | . . . . . . . . . . |
        |                 = x |
        | . . . . . . . . .=. |
        |                 x   |
        | P .x. P .x. P .x. . |
        |                     |
        | . . . . . . . . . R |
        |                     |
        | . . . . . . . . . . |
        |                   x |
        | . . . . . . . . . . |
        |                     |
        | . . . . . . . . . R |
        |                     |
        | . . . . . . . . . . |
        |                   x |
        | . . . . . . . . . . |
        |                     |
        | . . . . . . . . . R |
        +---------------------+"
        .parse()
        .expect("the text draws a board");
    let placed = puzzle.givens();
    let state = State::new(&puzzle, placed);
    assert!(!is_steady(&state));
    assert_eq!(LogicSolver::default().next_step(&puzzle, placed), {
        // No technique of a line applies, so the step is the what-if.
        let step = shortest(&puzzle, placed, 12).map(|reason| Step {
            technique: Technique::WhatIfShort,
            actions: vec![Action::Place {
                cell: Cell::new(0, 8),
                hand: Hand::Rock,
            }],
            reason,
        });
        Ok(step)
    });

    // The two moves of the conflict rest on cells of the board alone, so
    // the chain has two links, both of the third round. On a steady board
    // a contradiction of the third round has a chain of three links at
    // least, and the search may stop following an assumption after as
    // many rounds as the best chain so far has links. Here it must not:
    // among the chains of at most two links this is the first one.
    let mut search = Search::new(&puzzle);
    let refutation = search.shortest(&state, 2).expect("the board has a what-if");
    assert_eq!(
        (refutation.cell, refutation.assumed, refutation.length),
        (Cell::new(0, 8), Hand::Paper, 2)
    );
    let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = search.reason(&state, &refutation)
    else {
        panic!("the reason of a what-if");
    };
    let cell = Cell::new(2, 9);
    assert_eq!(contradiction, Contradiction::Conflict { cell });
    let links: Vec<(u16, Cell, Hand)> = chain
        .iter()
        .map(|link| (link.round, link.action.cell(), link.action.hand()))
        .collect();
    assert_eq!(links, [(3, cell, Hand::Rock), (3, cell, Hand::Paper)]);
    for link in &chain {
        assert!(
            matches!(link.reason, Reason::CrossPairCount { .. }),
            "{link:?}"
        );
    }

    // The definition says the same for every assumption and every limit.
    let mut seen = Seen::default();
    compare(&puzzle, placed, &mut seen);
    assert_eq!((seen.boards, seen.steady), (1, 0));
}

#[test]
fn the_search_agrees_with_the_definition_on_boards_with_mistakes() {
    let mut rng = Lcg(23);
    let mut seen = Seen::default();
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
            compare(&puzzle, &placed, &mut seen);
        }
    }
    assert!(seen.refuted > 1_000, "{seen:?}");
}

#[test]
fn the_search_agrees_with_the_definition_on_the_way_through_a_puzzle() {
    let solver = LogicSolver::default();
    let mut rng = Lcg(24);
    let mut seen = Seen::default();
    for _ in 0..3 {
        let solution = full_board(&mut rng, 6);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        let mut placed = puzzle.givens().clone();
        while let Some(step) = solver.next_step(&puzzle, &placed).unwrap() {
            compare(&puzzle, &placed, &mut seen);
            apply(&mut placed, &step);
        }
    }
    assert!(seen.refuted > 500, "{seen:?}");
}
