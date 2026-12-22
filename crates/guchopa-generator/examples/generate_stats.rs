//! Measures what the generator makes and how long it takes.
//!
//! For every board size and style that the generator offers, and there
//! for a request without a difficulty and for every difficulty that can
//! be asked for, the program generates the puzzles of the seeds 0 to 199
//! and prints the average, the smallest and the largest number of givens
//! and of signs, and the average time per puzzle. For every size it also
//! prints how much of that time goes into drawing the full board. The
//! puzzles are the same on every run; the times depend on the machine.
//!
//! ```bash
//! cargo run --release -p guchopa-generator --example generate_stats
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use guchopa_core::{Hands, Rules};
use guchopa_generator::{
    GameRng, GeneratorParams, Stats, capabilities, generate_seeded, sample_solution,
    supported_sizes,
};
use guchopa_solver::logic::Difficulty;

/// The number of seeds per board size and style.
const SEEDS: u64 = 200;

/// The smallest, the largest and the sum of a number of clues.
struct Range {
    least: u32,
    most: u32,
    sum: u32,
}

impl Range {
    fn new() -> Range {
        Range {
            least: u32::MAX,
            most: 0,
            sum: 0,
        }
    }

    fn add(&mut self, value: u32) {
        self.least = self.least.min(value);
        self.most = self.most.max(value);
        self.sum += value;
    }

    /// The average over the `puzzles` that were added, then the smallest
    /// and the largest value.
    fn summary(&self, puzzles: u64) -> String {
        let mean = f64::from(self.sum) / puzzles.max(1) as f64;
        format!("{mean:>5.2} {:>3} {:>3}", self.least, self.most)
    }
}

fn main() {
    let rules = Rules { hands: Hands::Two };
    println!(
        "Puzzles of the seeds 0 to {}; times in milliseconds.",
        SEEDS - 1
    );
    println!();
    println!("                           |    givens     |     signs     |");
    println!("size style      difficulty |  mean min max |  mean min max | time per puzzle");
    for &size in supported_sizes(rules) {
        for entry in capabilities() {
            if (entry.rules, entry.size) != (rules, size) {
                continue;
            }
            let targets = entry.difficulties.iter().copied().map(Some);
            for difficulty in std::iter::once(None).chain(targets) {
                let params = GeneratorParams {
                    style: entry.style,
                    difficulty,
                    ..GeneratorParams::new(rules, size)
                };
                let (mut givens, mut signs) = (Range::new(), Range::new());
                let mut failures = 0;
                let start = Instant::now();
                for seed in 0..SEEDS {
                    // A request that the table offers fails for fewer
                    // than one seed in a million.
                    let Ok(generated) = generate_seeded(seed, black_box(&params)) else {
                        failures += 1;
                        continue;
                    };
                    let Stats {
                        givens: given,
                        signs: sign,
                        ..
                    } = generated.stats;
                    givens.add(given);
                    signs.add(sign);
                }
                let time = millis(start.elapsed()) / SEEDS as f64;
                println!(
                    "{size:>4} {:<10} {:<10} | {} | {} | {time:>8.3}{}",
                    entry.style.name(),
                    difficulty.map_or("any", Difficulty::name),
                    givens.summary(SEEDS - failures),
                    signs.summary(SEEDS - failures),
                    if failures == 0 {
                        String::new()
                    } else {
                        format!(" ({failures} requests failed)")
                    },
                );
            }
        }
        let start = Instant::now();
        for seed in 0..SEEDS {
            let board = sample_solution(&mut GameRng::new(seed), rules, black_box(size));
            black_box(board).expect("the size is one of the sampled sizes");
        }
        println!(
            "{size:>4} the full board alone {:>52.3}",
            millis(start.elapsed()) / SEEDS as f64
        );
    }
}

/// A duration in milliseconds, for printing.
fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}
