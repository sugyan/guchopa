//! Measures how far the logic solver gets on puzzles with one solution, and
//! how long it takes.
//!
//! For the board sizes 6 and 8 of the two-hand game and 6 and 9 of the
//! three-hand game the program builds puzzles the way a generator does: it
//! draws a full board, gives every hand and every sign away and then takes
//! the clues back one by one, hands and signs in one random order, for as
//! long as the board stays the only solution. The boards of 9x9 come from the
//! exact solver with random choices, which prefers some boards to others; of
//! the other sizes every board has the same chance. It prints for each game
//!
//! - how the solver rates the puzzles, with its default limits and when a
//!   reason may list any number of completions of a line and of ways to put
//!   a hand into it;
//! - how many of the puzzles it solves when it is held to the techniques
//!   up to each tier;
//! - how often each technique makes a step, and in how many puzzles;
//! - how long the what-if steps are, by their number of deductions, with one
//!   more where a what-if with three hands ends in something that is missing;
//! - the time of [`LogicSolver::solve_with_difficulty`] by the rating of
//!   the puzzle, and the average time of [`LogicSolver::solvable`].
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
use guchopa_solver::logic::{
    Difficulty, LogicConfig, LogicSolver, Reason, Technique, chain_length,
};
use guchopa_solver::{ExactSolver, LineTable};

/// A game with its ladder and the board sizes to measure, each with the
/// number of puzzles.
struct Game {
    hands: Hands,
    ladder: &'static [Technique],
    cases: [(u8, usize); 2],
}

/// The two games.
const GAMES: [Game; 2] = [
    Game {
        hands: Hands::Two,
        ladder: &Technique::LADDER,
        cases: [(6, 200), (8, 40)],
    },
    Game {
        hands: Hands::Three,
        ladder: &Technique::THREE_HAND_LADDER,
        cases: [(6, 200), (9, 40)],
    },
];

/// The calls in one batch, and the batches, that give the time of a call.
const REPEATS: u32 = 20;
const BATCHES: u32 = 10;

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

/// The names of the ratings: the tiers and, last, the puzzles that the
/// solver does not solve.
const RATINGS: [&str; 6] = ["easy", "medium", "hard", "expert", "master", "unrated"];

/// What was measured for one board size.
struct Stats {
    /// The givens and the signs that the puzzles keep.
    givens: usize,
    signs: usize,
    /// The puzzles with each rating, in the order of [`RATINGS`].
    rated: [usize; 6],
    /// The same when a step may list any number of completions and fits.
    rated_without_cap: [usize; 6],
    /// The puzzles that the solver solves with the techniques up to each
    /// tier.
    solved_up_to: [usize; 5],
    /// For each technique, in the order of the ladder, the steps that it
    /// makes and the puzzles in which it makes one. A puzzle that the
    /// solver gives up counts with the steps up to there.
    steps: Vec<usize>,
    used_in: Vec<usize>,
    /// The what-if steps by their length.
    chains: Vec<usize>,
    /// The time of one call of `solve_with_difficulty` per puzzle: for
    /// each rating the sum and the longest.
    solve: [Duration; 6],
    slowest: [Duration; 6],
    /// The time of one call of `solvable` per puzzle, added up.
    solvable: Duration,
}

fn main() {
    for (index, game) in GAMES.iter().enumerate() {
        if index > 0 {
            println!("\n");
        }
        report(game);
    }
}

/// Measures the sizes of a game and prints the tables.
fn report(game: &Game) {
    let cases = game.cases.into_iter();
    let all: Vec<(u8, usize, Stats)> = cases
        .map(|(n, puzzles)| (n, puzzles, measure(game, n, puzzles)))
        .collect();

    println!(
        "Puzzles of the game with {} hands from which no clue can be removed.",
        game.hands
    );
    println!();
    println!("The rating of the puzzles:");
    println!("size puzzles givens signs |  easy medium   hard expert master unrated");
    for (n, puzzles, stats) in &all {
        print!(
            "{n:>4} {puzzles:>7} {:>6.1} {:>5.1} |",
            stats.givens as f64 / *puzzles as f64,
            stats.signs as f64 / *puzzles as f64,
        );
        print_ratings(&stats.rated);
    }
    println!();
    println!("The same when a step may list any number of completions and fits:");
    println!("size puzzles |  easy medium   hard expert master unrated");
    for (n, puzzles, stats) in &all {
        print!("{n:>4} {puzzles:>7} |");
        print_ratings(&stats.rated_without_cap);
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
        print!(" | size {n:<2} steps puzzles share");
    }
    println!();
    for (index, technique) in game.ladder.iter().enumerate() {
        print!(
            "{:18} {:6}",
            technique.name(),
            technique.difficulty().name()
        );
        for (_, puzzles, stats) in &all {
            print!(
                " | {:>13} {:>7} {:>4.0}%",
                stats.steps[index],
                stats.used_in[index],
                100.0 * stats.used_in[index] as f64 / *puzzles as f64,
            );
        }
        println!();
    }

    println!();
    println!("The what-if steps by their length:");
    let longest = all.iter().map(|(_, _, stats)| stats.chains.len()).max();
    print!("size |");
    for length in 0..longest.unwrap_or(0) {
        print!(" {length:>3}");
    }
    println!();
    for (n, _, stats) in &all {
        print!("{n:>4} |");
        for count in &stats.chains {
            print!(" {count:>3}");
        }
        println!();
    }

    println!();
    println!("The time of solve_with_difficulty per puzzle in microseconds, by rating:");
    println!("size rating  puzzles |    mean     max");
    for (n, puzzles, stats) in &all {
        for (index, rating) in RATINGS.into_iter().enumerate() {
            if let Some(count) = count_of(stats.rated[index]) {
                println!(
                    "{n:>4} {rating:7} {:>7} | {:>7.2} {:>7.2}",
                    stats.rated[index],
                    micros(stats.solve[index] / count),
                    micros(stats.slowest[index]),
                );
            }
        }
        let count = count_of(*puzzles).expect("at least one puzzle");
        println!(
            "{n:>4} {:7} {puzzles:>7} | {:>7.2} {:>7.2}",
            "all",
            micros(stats.solve.iter().sum::<Duration>() / count),
            micros(stats.slowest.into_iter().max().unwrap_or_default()),
        );
    }

    println!();
    println!("The average time of solvable per puzzle in microseconds:");
    println!("size puzzles | solvable");
    for (n, puzzles, stats) in &all {
        let count = count_of(*puzzles).expect("at least one puzzle");
        println!(
            "{n:>4} {puzzles:>7} | {:>8.2}",
            micros(stats.solvable / count)
        );
    }
}

/// Prints the number of puzzles with each rating.
fn print_ratings(rated: &[usize; 6]) {
    println!(
        " {:>5} {:>6} {:>6} {:>6} {:>6} {:>7}",
        rated[0], rated[1], rated[2], rated[3], rated[4], rated[5],
    );
}

/// A number of puzzles as a divisor of a duration, unless it is zero.
fn count_of(puzzles: usize) -> Option<u32> {
    u32::try_from(puzzles).ok().filter(|&count| count > 0)
}

/// A duration in microseconds, for printing.
fn micros(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e6
}

/// Builds `puzzles` puzzles of size `n` and lets the logic solver loose on
/// them.
fn measure(game: &Game, n: u8, puzzles: usize) -> Stats {
    let mut rng = Lcg(u64::from(n));
    let config = LogicConfig::default();
    let solver = LogicSolver::new(config);
    let without_cap = LogicSolver::new(LogicConfig {
        max_completions: u8::MAX,
        max_fits: u8::MAX,
        ..config
    });
    let limited =
        Difficulty::ALL.map(|max_tier| LogicSolver::new(LogicConfig { max_tier, ..config }));
    let mut stats = Stats {
        givens: 0,
        signs: 0,
        rated: [0; 6],
        rated_without_cap: [0; 6],
        solved_up_to: [0; 5],
        steps: vec![0; game.ladder.len()],
        used_in: vec![0; game.ladder.len()],
        chains: vec![0; usize::from(config.long_chain) + 1],
        solve: [Duration::ZERO; 6],
        slowest: [Duration::ZERO; 6],
        solvable: Duration::ZERO,
    };
    for _ in 0..puzzles {
        let solution = full_board(&mut rng, game.hands, n);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        stats.givens += puzzle.givens().count();
        stats.signs += puzzle.signs().count();

        let result = solver
            .solve_with_difficulty(&puzzle)
            .expect("the solver knows both games");
        let rating = rating_index(result.difficulty);
        stats.rated[rating] += 1;
        let mut steps = vec![0; game.ladder.len()];
        for step in &result.steps {
            steps[technique_index(game.ladder, step.technique)] += 1;
            if let Reason::WhatIf {
                chain,
                contradiction,
                ..
            } = &step.reason
            {
                stats.chains[chain_length(chain, contradiction)] += 1;
            }
        }
        for (index, &count) in steps.iter().enumerate() {
            stats.steps[index] += count;
            stats.used_in[index] += usize::from(count > 0);
        }
        for (index, limited) in limited.iter().enumerate() {
            let solved = limited.solvable(&puzzle);
            stats.solved_up_to[index] += usize::from(solved == Ok(true));
        }
        let uncapped = without_cap
            .solve_with_difficulty(&puzzle)
            .expect("the solver knows both games");
        stats.rated_without_cap[rating_index(uncapped.difficulty)] += 1;

        let time = time_of(|| {
            black_box(solver.solve_with_difficulty(black_box(&puzzle)).is_ok());
        });
        stats.solve[rating] += time;
        stats.slowest[rating] = stats.slowest[rating].max(time);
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

/// The place of a rating in [`RATINGS`].
fn rating_index(difficulty: Option<Difficulty>) -> usize {
    let mut tiers = Difficulty::ALL.into_iter();
    difficulty.map_or(RATINGS.len() - 1, |difficulty| {
        tiers
            .position(|tier| tier == difficulty)
            .expect("every tier is listed")
    })
}

/// The place of a technique in the ladder.
fn technique_index(ladder: &[Technique], technique: Technique) -> usize {
    ladder
        .iter()
        .position(|&listed| listed == technique)
        .expect("every technique is on the ladder")
}

/// A full board of size `n`, each with the same chance: rows that are
/// drawn from all valid rows, starting over as soon as a column breaks a
/// rule. With three hands that would take too long at 9x9, so the exact
/// solver finds these boards with random choices.
fn full_board(rng: &mut Lcg, hands: Hands, n: u8) -> Solution {
    let rules = Rules { hands };
    let table = LineTable::get(rules, n).expect("the size is allowed");
    let blank = Puzzle::new(rules, Grid::new(n), Signs::new(n)).expect("the size is allowed");
    if hands == Hands::Three && n > 6 {
        let mut boards = ExactSolver::new().solve_with(&blank, 1, |hands| rng.below(hands));
        return boards.pop().expect("a board without clues has a solution");
    }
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
            return Solution::new(rules, &grid).expect("a full board that breaks no rule");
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
