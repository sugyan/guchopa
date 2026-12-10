//! Measures how far the logic solver gets on puzzles with one solution, and
//! how long it takes.
//!
//! For the board sizes 6 and 8 of the two-hand game the program builds
//! puzzles the way a generator does: it draws a full board, every board
//! with the same chance, gives every hand and every sign away and then
//! takes the clues back one by one, hands and signs in one random order,
//! for as long as the board stays the only solution. It prints
//!
//! - how the solver rates the puzzles, and how many of them it solves
//!   when it is held to the techniques up to each tier;
//! - how often each technique makes a step, and in how many puzzles;
//! - the average time of [`LogicSolver::solve_with_difficulty`] and of
//!   [`LogicSolver::solvable`].
//!
//! The puzzles are the same on every run; the times depend on the machine.
//! The time of a puzzle is that of the fastest of a few batches of calls,
//! so that other work on the machine disturbs the numbers less.
//!
//! ```bash
//! cargo run --release -p guchopa-solver --example logic_stats
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use guchopa_core::{Cell, Edge, Grid, Hands, Puzzle, Rules, Signs, Solution, violations};
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Technique};
use guchopa_solver::{ExactSolver, LineTable};

/// The board sizes to measure, each with the number of puzzles.
const CASES: [(u8, usize); 2] = [(6, 200), (8, 40)];

/// The calls in one batch, and the batches, that give the time of a call.
const REPEATS: u32 = 20;
const BATCHES: u32 = 10;

/// The rules of the two-hand game.
const TWO: Rules = Rules { hands: Hands::Two };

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

/// What was measured for one board size.
struct Stats {
    /// The givens and the signs that the puzzles keep.
    givens: usize,
    signs: usize,
    /// The puzzles that the solver rates with each tier, in the order of
    /// [`Difficulty::ALL`]. The others are unrated.
    rated: [usize; 5],
    /// The puzzles that the solver solves with the techniques up to each
    /// tier.
    solved_up_to: [usize; 5],
    /// For each technique, in the order of the ladder, the steps that it
    /// makes and the puzzles in which it makes one. A puzzle that the
    /// solver gives up counts with the steps up to there.
    steps: [usize; 12],
    used_in: [usize; 12],
    /// The time of one call per puzzle, added up.
    solve: Duration,
    solvable: Duration,
}

fn main() {
    let all: Vec<(u8, usize, Stats)> = CASES
        .into_iter()
        .map(|(n, puzzles)| (n, puzzles, measure(n, puzzles)))
        .collect();

    println!("Puzzles of the two-hand game from which no clue can be removed.");
    println!();
    println!("The rating of the puzzles:");
    println!("size puzzles givens signs |  easy medium   hard expert master unrated");
    for (n, puzzles, stats) in &all {
        let rated: usize = stats.rated.iter().sum();
        println!(
            "{n:>4} {puzzles:>7} {:>6.1} {:>5.1} | {:>5} {:>6} {:>6} {:>6} {:>6} {:>7}",
            stats.givens as f64 / *puzzles as f64,
            stats.signs as f64 / *puzzles as f64,
            stats.rated[0],
            stats.rated[1],
            stats.rated[2],
            stats.rated[3],
            stats.rated[4],
            puzzles - rated,
        );
    }

    println!();
    println!("The puzzles that the techniques up to a tier solve:");
    println!("size puzzles |  easy medium   hard expert master");
    for (n, puzzles, stats) in &all {
        let solved = stats.solved_up_to;
        println!(
            "{n:>4} {puzzles:>7} | {:>5} {:>6} {:>6} {:>6} {:>6}",
            solved[0], solved[1], solved[2], solved[3], solved[4],
        );
    }

    println!();
    println!("The steps of each technique, and the puzzles that it has a step in:");
    print!("{:18} {:6}", "technique", "tier");
    for (n, _, _) in &all {
        print!(" | size {n:<2} steps puzzles");
    }
    println!();
    for (index, technique) in Technique::LADDER.into_iter().enumerate() {
        print!(
            "{:18} {:6}",
            technique.name(),
            technique.difficulty().name()
        );
        for (_, _, stats) in &all {
            print!(" | {:>13} {:>7}", stats.steps[index], stats.used_in[index]);
        }
        println!();
    }

    println!();
    println!("The average time per puzzle in microseconds:");
    println!("size puzzles | solve_with_difficulty solvable");
    for (n, puzzles, stats) in &all {
        let count = u32::try_from(*puzzles).expect("a small number of puzzles");
        println!(
            "{n:>4} {puzzles:>7} | {:>21.2} {:>8.2}",
            micros(stats.solve / count),
            micros(stats.solvable / count),
        );
    }
}

/// A duration in microseconds, for printing.
fn micros(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e6
}

/// Builds `puzzles` puzzles of size `n` and lets the logic solver loose on
/// them.
fn measure(n: u8, puzzles: usize) -> Stats {
    let mut rng = Lcg(u64::from(n));
    let solver = LogicSolver::default();
    let limited = Difficulty::ALL.map(|max_tier| {
        LogicSolver::new(LogicConfig {
            max_tier,
            ..LogicConfig::default()
        })
    });
    let mut stats = Stats {
        givens: 0,
        signs: 0,
        rated: [0; 5],
        solved_up_to: [0; 5],
        steps: [0; 12],
        used_in: [0; 12],
        solve: Duration::ZERO,
        solvable: Duration::ZERO,
    };
    for _ in 0..puzzles {
        let solution = full_board(&mut rng, n);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        stats.givens += puzzle.givens().count();
        stats.signs += puzzle.signs().count();

        let result = solver
            .solve_with_difficulty(&puzzle)
            .expect("a puzzle of the two-hand game");
        if let Some(difficulty) = result.difficulty {
            stats.rated[tier_index(difficulty)] += 1;
        }
        let mut steps = [0; 12];
        for step in &result.steps {
            steps[technique_index(step.technique)] += 1;
        }
        for (index, &count) in steps.iter().enumerate() {
            stats.steps[index] += count;
            stats.used_in[index] += usize::from(count > 0);
        }
        for (index, limited) in limited.iter().enumerate() {
            let solved = limited.solvable(&puzzle);
            stats.solved_up_to[index] += usize::from(solved == Ok(true));
        }

        stats.solve += time_of(|| {
            black_box(solver.solve_with_difficulty(black_box(&puzzle)).is_ok());
        });
        stats.solvable += time_of(|| {
            black_box(solver.solvable(black_box(&puzzle)).is_ok());
        });
    }
    stats
}

/// The time of one call of `call`: the average of the fastest of
/// [`BATCHES`] batches of [`REPEATS`] calls each.
fn time_of(mut call: impl FnMut()) -> Duration {
    let batches = (0..BATCHES).map(|_| {
        let start = Instant::now();
        for _ in 0..REPEATS {
            call();
        }
        start.elapsed() / REPEATS
    });
    batches.min().expect("at least one batch")
}

/// The place of a tier in [`Difficulty::ALL`].
fn tier_index(difficulty: Difficulty) -> usize {
    let mut tiers = Difficulty::ALL.into_iter();
    tiers
        .position(|tier| tier == difficulty)
        .expect("every tier is listed")
}

/// The place of a technique in the ladder.
fn technique_index(technique: Technique) -> usize {
    let mut ladder = Technique::LADDER.into_iter();
    ladder
        .position(|listed| listed == technique)
        .expect("every technique is on the ladder")
}

/// A full board of size `n`, each with the same chance: rows that are
/// drawn from all valid rows, starting over as soon as a column breaks a
/// rule.
fn full_board(rng: &mut Lcg, n: u8) -> Solution {
    let table = LineTable::get(TWO, n).expect("the size is allowed");
    let blank = Puzzle::new(TWO, Grid::new(n), Signs::new(n)).expect("the size is allowed");
    loop {
        let mut grid = Grid::new(n);
        let fits = (0..n).all(|row| {
            let hands = table.hands(rng.below(table.len()));
            for (col, hand) in (0..n).zip(hands) {
                grid.set(Cell::new(row, col), Some(hand));
            }
            violations(&blank, &grid).is_empty()
        });
        if fits {
            return Solution::new(TWO, &grid).expect("a full board that breaks no rule");
        }
    }
}

/// The puzzle that is left of `solution` when every clue has been taken
/// away that the single solution does not depend on, in a random order.
fn minimal_puzzle(rng: &mut Lcg, solution: &Solution) -> Puzzle {
    let n = solution.size();
    let exact = ExactSolver::new();
    let mut puzzle = Puzzle::from_solution(solution);
    let mut clues: Vec<Clue> = Cell::all(n)
        .map(Clue::Given)
        .chain(Edge::all(n).map(Clue::Sign))
        .collect();
    for last in (1..clues.len()).rev() {
        clues.swap(last, rng.below(last + 1));
    }
    for clue in clues {
        match clue {
            Clue::Given(cell) => {
                let hand = puzzle.remove_given(cell);
                if exact.count(&puzzle, 2) != 1 {
                    puzzle.set_given(cell, hand).expect("the hand was there");
                }
            }
            Clue::Sign(edge) => {
                let sign = puzzle.remove_sign(edge);
                if exact.count(&puzzle, 2) != 1 {
                    puzzle.set_sign(edge, sign).expect("the sign was there");
                }
            }
        }
    }
    puzzle
}
