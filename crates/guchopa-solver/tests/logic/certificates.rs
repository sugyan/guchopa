//! Every step of the logic solver before two judges that know nothing of
//! its techniques: the solution of the puzzle, which every action has to
//! agree with, and the reader of `guchopa_solver::logic::verify`, who checks
//! the reason of a step as a certificate, down to every move of a what-if.
//!
//! The puzzles come from the generator, in each of its styles: no clue can
//! be removed from them, so the solver has to work for every cell. Each is
//! followed from its givens and from boards on which a player has entered a
//! part of the solution already.

use guchopa_core::{Cell, Grid, Hand, Line, Puzzle, Sign, Solution};
use guchopa_generator::Style;
use guchopa_solver::logic::verify::verify_step;
use guchopa_solver::logic::{
    Action, Implication, Link, LogicSolver, Reason, Relation, Side, Step, Technique, Witness,
    deductions,
};

use crate::common::{Lcg, styled_puzzle};

/// What a sweep over puzzles has seen.
#[derive(Debug, Default)]
struct Seen {
    /// The puzzles, and how many of them the solver solved from the givens.
    puzzles: usize,
    solved: usize,
    /// The boards that the solver was followed from, the givens included.
    boards: usize,
    /// The steps by their technique, in the order of the ladder.
    steps: [usize; 15],
    /// The moves inside the chains of the what-if steps by the technique
    /// of their reason, in the order of the ladder.
    links: [usize; 15],
    /// The deductions of the longest chain.
    longest: usize,
    /// The wrong copies of steps that the reader refused.
    refused: usize,
}

impl Seen {
    fn count(tally: &mut [usize; 15], technique: Technique) {
        let rung = Technique::LADDER.iter().position(|&t| t == technique);
        tally[rung.expect("the ladder holds every technique")] += 1;
    }
}

/// The technique that the reason of a move of a chain belongs to.
fn technique_of(reason: &Reason) -> Technique {
    match reason {
        Reason::Pair { .. } => Technique::Pair,
        Reason::Sandwich { .. } => Technique::Sandwich,
        Reason::Sign { .. } => Technique::Sign,
        Reason::QuotaFull { .. } => Technique::QuotaFull,
        Reason::EqualPairCapped { .. } => Technique::EqualPairCapped,
        Reason::EqualPairQuota { .. } => Technique::EqualPairQuota,
        Reason::CrossPairCount { .. } => Technique::CrossPairCount,
        Reason::LastOne { .. } => Technique::LastOne,
        Reason::LastPair { .. } => Technique::LastPair,
        Reason::GroupCount { .. } => Technique::GroupCount,
        Reason::BalancedBlock { .. } => Technique::BalancedBlock,
        Reason::LineEnumeration { .. } => Technique::LineEnumeration,
        Reason::Rectangle { .. } => Technique::Rectangle,
        Reason::WhatIf { .. } => Technique::WhatIfShort,
        _ => panic!("the two-hand game has no such reason: {reason:?}"),
    }
}

fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Rock => Hand::Paper,
        Hand::Paper | Hand::Scissors => Hand::Rock,
    }
}

/// The action with the other hand.
fn flipped(action: Action) -> Action {
    Action::Place {
        cell: action.cell(),
        hand: other(action.hand()),
    }
}

/// The other relation of two cells.
fn turned(relation: Relation) -> Relation {
    match relation {
        Relation::Same => Relation::Differ,
        Relation::Differ => Relation::Same,
    }
}

/// The cell behind `cell` in `line`, on a board of size `n`.
fn behind(line: Line, cell: Cell, n: u8) -> Option<Cell> {
    let pos = line.position(cell)? + 1;
    (pos < n).then(|| line.cell(pos))
}

/// Whether the move `index` of `chain` fills a cell that the witness of a
/// `last-pair` of a later round shows.
///
/// Such a move can be in the chain for that witness alone. The cells of
/// the witness that are placed are premises of the `last-pair`, so the
/// chain holds the moves that fill them. But the reader has no use for
/// such a move: the line that the reason thinks through holds the same
/// hand in the cell when the cell is still empty, so the chain without
/// the move is a proof as well.
fn shown_by_a_later_witness(chain: &[Implication], index: usize) -> bool {
    let Implication { round, action, .. } = &chain[index];
    chain.iter().any(|link| {
        let Reason::LastPair { witness, .. } = &link.reason else {
            return false;
        };
        let shown = match witness {
            Witness::Triple { cells, .. } => cells.contains(&action.cell()),
            Witness::Sign { edge } => [edge.first(), edge.second()].contains(&action.cell()),
        };
        link.round > *round && shown
    })
}

/// The sides of the rectangle that `step` rests on, if it rests on one.
fn sides_of(step: &mut Step) -> Option<&mut [Side; 3]> {
    match &mut step.reason {
        Reason::Rectangle { sides, .. } => Some(sides),
        _ => None,
    }
}

/// Copies of `step` that are wrong in a single detail each, with the name
/// of the detail. The step was found on a board of size `n`.
fn spoiled(step: &Step, n: u8) -> Vec<(String, Step)> {
    let mut copies: Vec<(String, Step)> = Vec::new();
    let mut spoil = |detail: String, change: &dyn Fn(&mut Step) -> bool| {
        let mut copy = step.clone();
        if change(&mut copy) {
            assert_ne!(&copy, step, "{detail}");
            copies.push((detail, copy));
        }
    };

    // The actions and the name of the technique.
    for index in 0..step.actions.len() {
        spoil(format!("action {index} left out"), &|copy| {
            copy.actions.remove(index);
            true
        });
        spoil(format!("action {index} with the other hand"), &|copy| {
            copy.actions[index] = flipped(copy.actions[index]);
            true
        });
    }
    spoil("another technique".to_owned(), &|copy| {
        let rung = Technique::LADDER.iter().position(|&t| t == copy.technique);
        copy.technique = Technique::LADDER[(rung.unwrap_or(0) + 1) % Technique::LADDER.len()];
        true
    });

    // The hand of the reason.
    spoil("the other hand in the reason".to_owned(), &|copy| {
        match &mut copy.reason {
            Reason::Pair { hand, .. }
            | Reason::Sandwich { hand, .. }
            | Reason::Sign { hand, .. }
            | Reason::QuotaFull { hand, .. }
            | Reason::EqualPairCapped { hand, .. }
            | Reason::EqualPairQuota { hand, .. }
            | Reason::CrossPairCount { hand, .. }
            | Reason::LastOne { hand, .. }
            | Reason::LastPair { hand, .. }
            | Reason::GroupCount { hand, .. }
            | Reason::BalancedBlock { hand, .. }
            | Reason::WhatIf { assumed: hand, .. } => *hand = other(*hand),
            Reason::LineEnumeration { .. } | Reason::Rectangle { .. } => return false,
            reason => panic!("the two-hand game has no such reason: {reason:?}"),
        }
        true
    });
    // A placed cell of the premise less.
    spoil(
        "a counted cell left out".to_owned(),
        &|copy| match &mut copy.reason {
            Reason::QuotaFull { cells, .. }
            | Reason::EqualPairQuota { cells, .. }
            | Reason::CrossPairCount { cells, .. }
            | Reason::LastOne { cells, .. }
            | Reason::LastPair { cells, .. }
            | Reason::GroupCount { cells, .. }
            | Reason::BalancedBlock { cells, .. } => cells.pop().is_some(),
            _ => false,
        },
    );
    // The other parts of the premise.
    spoil("a cell of the premise moved".to_owned(), &|copy| {
        match &mut copy.reason {
            Reason::Pair { line, cells, .. } | Reason::Sandwich { line, cells, .. } => {
                match behind(*line, cells[1], n) {
                    Some(cell) => cells[1] = cell,
                    None => return false,
                }
            }
            Reason::EqualPairCapped { edge, cap, .. } => *cap = edge.first(),
            Reason::GroupCount { capped, .. } => match capped.first_mut() {
                Some(pair) => pair.cap = pair.cells[0],
                None => return false,
            },
            Reason::Sign { edge, from, .. } => {
                *from = if *from == edge.first() {
                    edge.second()
                } else {
                    edge.first()
                };
            }
            _ => return false,
        }
        true
    });
    spoil("another sign".to_owned(), &|copy| {
        let Reason::Sign { sign, .. } = &mut copy.reason else {
            return false;
        };
        *sign = if *sign == Sign::Same {
            Sign::Differ
        } else {
            Sign::Same
        };
        true
    });
    spoil(
        "a pair or a block left out".to_owned(),
        &|copy| match &mut copy.reason {
            Reason::CrossPairCount { pairs, .. } | Reason::GroupCount { pairs, .. } => {
                pairs.pop().is_some()
            }
            Reason::BalancedBlock { blocks, .. } => blocks.pop().is_some(),
            _ => false,
        },
    );
    spoil("a capped pair left out".to_owned(), &|copy| {
        let Reason::GroupCount { capped, .. } = &mut copy.reason else {
            return false;
        };
        capped.pop().is_some()
    });
    spoil("a cell of a capped pair moved".to_owned(), &|copy| {
        let Reason::GroupCount { capped, .. } = &mut copy.reason else {
            return false;
        };
        let pair = capped.last_mut();
        pair.map(|pair| pair.cells[1] = pair.cap).is_some()
    });
    spoil("a triple left out".to_owned(), &|copy| {
        let Reason::GroupCount { triples, .. } = &mut copy.reason else {
            return false;
        };
        triples.pop().is_some()
    });
    spoil("a witness that is not broken".to_owned(), &|copy| {
        let Reason::LastPair { edge, witness, .. } = &mut copy.reason else {
            return false;
        };
        // Both ends of the pair hold the same hand, so its own sign is
        // kept.
        *witness = Witness::Sign { edge: *edge };
        true
    });
    spoil("a blocked cell listed as free".to_owned(), &|copy| {
        let Reason::LastOne { blocked, free, .. } = &mut copy.reason else {
            return false;
        };
        let cell = blocked.remove(0).cell;
        free.push(cell);
        free.sort();
        true
    });
    spoil("a free cell left out".to_owned(), &|copy| {
        let Reason::LastOne { free, .. } = &mut copy.reason else {
            return false;
        };
        free.pop().is_some()
    });
    spoil(
        "a completion left out".to_owned(),
        &|copy| match &mut copy.reason {
            Reason::LineEnumeration { completions, .. } | Reason::Rectangle { completions, .. } => {
                completions.pop().is_some()
            }
            _ => false,
        },
    );
    spoil("a completion too many in the count".to_owned(), &|copy| {
        match &mut copy.reason {
            Reason::LineEnumeration { total, .. } | Reason::Rectangle { total, .. } => *total += 1,
            _ => return false,
        }
        true
    });

    // The cells and the sides of a rectangle.
    spoil("the other relation of the two cells".to_owned(), &|copy| {
        let Reason::Rectangle { relation, .. } = &mut copy.reason else {
            return false;
        };
        *relation = turned(*relation);
        true
    });
    spoil("the two cells swapped".to_owned(), &|copy| {
        let Reason::Rectangle { cells, .. } = &mut copy.reason else {
            return false;
        };
        cells.reverse();
        true
    });
    spoil("the sides in the other order".to_owned(), &|copy| {
        let Some(sides) = sides_of(copy) else {
            return false;
        };
        sides.reverse();
        true
    });
    for index in 0..3 {
        spoil(format!("the other relation of side {index}"), &|copy| {
            let Some(sides) = sides_of(copy) else {
                return false;
            };
            sides[index].relation = turned(sides[index].relation);
            true
        });
        spoil(format!("side {index} the other way round"), &|copy| {
            let Some(sides) = sides_of(copy) else {
                return false;
            };
            sides[index].cells.reverse();
            true
        });
        // Another kind of link never holds for the same two cells with the
        // edge of this one: the ends of a pair are the two cells that a sign
        // joins, and a list that is not complete is none.
        spoil(format!("another link of side {index}"), &|copy| {
            let Some(sides) = sides_of(copy) else {
                return false;
            };
            let why = &mut sides[index].why;
            *why = match why.clone() {
                Link::Sign { edge } => Link::EqualPair { edge },
                Link::EqualPair { edge } => Link::Sign { edge },
                Link::Count { line, .. } | Link::List { line, .. } => Link::List {
                    line,
                    total: 0,
                    completions: vec![],
                },
            };
            true
        });
        spoil(
            format!("the link of side {index} without its last part"),
            &|copy| match sides_of(copy).map(|sides| &mut sides[index].why) {
                Some(Link::Count { pairs, .. }) => pairs.pop().is_some(),
                Some(Link::List { completions, .. }) => completions.pop().is_some(),
                _ => false,
            },
        );
        spoil(
            format!("a completion too many in the count of side {index}"),
            &|copy| match sides_of(copy).map(|sides| &mut sides[index].why) {
                Some(Link::List { total, .. }) => {
                    *total += 1;
                    true
                }
                _ => false,
            },
        );
    }

    // The chain of a what-if.
    if let Reason::WhatIf { chain, .. } = &step.reason {
        for index in 0..chain.len() {
            spoil(format!("move {index} of the chain left out"), &|copy| {
                let Reason::WhatIf { chain, .. } = &mut copy.reason else {
                    return false;
                };
                if shown_by_a_later_witness(chain, index) {
                    return false;
                }
                chain.remove(index);
                true
            });
            spoil(
                format!("move {index} of the chain with the other hand"),
                &|copy| {
                    let Reason::WhatIf { chain, .. } = &mut copy.reason else {
                        return false;
                    };
                    chain[index].action = flipped(chain[index].action);
                    true
                },
            );
            spoil(
                format!("moves {index} and {} of the chain swapped", index + 1),
                &|copy| {
                    let Reason::WhatIf { chain, .. } = &mut copy.reason else {
                        return false;
                    };
                    let same_round = chain
                        .get(index + 1)
                        .is_some_and(|next| next.round == chain[index].round);
                    if same_round {
                        chain.swap(index, index + 1);
                    }
                    same_round
                },
            );
        }
    }
    copies
}

/// Follows the solver from the board `start` of `puzzle` for as long as it
/// finds a step. Every action has to put the hand of `solution` into an
/// empty cell, and every step has to pass the reader of the certificates.
/// With `spoil`, the reader also has to refuse every copy of a step that
/// is wrong in one detail. Returns the last board.
fn follow(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    start: &Grid,
    spoil: bool,
    seen: &mut Seen,
) -> Grid {
    let config = solver.config();
    let mut placed = start.clone();
    seen.boards += 1;
    while let Some(step) = solver.next_step(puzzle, &placed).unwrap() {
        let context = || format!("{step:#?}\non {placed:?}\nof\n{puzzle}");
        if let Err(error) = verify_step(puzzle, &placed, &step, &config) {
            panic!("the reader refuses a step: {error}\n{}", context());
        }
        if spoil {
            for (detail, copy) in spoiled(&step, puzzle.size()) {
                assert!(
                    verify_step(puzzle, &placed, &copy, &config).is_err(),
                    "the reader accepts a step with {detail}:\n{copy:#?}\nmade from {}",
                    context()
                );
                seen.refused += 1;
            }
        }
        Seen::count(&mut seen.steps, step.technique);
        if let Reason::WhatIf { chain, .. } = &step.reason {
            seen.longest = seen.longest.max(deductions(chain).count());
            for link in chain {
                Seen::count(&mut seen.links, technique_of(&link.reason));
            }
        }
        for action in &step.actions {
            let Action::Place { cell, hand } = *action else {
                panic!("the two-hand game has no notes\n{}", context());
            };
            assert_eq!(hand, solution.get(cell), "{}", context());
            assert_eq!(placed.get(cell), None, "{}", context());
        }
        for action in &step.actions {
            placed.set(action.cell(), Some(action.hand()));
        }
    }
    placed
}

/// The givens of `puzzle` and, with a chance of `percent` in a hundred
/// each, the hands of the other cells of `solution`.
fn entered(rng: &mut Lcg, puzzle: &Puzzle, solution: &Solution, percent: usize) -> Grid {
    let mut placed = puzzle.givens().clone();
    for (cell, hand) in solution.iter() {
        if rng.chance(percent) {
            placed.set(cell, Some(hand));
        }
    }
    placed
}

/// Follows the solver on generated puzzles: for every size of `sizes`, on
/// that many puzzles of each style, from the givens and from `boards`
/// boards with a part of the solution. With `spoil`, the reader also sees
/// wrong copies of every step from the givens.
fn sweep(sizes: &[(u8, u64)], boards: usize, spoil: bool) -> Seen {
    let solver = LogicSolver::default();
    let mut rng = Lcg::new(41);
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        for (number, style) in (0..).zip(Style::ALL) {
            for seed in 0..puzzles {
                // Another style gets other boards, not only other clues.
                let seed = 1_000_000 * number + seed;
                let (puzzle, solution) = &styled_puzzle(seed, size, style);
                let givens = puzzle.givens();
                let last = follow(&solver, puzzle, solution, givens, spoil, &mut seen);
                seen.puzzles += 1;
                seen.solved += usize::from(last.is_full());
                for _ in 0..boards {
                    let percent = rng.below(90);
                    let start = entered(&mut rng, puzzle, solution, percent);
                    follow(&solver, puzzle, solution, &start, false, &mut seen);
                }
            }
        }
    }
    seen
}

#[test]
fn every_step_agrees_with_the_solution_and_passes_the_reader() {
    let seen = sweep(&[(4, 10), (6, 20), (8, 2)], 2, false);
    assert_eq!((seen.puzzles, seen.boards), (96, 288));
    // The sample is large enough to mean something: most puzzles are
    // solved, and the reader has seen steps of every tier and chains.
    assert!(2 * seen.solved > seen.puzzles, "{seen:?}");
    assert!(seen.steps.iter().sum::<usize>() > 2_000, "{seen:?}");
    assert!(seen.steps[..8].iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.steps[12..].iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.links.iter().sum::<usize>() > 100, "{seen:?}");
}

#[test]
fn the_reader_refuses_every_step_with_one_wrong_detail() {
    // A reader who accepted everything would pass the test above. This
    // one shows it the same steps with a single change each: an action or
    // a move of a chain less, another hand, a premise that is not there.
    let seen = sweep(&[(4, 6), (6, 12), (8, 1)], 0, true);
    assert!(
        seen.refused > 5 * seen.steps.iter().sum::<usize>(),
        "{seen:?}"
    );
    assert!(seen.links.iter().sum::<usize>() > 50, "{seen:?}");
    assert!(seen.steps[12] > 10, "{seen:?}");
}

#[test]
#[ignore = "follows the solver on 1,350 puzzles; run it in release mode"]
fn every_step_of_a_large_sample_agrees_with_the_solution_and_passes_the_reader() {
    let seen = sweep(&[(4, 100), (6, 300), (8, 50)], 4, true);
    println!("{seen:#?}");
    assert_eq!((seen.puzzles, seen.boards), (1_350, 6_750));
    // Every technique makes a step, and every technique that a chain may
    // use is used in one.
    assert!(seen.steps.iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.links[..9].iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.links[9..].iter().all(|&count| count == 0), "{seen:?}");
    assert!(seen.longest > 4, "{seen:?}");
}
