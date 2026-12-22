//! The comfort condition of the three-hand game against its definition,
//! written out plainly as in `comfort.rs` for the two-hand game: on every
//! board of a walk the complete list of the instances, the set of cells to
//! which each of them does something, and the first or the last instance
//! applied. For a part of the puzzles the list also comes from the definition
//! of each technique, without the code of the solver.
//!
//! The puzzles are those that a generator would make under the two lowest
//! caps, each of them again without one of its clues, which is what a removal
//! asks about, puzzles that are minimal for their one solution alone, and
//! full boards with a random part of their clues.

use std::collections::BTreeSet;

use guchopa_core::{Cell, Puzzle};
use guchopa_generator::Style;
use guchopa_solver::logic::verify::instances_with_marks;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Step};

use super::{Progress, full_board, minimal_puzzle, puzzle_within};
use crate::common::{Lcg, cut};

/// The default configuration with a cap on the tier.
fn capped(max_tier: Difficulty) -> LogicConfig {
    LogicConfig {
        max_tier,
        ..LogicConfig::default()
    }
}

/// The cells to which an instance does something.
fn cells(instance: &Step) -> BTreeSet<Cell> {
    let actions = instance.actions.iter();
    actions.map(|action| action.cell()).collect()
}

/// The instances of a board as the solver lists them and, if `defined`, as
/// the definition of each technique gives them, which has to be the same.
fn listed(puzzle: &Puzzle, board: &Progress, config: &LogicConfig, defined: bool) -> Vec<Step> {
    let Progress { placed, marks } = board;
    let solver = LogicSolver::new(*config);
    let found = solver.instances_with_marks(puzzle, placed, marks).unwrap();
    if defined {
        assert_eq!(found, instances_with_marks(puzzle, placed, marks, config));
    }
    found
}

/// The number of empty cells of a board.
fn empty(board: &Progress) -> usize {
    Cell::count(board.placed.size()) - board.placed.count()
}

/// Whether the walk that applies the instance of `pick` on every board fills
/// the board, or else the board that has no instance or is a bottleneck.
fn walk(
    puzzle: &Puzzle,
    config: &LogicConfig,
    defined: bool,
    pick: fn(&[Step]) -> &Step,
) -> Result<(), Progress> {
    let mut board = Progress::new(puzzle.givens());
    loop {
        if board.placed.is_full() {
            return Ok(());
        }
        let found = listed(puzzle, &board, config, defined);
        let one_place = found.iter().all(|step| cells(step) == cells(&found[0]));
        if found.is_empty() || empty(&board) >= 2 && one_place {
            return Err(board);
        }
        board.apply(pick(&found));
    }
}

fn first(found: &[Step]) -> &Step {
    &found[0]
}

fn last(found: &[Step]) -> &Step {
    &found[found.len() - 1]
}

/// The three parts of the definition for a puzzle: whether the instances of
/// the givens have three cells or every empty one, and whether the walk of
/// the first instance and the walk of the last instance fill the board.
fn parts(puzzle: &Puzzle, config: &LogicConfig, defined: bool) -> [bool; 3] {
    let givens = Progress::new(puzzle.givens());
    let found = listed(puzzle, &givens, config, defined);
    let width: BTreeSet<Cell> = found.iter().flat_map(cells).collect();
    [
        width.len() >= empty(&givens).min(3),
        walk(puzzle, config, defined, first).is_ok(),
        walk(puzzle, config, defined, last).is_ok(),
    ]
}

/// How often each combination of the parts was seen under the caps easy and
/// medium.
type Tally = [usize; 8];

/// Holds the answer of the solver to the definition for `puzzle` under every
/// cap that has other techniques.
fn compare(puzzle: &Puzzle, defined: bool, tally: &mut Tally) {
    for max_tier in [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::Master,
    ] {
        let config = capped(max_tier);
        let solver = LogicSolver::new(config);
        let parts = parts(puzzle, &config, defined);
        let context = format!("{max_tier}, {parts:?}:\n{puzzle}");
        let all = parts == [true; 3];
        assert_eq!(solver.comfortable(puzzle), Ok(all), "{context}");
        if parts[1] {
            // The walk of the first instance is the path of the solver.
            assert_eq!(solver.solvable(puzzle), Ok(true), "{context}");
        }
        if max_tier <= Difficulty::Medium {
            let [wide, first, last] = parts.map(usize::from);
            tally[wide << 2 | first << 1 | last] += 1;
        }
    }
}

/// The puzzles that `puzzle` becomes without one of its clues.
fn with_a_clue_less(puzzle: &Puzzle) -> Vec<Puzzle> {
    let mut found = Vec::new();
    for (cell, _) in puzzle.givens().filled() {
        let mut fewer = puzzle.clone();
        fewer.remove_given(cell);
        found.push(fewer);
    }
    for (edge, _) in puzzle.signs().placed() {
        let mut fewer = puzzle.clone();
        fewer.remove_sign(edge);
        found.push(fewer);
    }
    found
}

/// Compares the answers for `puzzles` puzzles of size `n` of every style and
/// kind, and the lists of the definition as well for one in `stride`.
fn compare_many(rng: &mut Lcg, n: u8, puzzles: usize, stride: usize, tally: &mut Tally) {
    for style in Style::ALL {
        for number in 0..puzzles {
            let defined = number % stride == 0;
            for cap in [Difficulty::Easy, Difficulty::Medium] {
                let solution = full_board(rng, n);
                let puzzle = puzzle_within(rng, &solution, style, cap);
                compare(&puzzle, defined, tally);
                for fewer in with_a_clue_less(&puzzle) {
                    compare(&fewer, false, tally);
                }
            }
            let solution = full_board(rng, n);
            let blurred = [0, 40][number % 2];
            compare(
                &minimal_puzzle(rng, &solution, style, blurred),
                defined,
                tally,
            );
            for _ in 0..20 {
                let (givens, signs) = (15 + rng.below(80), rng.below(50));
                compare(&cut(rng, &solution, givens, signs), false, tally);
            }
        }
    }
}

#[test]
fn the_answer_is_the_one_of_the_definition() {
    let mut tally = [0; 8];
    compare_many(&mut Lcg::new(101), 6, 4, 4, &mut tally);
    // Comfortable puzzles and others. Those that fail on one part alone are
    // rare; the examples below have one of each.
    let [.., last, comfortable] = tally;
    assert!(last > 0 && comfortable > 100, "{tally:?}");
    assert!(tally[..6].iter().sum::<usize>() > 100, "{tally:?}");
}

#[test]
#[ignore = "slow without optimization: more and larger puzzles"]
fn the_answer_is_the_one_of_the_definition_on_many_puzzles() {
    let mut tally = [0; 8];
    let mut rng = Lcg::new(102);
    compare_many(&mut rng, 6, 150, 10, &mut tally);
    compare_many(&mut rng, 9, 15, 15, &mut tally);
    println!("{tally:?}");
    assert!(tally.iter().all(|&count| count > 0), "{tally:?}");
}

fn puzzle(text: &str) -> Puzzle {
    let text = format!("hands=3\n{text}");
    text.parse().expect("the text draws a puzzle")
}

/// The parts of the definition for `puzzle` under the lowest cap, after a
/// check that the solver gives the answer that they add up to.
fn easy_parts(puzzle: &Puzzle) -> [bool; 3] {
    let config = capped(Difficulty::Easy);
    let parts = parts(puzzle, &config, true);
    let answer = LogicSolver::new(config).comfortable(puzzle);
    assert_eq!(answer, Ok(parts == [true; 3]), "{parts:?}");
    parts
}

#[test]
fn a_comfortable_puzzle() {
    let puzzle = puzzle(
        "+-------------+
         | .<. . . .<. |
         |             |
         | .=. . . .=. |
         |             |
         | . .>R . . . |
         |       =     |
         | . . R R . . |
         |           ^ |
         | . .=S . . . |
         |             |
         | . P . . . S |
         +-------------+",
    );
    assert_eq!(easy_parts(&puzzle), [true, true, true]);
}

#[test]
fn a_puzzle_can_fail_on_the_width_of_its_givens_only() {
    // The signs give two cells, one of them twice, and nothing else is to be
    // seen yet, where three cells are asked for.
    let puzzle = puzzle(
        "+-------------+
         | . . R P<S R |
         |       v     |
         | S P P R S R |
         |             |
         | R R S S P P |
         | ^   ^       |
         | P=.>R S R . |
         |           v |
         | . R S P R<. |
         |             |
         | R S P R P S |
         +-------------+",
    );
    assert_eq!(easy_parts(&puzzle), [false, true, true]);
    let givens = Progress::new(puzzle.givens());
    let found = listed(&puzzle, &givens, &capped(Difficulty::Easy), true);
    let places: Vec<BTreeSet<Cell>> = found.iter().map(cells).collect();
    let (left, below) = (Cell::new(3, 1), Cell::new(4, 5));
    assert_eq!(
        places,
        [left, left, below].map(|cell| BTreeSet::from([cell]))
    );
}

#[test]
fn a_puzzle_can_fail_on_the_walk_of_the_first_instance_only() {
    let text = |rows: [&str; 6]| {
        format!(
            "+-------------+
             | {} |
             | v   =   ^   |
             | {} |
             |       v     |
             | {} |
             |             |
             | {} |
             |         ^   |
             | {} |
             |             |
             | {} |
             +-------------+",
            rows[0], rows[1], rows[2], rows[3], rows[4], rows[5]
        )
    };
    let puzzle = puzzle(&text([
        ". R . P . S",
        "P . R . . S",
        ". .>. S . P",
        "P R S=S . .",
        "R S>. P . .",
        "S P S R . .",
    ]));
    assert_eq!(easy_parts(&puzzle), [true, false, true]);
    // The first walk ends with five empty cells on a board on which three
    // instances fill the same one.
    let config = capped(Difficulty::Easy);
    let stopped = walk(&puzzle, &config, true, first).unwrap_err();
    let expected = self::puzzle(&text([
        "S R R P P S",
        "P P R R S S",
        "R S>P S R P",
        "P R S=S . .",
        "R S>P P . R",
        "S P S R . .",
    ]));
    assert_eq!(&stopped.placed, expected.givens());
    let found = listed(&puzzle, &stopped, &config, true);
    assert_eq!(found.len(), 3);
}

#[test]
fn a_puzzle_can_fail_on_the_walk_of_the_last_instance_only() {
    let text = |rows: [&str; 6]| {
        format!(
            "+-------------+
             | {} |
             |           = |
             | {} |
             |             |
             | {} |
             |       v     |
             | {} |
             |   v =       |
             | {} |
             |   ^   v     |
             | {} |
             +-------------+",
            rows[0], rows[1], rows[2], rows[3], rows[4], rows[5]
        )
    };
    let puzzle = puzzle(&text([
        "S R P . P S",
        "P R R S P<S",
        "R<P . . S R",
        ". . . . R P",
        "S P S P R R",
        "P S<R R S P",
    ]));
    assert_eq!(easy_parts(&puzzle), [true, true, false]);
    // The last walk fills the three cells that are the last of their line and
    // leaves a sign as the only thing to see.
    let config = capped(Difficulty::Easy);
    let stopped = walk(&puzzle, &config, true, last).unwrap_err();
    let expected = self::puzzle(&text([
        "S R P R P S",
        "P R R S P<S",
        "R<P . . S R",
        "R S . . R P",
        "S P S P R R",
        "P S<R R S P",
    ]));
    assert_eq!(&stopped.placed, expected.givens());
    let found = listed(&puzzle, &stopped, &config, true);
    assert_eq!(found.len(), 1);
}

#[test]
fn a_puzzle_that_needs_a_what_if_is_not_comfortable() {
    let mut rng = Lcg::new(103);
    let solver = LogicSolver::default();
    let mut found = 0;
    for _ in 0..12 {
        let solution = full_board(&mut rng, 6);
        let puzzle = minimal_puzzle(&mut rng, &solution, Style::Mixed, 0);
        let rating = solver.solve_with_difficulty(&puzzle).unwrap().difficulty;
        if rating.is_some_and(|tier| tier >= Difficulty::Expert) {
            found += 1;
            assert_eq!(solver.comfortable(&puzzle), Ok(false), "{puzzle}");
        }
    }
    assert!(found > 3, "{found}");
}
