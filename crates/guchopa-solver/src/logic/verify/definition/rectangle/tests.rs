//! The scan of the solver against the definition: the links of every two
//! cells of a line, and the instances of whole boards.
//!
//! The lines and the boards include some that no solution completes. A solver
//! meets those on a board with a mistake.

use std::ops::ControlFlow;

use guchopa_core::{Edge, Grid, Hands, Rules, Signs};

use super::*;
use crate::logic::rectangle::{Known, scan};
use crate::logic::state::State;
use crate::logic::step::Action;
use crate::logic::{LogicSolver, verify};
use crate::testing::{Lcg, cut, full_board, minimal_puzzle};

/// How often each kind of link was seen, in the order in which the kinds are
/// tried.
type Kinds = [usize; 4];

fn kind(link: &Link) -> usize {
    match link {
        Link::Sign { .. } => 0,
        Link::EqualPair { .. } => 1,
        Link::Count { .. } => 2,
        Link::List { .. } => 3,
    }
}

/// Compares the links of `line` on the board that the givens of `puzzle` make,
/// for a solver that lists at most `most` completions, and counts them.
fn compare_links(puzzle: &Puzzle, line: Line, most: usize, kinds: &mut Kinds) {
    let n = puzzle.size();
    let placed = puzzle.givens();
    let view = View::read(puzzle, placed, line).unwrap();
    let ways = view.completions();
    let seen = Seen { view, ways };
    let known = Known::of(State::new(puzzle, placed).view(line), most);
    for x in 0..n {
        for y in 0..n {
            let cells = [line.cell(x), line.cell(y)];
            let is_open = x != y && cells.iter().all(|&cell| placed.get(cell).is_none());
            let expected = is_open.then(|| link(&seen, cells, most)).flatten();
            let expected = expected.map(|(relation, why)| {
                kinds[kind(&why)] += 1;
                Side {
                    cells,
                    relation,
                    why,
                }
            });
            assert_eq!(known.side([x, y]), expected, "{x} and {y} in\n{puzzle}");
        }
    }
}

/// Compares the links of every `stride`-th line of size `n`, counted through
/// all ways to fill and to sign it, as a row and as a column in turn.
fn compare_lines(n: u8, stride: usize) -> Kinds {
    let cells = 3_usize.pow(u32::from(n));
    let signs = 3_usize.pow(u32::from(n) - 1);
    let mut kinds = Kinds::default();
    for (index, number) in (0..cells * signs).step_by(stride).enumerate() {
        let line = if index % 2 == 0 {
            Line::Row(n / 2)
        } else {
            Line::Col(n / 2 - 1)
        };
        let (mut givens, mut edges) = (Grid::new(n), Signs::new(n));
        let (mut filled, mut signed) = (number % cells, number / cells);
        for cell in line.cells(n) {
            givens.set(
                cell,
                [None, Some(Hand::Rock), Some(Hand::Paper)][filled % 3],
            );
            filled /= 3;
        }
        for edge in line.edges(n) {
            edges.set(
                edge,
                [None, Some(Sign::Same), Some(Sign::Differ)][signed % 3],
            );
            signed /= 3;
        }
        let rules = Rules { hands: Hands::Two };
        let puzzle = Puzzle::new(rules, givens, edges).unwrap();
        let most = [3, 1, 6][index % 3];
        compare_links(&puzzle, line, most, &mut kinds);
    }
    kinds
}

#[test]
fn the_links_of_a_line_are_those_of_the_definition() {
    for (n, stride) in [(4, 1), (6, 41)] {
        let kinds = compare_lines(n, stride);
        assert!(kinds.iter().all(|&count| count > 100), "{n}: {kinds:?}");
    }
}

#[test]
#[ignore = "reads 445,000 lines; run it in release mode"]
fn the_links_of_every_line_of_six_cells_are_those_of_the_definition() {
    for (n, stride) in [(6, 1), (8, 97), (10, 9_973), (12, 1_000_003)] {
        let kinds = compare_lines(n, stride);
        println!("{n} cells: links {kinds:?}");
        assert!(kinds.iter().all(|&count| count > 1_000), "{n}: {kinds:?}");
    }
}

/// What the comparisons on whole boards have seen.
#[derive(Debug, Default)]
struct Tally {
    boards: usize,
    instances: usize,
    /// The boards with more than five instances.
    rich: usize,
    /// The instances in a line with more ways than a step may list that fill
    /// nothing but cells on which all of these agree.
    agreed: usize,
    /// The links of the sides of the instances.
    kinds: Kinds,
}

/// Compares the whole list of the instances on the board `placed` of
/// `puzzle`, for solvers that list different numbers of completions.
fn compare_boards(puzzle: &Puzzle, placed: &Grid, tally: &mut Tally) {
    let state = State::new(puzzle, placed);
    for max_completions in [3, 1, 5] {
        let config = LogicConfig {
            max_completions,
            ..LogicConfig::default()
        };
        let most = usize::from(max_completions);
        let mut found = Vec::new();
        let flow = scan(&state, most, &mut |rectangle| {
            found.push(rectangle.step(&state, most));
            ControlFlow::Continue(())
        });
        assert!(flow.is_continue());
        let expected: Vec<Step> = rectangles(puzzle, placed, &config).collect();
        assert_eq!(
            found, expected,
            "{max_completions} on\n{puzzle}\n{placed:?}"
        );
        for step in &expected {
            assert_eq!(verify::verify_step(puzzle, placed, step, &config), Ok(()));
            if let Reason::Rectangle { line, sides, .. } = &step.reason {
                for side in sides {
                    tally.kinds[kind(&side.why)] += 1;
                }
                let view = View::read(puzzle, placed, *line).unwrap();
                let ways = view.completions();
                let agree = |action: &Action| {
                    let pos = view.position(action.cell()).unwrap();
                    ways.iter().all(|way| way[pos] == action.hand())
                };
                let agreed = ways.len() > most && step.actions.iter().all(agree);
                tally.agreed += usize::from(agreed);
            }
        }
        tally.instances += expected.len();
        tally.rich += usize::from(expected.len() > 5);
    }
    tally.boards += 1;
}

/// Compares `boards` boards of size `n` that show a part of a full board, with
/// up to `mistakes` wrong hands and as many wrong signs.
fn compare_parts(rng: &mut Lcg, n: u8, boards: usize, mistakes: usize, tally: &mut Tally) {
    for _ in 0..boards {
        let solution = full_board(rng, n);
        let (givens, signs) = (rng.below(50), rng.below(100));
        let mut puzzle = cut(rng, &solution, givens, signs);
        for _ in 0..rng.below(mistakes + 1) {
            let cell = Cell::from_index(rng.below(Cell::count(n)), n);
            let hand = [Hand::Rock, Hand::Paper][rng.below(2)];
            puzzle.set_given(cell, Some(hand)).unwrap();
            let edge = Edge::from_index(rng.below(Edge::count(n)), n);
            let sign = [Sign::Same, Sign::Differ][rng.below(2)];
            puzzle.set_sign(edge, Some(sign)).unwrap();
        }
        compare_boards(&puzzle, puzzle.givens(), tally);
    }
}

/// Compares every board on a way through a puzzle of size `n` from which no
/// clue can be removed: that of the solver or, in `percent` of a hundred steps
/// and wherever the solver has none, that of a player who fills any empty cell
/// with the hand of the solution.
fn compare_way(rng: &mut Lcg, n: u8, percent: usize, tally: &mut Tally) {
    let solution = full_board(rng, n);
    let puzzle = minimal_puzzle(rng, &solution);
    let mut placed = puzzle.givens().clone();
    loop {
        let open: Vec<Cell> = Cell::all(n)
            .filter(|&cell| placed.get(cell).is_none())
            .collect();
        if open.is_empty() {
            return;
        }
        compare_boards(&puzzle, &placed, tally);
        let step = LogicSolver::default().next_step(&puzzle, &placed).unwrap();
        match step {
            Some(step) if !rng.chance(percent) => {
                for action in &step.actions {
                    placed.set(action.cell(), Some(action.hand()));
                }
            }
            _ => {
                let cell = open[rng.below(open.len())];
                placed.set(cell, Some(solution.get(cell)));
            }
        }
    }
}

#[test]
fn the_scan_finds_the_instances_of_the_definition_on_any_board() {
    let mut rng = Lcg(81);
    for mistakes in [0, 3] {
        let mut tally = Tally::default();
        for (n, boards) in [(4, 60), (6, 25), (8, 3)] {
            compare_parts(&mut rng, n, boards, mistakes, &mut tally);
        }
        assert!(tally.instances > 100 && tally.rich > 5, "{tally:?}");
        assert!(tally.kinds.iter().all(|&count| count > 10), "{tally:?}");
    }
}

#[test]
fn the_scan_finds_the_instances_of_the_definition_on_the_way_through_a_puzzle() {
    let mut rng = Lcg(82);
    let mut tally = Tally::default();
    for n in [4, 4, 6, 6] {
        compare_way(&mut rng, n, 0, &mut tally);
    }
    assert!(tally.instances > 20, "{tally:?}");
}

#[test]
fn the_scan_finds_the_instances_of_the_definition_after_entries_of_a_player() {
    // Entries take ways of a line away until those that are left agree on a
    // cell, and they can still be more than a step may list.
    let mut rng = Lcg(110);
    let mut tally = Tally::default();
    for n in [4, 6, 6, 8] {
        compare_way(&mut rng, n, 30, &mut tally);
    }
    assert!(tally.instances > 20 && tally.agreed > 5, "{tally:?}");
}

#[test]
#[ignore = "lists the instances of some thousand boards; run it in release mode"]
fn the_scan_finds_the_instances_of_the_definition_on_many_boards() {
    let mut rng = Lcg(83);
    for mistakes in [0, 5] {
        let mut tally = Tally::default();
        for (n, boards) in [(4, 2_000), (6, 1_000), (8, 300), (10, 60), (12, 10)] {
            compare_parts(&mut rng, n, boards, mistakes, &mut tally);
        }
        println!("up to {mistakes} mistakes: {tally:?}");
        assert!(tally.kinds.iter().all(|&count| count > 1_000), "{tally:?}");
        assert!(tally.rich > 1_000, "{tally:?}");
    }
    let mut tally = Tally::default();
    for (n, puzzles) in [(4, 100), (6, 50), (8, 20), (10, 3)] {
        for _ in 0..puzzles {
            compare_way(&mut rng, n, 0, &mut tally);
        }
    }
    println!("on the way through puzzles: {tally:?}");
    assert!(tally.instances > 1_000, "{tally:?}");
    let mut tally = Tally::default();
    for (n, puzzles) in [(4, 60), (6, 60), (8, 120), (10, 10), (12, 3)] {
        for _ in 0..puzzles {
            compare_way(&mut rng, n, 30, &mut tally);
        }
    }
    println!("after entries of a player: {tally:?}");
    assert!(tally.agreed > 50, "{tally:?}");
}

/// With rock and paper alone the first row has three ways, the relation of its
/// second and its third cell leaves two, and both have a rock in the fifth. With
/// scissors in play the fifth cell can hold paper.
#[test]
#[should_panic(expected = "a rectangle is a technique of the two-hand game")]
fn a_board_of_three_hands_is_refused() {
    let puzzle: Puzzle = "
        hands=3
        +-------------+
        | S . . S . P |
        |   x x       |
        | . .x. . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+"
        .parse()
        .expect("the text draws a puzzle");
    let _ = rectangles(&puzzle, puzzle.givens(), &LogicConfig::default());
}
