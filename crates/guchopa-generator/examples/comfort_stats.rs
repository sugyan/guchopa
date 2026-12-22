//! Measures how many places to look a player has on the easy and the
//! medium puzzles of the generator.
//!
//! The generator asks these puzzles to be comfortable: the givens open
//! with at least three cells that can be deduced, and on two ways through
//! the puzzle no board leaves a single place to look. That is a condition
//! on those two ways and not on every order of play, and this program
//! measures what is left: it plays each puzzle in random orders and counts
//! the boards with a single place.
//!
//! For the sizes 6 and 8, the styles `mixed` and `sign-heavy` and the
//! difficulties easy and medium, the program generates the puzzles of the
//! seeds from 0 on. It plays each of them a number of times, from a
//! random generator with a fixed seed: on every board it lists the
//! instances of the techniques of a line up to the difficulty that was
//! asked for, in the order of the solver, draws one of them with equal
//! probability and makes its moves. A board is a *bottleneck* when at
//! least two of its cells are empty and every instance fills the same
//! cells. The program prints
//!
//! - the smallest and the average number of cells that the givens open,
//! - the share of the puzzles on which at least one of the orders met a
//!   bottleneck,
//! - the share of all orders that met one, which is the chance of a single
//!   random order to meet one,
//! - the average number of bottlenecks on an order, and
//! - the number of orders that came to a board without an instance, which
//!   is expected to be none.
//!
//! The puzzles and the orders are the same on every run. The arguments
//! are the number of puzzles of each kind and the number of orders per
//! puzzle:
//!
//! ```bash
//! cargo run --release -p guchopa-generator --example comfort_stats
//! cargo run --release -p guchopa-generator --example comfort_stats -- 100 5
//! ```

use std::collections::BTreeSet;

use guchopa_core::{Cell, Grid, Hands, Puzzle, Rules};
use guchopa_generator::{Draw, GameRng, GeneratorParams, Style, generate_seeded};
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Step};

/// The seed of the orders of play.
const ORDERS_SEED: u64 = 2;

/// What the orders of play of some puzzles met.
#[derive(Default)]
struct Tally {
    puzzles: u64,
    /// The sum and the smallest of the numbers of cells that the givens
    /// open.
    width: (u64, Option<usize>),
    /// The puzzles with a bottleneck on at least one order.
    narrow_puzzles: u64,
    orders: u64,
    /// The orders with at least one bottleneck.
    narrow_orders: u64,
    bottlenecks: u64,
    /// The orders that ended on a board without an instance.
    stuck: u64,
}

fn main() {
    let mut arguments = std::env::args().skip(1).map(|argument| {
        argument
            .parse::<u64>()
            .expect("the arguments are the numbers of puzzles and of orders")
    });
    let puzzles = arguments.next().unwrap_or(400);
    let orders = arguments.next().unwrap_or(20);

    println!("{puzzles} puzzles of each kind, {orders} random orders of play per puzzle.");
    println!();
    println!("                           | cells opened |   with a bottleneck   | bottlenecks |");
    println!(
        "size style      difficulty |   min   mean |  puzzles      orders  |  per order  | stuck"
    );
    for size in [6, 8] {
        for style in [Style::Mixed, Style::SignHeavy] {
            for difficulty in [Difficulty::Easy, Difficulty::Medium] {
                let tally = measure(size, style, difficulty, puzzles, orders);
                println!(
                    "{size:>4} {:<10} {:<10} | {:>5} {:>6.2} | {:>7.1}% {:>10.1}%  | {:>10.3}  | {:>5}",
                    style.name(),
                    difficulty.name(),
                    tally.width.1.unwrap_or(0),
                    ratio(tally.width.0, tally.puzzles),
                    100.0 * ratio(tally.narrow_puzzles, tally.puzzles),
                    100.0 * ratio(tally.narrow_orders, tally.orders),
                    ratio(tally.bottlenecks, tally.orders),
                    tally.stuck,
                );
            }
        }
    }
}

/// Plays the puzzles of the seeds below `puzzles` in `orders` random
/// orders each.
fn measure(size: u8, style: Style, difficulty: Difficulty, puzzles: u64, orders: u64) -> Tally {
    let rules = Rules { hands: Hands::Two };
    let params = GeneratorParams {
        style,
        difficulty: Some(difficulty),
        ..GeneratorParams::new(rules, size)
    };
    let solver = LogicSolver::new(LogicConfig {
        max_tier: difficulty,
        ..LogicConfig::default()
    });
    let mut rng = GameRng::new(ORDERS_SEED);
    let mut tally = Tally::default();
    for seed in 0..puzzles {
        let puzzle = generate_seeded(seed, &params)
            .expect("the request is offered")
            .puzzle;
        let opened = places(&instances(&solver, &puzzle, puzzle.givens()))
            .into_iter()
            .flatten()
            .collect::<BTreeSet<Cell>>()
            .len();
        tally.puzzles += 1;
        tally.width.0 += opened as u64;
        tally.width.1 = Some(tally.width.1.map_or(opened, |least| least.min(opened)));

        let mut narrow = false;
        for _ in 0..orders {
            let (bottlenecks, solved) = play(&solver, &puzzle, &mut rng);
            tally.orders += 1;
            tally.bottlenecks += bottlenecks;
            tally.narrow_orders += u64::from(bottlenecks > 0);
            tally.stuck += u64::from(!solved);
            narrow |= bottlenecks > 0;
        }
        tally.narrow_puzzles += u64::from(narrow);
    }
    tally
}

/// Plays `puzzle` once, with an instance drawn from `rng` on every board.
/// Returns the number of bottlenecks on the way and whether the board
/// became full.
fn play(solver: &LogicSolver, puzzle: &Puzzle, rng: &mut GameRng) -> (u64, bool) {
    let cells = usize::from(puzzle.size()) * usize::from(puzzle.size());
    let mut placed = puzzle.givens().clone();
    let mut bottlenecks = 0;
    loop {
        let empty = cells - placed.count();
        if empty == 0 {
            return (bottlenecks, true);
        }
        let instances = instances(solver, puzzle, &placed);
        if instances.is_empty() {
            return (bottlenecks, false);
        }
        if empty >= 2 && places(&instances).len() == 1 {
            bottlenecks += 1;
        }
        let count = u32::try_from(instances.len()).expect("a board has few instances");
        let drawn = &instances[rng.below(count) as usize];
        for action in &drawn.actions {
            placed.set(action.cell(), Some(action.hand()));
        }
    }
}

/// The instances of the techniques of a line on a board, in the order of
/// the solver.
fn instances(solver: &LogicSolver, puzzle: &Puzzle, placed: &Grid) -> Vec<Step> {
    solver
        .instances(puzzle, placed)
        .expect("the solver knows the game with two hands")
}

/// The places to look on a board: the sets of cells that its instances
/// fill, each set once.
fn places(instances: &[Step]) -> BTreeSet<BTreeSet<Cell>> {
    let cells = |step: &Step| step.actions.iter().map(|action| action.cell()).collect();
    instances.iter().map(cells).collect()
}

/// `part` divided by `whole`, or zero when there is nothing to divide by.
fn ratio(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}
