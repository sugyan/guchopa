//! The replay of a what-if, as a reader of its reason goes through it.
//!
//! The reader starts from the board with the assumed hand and applies the
//! chain round by round. The moves that the propagation found and the chain
//! leaves out are not there for the reader: a move of the chain has to
//! follow from what its own reason names, on the board, the assumption and
//! the moves of the earlier rounds of the chain alone. After the last round
//! the contradiction has to be there.
//!
//! The reader also counts the chain as the solver does, in deductions: the
//! moves of one round with one reason are one look at one line, they stand
//! together in the chain, and their number decides nothing.

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use guchopa_core::{Cell, Edge, Grid, Hand, Line, Puzzle, Sign, Violation, violations};

use crate::logic::state::{LineView, other};
use crate::logic::step::{Action, Contradiction, Implication, Reason, Step, Technique, Witness};
use crate::logic::techniques::{IN_CHAIN, scan_line};
use crate::logic::{LogicConfig, LogicSolver};
use crate::testing::{Lcg, full_board, minimal_puzzle};

/// What the reason of a move states about its line.
struct Named {
    /// The technique of the reason.
    technique: Technique,
    /// The line that the technique looks at.
    line: Line,
    /// The placed cells that the reason relies on, with their hands.
    cells: Vec<(Cell, Hand)>,
    /// The signs that the reason relies on.
    signs: Vec<(Edge, Sign)>,
}

/// What `reason` states about its line, on the board with the cells
/// `cells`.
///
/// A reason names the placed cells and the signs that it relies on. Only
/// `last-one` relies on more than it names: what it says about the cells
/// that can still take the hand holds for the whole line as it is. A
/// `last-pair` names the cells of its witness whether they are placed or
/// not; it relies on the placed ones.
fn named(reason: &Reason, puzzle: &Puzzle, cells: &Grid) -> Named {
    let n = puzzle.size();
    let holding = |hand: Hand, named: &[Cell]| named.iter().map(|&cell| (cell, hand)).collect();
    match reason {
        Reason::Pair { line, cells, hand } => Named {
            technique: Technique::Pair,
            line: *line,
            cells: holding(*hand, cells),
            signs: Vec::new(),
        },
        Reason::Sandwich { line, cells, hand } => Named {
            technique: Technique::Sandwich,
            line: *line,
            cells: holding(*hand, cells),
            signs: Vec::new(),
        },
        Reason::Sign {
            edge,
            sign,
            from,
            hand,
        } => Named {
            technique: Technique::Sign,
            line: line_of(*edge, n),
            cells: vec![(*from, *hand)],
            signs: vec![(*edge, *sign)],
        },
        Reason::QuotaFull { line, hand, cells } => Named {
            technique: Technique::QuotaFull,
            line: *line,
            cells: holding(*hand, cells),
            signs: Vec::new(),
        },
        Reason::EqualPairCapped {
            line,
            edge,
            cap,
            hand,
        } => Named {
            technique: Technique::EqualPairCapped,
            line: *line,
            cells: vec![(*cap, *hand)],
            signs: vec![(*edge, Sign::Same)],
        },
        Reason::EqualPairQuota {
            line,
            edge,
            hand,
            cells,
        } => Named {
            technique: Technique::EqualPairQuota,
            line: *line,
            cells: holding(*hand, cells),
            signs: vec![(*edge, Sign::Same)],
        },
        Reason::CrossPairCount {
            line,
            pairs,
            hand,
            cells,
        } => Named {
            technique: Technique::CrossPairCount,
            line: *line,
            cells: holding(*hand, cells),
            signs: pairs.iter().map(|&edge| (edge, Sign::Differ)).collect(),
        },
        Reason::LastOne { line, .. } => Named {
            technique: Technique::LastOne,
            line: *line,
            cells: line
                .cells(n)
                .filter_map(|cell| Some((cell, cells.get(cell)?)))
                .collect(),
            signs: line
                .edges(n)
                .filter_map(|edge| Some((edge, puzzle.signs().get(edge)?)))
                .collect(),
        },
        Reason::LastPair {
            line,
            edge,
            hand,
            cells: held,
            witness,
        } => {
            // What shows the flaw: three cells, or a sign with its two
            // ends. The placed ones among these cells count.
            let (shown, broken) = match *witness {
                Witness::Triple { cells, .. } => (cells.to_vec(), None),
                Witness::Sign { edge } => (vec![edge.first(), edge.second()], Some(edge)),
            };
            let mut relied: Vec<(Cell, Hand)> = holding(*hand, held);
            for cell in shown {
                if let (Some(hand), false) = (cells.get(cell), held.contains(&cell)) {
                    relied.push((cell, hand));
                }
            }
            let mut signs = vec![(*edge, Sign::Same)];
            signs.extend(broken.and_then(|edge| Some((edge, puzzle.signs().get(edge)?))));
            Named {
                technique: Technique::LastPair,
                line: *line,
                cells: relied,
                signs,
            }
        }
        Reason::GroupCount { .. }
        | Reason::BalancedBlock { .. }
        | Reason::LineEnumeration { .. }
        | Reason::Rectangle { .. }
        | Reason::LastHand { .. }
        | Reason::LastPlace { .. }
        | Reason::LineCount { .. }
        | Reason::HandFit { .. }
        | Reason::LineFit { .. }
        | Reason::WhatIf { .. } => {
            panic!("no move of a chain has this reason: {reason:?}")
        }
    }
}

/// The line that holds both cells of `edge`.
fn line_of(edge: Edge, n: u8) -> Line {
    Line::all(n)
        .find(|line| line.edges(n).any(|other| other == edge))
        .expect("an edge lies in a line")
}

/// The cell and the hand of a move.
fn placement(implication: &Implication) -> (Cell, Hand) {
    (implication.action.cell(), implication.action.hand())
}

/// Checks that the move of `implication` follows from its reason on the
/// board with the cells `cells`, and returns the placed cells that the
/// reason relies on.
///
/// What the reason names has to be on the board. The technique of the
/// reason then looks at a line that holds nothing else: the cells and the
/// signs that the reason names. It has to find the very same reason there
/// and the move with it. Every other cell and sign of the board only
/// narrows what the line can still become, so the move is forced on the
/// board as well.
fn follows(puzzle: &Puzzle, cells: &Grid, implication: &Implication) -> Vec<Cell> {
    let n = puzzle.size();
    let (cell, hand) = placement(implication);
    assert!(matches!(implication.action, Action::Place { .. }));
    assert_eq!(cells.get(cell), None, "{implication:?} fills a filled cell");

    let named = named(&implication.reason, puzzle, cells);
    assert!(IN_CHAIN.contains(&named.technique));
    for &(cell, hand) in &named.cells {
        assert_eq!(cells.get(cell), Some(hand), "{implication:?}");
    }
    for &(edge, sign) in &named.signs {
        assert_eq!(puzzle.signs().get(edge), Some(sign), "{implication:?}");
    }

    let hands: Vec<Option<Hand>> = named
        .line
        .cells(n)
        .map(|cell| Some(named.cells.iter().find(|named| named.0 == cell)?.1))
        .collect();
    let signs: Vec<Option<Sign>> = named
        .line
        .edges(n)
        .map(|edge| Some(named.signs.iter().find(|named| named.0 == edge)?.1))
        .collect();
    // Everything that the reason names lies in its line.
    assert_eq!(hands.iter().flatten().count(), named.cells.len());
    assert_eq!(signs.iter().flatten().count(), named.signs.len());

    let view = LineView::from_parts(named.line, &hands, &signs);
    let found = scan_line(named.technique, &view, 0, &mut |instance| {
        let same = instance.reason() == implication.reason
            && instance.placements().any(|placed| placed == (cell, hand));
        if same {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    assert!(found.is_break(), "{implication:?} does not follow");
    named.cells.into_iter().map(|(cell, _)| cell).collect()
}

/// The cells that show the broken rule `violation` on the board with the
/// cells `cells`.
fn cells_of(violation: &Violation, puzzle: &Puzzle, cells: &Grid) -> Vec<Cell> {
    match *violation {
        Violation::Triple { line, start, .. } => {
            (start..start + 3).map(|pos| line.cell(pos)).collect()
        }
        Violation::Quota { line, hand, .. } => line
            .cells(puzzle.size())
            .filter(|&cell| cells.get(cell) == Some(hand))
            .collect(),
        Violation::Sign { edge } => vec![edge.first(), edge.second()],
    }
}

/// The deductions of `chain`: for each run of moves with one round and one
/// reason, the place of its first move and the number of its moves.
fn runs(chain: &[Implication]) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (at, implication) in chain.iter().enumerate() {
        match runs.last_mut() {
            Some((start, moves))
                if chain[*start].round == implication.round
                    && chain[*start].reason == implication.reason =>
            {
                *moves += 1;
            }
            _ => runs.push((at, 1)),
        }
    }
    runs
}

/// Replays the what-if `step`, which the solver with the limits of
/// `config` takes on the board of `puzzle` with the cells `placed`, and
/// returns the length of its chain: the number of its deductions.
fn replay(puzzle: &Puzzle, placed: &Grid, step: &Step, config: &LogicConfig) -> usize {
    let Reason::WhatIf {
        cell,
        assumed,
        chain,
        contradiction,
    } = &step.reason
    else {
        panic!("not a what-if: {step:?}");
    };
    let context = || format!("{step:?}\n{puzzle}\n{placed:?}");

    // The step puts the other hand into the cell of the assumption, and
    // the length of its chain decides which technique it is. The length
    // is the number of the deductions, whatever number of cells they
    // fill.
    assert_eq!(placed.get(*cell), None, "{}", context());
    let place = Action::Place {
        cell: *cell,
        hand: other(*assumed),
    };
    assert_eq!(step.actions, [place], "{}", context());
    let runs = runs(chain);
    let length = runs.len();
    let technique = if length <= usize::from(config.short_chain) {
        Technique::WhatIfShort
    } else {
        let within = |limit: u8| length <= usize::from(limit);
        assert!(config.long_chain.is_none_or(within), "{}", context());
        Technique::WhatIfLong
    };
    assert_eq!(step.technique, technique, "{}", context());

    // The moves of one deduction stand together: no two runs have the
    // same round and the same reason. And they are sorted by the
    // positions of their cells in the line of the reason.
    for (at, &(start, moves)) in runs.iter().enumerate() {
        let (first, deduction) = (&chain[start], &chain[start..start + moves]);
        for &(earlier, _) in &runs[..at] {
            let same = chain[earlier].round == first.round && chain[earlier].reason == first.reason;
            assert!(!same, "{}", context());
        }
        let line = named(&first.reason, puzzle, placed).line;
        let positions: Vec<Option<u8>> = deduction
            .iter()
            .map(|implication| line.position(implication.action.cell()))
            .collect();
        assert!(positions.iter().all(Option::is_some), "{}", context());
        assert!(positions.is_sorted_by(|a, b| a < b), "{}", context());
    }

    // The chain is sorted by round and, as far as the reasons show it, in
    // the order of the solver: by technique and then by line.
    let order = |implication: &Implication| {
        let named = named(&implication.reason, puzzle, placed);
        let rung = IN_CHAIN.iter().position(|&t| t == named.technique);
        (implication.round, rung, named.line.index(puzzle.size()))
    };
    assert!(chain.iter().all(|implication| implication.round >= 1));
    assert!(
        chain
            .windows(2)
            .all(|pair| order(&pair[0]) <= order(&pair[1])),
        "{}",
        context()
    );
    let last = chain.last().expect("a chain has a move").round;

    let mut cells = placed.clone();
    cells.set(*cell, Some(*assumed));
    // For every move, the placed cells that its reason relies on.
    let mut relies_on: Vec<Vec<Cell>> = Vec::new();
    let mut conflicts: Vec<Cell> = Vec::new();
    let mut start = 0;
    while start < chain.len() {
        let round = chain[start].round;
        let moves = &chain[start..];
        let moves = &moves[..moves.iter().take_while(|m| m.round == round).count()];
        // No rule is broken before the last round has been applied.
        assert_eq!(violations(puzzle, &cells), [], "{}", context());
        for implication in moves {
            relies_on.push(follows(puzzle, &cells, implication));
        }
        // The moves of a round are applied together. A cell with two
        // hands stays empty.
        for implication in moves {
            let (cell, hand) = placement(implication);
            let hands: BTreeSet<Hand> = moves
                .iter()
                .map(placement)
                .filter(|&(other, _)| other == cell)
                .map(|(_, hand)| hand)
                .collect();
            let rivals = moves.iter().filter(|m| placement(m).0 == cell).count();
            // No move is listed twice.
            assert_eq!(rivals, hands.len(), "{}", context());
            if rivals == 1 {
                cells.set(cell, Some(hand));
            } else if !conflicts.contains(&cell) {
                conflicts.push(cell);
            }
        }
        start += moves.len();
    }

    // The contradiction is there, and so are the cells that show it.
    let involved = match contradiction {
        Contradiction::Conflict { cell } => {
            let rivals = chain.iter().filter(|m| placement(m).0 == *cell);
            assert!(rivals.clone().all(|m| m.round == last), "{}", context());
            assert_eq!(rivals.count(), 2, "{}", context());
            assert_eq!(conflicts, [*cell], "{}", context());
            vec![*cell]
        }
        Contradiction::Rule { violation } => {
            let broken = violations(puzzle, &cells);
            assert!(broken.contains(violation), "{}", context());
            assert_eq!(conflicts, [], "{}", context());
            cells_of(violation, puzzle, &cells)
        }
        Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => {
            panic!("a contradiction of the three-hand game\n{}", context())
        }
    };

    // The chain holds nothing that the contradiction does not rest on:
    // every move fills a cell of the contradiction, or a cell that the
    // reason of such a move relies on, and so on.
    let mut needed: BTreeSet<usize> = BTreeSet::new();
    let mut pending = involved;
    while let Some(cell) = pending.pop() {
        for (at, implication) in chain.iter().enumerate() {
            if placement(implication).0 == cell && needed.insert(at) {
                pending.extend(&relies_on[at]);
            }
        }
    }
    assert_eq!(needed.len(), chain.len(), "{}", context());
    length
}

/// Solves minimal puzzles of size `n` with the limits of `config` and
/// replays every what-if on the way. Returns the number of what-ifs for
/// every length of the chain, in deductions.
fn replay_all(rng: &mut Lcg, n: u8, puzzles: usize, config: LogicConfig) -> Vec<usize> {
    let solver = LogicSolver::new(config);
    let mut lengths = Vec::new();
    for _ in 0..puzzles {
        let solution = full_board(rng, n);
        let puzzle = minimal_puzzle(rng, &solution);
        let result = solver.solve_with_difficulty(&puzzle).unwrap();
        let mut placed = puzzle.givens().clone();
        for step in &result.steps {
            if matches!(step.reason, Reason::WhatIf { .. }) {
                let length = replay(&puzzle, &placed, step, &config);
                lengths.resize(lengths.len().max(length + 1), 0);
                lengths[length] += 1;
            }
            for action in &step.actions {
                assert_eq!(placed.get(action.cell()), None);
                placed.set(action.cell(), Some(action.hand()));
            }
        }
    }
    lengths
}

#[test]
fn every_what_if_of_the_solver_replays() {
    let mut rng = Lcg(31);
    let config = LogicConfig::default();
    let short = usize::from(config.short_chain);
    for (n, puzzles) in [(6, 150), (8, 16)] {
        let lengths = replay_all(&mut rng, n, puzzles, config);
        println!("size {n}: what-ifs by the length of the chain {lengths:?}");
        assert!(lengths[..=short].iter().sum::<usize>() > 10, "{lengths:?}");
        assert!(
            lengths[short + 1..].iter().sum::<usize>() > 10,
            "{lengths:?}"
        );
        // A chain can have more than twelve deductions.
        assert!(lengths.len() > 13, "{lengths:?}");
    }
}

#[test]
fn every_what_if_replays_without_the_techniques_of_whole_lines() {
    // Without line-enumeration a what-if takes over where the completions
    // of one line gave the step, also with a chain of one deduction or of
    // two.
    let mut rng = Lcg(32);
    let config = LogicConfig {
        max_completions: 0,
        ..LogicConfig::default()
    };
    for (n, puzzles) in [(6, 80), (8, 10)] {
        let lengths = replay_all(&mut rng, n, puzzles, config);
        println!("size {n}: what-ifs by the length of the chain {lengths:?}");
        assert!(lengths[1] + lengths[2] > 0, "{lengths:?}");
        assert!(lengths[13..].iter().sum::<usize>() > 0, "{lengths:?}");
    }
}
