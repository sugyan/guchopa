//! Measures how often the generator reaches each difficulty and how long
//! a puzzle of it takes: the two numbers of the rule behind the
//! capability table.
//!
//! The first table is about single attempts. For every board size of the
//! two-hand game up to 8x8, every style and every tier, the program makes
//! the first attempt of the seeds from 0 on, which is a full board, the
//! removal under the tier as the cap and the rating, and prints the share
//! of the attempts that are rated with the tier, how all of them were
//! rated, the mean and the longest time of an attempt, and the mean time
//! per puzzle of the tier, which is the mean time of an attempt divided
//! by that share.
//!
//! The rule lists a tier where at least five attempts in a hundred reach
//! it and a puzzle takes at most 50 milliseconds. The time depends on the
//! machine, so the rule is read with a margin: below 40 milliseconds the
//! column `rule` says `yes`, above 60 it says `no`, and in between it
//! says `open` and leaves the decision to the table. The last column
//! tells what the table says and marks a line where the rule says the
//! opposite.
//!
//! The second table is about `generate` as a whole, for everything that
//! the capability table offers and for a request without a difficulty:
//! the mean and the longest time and the mean and the largest number of
//! attempts over the seeds from 0 on, and the requests that failed.
//!
//! The puzzles are the same on every run; the times depend on the machine.
//! The arguments are the number of attempts at the sizes 4 and 6, the
//! number of attempts at the size 8 and the number of seeds of the second
//! table:
//!
//! ```bash
//! cargo run --release -p guchopa-generator --example difficulty_stats
//! cargo run --release -p guchopa-generator --example difficulty_stats -- 300 60 30
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use guchopa_core::{Hands, Rules};
use guchopa_generator::{
    GameRng, GeneratorParams, Style, capabilities, generate_seeded, reduce_within, sample_solution,
    sampled_sizes,
};
use guchopa_solver::logic::{Difficulty, LogicSolver};

/// The largest board that is measured: the generator offers none above,
/// although larger full boards are drawn.
const LARGEST: u8 = 8;

/// The share of the attempts, in percent, from which the rule lists a
/// tier.
const SHARE: u64 = 5;

/// The time per puzzle, in milliseconds, below which the rule lists a
/// tier and above which it does not; the rule itself says 50.
const MARGIN: (f64, f64) = (40.0, 60.0);

fn main() {
    let mut arguments = std::env::args().skip(1).map(|argument| {
        argument
            .parse::<u64>()
            .expect("the arguments are the numbers of attempts and of seeds")
    });
    let small = arguments.next().unwrap_or(1500);
    let large = arguments.next().unwrap_or(300);
    let seeds = arguments.next().unwrap_or(30);
    single_attempts(small, large);
    println!();
    whole_calls(seeds);
}

/// What the rule says about a tier that `reached` of `attempts` attempts
/// are rated with, when a puzzle of it takes `per_puzzle` milliseconds:
/// whether it is listed, or `None` when the time lies within the margin.
fn rule(reached: u64, attempts: u64, per_puzzle: f64) -> Option<bool> {
    if 100 * reached < SHARE * attempts || per_puzzle > MARGIN.1 {
        Some(false)
    } else if per_puzzle < MARGIN.0 {
        Some(true)
    } else {
        None
    }
}

/// Prints the table of the single attempts: `small` of them at the sizes
/// below the largest and `large` at the largest.
fn single_attempts(small: u64, large: u64) {
    let rules = Rules { hands: Hands::Two };
    let rater = LogicSolver::default();
    println!(
        "The first attempt of the seeds from 0 on: {small} below size {LARGEST}, {large} at size \
         {LARGEST}; times in milliseconds."
    );
    println!();
    println!(
        "                        |          |         |        rated as         | time per attempt | time per |      |"
    );
    println!(
        "size style      cap     | attempts | reached | easy  med hard  exp  mas |    mean      max |   puzzle | rule | table"
    );
    for &size in sampled_sizes(rules).iter().filter(|&&size| size <= LARGEST) {
        let attempts = if size == LARGEST { large } else { small };
        for style in Style::ALL {
            for cap in Difficulty::ALL {
                let mut rated = [0_u64; 5];
                let mut total = Duration::ZERO;
                let mut longest = Duration::ZERO;
                for seed in 0..attempts {
                    let start = Instant::now();
                    let mut rng = GameRng::new(seed);
                    let solution = sample_solution(&mut rng, rules, black_box(size))
                        .expect("the size is one of the sampled sizes");
                    let puzzle = reduce_within(&mut rng, &solution, style, cap)
                        .expect("a board of the two-hand game");
                    let rating = rater
                        .solve_with_difficulty(&puzzle)
                        .expect("a puzzle of the two-hand game")
                        .difficulty
                        .expect("the removal keeps the puzzle within reach");
                    let time = start.elapsed();
                    total += time;
                    longest = longest.max(time);
                    assert!(rating <= cap, "the cap holds");
                    rated[rating as usize] += 1;
                }
                let reached = rated[cap as usize];
                let mean = millis(total) / attempts as f64;
                // No puzzle of the tier: no time per puzzle either.
                let per_puzzle = (reached > 0).then(|| mean * attempts as f64 / reached as f64);
                let listed = capabilities().iter().any(|entry| {
                    (entry.rules, entry.size, entry.style) == (rules, size, style)
                        && entry.difficulties.contains(&cap)
                });
                let verdict = rule(reached, attempts, per_puzzle.unwrap_or(f64::INFINITY));
                println!(
                    "{size:>4} {:<10} {:<7} | {attempts:>8} | {:>6.1}% | {:>4} {:>4} {:>4} {:>4} {:>4} | {mean:>7.3} {:>8.3} | {} | {:<4} | {}{}",
                    style.name(),
                    cap.name(),
                    100.0 * reached as f64 / attempts as f64,
                    rated[0],
                    rated[1],
                    rated[2],
                    rated[3],
                    rated[4],
                    millis(longest),
                    per_puzzle.map_or(format!("{:>8}", "-"), |time| format!("{time:>8.3}")),
                    match verdict {
                        Some(true) => "yes",
                        Some(false) => "no",
                        None => "open",
                    },
                    if listed { "yes" } else { "no" },
                    if verdict.is_none_or(|verdict| verdict == listed) {
                        ""
                    } else {
                        " (the measurement contradicts the table)"
                    },
                );
            }
        }
    }
}

/// Prints the table of the calls of `generate`.
fn whole_calls(seeds: u64) {
    println!(
        "generate for the seeds 0 to {}; times in milliseconds.",
        seeds.saturating_sub(1)
    );
    println!();
    println!("                           |   time per puzzle |   attempts  |");
    println!("size style      difficulty |     mean      max |   mean  max | failures");
    for entry in capabilities() {
        let targets = entry.difficulties.iter().copied().map(Some);
        for difficulty in std::iter::once(None).chain(targets) {
            let params = GeneratorParams {
                style: entry.style,
                difficulty,
                ..GeneratorParams::new(entry.rules, entry.size)
            };
            let mut total = Duration::ZERO;
            let mut longest = Duration::ZERO;
            let (mut attempts, mut most, mut failures) = (0_u64, 0_u32, 0_u32);
            for seed in 0..seeds {
                let start = Instant::now();
                let generated = generate_seeded(seed, black_box(&params));
                let time = start.elapsed();
                total += time;
                longest = longest.max(time);
                match generated {
                    Ok(generated) => {
                        attempts += u64::from(generated.stats.attempts);
                        most = most.max(generated.stats.attempts);
                    }
                    Err(_) => failures += 1,
                }
            }
            println!(
                "{:>4} {:<10} {:<10} | {:>8.3} {:>8.3} | {:>6.2} {:>4} | {failures}",
                entry.size,
                entry.style.name(),
                difficulty.map_or("any", Difficulty::name),
                millis(total) / seeds as f64,
                millis(longest),
                attempts as f64 / (seeds - u64::from(failures)).max(1) as f64,
                most,
            );
        }
    }
}

/// A duration in milliseconds, for printing.
fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}
