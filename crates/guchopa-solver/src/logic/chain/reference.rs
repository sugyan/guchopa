//! The what-if as it is defined, written down with nothing clever, and the
//! comparison of the search with it.
//!
//! The reference builds the board anew for every round, scans every line
//! of it, keeps every instance of a round in a plain list with its actions
//! and its premises, asks the core for the broken rules after every round
//! and builds the chain of every contradiction from plain lists of pairs
//! of a cell and a hand. The search has to find the same chain for every
//! assumption on every board, also on boards that no solver arrives at:
//! boards where cheaper techniques still apply, and boards with a mistake.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Grid, Hand, Puzzle, Violation, violations};

use super::{Search, is_steady};
use crate::logic::LogicSolver;
use crate::logic::state::{State, other};
use crate::logic::step::{Action, Contradiction, Implication, Reason, Step, Technique, deductions};
use crate::logic::techniques::{IN_CHAIN, Instance, bits, scan_line};
use crate::testing::{Lcg, cut, full_board, minimal_puzzle};

/// A cell with a hand that a round puts into it.
type Pair = (Cell, Hand);

/// One instance of a technique in a round of a propagation.
struct Found {
    /// The round, starting at 1.
    round: u16,
    /// What the technique found in its line.
    instance: Instance,
    /// The pairs that the instance gives, in its own order.
    actions: Vec<Pair>,
    /// The placed cells that the instance relies on.
    premises: Vec<Cell>,
}

/// A deduction of a chain: the instance at the place `at` of the log, and
/// the pairs that the chain takes from it.
struct Taken {
    at: usize,
    given: Vec<Pair>,
}

/// The chain of a contradiction of the round `last` whose cells have the
/// derived pairs `needed`: the deductions in the order in which the chain
/// takes them, from the last round back to the first.
///
/// `log` holds every instance of every round in the order of the solver,
/// and `derived` every pair that the propagation derived, with its round.
fn chain(log: &[Found], derived: &[(u16, Pair)], last: u16, mut needed: Vec<Pair>) -> Vec<Taken> {
    let mut taken = Vec::new();
    for round in (1..=last).rev() {
        while needed.iter().any(|&pair| derived.contains(&(round, pair))) {
            // The instance of the round that gives the most of what is
            // needed, and the first of several.
            let gives = |found: &Found| found.actions.iter().filter(|a| needed.contains(a)).count();
            let mut most: Option<usize> = None;
            for (at, found) in log.iter().enumerate() {
                if found.round == round && most.is_none_or(|most| gives(found) > gives(&log[most]))
                {
                    most = Some(at);
                }
            }
            let at = most.expect("a pair of the round is an action of one of its instances");
            let given: Vec<Pair> = log[at]
                .actions
                .iter()
                .copied()
                .filter(|action| needed.contains(action))
                .collect();
            assert!(!given.is_empty());
            needed.retain(|pair| !given.contains(pair));
            // What the instance relies on is needed in turn, as far as the
            // what-if filled it.
            for &premise in &log[at].premises {
                for &(before, pair) in derived {
                    if pair.0 == premise && !needed.contains(&pair) {
                        assert!(before < round);
                        needed.push(pair);
                    }
                }
            }
            taken.push(Taken { at, given });
        }
    }
    assert!(needed.is_empty());
    taken
}

/// Why the empty cell `cell` cannot hold `assumed` on the board of `puzzle`
/// with the cells of `placed`, or `None` when the forced moves lead to no
/// contradiction.
pub(super) fn explain(puzzle: &Puzzle, placed: &Grid, cell: Cell, assumed: Hand) -> Option<Reason> {
    let n = puzzle.size();
    assert_eq!(placed.get(cell), None);
    let mut cells = placed.clone();
    cells.set(cell, Some(assumed));
    let mut log: Vec<Found> = Vec::new();
    let mut derived: Vec<(u16, Pair)> = Vec::new();
    for round in 1..=2 * u16::from(n) * u16::from(n) {
        // Every instance of the board as the round before left it, in the
        // order of the solver.
        let state = State::new(puzzle, &cells);
        let mut found: Vec<Found> = Vec::new();
        for &technique in IN_CHAIN {
            for view in state.lines() {
                let flow = scan_line(technique, &view, 0, &mut |instance| {
                    found.push(Found {
                        round,
                        instance: *instance,
                        actions: instance.placements().collect(),
                        premises: bits(instance.premises())
                            .map(|pos| instance.line().cell(pos))
                            .collect(),
                    });
                    ControlFlow::Continue(())
                });
                assert_eq!(flow, ControlFlow::Continue(()));
            }
        }

        // The pairs of the round are derived in it, and all of them are
        // applied together. A cell with both hands stays empty.
        let mut fresh: Vec<Pair> = Vec::new();
        for action in found.iter().flat_map(|found| &found.actions) {
            if !fresh.contains(action) {
                fresh.push(*action);
            }
        }
        let conflicts: Vec<Cell> = Cell::all(n)
            .filter(|&cell| {
                [Hand::Rock, Hand::Paper]
                    .iter()
                    .all(|&hand| fresh.contains(&(cell, hand)))
            })
            .collect();
        for &(cell, hand) in &fresh {
            assert_eq!(cells.get(cell), None);
            if !conflicts.contains(&cell) {
                cells.set(cell, Some(hand));
            }
            derived.push((round, (cell, hand)));
        }
        let nothing_follows = found.is_empty();
        log.extend(found);

        // The contradictions of the round, each with the cells involved.
        let mut contradictions: Vec<(Contradiction, Vec<Cell>)> = Vec::new();
        for &cell in &conflicts {
            contradictions.push((Contradiction::Conflict { cell }, vec![cell]));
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
            contradictions.push((Contradiction::Rule { violation }, involved));
        }

        // Each of them has a chain. The one with the fewest deductions is
        // the chain of the assumption, and of several the first one.
        let mut best: Option<(Contradiction, Vec<Taken>)> = None;
        for (contradiction, involved) in contradictions {
            // A cell that the what-if filled has one derived pair, the cell
            // of a conflict has two, and every other cell has none.
            let needed: Vec<Pair> = derived
                .iter()
                .map(|&(_, pair)| pair)
                .filter(|pair| involved.contains(&pair.0))
                .collect();
            let taken = chain(&log, &derived, round, needed);
            if best.as_ref().is_none_or(|best| taken.len() < best.1.len()) {
                best = Some((contradiction, taken));
            }
        }
        if let Some((contradiction, mut taken)) = best {
            // The chain lists the deductions by their rounds and in the
            // order of the solver, which is the order of the log, and of
            // each deduction the pairs that it gives, in its own order.
            taken.sort_by_key(|taken| taken.at);
            let mut chain: Vec<Implication> = Vec::new();
            for taken in &taken {
                let found = &log[taken.at];
                for &(cell, hand) in &found.actions {
                    if taken.given.contains(&(cell, hand)) {
                        chain.push(Implication {
                            round: found.round,
                            action: Action::Place { cell, hand },
                            reason: found.instance.reason(),
                        });
                    }
                }
            }
            assert_eq!(deductions(&chain).count(), taken.len());
            return Some(Reason::WhatIf {
                cell,
                assumed,
                chain,
                contradiction,
            });
        }
        if nothing_follows {
            return None;
        }
    }
    None
}

/// The number of deductions in the chain of a what-if.
fn length(reason: &Reason) -> usize {
    match reason {
        Reason::WhatIf { chain, .. } => deductions(chain).count(),
        other => panic!("not a what-if: {other:?}"),
    }
}

/// The what-if of the board: of the assumptions with a chain of at most
/// `limit` deductions the one with the shortest chain, and of several the
/// first in row-major order, rock before paper.
fn shortest(puzzle: &Puzzle, placed: &Grid, limit: usize) -> Option<Reason> {
    let mut best: Option<Reason> = None;
    for cell in Cell::all(puzzle.size()) {
        for assumed in [Hand::Rock, Hand::Paper] {
            if placed.get(cell).is_some() {
                continue;
            }
            if let Some(reason) = explain(puzzle, placed, cell, assumed) {
                let bound = best.as_ref().map_or(limit.saturating_add(1), length);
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
    /// Those of them whose chain takes some deduction for several cells.
    reused: usize,
    /// The chains by the number of their deductions; the last entry counts
    /// the longer ones as well.
    lengths: [usize; 14],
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
            if let Some(reason @ Reason::WhatIf { chain, .. }) = &expected {
                seen.refuted += 1;
                // What lets the search give up early: the chain has a
                // deduction for every round up to its last one.
                let rounds = chain.last().map_or(0, |link| usize::from(link.round));
                let length = length(reason);
                assert!(!steady || length >= rounds, "{expected:?}\n{puzzle}");
                seen.reused += usize::from(length < chain.len());
                seen.lengths[length.min(seen.lengths.len() - 1)] += 1;
            }
        }
    }
    for limit in [0, 2, 4, 12, usize::MAX] {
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
    // The solver follows a chain of any length.
    let solver = LogicSolver::default();
    let limit = usize::MAX;
    let mut rng = Lcg(21);
    let (mut short, mut long, mut longest) = (0, 0, 0);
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
                    longest = longest.max(length(&step.reason));
                }
                apply(&mut placed, &step);
            }
            if !placed.is_full() {
                // Where the solver gives up, the definition has no what-if
                // either.
                assert_eq!(shortest(&puzzle, &placed, limit), None);
            }
        }
    }
    assert!(
        short > 20 && long > 10 && longest > 12,
        "{short} {long} {longest}"
    );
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
    // Chains of every length up to four deductions, those of no deduction
    // among them, and chains that take a deduction for several cells.
    assert!(
        seen.lengths[..5].iter().all(|&count| count > 20),
        "{seen:?}"
    );
    assert!(seen.reused > 100, "{seen:?}");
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
    assert!(seen.reused > 100, "{seen:?}");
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
    // The third row holds three papers and four `x` between empty cells,
    // which makes seven papers, and the last column three rocks and four
    // such pairs. No rule is broken yet and no technique says anything,
    // but the board has no solution: it is one with wrong entries. A paper
    // in the eleventh cell of the first row makes the cell below it a
    // paper, and that one puts a rock into a pair of the row and a paper
    // into a pair of the column. Now both lines count their pairs anew and
    // want different hands in the cell where they cross.
    let puzzle: Puzzle = "
        +-------------------------+
        | . . . . . . . . . . . . |
        |                     = x |
        | . . . . . . . . . . .=. |
        |                     x   |
        | P .x. P .x. P .x. .x. . |
        |                         |
        | . . . . . . . . . . . R |
        |                         |
        | . . . . . . . . . . . . |
        |                       x |
        | . . . . . . . . . . . . |
        |                         |
        | . . . . . . . . . . . R |
        |                         |
        | . . . . . . . . . . . . |
        |                       x |
        | . . . . . . . . . . . . |
        |                         |
        | . . . . . . . . . . . R |
        |                         |
        | . . . . . . . . . . . . |
        |                       x |
        | . . . . . . . . . . . . |
        +-------------------------+"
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
                cell: Cell::new(0, 10),
                hand: Hand::Rock,
            }],
            reason,
        });
        Ok(step)
    });

    // The two instances of the conflict rest on cells of the board alone,
    // so the chain has two deductions, both of the third round. On a
    // steady board a contradiction of the third round has a chain of three
    // deductions at least, and the search may stop following an assumption
    // after two rounds when it looks for a chain of at most two. Here it
    // must not: among the chains of at most two deductions this is the
    // first one, and the board has none with fewer.
    let mut search = Search::new(&puzzle);
    for limit in [2, 12] {
        let refutation = search
            .shortest(&state, limit)
            .expect("the board has a what-if");
        assert_eq!(
            (refutation.cell, refutation.assumed, refutation.length),
            (Cell::new(0, 10), Hand::Paper, 2)
        );
    }
    assert_eq!(search.shortest(&state, 1), None);
    let cell = Cell::new(0, 10);
    let busy = super::busy_lines(&state);
    assert!(search.follow(&state, busy, cell, Hand::Paper, 2).is_none());
    let Some(Reason::WhatIf {
        chain,
        contradiction,
        ..
    }) = search.explain(&state, cell, Hand::Paper)
    else {
        panic!("the reason of a what-if");
    };
    let cell = Cell::new(2, 11);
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
fn a_hand_that_breaks_a_rule_by_itself_is_refuted_without_a_deduction() {
    // One cell is empty. With a paper in it the board is full, so the
    // first round has no instance and makes no move. Its end is looked at
    // all the same: the paper is the third in a row, and nobody has to
    // follow a deduction to see that.
    let alone = "
        +---------+
        | R P P . |
        |         |
        | R P P R |
        |         |
        | P R R P |
        |         |
        | P R R P |
        +---------+";
    // With another cell empty the first round has an instance, a paper
    // next to two rocks in the last row, which has nothing to do with the
    // assumed hand. The answer must not depend on it.
    let beside = "
        +---------+
        | R P P . |
        |         |
        | R P P R |
        |         |
        | P R R P |
        |         |
        | . R R P |
        +---------+";
    let cell = Cell::new(0, 3);
    let triple = Violation::Triple {
        line: guchopa_core::Line::Row(0),
        start: 1,
        hand: Hand::Paper,
    };
    let expected = Reason::WhatIf {
        cell,
        assumed: Hand::Paper,
        chain: Vec::new(),
        contradiction: Contradiction::Rule { violation: triple },
    };
    for (text, instances) in [(alone, false), (beside, true)] {
        let puzzle: Puzzle = text.parse().expect("the text draws a board");
        let placed = puzzle.givens();
        let state = State::new(&puzzle, placed);

        // What the first round finds on the board with the assumed hand.
        let mut after = state.clone();
        after.place(cell, Hand::Paper);
        let mut found = false;
        for &technique in IN_CHAIN {
            for view in after.lines() {
                let flow = scan_line(technique, &view, 0, &mut |_| {
                    found = true;
                    ControlFlow::Continue(())
                });
                assert_eq!(flow, ControlFlow::Continue(()));
            }
        }
        assert_eq!(found, instances, "{text}");

        assert_eq!(
            explain(&puzzle, placed, cell, Hand::Paper).as_ref(),
            Some(&expected),
            "{text}"
        );
        let mut search = Search::new(&puzzle);
        assert_eq!(
            search.explain(&state, cell, Hand::Paper).as_ref(),
            Some(&expected),
            "{text}"
        );
        // The rock is the hand of the solution: nothing breaks, and where
        // the moves run out the assumption shows nothing.
        assert_eq!(explain(&puzzle, placed, cell, Hand::Rock), None, "{text}");
        assert_eq!(search.explain(&state, cell, Hand::Rock), None, "{text}");

        let mut seen = Seen::default();
        compare(&puzzle, placed, &mut seen);
        assert!(seen.lengths[0] >= 1, "{seen:?}");
    }
}

#[test]
fn a_line_with_more_pairs_than_room_can_fail_in_one_deduction() {
    // The board of the test above with ten cells in a line: the third row
    // holds three papers and three `x` between empty cells, and the last
    // column three rocks and three such pairs. A rock at the top of the
    // column is its fourth, and the last one fits nowhere: in any cell it
    // leaves a pair with two papers. So every empty cell of the column is
    // a paper, by one look at the column, and the papers break a sign.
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
    let mut search = Search::new(&puzzle);
    let refutation = search
        .shortest(&state, 12)
        .expect("the board has a what-if");
    assert_eq!(
        (refutation.cell, refutation.assumed, refutation.length),
        (Cell::new(0, 9), Hand::Rock, 1)
    );
    let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = search.reason(&state, &refutation)
    else {
        panic!("the reason of a what-if");
    };
    // Three equal hands and a hand too many come before a broken sign
    // among the broken rules. The column has no three papers in a row,
    // but six papers where five are allowed: that is the contradiction,
    // and its chain is the six papers of the one deduction.
    let column = guchopa_core::Line::Col(9);
    let quota = Violation::Quota {
        line: column,
        hand: Hand::Paper,
        count: 6,
    };
    assert_eq!(contradiction, Contradiction::Rule { violation: quota });
    assert_eq!(chain.len(), 6);
    assert_eq!(deductions(&chain).count(), 1);
    for link in &chain {
        assert!(matches!(link.reason, Reason::LastOne { .. }), "{link:?}");
        assert_eq!(link.action.hand(), Hand::Paper);
    }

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
    // Many assumptions break a rule at once next to a mistake.
    assert!(seen.lengths[0] > 500 && seen.reused > 100, "{seen:?}");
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
    // Some chains have more than twelve deductions.
    assert!(seen.lengths[13] > 0 && seen.reused > 100, "{seen:?}");
}
