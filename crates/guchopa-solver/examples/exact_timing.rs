//! Measures how long the exact solver takes to check that a puzzle has one
//! solution.
//!
//! For every game and board size the program builds puzzles the way a
//! generator does: it draws a full board, gives every hand and every sign
//! away and then takes the clues back one by one, in random order, for as
//! long as the board stays the only solution. It reports the time of the
//! uniqueness checks on the way and of the check of the puzzle that is
//! left, from which no clue can be removed. The puzzles are the same on
//! every run; the times depend on the machine.
//!
//! ```bash
//! cargo run --release -p guchopa-solver --example exact_timing
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use guchopa_core::{Cell, Edge, Grid, Hands, Puzzle, Rules, Signs};
use guchopa_solver::{ExactSolver, Uniqueness};

/// The games and board sizes to measure, each with the number of puzzles.
const CASES: [(Hands, u8, usize); 10] = [
    (Hands::Two, 4, 200),
    (Hands::Two, 6, 200),
    (Hands::Two, 8, 100),
    (Hands::Two, 10, 50),
    (Hands::Two, 12, 50),
    (Hands::Two, 14, 20),
    (Hands::Two, 16, 10),
    (Hands::Three, 6, 100),
    (Hands::Three, 9, 30),
    (Hands::Three, 12, 5),
];

/// How often the check of every finished puzzle is repeated.
const REPEATS: u32 = 20;

/// A linear congruential generator: the same puzzles on every run.
struct Lcg(u64);

impl Lcg {
    /// A number below `bound`, which must not be zero.
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }
}

/// A clue of a puzzle: the given of a cell or the sign on an edge.
#[derive(Clone, Copy)]
enum Clue {
    Given(Cell),
    Sign(Edge),
}

/// What was measured for one game and board size.
#[derive(Default)]
struct Timing {
    /// The clues that the finished puzzles keep.
    clues: usize,
    /// The uniqueness checks while clues were removed, and their time.
    checks: u32,
    removal: Duration,
    /// The time of one check of every finished puzzle.
    finished: Vec<Duration>,
}

fn main() {
    println!("Uniqueness checks of the exact solver; times in microseconds.");
    println!();
    println!("{:24} | {:18} | finished puzzle", "", "removing clues");
    println!("hands size puzzles clues | checks        mean |  median     mean  slowest");
    for (hands, n, puzzles) in CASES {
        let mut timing = measure(Rules { hands }, n, puzzles);
        timing.finished.sort();
        let count = u32::try_from(puzzles).expect("a small number of puzzles");
        let total: Duration = timing.finished.iter().sum();
        println!(
            "{hands:>5} {n:>4} {puzzles:>7} {:>5.1} | {:>6} {:>11.2} | {:>7.2} {:>8.2} {:>8.2}",
            timing.clues as f64 / puzzles as f64,
            timing.checks / count,
            micros(timing.removal / timing.checks),
            micros(timing.finished[puzzles / 2]),
            micros(total / count),
            micros(timing.finished[puzzles - 1]),
        );
    }
}

/// A duration in microseconds, for printing.
fn micros(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e6
}

/// Builds `puzzles` puzzles of size `n` and measures the uniqueness checks.
fn measure(rules: Rules, n: u8, puzzles: usize) -> Timing {
    let solver = ExactSolver::new();
    let mut rng = Lcg(u64::from(n) * 10 + rules.hands as u64);
    let mut timing = Timing::default();
    let blank = Puzzle::new(rules, Grid::new(n), Signs::new(n)).expect("the size is allowed");
    for _ in 0..puzzles {
        let full = solver
            .solve_with(&blank, 1, |hands| rng.below(hands))
            .pop()
            .expect("a board without clues has a solution");
        let mut puzzle = Puzzle::from_solution(&full);
        let mut clues: Vec<Clue> = Cell::all(n)
            .map(Clue::Given)
            .chain(Edge::all(n).map(Clue::Sign))
            .collect();
        for last in (1..clues.len()).rev() {
            clues.swap(last, rng.below(last + 1));
        }

        let start = Instant::now();
        for clue in clues {
            match clue {
                Clue::Given(cell) => {
                    let hand = puzzle.remove_given(cell);
                    if solver.count(&puzzle, 2) != 1 {
                        puzzle.set_given(cell, hand).expect("the hand was there");
                    }
                }
                Clue::Sign(edge) => {
                    let sign = puzzle.remove_sign(edge);
                    if solver.count(&puzzle, 2) != 1 {
                        puzzle.set_sign(edge, sign).expect("the sign was there");
                    }
                }
            }
            timing.checks += 1;
        }
        timing.removal += start.elapsed();
        timing.clues += puzzle.givens().count() + puzzle.signs().count();

        let start = Instant::now();
        for _ in 0..REPEATS {
            let verdict = solver.uniqueness(black_box(&puzzle));
            assert_eq!(verdict, Uniqueness::Unique(full.clone()));
        }
        timing.finished.push(start.elapsed() / REPEATS);
    }
    timing
}
