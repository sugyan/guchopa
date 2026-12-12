//! Measures the sampler of the large boards of the two-hand game: the
//! chain of switch moves behind `sample_solution` at 10x10 and above.
//!
//! ```bash
//! cargo run --release -p guchopa-generator --example sampler_stats -- [SECTION]...
//! ```
//!
//! Without an argument the program prints every section that takes less
//! than a few minutes on four processors. The sections are:
//!
//! - `graph`: all boards at 4x4, 6x6 and 8x8 as a graph whose edges are the
//!   accepted switch moves: its connected components and how many moves a
//!   board has. The graph of 8x8 takes about 2 GB of memory.
//! - `mixing`: the exact distribution of the chain after `t` proposals at
//!   4x4 and 6x6, as its total variation distance to the uniform
//!   distribution, and the second eigenvalue of the chain.
//! - `mixing8` (only when asked for, about half an hour): the same at 8x8,
//!   from the board where the sampler starts.
//! - `compare`: boards of the chain at 8x8 against the exact frequencies of
//!   line patterns, of pairs of neighbouring lines and of the agreement with
//!   the start, for several numbers of proposals, with the exact sampler as
//!   a control.
//! - `decay`: how fast the agreement with the start falls at every size,
//!   which is what the number of proposals of the sampler is scaled by.
//! - `diagnostics`: at 10x10 to 16x16, where no exact numbers exist, the
//!   properties that uniformly drawn boards must have, for the number of
//!   proposals of the sampler and for too few.
//! - `stuck`: a search for the boards with the fewest moves at 6x6, 8x8 and
//!   10x10, which does not go through all boards.
//! - `stuck12` (only when asked for, several hours): the boards of 12x12
//!   that have no move at all.
//! - `speed`: the time that `sample_solution` takes for a board.
//!
//! Every board is drawn from a fixed seed, so all numbers but the times are
//! the same on every run.

use std::env;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Instant;

use guchopa_core::{Cell, Grid, Hand, Hands, Rules, Solution};
use guchopa_generator::{
    GameRng, SwitchChain, diagonal_board, sample_solution, sampled_sizes, switch_proposals,
};
use guchopa_solver::LineTable;

const TWO: Rules = Rules { hands: Hands::Two };

/// The sections that run when none is asked for.
const DEFAULT_SECTIONS: [&str; 7] = [
    "graph",
    "mixing",
    "compare",
    "decay",
    "diagnostics",
    "stuck",
    "speed",
];

fn main() {
    let asked: Vec<String> = env::args().skip(1).collect();
    let known = ["mixing8", "stuck12"];
    for section in &asked {
        let section = section.as_str();
        assert!(
            DEFAULT_SECTIONS.contains(&section) || known.contains(&section),
            "unknown section {section}"
        );
    }
    let wanted = |section: &str| {
        if asked.is_empty() {
            DEFAULT_SECTIONS.contains(&section)
        } else {
            asked.iter().any(|name| name == section)
        }
    };
    if wanted("graph") {
        graph_section();
    }
    if wanted("mixing") {
        mixing_section(4, 120, 10);
        mixing_section(6, 2_000, 100);
    }
    if wanted("mixing8") {
        mixing_section(8, 4_000, 100);
    }
    if wanted("compare") {
        compare_section();
    }
    if wanted("decay") {
        decay_section();
    }
    if wanted("diagnostics") {
        diagnostics_section();
    }
    if wanted("stuck") {
        stuck_section();
    }
    if wanted("stuck12") {
        stuck12_section();
    }
    if wanted("speed") {
        speed_section();
    }
}

// ----------------------------------------------------------------------
// Helpers
// ----------------------------------------------------------------------

/// Runs `job` for every number below `jobs`, on all processors, and returns
/// the results in the order of the numbers.
fn in_parallel<T: Send>(jobs: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism().map_or(1, usize::from);
    let mut results: Vec<(usize, T)> = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= jobs {
                            break done;
                        }
                        done.push((index, job(index)));
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("a worker panicked"))
            .collect()
    });
    results.sort_by_key(|&(index, _)| index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// A chi-square statistic with its degrees of freedom.
#[derive(Clone, Copy)]
struct ChiSquare {
    value: f64,
    freedom: usize,
}

impl ChiSquare {
    /// The statistic on the scale of a standard normal variable, by the
    /// approximation of Wilson and Hilferty: about 0 for a sample that
    /// fits, and above 3 once in 700 such samples.
    fn z(self) -> f64 {
        let freedom = self.freedom as f64;
        let spread = 2.0 / (9.0 * freedom);
        ((self.value / freedom).cbrt() - (1.0 - spread)) / spread.sqrt()
    }

    /// Compares counts with the probabilities of their classes. Classes in
    /// which fewer than five are expected count as one class.
    fn against(observed: &[u64], probabilities: &[f64]) -> ChiSquare {
        let total = observed.iter().sum::<u64>() as f64;
        let (mut value, mut classes) = (0.0, 0);
        let (mut rare_seen, mut rare_expected) = (0.0, 0.0);
        for (&seen, &probability) in observed.iter().zip(probabilities) {
            let expected = total * probability;
            if expected < 5.0 {
                rare_seen += seen as f64;
                rare_expected += expected;
            } else {
                value += (seen as f64 - expected).powi(2) / expected;
                classes += 1;
            }
        }
        if rare_expected > 0.0 {
            value += (rare_seen - rare_expected).powi(2) / rare_expected;
            classes += 1;
        }
        ChiSquare {
            value,
            freedom: classes - 1,
        }
    }

    /// Compares the counts of two samples of the same classes with each
    /// other. Classes that neither sample has seen are left out.
    fn between(first: &[u32], second: &[u32]) -> ChiSquare {
        let size = |counts: &[u32]| counts.iter().map(|&count| f64::from(count)).sum::<f64>();
        let ratio = (size(second) / size(first)).sqrt();
        let (mut value, mut classes) = (0.0, 0);
        for (&a, &b) in first.iter().zip(second) {
            if a + b > 0 {
                let (a, b) = (f64::from(a), f64::from(b));
                value += (a * ratio - b / ratio).powi(2) / (a + b);
                classes += 1;
            }
        }
        ChiSquare {
            value,
            freedom: classes - 1,
        }
    }
}

/// The largest of some numbers.
fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::NEG_INFINITY, f64::max)
}

/// The patterns of the lines of a size as bit masks of the places that
/// hold paper, and the index of every such mask in the line table.
struct Patterns {
    masks: Vec<u16>,
    index: Vec<u16>,
}

impl Patterns {
    fn new(size: u8) -> Patterns {
        let table = LineTable::get(TWO, size).expect("the size is allowed");
        let masks: Vec<u16> = (0..table.len())
            .map(|index| table.masks(index)[Hand::Paper.index()])
            .collect();
        let mut index = vec![u16::MAX; 1 << size];
        for (number, &mask) in masks.iter().enumerate() {
            index[usize::from(mask)] = u16::try_from(number).expect("fewer than 2^16 patterns");
        }
        Patterns { masks, index }
    }

    fn len(&self) -> usize {
        self.masks.len()
    }

    /// The index of the pattern with the given mask.
    fn of(&self, mask: u16) -> usize {
        usize::from(self.index[usize::from(mask)])
    }
}

/// The rows and then the columns of the board of a chain, as bit masks of
/// the places that hold paper.
fn lines_of(chain: &SwitchChain) -> Vec<u16> {
    let size = chain.size();
    let mut lines = vec![0; 2 * usize::from(size)];
    for cell in Cell::all(size) {
        if chain.get(cell) == Hand::Paper {
            lines[usize::from(cell.row)] |= 1 << cell.col;
            lines[usize::from(size) + usize::from(cell.col)] |= 1 << cell.row;
        }
    }
    lines
}

/// The board after `proposals` proposals of a chain that starts at the
/// diagonal board, as [`lines_of`] gives it.
fn chain_lines(rng: &mut GameRng, start: &SwitchChain, proposals: u32) -> Vec<u16> {
    let mut chain = start.clone();
    chain.run(rng, proposals);
    lines_of(&chain)
}

/// The chain at the board where the sampler starts.
fn start_of(size: u8) -> SwitchChain {
    SwitchChain::new(&diagonal_board(TWO, size).expect("the size is allowed"))
}

/// In how many cells two boards, given by their rows, hold the same hand.
fn agreement(size: u8, rows: &[u16], other: &[u16]) -> u32 {
    let n = usize::from(size);
    let differing: u32 = rows[..n]
        .iter()
        .zip(&other[..n])
        .map(|(a, b)| (a ^ b).count_ones())
        .sum();
    u32::from(size) * u32::from(size) - differing
}

// ----------------------------------------------------------------------
// All boards of a small size
// ----------------------------------------------------------------------

/// Every full board of a size up to 8, in ascending order. A board is a
/// number here: the bit `row * size + col` is set when the cell holds
/// paper.
fn all_boards(size: u8) -> Vec<u64> {
    let patterns = Patterns::new(size);
    let mut boards = Vec::new();
    extend_board(
        &patterns.masks,
        usize::from(size),
        &mut Vec::new(),
        &mut boards,
    );
    boards.sort_unstable();
    boards
}

/// Adds every board that starts with `rows` to `boards`.
fn extend_board(lines: &[u16], n: usize, rows: &mut Vec<u16>, boards: &mut Vec<u64>) {
    if rows.len() == n {
        let key = rows
            .iter()
            .rev()
            .fold(0, |key, &row| key << n | u64::from(row));
        boards.push(key);
        return;
    }
    let full = (1 << n) - 1;
    for &line in lines {
        let three = match rows[..] {
            [.., a, b] => line & a & b != 0 || !(line | a | b) & full != 0,
            _ => false,
        };
        let fits = !three
            && (0..n).all(|col| {
                let above = rows.iter().filter(|&&row| row >> col & 1 == 1).count();
                let papers = above + usize::from(line >> col & 1);
                papers <= n / 2 && rows.len() + 1 - papers <= n / 2
            });
        if fits {
            rows.push(line);
            extend_board(lines, n, rows, boards);
            rows.pop();
        }
    }
}

/// The board with the given number.
fn solution(size: u8, key: u64) -> Solution {
    let mut grid = Grid::new(size);
    for cell in Cell::all(size) {
        let hand = if key >> cell.index(size) & 1 == 1 {
            Hand::Paper
        } else {
            Hand::Rock
        };
        grid.set(cell, Some(hand));
    }
    Solution::new(TWO, &grid).expect("the number stands for a valid board")
}

/// The number of a board that is given by its rows.
fn key_of(size: u8, rows: &[u16]) -> u64 {
    rows[..usize::from(size)]
        .iter()
        .rev()
        .fold(0, |key, &row| key << size | u64::from(row))
}

/// The rows and then the columns of the board with the given number.
fn lines_of_key(size: u8, key: u64) -> Vec<u16> {
    let n = usize::from(size);
    let mut lines = vec![0_u16; 2 * n];
    for row in 0..n {
        for col in 0..n {
            if key >> (row * n + col) & 1 == 1 {
                lines[row] |= 1 << col;
                lines[n + col] |= 1 << row;
            }
        }
    }
    lines
}

/// All boards of a size and, for each of them, the boards that one accepted
/// switch move leads to.
struct Graph {
    size: u8,
    boards: Vec<u64>,
    /// Where the moves of every board start in `moves`, and the end of the
    /// last.
    starts: Vec<usize>,
    /// The indices of the boards that the moves lead to.
    moves: Vec<u32>,
}

impl Graph {
    /// Builds the graph by trying every pair of rows with every pair of
    /// columns on every board, with [`SwitchChain::switch`].
    fn new(size: u8) -> Graph {
        const CHUNK: usize = 1 << 14;
        let boards = all_boards(size);
        let n = usize::from(size);
        let parts = in_parallel(boards.len().div_ceil(CHUNK), |part| {
            let mut counts = Vec::new();
            let mut moves = Vec::new();
            for &key in boards.iter().skip(part * CHUNK).take(CHUNK) {
                let mut chain = SwitchChain::new(&solution(size, key));
                let before = moves.len();
                for r1 in 0..size {
                    for r2 in r1 + 1..size {
                        for c1 in 0..size {
                            for c2 in c1 + 1..size {
                                if !chain.switch([r1, r2], [c1, c2]) {
                                    continue;
                                }
                                assert!(chain.switch([r1, r2], [c1, c2]), "a move leads back");
                                let bit = |row: u8, col: u8| {
                                    1_u64 << (usize::from(row) * n + usize::from(col))
                                };
                                let other =
                                    key ^ bit(r1, c1) ^ bit(r1, c2) ^ bit(r2, c1) ^ bit(r2, c2);
                                let index = boards
                                    .binary_search(&other)
                                    .expect("a move leads to a board");
                                moves.push(u32::try_from(index).expect("fewer than 2^32 boards"));
                            }
                        }
                    }
                }
                counts.push(moves.len() - before);
            }
            (counts, moves)
        });
        let mut starts = vec![0];
        let mut moves = Vec::new();
        for (counts, part) in parts {
            for count in counts {
                starts.push(starts[starts.len() - 1] + count);
            }
            moves.extend(part);
        }
        Graph {
            size,
            boards,
            starts,
            moves,
        }
    }

    fn len(&self) -> usize {
        self.boards.len()
    }

    /// The boards that the moves of a board lead to.
    fn moves(&self, board: usize) -> &[u32] {
        &self.moves[self.starts[board]..self.starts[board + 1]]
    }

    /// The index of the board where the sampler starts.
    fn start(&self) -> usize {
        let key = key_of(self.size, &lines_of(&start_of(self.size)));
        self.boards
            .binary_search(&key)
            .expect("the start is a board")
    }

    /// The number of pairs of rows times the number of pairs of columns:
    /// one proposal makes each move of a board with one chance in this
    /// number.
    fn proposals(&self) -> f64 {
        let n = f64::from(self.size);
        (n * (n - 1.0) / 2.0).powi(2)
    }

    /// The sizes of the connected components, the largest first.
    fn components(&self) -> Vec<usize> {
        let mut seen = vec![false; self.len()];
        let mut sizes = Vec::new();
        let mut open = Vec::new();
        for first in 0..self.len() {
            if seen[first] {
                continue;
            }
            seen[first] = true;
            open.push(first);
            let mut size = 0;
            while let Some(board) = open.pop() {
                size += 1;
                for &other in self.moves(board) {
                    if !seen[other as usize] {
                        seen[other as usize] = true;
                        open.push(other as usize);
                    }
                }
            }
            sizes.push(size);
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes
    }

    /// One proposal of the chain: `to` becomes the distribution after a
    /// proposal from the distribution `from`. The matrix of the chain is
    /// symmetric, so the same step multiplies any vector by it.
    fn step(&self, from: &[f64], to: &mut [f64]) {
        const CHUNK: usize = 1 << 16;
        let weight = 1.0 / self.proposals();
        let next = AtomicUsize::new(0);
        let chunks: Vec<_> = to.chunks_mut(CHUNK).map(std::sync::Mutex::new).collect();
        let workers = thread::available_parallelism().map_or(1, usize::from);
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        let chunk = next.fetch_add(1, Ordering::Relaxed);
                        let Some(slots) = chunks.get(chunk) else {
                            break;
                        };
                        let mut slots = slots.lock().expect("no worker panicked");
                        for (offset, slot) in slots.iter_mut().enumerate() {
                            let board = chunk * CHUNK + offset;
                            let moves = self.moves(board);
                            let arriving: f64 =
                                moves.iter().map(|&other| from[other as usize]).sum();
                            let leaving = moves.len() as f64 * from[board];
                            *slot = from[board] + weight * (arriving - leaving);
                        }
                    }
                });
            }
        });
    }
}

// ----------------------------------------------------------------------
// graph
// ----------------------------------------------------------------------

fn graph_section() {
    println!("== graph: the boards and the accepted switch moves between them ==");
    println!();
    println!("                              moves of a board");
    println!("size     boards  components   least    mean  most  at the start  proposals");
    for size in [4, 6, 8] {
        let graph = Graph::new(size);
        let components = graph.components();
        let degrees: Vec<usize> = (0..graph.len())
            .map(|board| graph.moves(board).len())
            .collect();
        let least = *degrees.iter().min().expect("there are boards");
        let most = *degrees.iter().max().expect("there are boards");
        let fewest = degrees.iter().filter(|&&degree| degree == least).count();
        println!(
            "{size:>4} {:>10} {:>11} {least:>4} ({fewest:>2}) {:>6.2} {most:>5} {:>13} {:>10}",
            graph.len(),
            components.len(),
            graph.moves.len() as f64 / graph.len() as f64,
            degrees[graph.start()],
            graph.proposals(),
        );
        if components.len() > 1 {
            println!("     sizes of the components: {components:?}");
        }
    }
    println!();
    println!("In brackets: how many boards have the least number of moves. A proposal");
    println!("picks one of the pairs of rows and one of the pairs of columns; the last");
    println!("column is the number of these choices.");
    println!();
}

// ----------------------------------------------------------------------
// mixing
// ----------------------------------------------------------------------

/// The total variation distance of a distribution to the uniform one.
fn distance(distribution: &[f64]) -> f64 {
    let uniform = 1.0 / distribution.len() as f64;
    distribution
        .iter()
        .map(|p| (p - uniform).abs())
        .sum::<f64>()
        / 2.0
}

/// The second largest eigenvalue of the chain and its eigenvector, by
/// repeated multiplication of a vector whose entries add up to zero.
/// Returns `None` when the value does not settle within `limit` steps.
fn second_eigenvalue(graph: &Graph, limit: usize) -> Option<(f64, Vec<f64>)> {
    let count = graph.len();
    // Any start will do that is not orthogonal to the eigenvector.
    let mut vector: Vec<f64> = (0..count)
        .map(|index| (index as f64 * 0.618_033_988_749_895).fract() - 0.5)
        .collect();
    let mut image = vec![0.0; count];
    let mut value = 0.0;
    for step in 0..limit {
        let mean = vector.iter().sum::<f64>() / count as f64;
        vector.iter_mut().for_each(|entry| *entry -= mean);
        let norm = vector.iter().map(|entry| entry * entry).sum::<f64>().sqrt();
        vector.iter_mut().for_each(|entry| *entry /= norm);
        graph.step(&vector, &mut image);
        let quotient: f64 = vector.iter().zip(&image).map(|(a, b)| a * b).sum();
        std::mem::swap(&mut vector, &mut image);
        if step > 100 && (quotient - value).abs() < 1e-13 {
            return Some((quotient, vector));
        }
        value = quotient;
    }
    None
}

fn mixing_section(size: u8, horizon: usize, every: usize) {
    println!("== mixing: the exact distribution after t proposals at {size}x{size} ==");
    println!();
    let graph = Graph::new(size);
    let count = graph.len();
    let begin = graph.start();
    let mut starts = vec![("the start", begin)];
    // The spectrum of 8x8 would take hours of multiplications.
    if size < 8 {
        let (value, vector) = second_eigenvalue(&graph, 1_000_000).expect("the value settles");
        println!(
            "second eigenvalue {value:.6}: relaxation time {:.1} proposals",
            1.0 / (1.0 - value)
        );
        let slowest = (0..count)
            .max_by(|&a, &b| vector[a].abs().total_cmp(&vector[b].abs()))
            .expect("there are boards");
        let fewest = (0..count)
            .min_by_key(|&board| graph.moves(board).len())
            .expect("there are boards");
        // The entries of the eigenvector, with 1 for their root mean square.
        let scale = (count as f64).sqrt() / vector.iter().map(|x| x * x).sum::<f64>().sqrt();
        for (name, board) in [
            ("the start", begin),
            ("fewest moves", fewest),
            ("slowest", slowest),
        ] {
            println!(
                "{name:>14}: board {:#x}, {} moves, entry of the eigenvector {:.3}",
                graph.boards[board],
                graph.moves(board).len(),
                (vector[board] * scale).abs()
            );
        }
        starts.push(("fewest moves", fewest));
        starts.push(("slowest", slowest));
    }
    println!();

    // The agreement of every board with the start, to follow its mean.
    let begin_rows = lines_of_key(size, graph.boards[begin]);
    let agreeing: Vec<f64> = graph
        .boards
        .iter()
        .map(|&key| f64::from(agreement(size, &lines_of_key(size, key), &begin_rows)))
        .collect();
    let half = f64::from(size) * f64::from(size) / 2.0;

    let mut distributions: Vec<Vec<f64>> = starts
        .iter()
        .map(|&(_, board)| {
            let mut distribution = vec![0.0; count];
            distribution[board] = 1.0;
            distribution
        })
        .collect();
    let mut next = vec![0.0; count];
    let limits = [1e-2, 1e-3, 1e-4, 1e-6];
    let mut reached = vec![[None; 4]; starts.len()];
    println!("total variation distance to the uniform distribution, by the first board,");
    println!("and the mean number of cells that agree with the start, less {half}:");
    print!("     t");
    for (name, _) in &starts {
        print!(" {name:>13}");
    }
    println!("     agreement");
    for t in 0..=horizon {
        let distances: Vec<f64> = distributions.iter().map(|d| distance(d)).collect();
        for (reached, &distance) in reached.iter_mut().zip(&distances) {
            for (slot, limit) in reached.iter_mut().zip(limits) {
                if slot.is_none() && distance < limit {
                    *slot = Some(t);
                }
            }
        }
        if t % every == 0 {
            print!("{t:>6}");
            for distance in &distances {
                print!(" {distance:>13.3e}");
            }
            let mean: f64 = distributions[0]
                .iter()
                .zip(&agreeing)
                .map(|(p, a)| p * a)
                .sum();
            println!(" {:>13.3e}", mean - half);
        }
        for distribution in &mut distributions {
            graph.step(distribution, &mut next);
            std::mem::swap(distribution, &mut next);
        }
    }
    println!();
    println!("first t with a distance below");
    print!("      ");
    for (name, _) in &starts {
        print!(" {name:>13}");
    }
    println!();
    for (index, limit) in limits.iter().enumerate() {
        print!("{limit:>6.0e}");
        for reached in &reached {
            match reached[index] {
                Some(t) => print!(" {t:>13}"),
                None => print!(" {:>13}", format!("> {horizon}")),
            }
        }
        println!();
    }
    println!();
}

// ----------------------------------------------------------------------
// compare
// ----------------------------------------------------------------------

/// Counts of what the boards of one size look like: the pattern of every
/// line, the patterns of every two neighbouring lines, and the number of
/// cells that agree with the start.
struct Tally {
    size: u8,
    patterns: usize,
    /// For every line, rows first: how often it has each pattern.
    lines: Vec<u64>,
    /// For every line but the last row and the last column: how often it
    /// and the next line have each pair of patterns.
    pairs: Vec<u64>,
    /// How often each number of cells agrees with the start.
    agreement: Vec<u64>,
}

impl Tally {
    fn new(size: u8, patterns: &Patterns) -> Tally {
        let n = usize::from(size);
        let patterns = patterns.len();
        Tally {
            size,
            patterns,
            lines: vec![0; 2 * n * patterns],
            pairs: vec![0; 2 * n * patterns * patterns],
            agreement: vec![0; n * n + 1],
        }
    }

    /// Counts a board, given by its rows and columns.
    fn add(&mut self, lines: &[u16], patterns: &Patterns, start: &[u16]) {
        let n = usize::from(self.size);
        for (line, &mask) in lines.iter().enumerate() {
            let pattern = patterns.of(mask);
            self.lines[line * self.patterns + pattern] += 1;
            // The last row has no row after it, and the last column no
            // column.
            if line % n != n - 1 {
                let next = patterns.of(lines[line + 1]);
                self.pairs[(line * self.patterns + pattern) * self.patterns + next] += 1;
            }
        }
        self.agreement[agreement(self.size, lines, start) as usize] += 1;
    }

    fn merge(&mut self, other: &Tally) {
        let sum = |into: &mut Vec<u64>, from: &Vec<u64>| {
            into.iter_mut().zip(from).for_each(|(a, b)| *a += b);
        };
        sum(&mut self.lines, &other.lines);
        sum(&mut self.pairs, &other.pairs);
        sum(&mut self.agreement, &other.agreement);
    }

    /// The share of every count in the number of boards.
    fn shares(counts: &[u64], boards: u64) -> Vec<f64> {
        counts
            .iter()
            .map(|&count| count as f64 / boards as f64)
            .collect()
    }

    /// Compares these counts with those of all boards: the largest z over
    /// the lines, the largest z over the pairs of neighbouring lines, and
    /// the z of the agreement with the start.
    fn against(&self, exact: &Tally) -> [f64; 3] {
        let n = usize::from(self.size);
        let boards: u64 = exact.agreement.iter().sum();
        let line = self.patterns;
        let pair = self.patterns * self.patterns;
        let lines = (0..2 * n).map(|index| {
            let range = index * line..(index + 1) * line;
            let expected = Tally::shares(&exact.lines[range.clone()], boards);
            ChiSquare::against(&self.lines[range], &expected).z()
        });
        let pairs = (0..2 * n).filter(|index| index % n != n - 1).map(|index| {
            let range = index * pair..(index + 1) * pair;
            let expected = Tally::shares(&exact.pairs[range.clone()], boards);
            ChiSquare::against(&self.pairs[range], &expected).z()
        });
        let expected = Tally::shares(&exact.agreement, boards);
        [
            largest(lines),
            largest(pairs),
            ChiSquare::against(&self.agreement, &expected).z(),
        ]
    }
}

/// Draws `chunks` times `per_chunk` boards with `draw` and counts them.
/// Every chunk has its own generator, seeded with `seed` and its number.
fn tally(
    size: u8,
    patterns: &Patterns,
    seed: u64,
    chunks: usize,
    per_chunk: usize,
    draw: impl Fn(&mut GameRng) -> Vec<u16> + Sync,
) -> Tally {
    let start = lines_of(&start_of(size));
    let parts = in_parallel(chunks, |chunk| {
        let mut rng = GameRng::new(seed << 32 | chunk as u64);
        let mut tally = Tally::new(size, patterns);
        for _ in 0..per_chunk {
            tally.add(&draw(&mut rng), patterns, &start);
        }
        tally
    });
    let mut total = Tally::new(size, patterns);
    for part in &parts {
        total.merge(part);
    }
    total
}

fn compare_section() {
    const SIZE: u8 = 8;
    const CHUNKS: usize = 100;
    const PER_CHUNK: usize = 2_000;
    println!("== compare: boards of the chain at 8x8 against all 8x8 boards ==");
    println!();
    let patterns = Patterns::new(SIZE);
    let start = start_of(SIZE);
    let start_lines = lines_of(&start);
    let mut exact = Tally::new(SIZE, &patterns);
    for key in all_boards(SIZE) {
        exact.add(&lines_of_key(SIZE, key), &patterns, &start_lines);
    }
    println!(
        "{} boards per row. Each number is a chi-square statistic against the exact",
        CHUNKS * PER_CHUNK
    );
    println!("frequencies, on the scale of a standard normal variable (z): the largest of");
    println!("the 16 lines for their patterns (33 degrees of freedom each), the largest of");
    println!("the 14 pairs of neighbouring lines for their two patterns, and the number of");
    println!("cells that agree with the start.");
    println!();
    println!("proposals            lines     pairs  agreement");
    let formula = switch_proposals(SIZE);
    for (seed, proposals) in (1..).zip([125, 250, 500, 1_000, 2_000, 4_000, 8_000, formula]) {
        let counts = tally(SIZE, &patterns, seed, CHUNKS, PER_CHUNK, |rng| {
            chain_lines(rng, &start, proposals)
        });
        let [lines, pairs, agreement] = counts.against(&exact);
        let note = if proposals == formula { " (n^5)" } else { "" };
        println!("{proposals:>9}{note:<8} {lines:>8.1} {pairs:>9.1} {agreement:>10.1}");
    }
    // The exact sampler is slow at this size, so it draws a fifth of the
    // boards; z is on the same scale for any number of boards.
    let counts = tally(SIZE, &patterns, 100, CHUNKS, PER_CHUNK / 5, |rng| {
        let board = sample_solution(rng, TWO, SIZE).expect("the size is sampled");
        lines_of(&SwitchChain::new(&board))
    });
    let [lines, pairs, agreement] = counts.against(&exact);
    println!("exact sampler     {lines:>8.1} {pairs:>9.1} {agreement:>10.1}");
    println!();
    println!(
        "The last row is the control: {} boards of the exact sampler.",
        CHUNKS * PER_CHUNK / 5
    );
    println!();
}

// ----------------------------------------------------------------------
// decay
// ----------------------------------------------------------------------

fn decay_section() {
    const CHUNKS: usize = 40;
    const PER_CHUNK: usize = 500;
    const POINTS: usize = 40;
    println!("== decay: how fast the chain forgets its start ==");
    println!();
    println!(
        "{} chains per size. The mean number of cells that agree with the start falls",
        CHUNKS * PER_CHUNK
    );
    println!("to half the cells like exp(-t / tau); tau is fitted where the excess is");
    println!("between 30 % and 3 % of its first value. `accepted` is the share of accepted");
    println!("proposals in the long run.");
    println!();
    println!("size  accepted      tau  proposals  proposals / tau");
    for size in [4, 6, 8, 10, 12, 14, 16] {
        let start = start_of(size);
        let start_lines = lines_of(&start);
        let n = u32::from(size);
        let half = f64::from(n * n) / 2.0;
        let step = (n.pow(4) / 80).max(1);

        // The share of accepted proposals, after a long run from the start.
        let mut rng = GameRng::new(u64::from(size));
        let mut chain = start.clone();
        chain.run(&mut rng, 1_000_000);
        let accepted = f64::from(chain.run(&mut rng, 2_000_000)) / 2e6;

        let parts = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new(u64::from(size) << 32 | chunk as u64);
            let mut sums = [0.0; POINTS];
            for _ in 0..PER_CHUNK {
                let mut chain = start.clone();
                for sum in &mut sums {
                    chain.run(&mut rng, step);
                    *sum += f64::from(agreement(size, &lines_of(&chain), &start_lines)) - half;
                }
            }
            sums
        });
        // A line through the logarithm of the excess, by least squares.
        let chains = (CHUNKS * PER_CHUNK) as f64;
        let points: Vec<(f64, f64)> = (0..POINTS)
            .map(|point| {
                let mean = parts.iter().map(|sums| sums[point]).sum::<f64>() / chains;
                (f64::from(step) * (point + 1) as f64, mean / half)
            })
            .filter(|&(_, excess)| (0.03..=0.3).contains(&excess))
            .map(|(t, excess)| (t, excess.ln()))
            .collect();
        let count = points.len() as f64;
        let mean_t = points.iter().map(|&(t, _)| t).sum::<f64>() / count;
        let mean_y = points.iter().map(|&(_, y)| y).sum::<f64>() / count;
        let slope = points
            .iter()
            .map(|&(t, y)| (t - mean_t) * (y - mean_y))
            .sum::<f64>()
            / points
                .iter()
                .map(|&(t, _)| (t - mean_t).powi(2))
                .sum::<f64>();
        let tau = -1.0 / slope;
        let proposals = switch_proposals(size);
        println!(
            "{size:>4} {accepted:>9.4} {tau:>8.0} {proposals:>10} {:>16.0}",
            f64::from(proposals) / tau,
        );
    }
    println!();
}

// ----------------------------------------------------------------------
// diagnostics
// ----------------------------------------------------------------------

/// What the boards of a chain look like at a size without exact numbers.
struct Diagnosis {
    /// The sum and the sum of the squares of the numbers of cells that
    /// agree with the start.
    agreement: [f64; 2],
    /// The pattern counts of every line, rows first, in the boards with an
    /// even number and in those with an odd number. Two lines are compared
    /// across the two halves, so that the two samples are independent.
    halves: [Vec<u32>; 2],
}

fn diagnose(size: u8, patterns: &Patterns, proposals: u32, seed: u64) -> [f64; 3] {
    const CHUNKS: usize = 40;
    const PER_CHUNK: usize = 500;
    let n = usize::from(size);
    let start = start_of(size);
    let start_lines = lines_of(&start);
    let width = patterns.len();
    let parts = in_parallel(CHUNKS, |chunk| {
        let mut rng = GameRng::new(seed << 32 | chunk as u64);
        let mut part = Diagnosis {
            agreement: [0.0; 2],
            halves: [vec![0; 2 * n * width], vec![0; 2 * n * width]],
        };
        for board in 0..PER_CHUNK {
            let lines = chain_lines(&mut rng, &start, proposals);
            let agreeing = f64::from(agreement(size, &lines, &start_lines));
            part.agreement[0] += agreeing;
            part.agreement[1] += agreeing * agreeing;
            for (line, &mask) in lines.iter().enumerate() {
                part.halves[board % 2][line * width + patterns.of(mask)] += 1;
            }
        }
        part
    });
    let mut total = Diagnosis {
        agreement: [0.0; 2],
        halves: [vec![0; 2 * n * width], vec![0; 2 * n * width]],
    };
    for part in &parts {
        for half in 0..2 {
            total.agreement[half] += part.agreement[half];
            let counts = total.halves[half].iter_mut().zip(&part.halves[half]);
            counts.for_each(|(a, b)| *a += b);
        }
    }

    // The mean agreement against half the cells, in standard errors.
    let boards = (CHUNKS * PER_CHUNK) as f64;
    let mean = total.agreement[0] / boards;
    let variance = total.agreement[1] / boards - mean * mean;
    let agreement = (mean - (n * n) as f64 / 2.0) / (variance / boards).sqrt();

    let line = |half: usize, line: usize| &total.halves[half][line * width..(line + 1) * width];
    let compare =
        |first: usize, second: usize| ChiSquare::between(line(0, first), line(1, second)).z();
    // Every line with its mirror image: the row i with the row n - 1 - i,
    // and the same for the columns.
    let mirrored = (0..2 * n)
        .filter(|index| index % n < n / 2)
        .map(|index| compare(index, index - index % n + n - 1 - index % n));
    // Every row with the column of the same number.
    let transposed = (0..n).map(|row| compare(row, n + row));
    [agreement, largest(mirrored), largest(transposed)]
}

fn diagnostics_section() {
    println!("== diagnostics: what uniformly drawn boards must show, at 10x10 to 16x16 ==");
    println!();
    println!("20000 boards per row. Exchanging the hands, mirroring and transposing map");
    println!("boards to boards, so with uniformly drawn boards");
    println!("  - half the cells agree with the start on average (`agreement`: the");
    println!("    difference from that in standard errors);");
    println!("  - a line has the patterns of its mirror image equally often (`mirrored`:");
    println!("    the largest z of the chi-square tests of the n pairs of such lines);");
    println!("  - a row has the patterns of the column with its number equally often");
    println!("    (`transposed`: the largest z of n tests).");
    println!("The start is its own transpose, so the last holds for any number of");
    println!("proposals: it checks the program and not the number of proposals.");
    println!();
    println!("size  patterns   proposals          agreement  mirrored  transposed");
    for (seed, size) in (1..).zip([10, 12, 14, 16]) {
        let patterns = Patterns::new(size);
        let formula = switch_proposals(size);
        for (step, divisor) in (0..).zip([256, 64, 16, 1]) {
            let proposals = formula / divisor;
            let [agreement, mirrored, transposed] =
                diagnose(size, &patterns, proposals, seed * 10 + step);
            let note = match divisor {
                1 => "(n^5)".to_string(),
                _ => format!("(1/{divisor})"),
            };
            println!(
                "{size:>4} {:>9} {proposals:>11} {note:<8} {agreement:>9.1} {mirrored:>9.1} {transposed:>11.1}",
                patterns.len()
            );
        }
    }
    println!();
}

// ----------------------------------------------------------------------
// stuck
// ----------------------------------------------------------------------

/// A search for the boards with at most `most` accepted moves, row by row
/// from the top. It counts the moves of the rows that are placed and turns
/// back as soon as there are too many, so it never sees most boards.
struct Stuck {
    n: usize,
    most: u32,
    lines: Vec<u16>,
    rows: Vec<u16>,
    /// For every column: the rows in which it holds paper.
    cols: Vec<u16>,
    /// How many boards have each number of moves up to `most`.
    found: Vec<u64>,
    /// The first boards that were found, as their rows.
    examples: Vec<Vec<u16>>,
}

/// Whether a line holds three equal hands in a row among its first `known`
/// places; `papers` has the places that hold paper.
fn three_equal(papers: u16, known: usize) -> bool {
    let rocks = !papers & ((1 << known) - 1);
    let papers = papers & ((1 << known) - 1);
    papers & papers >> 1 & papers >> 2 != 0 || rocks & rocks >> 1 & rocks >> 2 != 0
}

impl Stuck {
    /// Searches the boards whose first row is the line with the given
    /// index.
    fn search(size: u8, most: u32, first: usize) -> Stuck {
        let n = usize::from(size);
        let mut search = Stuck {
            n,
            most,
            lines: Patterns::new(size).masks,
            rows: Vec::new(),
            cols: vec![0; n],
            found: vec![0; most as usize + 1],
            examples: Vec::new(),
        };
        let line = search.lines[first];
        search.place(line, 0);
        search
    }

    /// The accepted moves of the rows `upper` and `lower`. Only the rows
    /// that are placed count for the columns, so the result is final once
    /// two more rows are placed below `lower`, or when the board is full.
    fn moves(&self, upper: usize, lower: usize) -> u32 {
        let (n, known) = (self.n, self.rows.len());
        let (a, b) = (self.rows[upper], self.rows[lower]);
        let in_cols = 1 << upper | 1 << lower;
        let mut count = 0;
        for c1 in (0..n).filter(|&col| (a & !b) >> col & 1 == 1) {
            for c2 in (0..n).filter(|&col| (!a & b) >> col & 1 == 1) {
                let in_rows = 1 << c1 | 1 << c2;
                let refused = three_equal(a ^ in_rows, n)
                    || three_equal(b ^ in_rows, n)
                    || three_equal(self.cols[c1] ^ in_cols, known)
                    || three_equal(self.cols[c2] ^ in_cols, known);
                count += u32::from(!refused);
            }
        }
        count
    }

    /// Places `line` as the next row, with `moves` moves counted so far,
    /// and goes on from there.
    fn place(&mut self, line: u16, mut moves: u32) {
        let (n, row) = (self.n, self.rows.len());
        let fits = (0..n).all(|col| {
            let papers = (self.cols[col].count_ones() + u32::from(line >> col & 1)) as usize;
            papers <= n / 2 && row + 1 - papers <= n / 2 && {
                let col = self.cols[col] | (line >> col & 1) << row;
                row < 2 || !three_equal(col >> (row - 2), 3)
            }
        });
        if !fits {
            return;
        }
        self.rows.push(line);
        for col in 0..n {
            self.cols[col] |= (line >> col & 1) << row;
        }
        // The moves of a row are final when the two rows below it are
        // placed; the last two rows have none below them.
        let mut finished = Vec::new();
        if row >= 2 {
            finished.push(row - 2);
        }
        if row + 1 == n {
            finished.extend([n - 2, n - 1]);
        }
        for lower in finished {
            for upper in 0..lower {
                moves += self.moves(upper, lower);
            }
        }
        if moves <= self.most {
            if row + 1 == n {
                self.found[moves as usize] += 1;
                if self.examples.len() < 3 || n >= 12 {
                    self.examples.push(self.rows.clone());
                }
            } else {
                for index in 0..self.lines.len() {
                    self.place(self.lines[index], moves);
                }
            }
        }
        self.rows.pop();
        for col in 0..n {
            self.cols[col] &= !(1 << row);
        }
    }
}

/// The boards of a size with at most `most` moves: how many have each
/// number of moves, and some of them. With `classes`, only one first row
/// of every class under exchanging the hands and mirroring is searched;
/// both keep the number of moves of a board.
fn stuck(size: u8, most: u32, classes: bool) -> (Vec<u64>, Vec<Vec<u16>>) {
    let lines = Patterns::new(size).masks;
    let full = (1_u16 << size) - 1;
    let firsts: Vec<usize> = (0..lines.len())
        .filter(|&index| {
            let line = lines[index];
            let mirror = line.reverse_bits() >> (16 - size);
            !classes || line == line.min(!line & full).min(mirror).min(!mirror & full)
        })
        .collect();
    let parts = in_parallel(firsts.len(), |part| Stuck::search(size, most, firsts[part]));
    let mut found = vec![0; most as usize + 1];
    let mut examples = Vec::new();
    for part in parts {
        found.iter_mut().zip(&part.found).for_each(|(a, b)| *a += b);
        examples.extend(part.examples);
    }
    (found, examples)
}

/// Prints a board that is given by its rows.
fn print_rows(size: u8, rows: &[u16]) {
    for row in rows {
        let text: String = (0..size)
            .map(|col| if row >> col & 1 == 1 { 'P' } else { 'R' })
            .collect();
        println!("    {text}");
    }
}

fn stuck_section() {
    println!("== stuck: the boards with the fewest accepted moves ==");
    println!();
    println!("size  boards by their number of moves, from no move upwards");
    for (size, most) in [(6, 7), (8, 3), (10, 0)] {
        let (found, _) = stuck(size, most, false);
        println!("{size:>4}  {found:?}");
    }
    println!();
    println!("The search turns back from a board as soon as it has more moves, so it");
    println!("reaches 10x10, where the boards cannot be listed: every board of 10x10");
    println!("has a move. At 6x6 and 8x8 the numbers are those of the graph.");
    println!();
}

fn stuck12_section() {
    println!("== stuck12: the boards of 12x12 without a move ==");
    println!();
    let (found, examples) = stuck(12, 0, true);
    for rows in &examples {
        print_rows(12, rows);
        println!();
    }
    println!(
        "{} boards without a move have a first row that is the least of its class",
        found[0]
    );
    println!("under exchanging the hands and mirroring.");
    println!();
}

// ----------------------------------------------------------------------
// speed
// ----------------------------------------------------------------------

fn speed_section() {
    println!("== speed: the time of sample_solution per board ==");
    println!();
    println!("size  method      proposals  milliseconds");
    for &size in sampled_sizes(TWO) {
        let boards = if size == 8 { 50 } else { 200 };
        let mut rng = GameRng::new(u64::from(size));
        let clock = Instant::now();
        for _ in 0..boards {
            let board = sample_solution(&mut rng, TWO, black_box(size));
            black_box(board).expect("the size is sampled");
        }
        let millis = clock.elapsed().as_secs_f64() * 1e3 / f64::from(boards);
        if size <= 8 {
            println!("{size:>4}  rejection           -  {millis:>12.3}");
        } else {
            println!(
                "{size:>4}  chain      {:>10}  {millis:>12.3}",
                switch_proposals(size)
            );
        }
    }
    println!();
}
