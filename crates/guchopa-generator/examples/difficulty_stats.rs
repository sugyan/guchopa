//! Measures how often the generator reaches each difficulty and how long
//! it takes: the numbers behind the capability table.
//!
//! The first table is about single attempts. For every board size of the
//! two-hand game up to 8x8, every style and every tier, the program makes
//! the first attempt of the seeds 0 to 999, which is a full board, the
//! removal under the tier as the cap and the rating, and prints how many
//! attempts reached the tier, how the others were rated, and the mean and
//! the longest time of an attempt. The capability table lists a tier
//! where at least five attempts in a hundred reach it; the last column
//! says whether it does, and whether that is what this run found.
//!
//! The second table is about `generate` as a whole, for everything that
//! the capability table offers and for a request without a difficulty:
//! the mean and the longest time and the mean and the largest number of
//! attempts over the seeds 0 to 29.
//!
//! The puzzles are the same on every run; the times depend on the machine.
//! The numbers of attempts and of seeds can be given as arguments:
//!
//! ```bash
//! cargo run --release -p guchopa-generator --example difficulty_stats
//! cargo run --release -p guchopa-generator --example difficulty_stats -- 100 30
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use guchopa_core::{Hands, Rules};
use guchopa_generator::{
    GameRng, GeneratorParams, Style, capabilities, generate_seeded, reduce_within, sample_solution,
    sampled_sizes,
};
use guchopa_solver::logic::{Difficulty, LogicSolver};

/// The largest board that is measured: the generator offers none above.
const LARGEST: u8 = 8;

/// The share of the attempts, in percent, from which the capability table
/// lists a tier.
const THRESHOLD: u64 = 5;

fn main() {
    let mut arguments = std::env::args().skip(1).map(|argument| {
        argument
            .parse::<u64>()
            .expect("the arguments are the numbers of attempts and of seeds")
    });
    let attempts = arguments.next().unwrap_or(1000);
    let seeds = arguments.next().unwrap_or(30);
    single_attempts(attempts);
    println!();
    whole_calls(seeds);
}

/// Prints the table of the single attempts.
fn single_attempts(attempts: u64) {
    let rules = Rules { hands: Hands::Two };
    let rater = LogicSolver::default();
    println!(
        "The first attempt of the seeds 0 to {}; times in milliseconds.",
        attempts - 1
    );
    println!();
    println!("                        |         |        rated as        |   time per attempt |");
    println!(
        "size style      cap     | reached | easy  med hard  exp mas |     mean       max | listed"
    );
    for &size in sampled_sizes(rules).iter().filter(|&&size| size <= LARGEST) {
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
                let listed = capabilities().iter().any(|entry| {
                    (entry.rules, entry.size, entry.style) == (rules, size, style)
                        && entry.difficulties.contains(&cap)
                });
                let earned = 100 * reached >= THRESHOLD * attempts;
                println!(
                    "{size:>4} {:<10} {:<7} | {:>6.1}% | {:>4} {:>4} {:>4} {:>4} {:>3} | {:>8.3} {:>9.3} | {}{}",
                    style.name(),
                    cap.name(),
                    100.0 * reached as f64 / attempts as f64,
                    rated[0],
                    rated[1],
                    rated[2],
                    rated[3],
                    rated[4],
                    millis(total) / attempts as f64,
                    millis(longest),
                    if listed { "yes" } else { "no" },
                    if listed == earned {
                        ""
                    } else {
                        " (the measurement disagrees)"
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
        seeds - 1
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
