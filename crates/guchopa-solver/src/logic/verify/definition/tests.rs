//! The scans of the solver against the definition, line by line.
//!
//! The first step on a board shows the first instance only. Here every
//! instance of every technique is compared, in the order of its scan, on
//! every line of a small board: every way to leave a cell empty or to put
//! one of the two hands into it, with every way to put signs between the
//! cells. Lines that break a rule are among them; a solver meets those on
//! a board with a mistake.
//!
//! The what-if is compared in the same way: for every assumption on a
//! board, the search of the solver has to find the chain of the
//! definition, whether or not a cheaper technique applies on the board,
//! and also on a board with a mistake.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Grid, Hand, Hands, Line, Puzzle, Rules, Sign, Signs, Violation};

use super::{HANDS, IN_LINE, instances_in, refute, shortest};
use crate::logic::chain::Search;
use crate::logic::state::State;
use crate::logic::step::{Action, Contradiction, Reason, Step, Technique};
use crate::logic::techniques::scan_line;
use crate::logic::{LogicSolver, verify::verify_reason};
use crate::testing::{Lcg, cut, full_board, minimal_puzzle};

/// The puzzle of size `n` whose line `line` holds the cells and the signs
/// that the digits of `cells` and of `signs` name in base three, the first
/// position in the lowest digit: nothing, rock or paper for a cell, and
/// nothing, `=` or `x` for a slot. The rest of the board is empty.
fn board(n: u8, line: Line, mut cells: usize, mut signs: usize) -> Puzzle {
    let mut givens = Grid::new(n);
    let mut edges = Signs::new(n);
    for pos in 0..n {
        let hand = [None, Some(Hand::Rock), Some(Hand::Paper)][cells % 3];
        givens.set(line.cell(pos), hand);
        cells /= 3;
        if pos + 1 < n {
            let sign = [None, Some(Sign::Same), Some(Sign::Differ)][signs % 3];
            edges.set(line.edge(pos), sign);
            signs /= 3;
        }
    }
    let rules = Rules { hands: Hands::Two };
    Puzzle::new(rules, givens, edges).expect("a size of the game")
}

/// The number of instances of every technique of [`IN_LINE`].
type Tally = [usize; IN_LINE.len()];

/// The count of `technique` in `tally`.
fn count(tally: &Tally, technique: Technique) -> usize {
    let rung = IN_LINE.iter().position(|&listed| listed == technique);
    tally[rung.expect("a technique of one line")]
}

/// Compares the scans of the solver with the definition in `line` of the
/// board that the givens of `puzzle` make, for a solver that lists at most
/// `max_completions` completions. Adds the number of instances of every
/// technique to `tally`.
fn compare(puzzle: &Puzzle, line: Line, max_completions: u8, tally: &mut Tally) {
    let placed = puzzle.givens();
    let state = State::new(puzzle, placed);
    let view = state.view(line);
    for (rung, technique) in IN_LINE.into_iter().enumerate() {
        let mut found: Vec<Step> = Vec::new();
        let flow = scan_line(
            technique,
            &view,
            usize::from(max_completions),
            &mut |instance| {
                found.push(instance.step());
                ControlFlow::Continue(())
            },
        );
        assert!(flow.is_continue());
        let expected: Vec<Step> = instances_in(puzzle, placed, line, technique, max_completions)
            .into_iter()
            .map(|(reason, actions)| Step {
                technique,
                actions,
                reason,
            })
            .collect();
        assert_eq!(found, expected, "{technique} in {line:?} of\n{puzzle}");
        tally[rung] += found.len();
    }
}

/// Compares the solver with the definition on every `stride`-th line of
/// size `n`, counted through all cells and signs, as a row and as a column
/// in turn. Returns the number of lines and the instances by technique.
fn compare_lines(n: u8, stride: usize) -> (usize, Tally) {
    let cells = 3_usize.pow(u32::from(n));
    let signs = 3_usize.pow(u32::from(n) - 1);
    let mut tally = Tally::default();
    let mut lines = 0;
    for number in (0..cells * signs).step_by(stride) {
        // A line in the middle of the board, so that a mix-up of rows and
        // columns or of the two ends of the board would show.
        let line = if lines % 2 == 0 {
            Line::Row(n / 2)
        } else {
            Line::Col(n / 2 - 1)
        };
        let puzzle = board(n, line, number % cells, number / cells);
        // The completions of most lines fit under the first cap, and those
        // of few lines under the second.
        let max_completions = if lines % 3 == 0 { 2 } else { 8 };
        compare(&puzzle, line, max_completions, &mut tally);
        lines += 1;
    }
    (lines, tally)
}

#[test]
fn the_scans_find_the_instances_of_the_definition_in_every_line_of_four_cells() {
    let (lines, tally) = compare_lines(4, 1);
    assert_eq!(lines, 81 * 27);
    // A block and a cell beside it need a longer line, and so do a group
    // that is no pair of `x`, a cell with the hand and a cell beside them.
    assert_eq!(count(&tally, Technique::BalancedBlock), 0);
    assert_eq!(count(&tally, Technique::GroupCount), 0);
    // `cross-pair-count` needs a pair, one cell with the hand and one empty
    // cell. With the hand at an end of the line, one of the two slots
    // between the three empty cells carries `x`, which five of their nine
    // signs do, whatever the third slot carries; with the hand in between,
    // the slot between the two empty neighbours carries `x`. That makes
    // 15 + 9 + 9 + 15 lines for each hand.
    assert_eq!(count(&tally, Technique::CrossPairCount), 96);
    for technique in IN_LINE {
        let pinned = matches!(
            technique,
            Technique::CrossPairCount | Technique::GroupCount | Technique::BalancedBlock
        );
        assert!(pinned || count(&tally, technique) > 100, "{tally:?}");
    }
}

#[test]
fn the_scans_find_the_instances_of_the_definition_in_lines_of_six_cells() {
    let (lines, tally) = compare_lines(6, 41);
    assert_eq!(lines, 4_321);
    assert!(tally.iter().all(|&count| count > 10), "{tally:?}");
}

#[test]
#[ignore = "reads 441,615 lines; run it in release mode"]
fn the_scans_find_the_instances_of_the_definition_in_every_line_of_six_cells() {
    let (lines, tally) = compare_lines(6, 1);
    println!("six cells: {lines} lines, instances {tally:?}");
    assert_eq!(lines, 729 * 243);
    let (lines, tally) = compare_lines(8, 97);
    println!("eight cells: {lines} lines, instances {tally:?}");
    assert_eq!(lines, 147_927);
    let (lines, tally) = compare_lines(10, 9_973);
    println!("ten cells: {lines} lines, instances {tally:?}");
    assert_eq!(lines, 116_541);
}

/// What the comparisons of the what-if have seen.
#[derive(Debug, Default)]
struct Seen {
    /// The boards, those of them with a line that has three separate
    /// pairs of empty cells with an `x` between them, and the assumptions
    /// on the boards.
    boards: usize,
    crowded: usize,
    assumptions: usize,
    /// The assumptions that end in a contradiction, and those of them
    /// that need no forced move for it: the board breaks a rule as soon as
    /// the assumed hand is in its cell.
    refuted: usize,
    direct: usize,
    /// The longest chain.
    longest: usize,
}

/// Whether a line of the board has three pairs of empty cells with an
/// `x` between them that share no cell. On such a board the search may
/// not give an assumption up early.
fn is_crowded(puzzle: &Puzzle, placed: &Grid) -> bool {
    let n = puzzle.size();
    Line::all(n).any(|line| {
        let is_pair = |pos: u8| {
            let empty = |pos| placed.get(line.cell(pos)).is_none();
            puzzle.signs().get(line.edge(pos)) == Some(Sign::Differ) && empty(pos) && empty(pos + 1)
        };
        // The first pair that begins behind the pair before it: no choice
        // of pairs has more of them.
        let (mut pairs, mut pos) = (0, 0);
        while pos + 1 < n {
            if is_pair(pos) {
                pairs += 1;
                pos += 2;
            } else {
                pos += 1;
            }
        }
        pairs >= 3
    })
}

/// Compares the search of the solver with the definition on the board
/// `placed` of `puzzle`: the chain of every assumption, and the what-if of
/// the board for chains of any length and under a few limits.
fn compare_what_ifs(puzzle: &Puzzle, placed: &Grid, seen: &mut Seen) {
    let state = State::new(puzzle, placed);
    let mut search = Search::new(puzzle);
    seen.boards += 1;
    seen.crowded += usize::from(is_crowded(puzzle, placed));
    for cell in Cell::all(puzzle.size()) {
        if placed.get(cell).is_some() {
            continue;
        }
        for (assumed, rest) in HANDS {
            let expected = refute(puzzle, placed, cell, assumed);
            let found = search.explain(&state, cell, assumed);
            let context = || format!("{assumed} in {cell:?}\n{puzzle}\n{placed:?}");
            seen.assumptions += 1;
            let Some((length, reason)) = expected else {
                assert_eq!(found, None, "{}", context());
                continue;
            };
            assert_eq!(found.as_ref(), Some(&reason), "{}", context());
            // What the definition gives is a certificate.
            let actions = [Action::Place { cell, hand: rest }];
            if let Err(error) = verify_reason(puzzle, placed, &actions, &reason) {
                panic!("{error}\n{reason:?}\n{}", context());
            }
            seen.refuted += 1;
            seen.direct += usize::from(length == 0);
            seen.longest = seen.longest.max(length);
        }
    }

    let expected = shortest(puzzle, placed);
    for limit in [usize::MAX - 1, 12, 4, 1, 0] {
        let found = search.shortest(&state, limit).map(|refutation| {
            let hand = if refutation.assumed == Hand::Rock {
                Hand::Paper
            } else {
                Hand::Rock
            };
            let cell = refutation.cell;
            let reason = search.reason(&state, &refutation);
            (
                refutation.length,
                vec![Action::Place { cell, hand }],
                reason,
            )
        });
        let within = expected.clone().filter(|(length, _, _)| *length <= limit);
        assert_eq!(found, within, "at most {limit}\n{puzzle}\n{placed:?}");
    }
}

/// Compares the search with the definition on `boards` boards of size `n`
/// that show a part of a full board and, with `mistakes`, a few cells with
/// the wrong hand.
fn compare_on_boards(rng: &mut Lcg, n: u8, boards: usize, mistakes: bool, seen: &mut Seen) {
    for _ in 0..boards {
        let solution = full_board(rng, n);
        let (givens, signs) = (rng.below(50), rng.below(70));
        let puzzle = cut(rng, &solution, givens, signs);
        let mut placed = puzzle.givens().clone();
        if mistakes {
            for _ in 0..1 + rng.below(3) {
                let cell = Cell::from_index(rng.below(Cell::count(n)), n);
                let wrong = if solution.get(cell) == Hand::Rock {
                    Hand::Paper
                } else {
                    Hand::Rock
                };
                placed.set(cell, Some(wrong));
            }
        }
        compare_what_ifs(&puzzle, &placed, seen);
    }
}

/// The number of deductions and of moves in the chain that the definition
/// gives for `assumed` in the cell in the given row and column of the
/// board that `text` draws. The search of the solver gives the same chain.
fn chain_of(text: &str, row: u8, col: u8, assumed: Hand) -> (usize, usize) {
    let puzzle: Puzzle = text.parse().expect("the text draws a board");
    let cell = Cell::new(row, col);
    let (length, reason) =
        refute(&puzzle, puzzle.givens(), cell, assumed).expect("the assumption is refuted");
    let state = State::new(&puzzle, puzzle.givens());
    let found = Search::new(&puzzle).explain(&state, cell, assumed);
    assert_eq!(found.as_ref(), Some(&reason));
    let Reason::WhatIf { chain, .. } = reason else {
        panic!("the reason of a what-if is a chain");
    };
    (length, chain.len())
}

#[test]
fn the_first_round_is_checked_even_without_an_instance() {
    // One cell is empty, and with a paper in it the board is full: no
    // technique has an instance, so the first round makes no move. The
    // definition looks at the end of that round like at the end of any
    // other, and the paper is the third in a row. The assumption is
    // refuted, and its chain has no deduction.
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
    // With the first cell of the last row empty as well, the first round
    // has a move that has nothing to do with the assumed hand: a paper
    // next to two rocks. A reading that gave an assumption up wherever a
    // round has no instance would refute the paper on this board and not
    // on the one above.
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
        line: Line::Row(0),
        start: 1,
        hand: Hand::Paper,
    };
    let expected = Reason::WhatIf {
        cell,
        assumed: Hand::Paper,
        chain: Vec::new(),
        contradiction: Contradiction::Rule { violation: triple },
    };
    for text in [alone, beside] {
        assert_eq!(chain_of(text, 0, 3, Hand::Paper), (0, 0), "{text}");
        let puzzle: Puzzle = text.parse().expect("the text draws a board");
        let placed = puzzle.givens();
        assert_eq!(
            refute(&puzzle, placed, cell, Hand::Paper),
            Some((0, expected.clone())),
            "{text}"
        );
        // It is a certificate for a reader who knows nothing of rounds.
        let actions = [Action::Place {
            cell,
            hand: Hand::Rock,
        }];
        assert_eq!(
            verify_reason(&puzzle, placed, &actions, &expected),
            Ok(()),
            "{text}"
        );
        // The rock is the hand of the solution. Nothing breaks, and where
        // the moves run out without a contradiction nothing is shown.
        assert_eq!(refute(&puzzle, placed, cell, Hand::Rock), None, "{text}");
        let state = State::new(&puzzle, placed);
        let found = Search::new(&puzzle).explain(&state, cell, Hand::Rock);
        assert_eq!(found, None, "{text}");
    }

    // The solver itself never asks: on a board that breaks no rule, a
    // hand that breaks one by itself is ruled out by a technique of a
    // line, here by the two papers next to the cell.
    for text in [alone, beside] {
        let puzzle: Puzzle = text.parse().expect("the text draws a board");
        let step = LogicSolver::default()
            .next_step(&puzzle, puzzle.givens())
            .expect("a puzzle of two hands")
            .expect("the board has a step");
        assert_eq!(step.technique, Technique::Pair, "{text}");
    }
}

#[test]
fn the_definition_counts_a_deduction_once_for_all_its_cells() {
    // A paper in the first cell of the second row fills the row with
    // papers: the three cells left are rocks, by one deduction. Two of
    // them are copied into the first row, where they are the third and the
    // fourth rock. That is one deduction for two cells and one for each
    // sign: three deductions, four moves. The second cell of the second
    // row is also a rock between two papers, by a technique that comes
    // first; a chain that named that reason for it would have four.
    let both = "
        +-------------+
        | R . . R . . |
        |   =     =   |
        | . . P . . P |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    assert_eq!(chain_of(both, 1, 0, Hand::Paper), (3, 4));

    // The third paper of the row leaves three rocks for the three cells
    // behind it: three in a row, by one deduction.
    let one = "
        +-------------+
        | . . . . P P |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    assert_eq!(chain_of(one, 0, 0, Hand::Paper), (1, 3));

    // A rock before three cells that hold one hand makes the first two of
    // them papers, as an equal pair next to a rock. The last two cannot
    // take the last two rocks of the row, because the cell before them
    // would be a paper then and break its sign: they are papers as well,
    // and the chain needs one of them for three papers in a row. Two
    // deductions, three moves.
    let two = "
        +-------------+
        | . . . . . . |
        |             |
        | . .=.=. . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    assert_eq!(chain_of(two, 1, 0, Hand::Rock), (2, 3));
}

#[test]
fn the_search_finds_the_chains_of_the_definition_on_any_board() {
    let mut rng = Lcg(71);
    let mut seen = Seen::default();
    for (n, boards) in [(4, 12), (6, 8), (8, 1)] {
        compare_on_boards(&mut rng, n, boards, false, &mut seen);
    }
    assert!(seen.refuted > 200 && seen.longest > 4, "{seen:?}");
}

#[test]
fn the_search_finds_the_chains_of_the_definition_on_boards_full_of_signs() {
    // With a sign on most edges and few hands, some lines have three
    // separate pairs of empty cells with an `x` between them.
    let mut rng = Lcg(75);
    let mut seen = Seen::default();
    for (n, boards) in [(6, 12), (8, 2)] {
        for _ in 0..boards {
            let solution = full_board(&mut rng, n);
            let (givens, signs) = (rng.below(10), 30 + rng.below(70));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            compare_what_ifs(&puzzle, puzzle.givens(), &mut seen);
        }
    }
    assert!(
        seen.crowded > 3 && seen.boards - seen.crowded > 3,
        "{seen:?}"
    );
    assert!(seen.refuted > 200, "{seen:?}");
}

#[test]
fn the_search_finds_the_chains_of_the_definition_on_boards_with_mistakes() {
    let mut rng = Lcg(72);
    let mut seen = Seen::default();
    for (n, boards) in [(4, 12), (6, 8), (8, 1)] {
        compare_on_boards(&mut rng, n, boards, true, &mut seen);
    }
    // On a board that breaks a rule, every assumption ends at once.
    assert!(seen.refuted > 400 && seen.direct > 200, "{seen:?}");
}

#[test]
fn the_search_finds_the_chains_of_the_definition_on_the_way_through_a_puzzle() {
    let solver = LogicSolver::default();
    let mut rng = Lcg(73);
    let mut seen = Seen::default();
    for n in [4, 6] {
        let solution = full_board(&mut rng, n);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        let mut placed = puzzle.givens().clone();
        while let Some(step) = solver.next_step(&puzzle, &placed).unwrap() {
            compare_what_ifs(&puzzle, &placed, &mut seen);
            for action in &step.actions {
                placed.set(action.cell(), Some(action.hand()));
            }
        }
    }
    assert!(seen.refuted > 300 && seen.longest > 12, "{seen:?}");
}

#[test]
#[ignore = "follows every assumption on 2,860 boards; run it in release mode"]
fn the_search_finds_the_chains_of_the_definition_on_many_boards() {
    let mut rng = Lcg(74);
    for mistakes in [false, true] {
        let mut seen = Seen::default();
        for (n, boards) in [(4, 400), (6, 800), (8, 200), (10, 30)] {
            compare_on_boards(&mut rng, n, boards, mistakes, &mut seen);
        }
        println!("mistakes {mistakes}: {seen:?}");
        assert_eq!(seen.boards, 1_430);
        assert!(seen.refuted > 10_000, "{seen:?}");
    }
}
