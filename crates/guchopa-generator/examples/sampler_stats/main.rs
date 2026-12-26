//! Measures the samplers of the large boards: the chain of switch and cycle
//! moves behind `sample_solution` with two hands at 10x10 and above, the
//! chain of switch moves and trades with three hands at 12x12, and the
//! frequency squares from which the boards of 9x9 are drawn.
//!
//! ```bash
//! cargo run --release -p guchopa-generator --example sampler_stats -- [SECTION]...
//! ```
//!
//! Without an argument the program prints every section that takes at most
//! a few minutes on four processors. The sections for two hands are:
//!
//! - `graph`: all boards at 4x4, 6x6 and 8x8 as a graph whose edges are the
//!   accepted switch moves, and at 4x4 and 6x6 also with the cycle moves:
//!   its connected components and how many moves a board has. The graph of
//!   8x8 takes about 2 GB of memory.
//! - `mixing`: the exact distribution of the chain after `t` proposals at
//!   4x4 and 6x6, as its total variation distance to the uniform
//!   distribution, from the start of the sampler and from the boards that
//!   are slowest to leave; the second eigenvalue of the chain; and a check
//!   of the matrix behind these numbers against the chain itself.
//! - `mixing8` (only when asked for, it takes several minutes): the
//!   distance at 8x8, from the board where the sampler starts.
//! - `starts` (only when asked for, it takes several minutes): the
//!   number of proposals that a chain needs at 4x4 and 6x6 from every first
//!   board, which shows the boards that are the worst to start from.
//! - `compare`: boards of the chain at 8x8 against the exact frequencies of
//!   line patterns, of pairs of neighbouring lines and of the agreement with
//!   the start, for several numbers of proposals, with boards of the exact
//!   sampler and boards picked from the list of all boards as controls.
//! - `decay`: how fast the board of a chain stops agreeing with an earlier
//!   one at every size, next to the number of proposals of the sampler, and
//!   that number in units of what a board needs when the exact numbers of
//!   6x6 and 8x8 are carried on to the larger sizes.
//! - `diagnostics`: at 10x10 to 16x16, where no exact numbers exist, the
//!   properties that uniformly drawn boards must have, for the number of
//!   proposals of the sampler and for too few.
//! - `stuck`: a search for the boards with the fewest switch moves at 6x6,
//!   8x8 and 10x10, which does not go through all boards.
//! - `stuck12` (only when asked for, it takes more than an hour): the
//!   boards of 12x12 without a switch move, and how many cycle moves each
//!   of them has.
//! - `stay`: how often a chain that starts on a board of 12x12 without a
//!   switch move is still there after the proposals of the sampler.
//!
//! The sections for three hands are:
//!
//! - `graph3`: all boards of 6x6 and the accepted moves between them: which
//!   boards the moves reach, and how many moves a board has.
//! - `mixing3`: the exact distribution of the chain after `t` proposals at
//!   6x6, as its total variation distance to the uniform distribution; the
//!   second eigenvalue of the chain; and a check of this computation
//!   against the chain itself.
//! - `shares3`: how fast the chain would be with more or fewer trades.
//! - `compare3`: boards of the chain at 6x6 against the exact frequencies of
//!   several properties, for several numbers of proposals, and boards of the
//!   two exact methods as well.
//! - `count3`: how many boards there are at 9x9 and at 12x12, and how many
//!   squares the sampler draws for a board of 9x9.
//! - `compare9`: boards of the chain at 9x9 against those of the sampler,
//!   which are exactly uniform and come from another method.
//! - `decay3`: how fast a chain forgets an earlier board at every size, and
//!   how many proposals are enough if nothing is forgotten more slowly.
//! - `stuck3` (only when asked for, it takes a quarter of an hour): a
//!   search through all boards of 9x9 for one without a move.
//! - `moves3`: how many moves random boards of 9x9 and 12x12 have.
//! - `reach3`: a million random boards of 9x9 and ten thousand of 12x12 that
//!   are led to the start by accepted moves.
//! - `diagnostics12`: properties of the boards of 12x12, and chains from two
//!   kinds of first boards against each other.
//!
//! One section is for both games:
//!
//! - `speed`: the time that `sample_solution` takes for a board, and the time
//!   to count the squares of 9x9, which the first board of that size needs.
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
    Draw, FrequencySquares, GameRng, SwitchChain, chain_proposals, diagonal_board, exact_sizes,
    sample_solution, sampled_sizes,
};
use guchopa_solver::LineTable;

mod three_hands;

const TWO: Rules = Rules { hands: Hands::Two };

/// The sections in the order in which they run, each with whether it runs
/// when no section is asked for.
const SECTIONS: [(&str, bool, fn()); 22] = [
    ("graph", true, graph_section),
    ("mixing", true, || {
        mixing_section(4, 120, 10);
        mixing_section(6, 2_000, 100);
    }),
    ("mixing8", false, || mixing_section(8, 3_000, 100)),
    ("starts", false, starts_section),
    ("compare", true, compare_section),
    ("decay", true, decay_section),
    ("diagnostics", true, diagnostics_section),
    ("stuck", true, stuck_section),
    ("stuck12", false, stuck12_section),
    ("stay", true, stay_section),
    ("graph3", true, three_hands::graph3_section),
    ("mixing3", true, three_hands::mixing3_section),
    ("shares3", true, three_hands::shares3_section),
    ("compare3", true, three_hands::compare3_section),
    ("count3", true, three_hands::count3_section),
    ("compare9", true, three_hands::compare9_section),
    ("decay3", true, three_hands::decay3_section),
    ("stuck3", false, three_hands::stuck3_section),
    ("moves3", true, three_hands::moves3_section),
    ("reach3", true, three_hands::reach3_section),
    ("diagnostics12", true, three_hands::diagnostics12_section),
    ("speed", true, speed_section),
];

fn main() {
    let asked: Vec<String> = env::args().skip(1).collect();
    for name in &asked {
        let known = SECTIONS.iter().any(|&(section, ..)| section == name);
        assert!(known, "unknown section {name}");
    }
    for (section, by_default, run) in SECTIONS {
        let wanted = if asked.is_empty() {
            by_default
        } else {
            asked.iter().any(|name| name == section)
        };
        if wanted {
            run();
        }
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

/// The places of the bits that are set in `mask`, from the lowest.
fn ones(mask: u64) -> impl Iterator<Item = u8> {
    (0..64).filter(move |&place| mask >> place & 1 == 1)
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

/// The board with the given rows, of any size.
fn solution_of_rows(size: u8, rows: &[u16]) -> Solution {
    let mut grid = Grid::new(size);
    for cell in Cell::all(size) {
        let hand = if rows[usize::from(cell.row)] >> cell.col & 1 == 1 {
            Hand::Paper
        } else {
            Hand::Rock
        };
        grid.set(cell, Some(hand));
    }
    Solution::new(TWO, &grid).expect("the rows are a valid board")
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

/// The boards of a size and, for each of them, the boards that one accepted
/// switch move leads to and the boards that one accepted move of the other
/// kind of the game leads to: a cycle move with two hands, which is left
/// out unless it is asked for, and a trade with three.
///
/// A graph holds either all boards or, when it is *folded*, one board of
/// every class under symmetries that keep the start of the sampler; see
/// [`images`] for two hands. A chain that starts there is at every moment as likely to be
/// at a board as at any of its images, so the probabilities of one board of
/// every class describe its whole distribution, and a move that leads to
/// another board of a class counts as a move to the board that stands for
/// the class.
struct Graph {
    size: u8,
    boards: Vec<u64>,
    /// How many boards every board stands for: one in a graph of all
    /// boards, the size of its class in a folded graph.
    classes: Vec<u32>,
    /// The index of the board where the sampler starts.
    start: usize,
    /// The probabilities with which one proposal makes a given switch move
    /// and a given move of the other kind, as [`SwitchChain::propose`]
    /// describes them.
    weights: [f64; 2],
    /// Where the switch moves of every board start in `switches`, and the
    /// end of the last.
    switch_starts: Vec<usize>,
    /// The indices of the boards that the switch moves lead to.
    switches: Vec<u32>,
    /// The same for the moves of the other kind.
    other_starts: Vec<usize>,
    others: Vec<u32>,
}

/// The images of a board under the symmetries that keep the board where the
/// sampler starts: transposing, turning the order of the rows around while
/// exchanging the two hands, doing the same to the columns, and every
/// combination of these. The chain treats all rows alike, all columns alike
/// and both hands alike, so each of them maps a run of the chain from that
/// start to an equally likely run.
fn images(size: u8, key: u64) -> [u64; 8] {
    let n = usize::from(size);
    let full = (1_u16 << n) - 1;
    let lines = lines_of_key(size, key);
    let mut images = [0; 8];
    for (index, image) in images.iter_mut().enumerate() {
        // The rows of the board or of its transpose.
        let mut rows = if index & 1 == 0 {
            lines[..n].to_vec()
        } else {
            lines[n..].to_vec()
        };
        if index & 2 != 0 {
            rows.reverse();
            rows.iter_mut().for_each(|row| *row = !*row & full);
        }
        if index & 4 != 0 {
            rows.iter_mut()
                .for_each(|row| *row = !(row.reverse_bits() >> (16 - n)) & full);
        }
        *image = key_of(size, &rows);
    }
    images
}

/// The moves of the boards of one part of a graph: how many each board
/// has, and where they lead.
#[derive(Default)]
struct Part {
    switch_counts: Vec<usize>,
    switches: Vec<u32>,
    other_counts: Vec<usize>,
    others: Vec<u32>,
}

impl Graph {
    /// Builds the graph by trying every switch move, and with `cycles`
    /// every cycle move, on every board, with [`SwitchChain::switch`] and
    /// [`SwitchChain::cycle`]. With `folded`, the graph holds the least
    /// board of every class under [`images`].
    fn new(size: u8, cycles: bool, folded: bool) -> Graph {
        const CHUNK: usize = 1 << 14;
        let mut boards = all_boards(size);
        let mut classes = vec![1; boards.len()];
        if folded {
            boards.retain(|&key| images(size, key).iter().all(|&image| key <= image));
            classes = boards
                .iter()
                .map(|&key| {
                    let mut images = images(size, key);
                    images.sort_unstable();
                    1 + images.windows(2).filter(|pair| pair[0] != pair[1]).count() as u32
                })
                .collect();
        }
        let n = usize::from(size);
        let full = (1_u64 << n) - 1;
        let bit = |row: u8, col: u8| 1_u64 << (usize::from(row) * n + usize::from(col));
        let index_of = |key: u64| {
            let key = if folded {
                images(size, key).into_iter().fold(key, u64::min)
            } else {
                key
            };
            let index = boards.binary_search(&key).expect("a move leads to a board");
            u32::try_from(index).expect("fewer than 2^32 boards")
        };
        let parts = in_parallel(boards.len().div_ceil(CHUNK), |part| {
            let mut done = Part::default();
            for &key in boards.iter().skip(part * CHUNK).take(CHUNK) {
                let mut chain = SwitchChain::new(&solution(size, key));
                let before = done.switches.len();
                for r1 in 0..size {
                    for r2 in r1 + 1..size {
                        for c1 in 0..size {
                            for c2 in c1 + 1..size {
                                if !chain.switch([r1, r2], [c1, c2]) {
                                    continue;
                                }
                                assert!(chain.switch([r1, r2], [c1, c2]), "a move leads back");
                                let other =
                                    key ^ bit(r1, c1) ^ bit(r1, c2) ^ bit(r2, c1) ^ bit(r2, c2);
                                done.switches.push(index_of(other));
                            }
                        }
                    }
                }
                done.switch_counts.push(done.switches.len() - before);
                if !cycles {
                    done.other_counts.push(0);
                    continue;
                }
                // Only the columns in which the rows hold the right hands
                // need a try: with `x` in the cell of the row `ri` and the
                // column `ci`, and the other hand in the next column.
                let before = done.others.len();
                let papers = |row: u8| key >> (usize::from(row) * n) & full;
                for r0 in 0..size {
                    for r1 in r0 + 1..size {
                        for r2 in r1 + 1..size {
                            let rows = [r0, r1, r2];
                            for x_is_paper in [false, true] {
                                let x = |row: u8| {
                                    if x_is_paper {
                                        papers(row)
                                    } else {
                                        !papers(row) & full
                                    }
                                };
                                let y = |row: u8| !x(row) & full;
                                let columns = [x(r0) & y(r2), y(r0) & x(r1), y(r1) & x(r2)];
                                for c0 in ones(columns[0]) {
                                    for c1 in ones(columns[1]) {
                                        for c2 in ones(columns[2]) {
                                            let cols = [c0, c1, c2];
                                            if !chain.cycle(rows, cols) {
                                                continue;
                                            }
                                            assert!(chain.cycle(rows, cols), "a move leads back");
                                            let other = (0..3).fold(key, |other, i| {
                                                other
                                                    ^ bit(rows[i], cols[i])
                                                    ^ bit(rows[i], cols[(i + 1) % 3])
                                            });
                                            done.others.push(index_of(other));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                done.other_counts.push(done.others.len() - before);
            }
            done
        });
        let begin = key_of(size, &lines_of(&start_of(size)));
        let start = boards.binary_search(&begin).expect("the start is a board");
        let n = f64::from(size);
        let pairs = n * (n - 1.0) / 2.0;
        let triples = pairs * (n - 2.0) / 3.0;
        let weights = [
            7.0 / (8.0 * pairs * pairs),
            1.0 / (48.0 * triples * triples),
        ];
        Graph::join(size, boards, classes, start, weights, parts)
    }

    /// The graph of the boards `boards` whose moves are in `parts`, in the
    /// order of the boards.
    fn join(
        size: u8,
        boards: Vec<u64>,
        classes: Vec<u32>,
        start: usize,
        weights: [f64; 2],
        parts: Vec<Part>,
    ) -> Graph {
        let mut graph = Graph {
            size,
            boards,
            classes,
            start,
            weights,
            switch_starts: vec![0],
            switches: Vec::new(),
            other_starts: vec![0],
            others: Vec::new(),
        };
        for part in parts {
            for (starts, counts) in [
                (&mut graph.switch_starts, &part.switch_counts),
                (&mut graph.other_starts, &part.other_counts),
            ] {
                for count in counts {
                    starts.push(starts[starts.len() - 1] + count);
                }
            }
            graph.switches.extend(part.switches);
            graph.others.extend(part.others);
        }
        graph
    }

    fn len(&self) -> usize {
        self.boards.len()
    }

    /// The boards that the switch moves of a board lead to.
    fn switches(&self, board: usize) -> &[u32] {
        &self.switches[self.switch_starts[board]..self.switch_starts[board + 1]]
    }

    /// The boards that the moves of the other kind of a board lead to.
    fn others(&self, board: usize) -> &[u32] {
        &self.others[self.other_starts[board]..self.other_starts[board + 1]]
    }

    /// The probability that one proposal changes the given board.
    fn leaving(&self, board: usize) -> f64 {
        let [switch, other] = self.weights;
        switch * self.switches(board).len() as f64 + other * self.others(board).len() as f64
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
                for &other in self.switches(board).iter().chain(self.others(board)) {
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
        let [switch, other_kind] = self.weights;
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
                            let flow = |moves: &[u32]| {
                                let arriving: f64 =
                                    moves.iter().map(|&other| from[other as usize]).sum();
                                arriving - moves.len() as f64 * from[board]
                            };
                            *slot = from[board]
                                + switch * flow(self.switches(board))
                                + other_kind * flow(self.others(board));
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
    println!("== graph: the boards and the accepted moves between them ==");
    println!();
    println!("Switch moves alone:");
    println!();
    println!("                              moves of a board");
    println!("size     boards  components   least    mean  most  at the start");
    for size in [4, 6, 8] {
        graph_line(&Graph::new(size, false, false), |graph, board| {
            graph.switches(board).len()
        });
    }
    println!();
    println!("Switch and cycle moves, as the chain makes them:");
    println!();
    println!("                              moves of a board");
    println!("size     boards  components   least    mean  most  at the start");
    for size in [4, 6] {
        graph_line(&Graph::new(size, true, false), |graph, board| {
            graph.switches(board).len() + graph.others(board).len()
        });
    }
    println!();
    println!("In brackets: how many boards have the least number of moves. The switch");
    println!("moves connect all boards at each of these sizes, so every larger set of");
    println!("moves does as well; the cycle moves of 8x8 are not listed.");
    println!();
}

/// Prints the line of the table of `graph_section` for one graph, with
/// `degree` as the number of moves of a board.
fn graph_line(graph: &Graph, degree: impl Fn(&Graph, usize) -> usize) {
    let components = graph.components();
    let degrees: Vec<usize> = (0..graph.len()).map(|board| degree(graph, board)).collect();
    let least = *degrees.iter().min().expect("there are boards");
    let most = *degrees.iter().max().expect("there are boards");
    let fewest = degrees.iter().filter(|&&degree| degree == least).count();
    let mean = degrees.iter().sum::<usize>() as f64 / graph.len() as f64;
    println!(
        "{:>4} {:>10} {:>11} {least:>4} ({fewest:>2}) {mean:>6.2} {most:>5} {:>13}",
        graph.size,
        graph.len(),
        components.len(),
        degrees[graph.start],
    );
    if components.len() > 1 {
        println!("     sizes of the components: {components:?}");
    }
}

// ----------------------------------------------------------------------
// mixing
// ----------------------------------------------------------------------

/// The total variation distance to the uniform distribution of the
/// distribution that gives every board of a graph, and every board that it
/// stands for, the probability in `distribution`.
fn distance(graph: &Graph, distribution: &[f64]) -> f64 {
    let all: f64 = graph.classes.iter().map(|&class| f64::from(class)).sum();
    distribution
        .iter()
        .zip(&graph.classes)
        .map(|(p, &class)| f64::from(class) * (p - 1.0 / all).abs())
        .sum::<f64>()
        / 2.0
}

/// The second largest eigenvalue of the chain and its eigenvector, by
/// repeated multiplication of a vector whose entries add up to zero over
/// all boards. In a folded graph these are the largest value and the vector
/// among those that give all boards of a class the same entry.
/// Returns `None` when the value does not settle within `limit` steps.
fn second_eigenvalue(graph: &Graph, limit: usize) -> Option<(f64, Vec<f64>)> {
    let classes: Vec<f64> = graph
        .classes
        .iter()
        .map(|&class| f64::from(class))
        .collect();
    let count: f64 = classes.iter().sum();
    let sum = |of: &dyn Fn(usize) -> f64| -> f64 {
        (0..classes.len())
            .map(|board| classes[board] * of(board))
            .sum()
    };
    // Any start will do that is not orthogonal to the eigenvector.
    let mut vector: Vec<f64> = (0..graph.len())
        .map(|index| (index as f64 * 0.618_033_988_749_895).fract() - 0.5)
        .collect();
    let mut image = vec![0.0; graph.len()];
    let mut value = 0.0;
    for step in 0..limit {
        let mean = sum(&|board| vector[board]) / count;
        vector.iter_mut().for_each(|entry| *entry -= mean);
        let norm = sum(&|board| vector[board] * vector[board]).sqrt();
        vector.iter_mut().for_each(|entry| *entry /= norm);
        graph.step(&vector, &mut image);
        let quotient = sum(&|board| vector[board] * image[board]);
        std::mem::swap(&mut vector, &mut image);
        if step > 100 && (quotient - value).abs() < 1e-13 {
            return Some((quotient, vector));
        }
        value = quotient;
    }
    None
}

/// Compares the matrix of the chain with the chain itself: the boards of
/// `chains` chains after `t` proposals from the start against their exact
/// distribution, as a chi-square statistic.
fn check_matrix(graph: &Graph, t: usize, chains: usize) -> ChiSquare {
    const CHUNKS: usize = 64;
    let count = graph.len();
    let mut exact = vec![0.0; count];
    exact[graph.start] = 1.0;
    let mut next = vec![0.0; count];
    for _ in 0..t {
        graph.step(&exact, &mut next);
        std::mem::swap(&mut exact, &mut next);
    }
    let start = start_of(graph.size);
    let proposals = u32::try_from(t).expect("a short run");
    let parts = in_parallel(CHUNKS, |chunk| {
        let mut rng = GameRng::new(u64::from(graph.size) << 32 | chunk as u64);
        let mut seen = vec![0_u64; count];
        for _ in 0..chains / CHUNKS {
            let key = key_of(graph.size, &chain_lines(&mut rng, &start, proposals));
            seen[graph.boards.binary_search(&key).expect("a board")] += 1;
        }
        seen
    });
    let mut seen = vec![0_u64; count];
    for part in &parts {
        seen.iter_mut().zip(part).for_each(|(a, b)| *a += b);
    }
    ChiSquare::against(&seen, &exact)
}

/// The distributions of chains that start at each of `starts`, after 0,
/// 1, ... `horizon` proposals: for every start the total variation distance
/// to the uniform distribution at each of these times, and for the first
/// start also the mean number of cells that agree with the board where the
/// sampler starts.
fn curves(graph: &Graph, starts: &[usize], horizon: usize) -> (Vec<Vec<f64>>, Vec<f64>) {
    let size = graph.size;
    let begin = lines_of(&start_of(size));
    let agreeing: Vec<f64> = graph
        .boards
        .iter()
        .zip(&graph.classes)
        .map(|(&key, &class)| {
            f64::from(class) * f64::from(agreement(size, &lines_of_key(size, key), &begin))
        })
        .collect();
    let mut distances = vec![Vec::new(); starts.len()];
    let mut agreement = Vec::new();
    let mut next = vec![0.0; graph.len()];
    for (start, distances) in starts.iter().zip(&mut distances) {
        let mut distribution = vec![0.0; graph.len()];
        distribution[*start] = 1.0 / f64::from(graph.classes[*start]);
        for t in 0..=horizon {
            distances.push(distance(graph, &distribution));
            if *start == starts[0] {
                agreement.push(distribution.iter().zip(&agreeing).map(|(p, a)| p * a).sum());
            }
            if t < horizon {
                graph.step(&distribution, &mut next);
                std::mem::swap(&mut distribution, &mut next);
            }
        }
    }
    (distances, agreement)
}

fn mixing_section(size: u8, horizon: usize, every: usize) {
    println!("== mixing: the exact distribution after t proposals at {size}x{size} ==");
    println!();
    // A chain from the start of the sampler, on one board of every class
    // under the symmetries of that start.
    let folded = Graph::new(size, true, true);
    let (mut distances, agreement) = curves(&folded, &[folded.start], horizon);
    let mut names = vec!["the start"];
    // The other first boards need all boards, which takes too long at 8x8.
    if size < 8 {
        let graph = Graph::new(size, true, false);
        let count = graph.len();
        let begin = graph.start;
        // After so few proposals the boards are still far from evenly
        // likely, so this tells a wrong matrix from the right one.
        let t = usize::from(size) * usize::from(size);
        let chains = 200 * count.max(5_000);
        let check = check_matrix(&graph, t, chains);
        println!(
            "The matrix against the chain itself: {chains} chains of {t} proposals give a\n\
             chi-square of {:.0} with {} degrees of freedom against their exact distribution\n\
             (z = {:.1}).",
            check.value,
            check.freedom,
            check.z()
        );
        println!();

        let (value, vector) = second_eigenvalue(&graph, 1_000_000).expect("the value settles");
        println!(
            "second eigenvalue {value:.6}: relaxation time {:.1} proposals",
            1.0 / (1.0 - value)
        );
        let slowest = (0..count)
            .max_by(|&a, &b| vector[a].abs().total_cmp(&vector[b].abs()))
            .expect("there are boards");
        let stays = (0..count)
            .min_by(|&a, &b| graph.leaving(a).total_cmp(&graph.leaving(b)))
            .expect("there are boards");
        // The entries of the eigenvector, with 1 for their root mean square.
        let scale = (count as f64).sqrt() / vector.iter().map(|x| x * x).sum::<f64>().sqrt();
        for (name, board) in [
            ("the start", begin),
            ("stays longest", stays),
            ("slowest", slowest),
        ] {
            println!(
                "{name:>14}: board {:#x}, {} switch and {} cycle moves, leaves with probability {:.5}, entry of the eigenvector {:.3}",
                graph.boards[board],
                graph.switches(board).len(),
                graph.others(board).len(),
                graph.leaving(board),
                (vector[board] * scale).abs()
            );
        }
        println!();

        let (all, _) = curves(&graph, &[begin, stays, slowest], horizon);
        let difference = largest(all[0].iter().zip(&distances[0]).map(|(a, b)| (a - b).abs()));
        println!(
            "From the start, the distances that are computed on all {count} boards and on\n\
             one board of each of the {} classes under the symmetries of the start differ\n\
             by at most {difference:.1e}.",
            folded.len()
        );
        println!();
        distances = all;
        names.extend(["stays longest", "slowest"]);
    } else {
        println!(
            "{} classes of boards under the symmetries of the start.",
            folded.len()
        );
        println!();
    }

    let half = f64::from(size) * f64::from(size) / 2.0;
    println!("total variation distance to the uniform distribution, by the first board,");
    println!("and the mean number of cells that agree with the start, less {half}:");
    print!("     t");
    for name in &names {
        print!(" {name:>13}");
    }
    println!("     agreement");
    for t in (0..=horizon).step_by(every) {
        print!("{t:>6}");
        for distances in &distances {
            print!(" {:>13.3e}", distances[t]);
        }
        println!(" {:>13.3e}", agreement[t] - half);
    }
    println!();
    println!("first t with a distance below");
    print!("      ");
    for name in &names {
        print!(" {name:>13}");
    }
    println!();
    for limit in [1e-2, 1e-3, 1e-4, 1e-6] {
        print!("{limit:>6.0e}");
        for distances in &distances {
            match distances.iter().position(|&distance| distance < limit) {
                Some(t) => print!(" {t:>13}"),
                None => print!(" {:>13}", format!("> {horizon}")),
            }
        }
        println!();
    }
    println!();
}

// ----------------------------------------------------------------------
// starts
// ----------------------------------------------------------------------

/// The first number of proposals after which a chain from the board `start`
/// of a graph is closer to the uniform distribution than `limit` in total
/// variation distance.
fn first_below(graph: &Graph, start: usize, limit: f64) -> usize {
    let mut distribution = vec![0.0; graph.len()];
    distribution[start] = 1.0 / f64::from(graph.classes[start]);
    let mut next = vec![0.0; graph.len()];
    let mut t = 0;
    while distance(graph, &distribution) >= limit {
        graph.step(&distribution, &mut next);
        std::mem::swap(&mut distribution, &mut next);
        t += 1;
    }
    t
}

fn starts_section() {
    const LIMIT: f64 = 1e-3;
    println!("== starts: the proposals that a chain needs from every first board ==");
    println!();
    println!("The first t at which the distribution of a chain is closer to the uniform");
    println!("distribution than {LIMIT} in total variation distance, for a chain from every");
    println!("board: `least` and `most` are over all first boards. The symmetries of the");
    println!("start map chains to chains, so one board of each class is computed.");
    println!();
    println!("size  boards  classes  the start  least   most  boards with the most");
    for size in [4, 6] {
        let graph = Graph::new(size, true, false);
        let folded = Graph::new(size, true, true);
        let firsts = in_parallel(folded.len(), |class| {
            let board = graph.boards.binary_search(&folded.boards[class]);
            first_below(&graph, board.expect("a board of all boards"), LIMIT)
        });
        let least = firsts.iter().min().expect("there are boards");
        let most = firsts.iter().max().expect("there are boards");
        let with_most: u32 = firsts
            .iter()
            .zip(&folded.classes)
            .filter(|&(first, _)| first == most)
            .map(|(_, &class)| class)
            .sum();
        println!(
            "{size:>4} {:>7} {:>8} {:>10} {least:>6} {most:>6} {with_most:>21}",
            graph.len(),
            folded.len(),
            firsts[folded.start]
        );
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
    const PICKS: u64 = 20;
    println!("== compare: boards of the chain at 8x8 against all 8x8 boards ==");
    println!();
    let patterns = Patterns::new(SIZE);
    let start = start_of(SIZE);
    let start_lines = lines_of(&start);
    let boards = all_boards(SIZE);
    let mut exact = Tally::new(SIZE, &patterns);
    for &key in &boards {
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
    let formula = chain_proposals(SIZE);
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

    // What the three numbers are for boards that are evenly likely for
    // certain: boards picked from the list of all boards.
    let count = u32::try_from(boards.len()).expect("fewer than 2^32 boards");
    let picks: Vec<[f64; 3]> = (0..PICKS)
        .map(|batch| {
            let counts = tally(SIZE, &patterns, 200 + batch, CHUNKS, PER_CHUNK, |rng| {
                lines_of_key(SIZE, boards[rng.below(count) as usize])
            });
            counts.against(&exact)
        })
        .collect();
    let column = |index: usize| picks.iter().map(move |pick| pick[index]);
    let mean = |index: usize| column(index).sum::<f64>() / PICKS as f64;
    println!(
        "picked, mean      {:>8.1} {:>9.1} {:>10.1}",
        mean(0),
        mean(1),
        mean(2)
    );
    println!(
        "picked, largest   {:>8.1} {:>9.1} {:>10.1}",
        largest(column(0)),
        largest(column(1)),
        largest(column(2))
    );
    println!();
    println!(
        "The last three rows are controls: {} boards of the exact sampler, and the",
        CHUNKS * PER_CHUNK / 5
    );
    println!(
        "mean and the largest of the numbers of {PICKS} times {} boards that were picked",
        CHUNKS * PER_CHUNK
    );
    println!("from the list of all boards, every board with the same chance.");
    println!();
}

// ----------------------------------------------------------------------
// decay
// ----------------------------------------------------------------------

/// The time `tau` of a decay like `exp(-t / tau)`, from a line through the
/// logarithm of the points `(t, value)` whose values are between `low` and
/// `high`, by least squares. `None` when fewer than three points are in
/// that range or when they do not fall.
fn decay_time(points: &[(f64, f64)], low: f64, high: f64) -> Option<f64> {
    let points: Vec<(f64, f64)> = points
        .iter()
        .filter(|&&(_, value)| (low..=high).contains(&value))
        .map(|&(t, value)| (t, value.ln()))
        .collect();
    if points.len() < 3 {
        return None;
    }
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
    (slope < 0.0).then_some(-1.0 / slope)
}

/// How many pairs of neighbouring cells hold the same hand, for a board
/// that is given by its rows and columns.
fn equal_neighbours(size: u8, lines: &[u16]) -> u32 {
    let pairs = (1_u16 << (size - 1)) - 1;
    lines
        .iter()
        .map(|line| (!(line ^ line >> 1) & pairs).count_ones())
        .sum()
}

/// What the runs of one part of `decay_section` add up to. Every sum has
/// one entry per point in time.
struct Decay<const POINTS: usize> {
    /// From the start: the cells that agree with the start, less half the
    /// cells, and the number of equal neighbours.
    start_agreeing: [f64; POINTS],
    start_equal: [f64; POINTS],
    /// From a late board: the cells that agree with it, less half the
    /// cells; the number of equal neighbours; and that number times the
    /// number of equal neighbours of the late board.
    late_agreeing: [f64; POINTS],
    late_equal: [f64; POINTS],
    late_products: [f64; POINTS],
    /// The number of equal neighbours of the late boards, and its square.
    equal: f64,
    equal_squares: f64,
}

/// The first number of proposals after which the board of a chain from
/// the diagonal board is closer than 0.001 to uniformly drawn, at 6x6 and
/// at 8x8: what the sections `mixing` and `mixing8` print.
const EXACT_NEED: [f64; 2] = [395.0, 2_419.0];

fn decay_section() {
    const CHUNKS: usize = 100;
    const PER_CHUNK: usize = 1_000;
    const POINTS: usize = 50;
    println!("== decay: how fast the chain forgets a board ==");
    println!();
    println!(
        "{} runs per size and kind, each of 1.25 n^4 proposals. Two numbers are",
        CHUNKS * PER_CHUNK
    );
    println!("followed, and each of them from two kinds of first boards:");
    println!("  - `agree`: in how many cells the board agrees with the first board of the");
    println!("    run, as the excess over half the cells, which is what boards without a");
    println!("    memory of the first board have on average;");
    println!("  - `equal`: how many pairs of neighbouring cells hold the same hand. This");
    println!("    stays the same when the two hands are exchanged, and `agree` turns round;");
    println!("  - `start`: the first board is the start of the sampler, where all cells");
    println!("    agree and no neighbours are equal. Followed is the distance of the mean");
    println!("    to its value in the long run, as a share of the distance at the start;");
    println!("  - `late`: the first board is one that a chain has reached after the");
    println!("    proposals of the sampler and more, which stands for any board. Followed");
    println!("    is the mean excess of `agree` as a share of half the cells, and the");
    println!("    correlation of `equal` with its value on the first board.");
    println!("Each column is the time tau of a decay like exp(-t / tau), fitted where the");
    println!("share is in the given range; the decays slow down as they go on. `slowest`");
    println!("is the largest of them, and the last column the proposals of the sampler in");
    println!("units of it. `accepted` is the share of accepted proposals in the long run.");
    println!();
    println!("                 start, agree    start, equal     late, agree  late, equal");
    println!(
        "size  accepted   30-3%  3-0.3%   30-3%  3-0.3%   10-1%  3-0.3%       30-3%  slowest  proposals  / slowest"
    );
    // The board of 4x4 forgets within a few proposals, too fast for this.
    let sizes = [6_u8, 8, 10, 12, 14, 16];
    let mut slowest_times = Vec::new();
    for size in sizes {
        let start = start_of(size);
        let start_lines = lines_of(&start);
        let n = u32::from(size);
        let half = f64::from(n * n) / 2.0;
        let step = n.pow(4) / 40;
        let proposals = chain_proposals(size);

        // The share of accepted proposals, after a long run from the start.
        let mut rng = GameRng::new(u64::from(size));
        let mut chain = start.clone();
        chain.run(&mut rng, 1_000_000);
        let accepted = f64::from(chain.run(&mut rng, 2_000_000)) / 2e6;

        let parts = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new(u64::from(size) << 32 | chunk as u64);
            let mut sums = Decay {
                start_agreeing: [0.0; POINTS],
                start_equal: [0.0; POINTS],
                late_agreeing: [0.0; POINTS],
                late_equal: [0.0; POINTS],
                late_products: [0.0; POINTS],
                equal: 0.0,
                equal_squares: 0.0,
            };
            for _ in 0..PER_CHUNK {
                let mut chain = start.clone();
                for point in 0..POINTS {
                    chain.run(&mut rng, step);
                    let lines = lines_of(&chain);
                    sums.start_agreeing[point] +=
                        f64::from(agreement(size, &lines, &start_lines)) - half;
                    sums.start_equal[point] += f64::from(equal_neighbours(size, &lines));
                }
            }
            // One long chain: every board in which a run ends is the
            // first board of the next run.
            let mut chain = start.clone();
            chain.run(&mut rng, proposals);
            for _ in 0..PER_CHUNK {
                let first = lines_of(&chain);
                let first_equal = f64::from(equal_neighbours(size, &first));
                sums.equal += first_equal;
                sums.equal_squares += first_equal * first_equal;
                for point in 0..POINTS {
                    chain.run(&mut rng, step);
                    let lines = lines_of(&chain);
                    let equal = f64::from(equal_neighbours(size, &lines));
                    sums.late_agreeing[point] += f64::from(agreement(size, &lines, &first)) - half;
                    sums.late_equal[point] += equal;
                    sums.late_products[point] += equal * first_equal;
                }
            }
            sums
        });
        let runs = (CHUNKS * PER_CHUNK) as f64;
        let total = |of: &dyn Fn(&Decay<POINTS>) -> f64| parts.iter().map(of).sum::<f64>() / runs;
        let time = |point: usize| f64::from(step) * (point + 1) as f64;
        // The number of equal neighbours in the long run, and its variance.
        let equal = total(&|part| part.equal);
        let variance = total(&|part| part.equal_squares) - equal * equal;
        let curve = |share: &dyn Fn(usize) -> f64| -> Vec<(f64, f64)> {
            (0..POINTS)
                .map(|point| (time(point), share(point)))
                .collect()
        };
        let start_agreeing = curve(&|point| total(&|part| part.start_agreeing[point]) / half);
        let start_equal = curve(&|point| 1.0 - total(&|part| part.start_equal[point]) / equal);
        let late_agreeing = curve(&|point| total(&|part| part.late_agreeing[point]) / half);
        let late_equal = curve(&|point| {
            let product = total(&|part| part.late_products[point]);
            (product - equal * total(&|part| part.late_equal[point])) / variance
        });
        let times = [
            decay_time(&start_agreeing, 0.03, 0.3),
            decay_time(&start_agreeing, 0.003, 0.03),
            decay_time(&start_equal, 0.03, 0.3),
            decay_time(&start_equal, 0.003, 0.03),
            decay_time(&late_agreeing, 0.01, 0.1),
            decay_time(&late_agreeing, 0.003, 0.03),
            decay_time(&late_equal, 0.03, 0.3),
        ];
        // On a small board a decay can be over within a few points, and a
        // range then holds too few of them for a line.
        let slowest = largest(times.iter().flatten().copied());
        print!("{size:>4} {accepted:>9.4}");
        for (index, time) in times.iter().enumerate() {
            let gap = match index {
                2 | 4 => "  ",
                6 => "      ",
                _ => "",
            };
            match time {
                Some(time) => print!("{gap} {time:>7.0}"),
                None => print!("{gap}       -"),
            }
        }
        println!(
            " {slowest:>8.0} {proposals:>10} {:>10.0}",
            f64::from(proposals) / slowest
        );
        slowest_times.push(slowest);
    }
    println!();

    // What a larger board needs, carried on from the two exact numbers.
    let multiples = [
        EXACT_NEED[0] / slowest_times[0],
        EXACT_NEED[1] / slowest_times[1],
    ];
    let step = multiples[1] - multiples[0];
    let factor = multiples[1] / multiples[0];
    let power = (EXACT_NEED[1] / EXACT_NEED[0]).ln() / (8.0_f64 / 6.0).ln();
    println!("From the diagonal board the exact distance to the uniform distribution is below");
    println!(
        "0.001 after {} proposals at 6x6 and {} at 8x8 (sections `mixing` and `mixing8`):",
        EXACT_NEED[0], EXACT_NEED[1]
    );
    println!(
        "{:.2} and {:.2} times `slowest`. Nothing says how many times a larger board needs.",
        multiples[0], multiples[1]
    );
    println!("Below, the two numbers are carried on in four ways, and each column is the");
    println!("number of proposals of the sampler in units of what a board then needs:");
    println!("  - `step`: the multiple grows by the same {step:.2} with every size;");
    println!("  - `factor`: it grows by the same factor {factor:.2} with every size;");
    println!("  - `cells`: it grows in proportion to the cells of the board;");
    println!("  - `power`: the needed proposals grow as a power of the size, n^{power:.2}.");
    println!();
    println!("size    step  factor   cells   power");
    for (&size, &slowest) in sizes.iter().zip(&slowest_times).skip(2) {
        let n = f64::from(size);
        let steps = (n - 8.0) / 2.0;
        let needs = [
            (multiples[1] + step * steps) * slowest,
            multiples[1] * factor.powf(steps) * slowest,
            (multiples[1] + step * (n * n - 64.0) / 28.0) * slowest,
            EXACT_NEED[1] * (n / 8.0).powf(power),
        ];
        print!("{size:>4}");
        for need in needs {
            print!(" {:>7.1}", f64::from(chain_proposals(size)) / need);
        }
        println!();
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
        let formula = chain_proposals(size);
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

/// A search for the boards with at most `most` accepted switch moves, row
/// by row from the top. It counts the moves of the rows that are placed and
/// turns back as soon as there are too many, so it never sees most boards.
struct Stuck {
    n: usize,
    most: u32,
    lines: Vec<u16>,
    rows: Vec<u16>,
    /// For every column: the rows in which it holds paper.
    cols: Vec<u16>,
    /// How many boards have each number of moves up to `most`.
    found: Vec<u64>,
    /// The boards that were found, as their rows.
    boards: Vec<Vec<u16>>,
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
            boards: Vec::new(),
        };
        let line = search.lines[first];
        search.place(line, 0);
        search
    }

    /// The switch moves of the rows `upper` and `lower` that are accepted
    /// whatever the rows hold that are not placed yet. Once two more rows
    /// are placed below `lower`, or when the board is full, these are all
    /// the accepted moves of the two rows.
    ///
    /// A move changes a column in the rows `upper` and `lower`. Among the
    /// rows that are placed it must leave no three equal hands. A row that
    /// is placed later can only complete three equal hands in the last two
    /// placed rows, so the move is certain when these do not hold the same
    /// hand in either column after it, or when `lower` is not one of them.
    fn moves(&self, upper: usize, lower: usize) -> u32 {
        let (n, known) = (self.n, self.rows.len());
        let (a, b) = (self.rows[upper], self.rows[lower]);
        let in_cols = 1 << upper | 1 << lower;
        // Whether rows that are placed later can still refuse a move that
        // changes the cell of `lower` in this column.
        let open = |col: u16| {
            known < n && lower + 2 == known && (col >> lower ^ col >> (lower + 1)) & 1 == 0
        };
        let mut count = 0;
        for c1 in (0..n).filter(|&col| (a & !b) >> col & 1 == 1) {
            for c2 in (0..n).filter(|&col| (!a & b) >> col & 1 == 1) {
                let in_rows = 1 << c1 | 1 << c2;
                let (col1, col2) = (self.cols[c1] ^ in_cols, self.cols[c2] ^ in_cols);
                let refused = three_equal(a ^ in_rows, n)
                    || three_equal(b ^ in_rows, n)
                    || three_equal(col1, known)
                    || three_equal(col2, known)
                    || open(col1)
                    || open(col2);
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
        for (col, bits) in self.cols.iter_mut().enumerate().take(n) {
            *bits |= (line >> col & 1) << row;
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
        // The moves of the row above the new one that are certain already
        // are counted again when that row is finished, so they only help
        // to turn back early.
        let mut certain = moves;
        if row >= 1 && row + 1 < n {
            for upper in 0..row - 1 {
                if certain > self.most {
                    break;
                }
                certain += self.moves(upper, row - 1);
            }
        }
        if certain <= self.most {
            if row + 1 == n {
                self.found[moves as usize] += 1;
                self.boards.push(self.rows.clone());
            } else {
                for index in 0..self.lines.len() {
                    self.place(self.lines[index], moves);
                }
            }
        }
        self.rows.pop();
        for bits in self.cols.iter_mut().take(n) {
            *bits &= !(1 << row);
        }
    }
}

/// The boards of a size with at most `most` switch moves: how many boards
/// have each number of moves, and those of them whose first row is the
/// least of its class under exchanging the hands and mirroring, each with
/// the number of boards that it stands for. Both exchanges keep the number
/// of moves of a board, so only these first rows are searched. With
/// `progress`, every first row that is done is reported on standard error.
fn stuck(size: u8, most: u32, progress: bool) -> (Vec<u64>, Vec<(Vec<u16>, u64)>) {
    let lines = Patterns::new(size).masks;
    let full = (1_u16 << size) - 1;
    // The first rows to search, each with the size of its class.
    let firsts: Vec<(usize, u64)> = (0..lines.len())
        .filter_map(|index| {
            let line = lines[index];
            let mirror = line.reverse_bits() >> (16 - size);
            let mut class = [line, !line & full, mirror, !mirror & full];
            class.sort_unstable();
            let distinct = 1 + class.windows(2).filter(|pair| pair[0] != pair[1]).count();
            (line == class[0]).then_some((index, distinct as u64))
        })
        .collect();
    let clock = Instant::now();
    let done = AtomicUsize::new(0);
    let parts = in_parallel(firsts.len(), |part| {
        let search = Stuck::search(size, most, firsts[part].0);
        if progress {
            eprintln!(
                "{} of {} first rows after {:.0} s",
                done.fetch_add(1, Ordering::Relaxed) + 1,
                firsts.len(),
                clock.elapsed().as_secs_f64()
            );
        }
        search
    });
    let mut found = vec![0; most as usize + 1];
    let mut boards = Vec::new();
    for (part, &(_, class)) in parts.into_iter().zip(&firsts) {
        for (total, count) in found.iter_mut().zip(&part.found) {
            *total += count * class;
        }
        boards.extend(part.boards.into_iter().map(|rows| (rows, class)));
    }
    (found, boards)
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

/// The number of accepted cycle moves of the board with the given rows, by
/// trying every one with [`SwitchChain::cycle`].
fn cycle_moves(size: u8, rows: &[u16]) -> usize {
    let mut chain = SwitchChain::new(&solution_of_rows(size, rows));
    let mut count = 0;
    for r0 in 0..size {
        for r1 in r0 + 1..size {
            for r2 in r1 + 1..size {
                for c0 in 0..size {
                    for c1 in 0..size {
                        for c2 in 0..size {
                            if chain.cycle([r0, r1, r2], [c0, c1, c2]) {
                                count += 1;
                                assert!(chain.cycle([r0, r1, r2], [c0, c1, c2]));
                            }
                        }
                    }
                }
            }
        }
    }
    count
}

fn stuck_section() {
    println!("== stuck: the boards with the fewest accepted switch moves ==");
    println!();
    println!("size  boards by their number of switch moves, from none upwards");
    for (size, most) in [(6, 7), (8, 3), (10, 0)] {
        let (found, _) = stuck(size, most, false);
        println!("{size:>4}  {found:?}");
    }
    println!();
    println!("The search turns back from a board as soon as it has more switch moves,");
    println!("so it reaches 10x10, where the boards cannot be listed: every board of");
    println!("10x10 has a switch move. At 6x6 and 8x8 the numbers are those of the graph.");
    println!();
}

fn stuck12_section() {
    println!("== stuck12: the boards of 12x12 without a switch move ==");
    println!();
    let (found, boards) = stuck(12, 0, true);
    let cycles: Vec<usize> = boards
        .iter()
        .map(|(rows, _)| cycle_moves(12, rows))
        .collect();
    println!(
        "{} boards of 12x12 have no accepted switch move: {} whose first row is the",
        found[0],
        boards.len()
    );
    println!("least of its class under exchanging the hands and mirroring, and their images.");
    println!();
    println!("first row     boards it stands for  cycle moves");
    for ((rows, class), cycles) in boards.iter().zip(&cycles) {
        let first: String = (0..12)
            .map(|col| if rows[0] >> col & 1 == 1 { 'P' } else { 'R' })
            .collect();
        println!("{first} {class:>21} {cycles:>12}");
    }
    println!();
    if let Some(least) = (0..boards.len()).min_by_key(|&board| cycles[board]) {
        println!(
            "The board with the fewest cycle moves, {} of them:",
            cycles[least]
        );
        println!();
        print_rows(12, &boards[least].0);
        println!();
    }
}

// ----------------------------------------------------------------------
// stay
// ----------------------------------------------------------------------

/// Two of the 32 boards of 12x12 without a switch move, as `stuck12` finds
/// them, each with the number of its cycle moves: 16 of the boards have 58
/// cycle moves and the other 16 have 25.
const STUCK_BOARDS: [(usize, [&str; 12]); 2] = [
    (
        58,
        [
            "PRPRPRPPRPRR",
            "RPPRRPRPPRRP",
            "PRRPRRPRPRPP",
            "PPRPPRRPRPRR",
            "RPPRRPRRPRPP",
            "RRPPRPPRRPRP",
            "PPRPPRRPRRPR",
            "RPRRPPRPPRPR",
            "RRPPRPPRRPRP",
            "PRRPRRPRPRPP",
            "RPRRPPRPRPPR",
            "PRPRPRPRPPRR",
        ],
    ),
    (
        25,
        [
            "RPRPRPPRPPRR",
            "PRRPPRPPRRPR",
            "RRPRPPRPRPRP",
            "RPPRRPPRPRRP",
            "PPRPPRRPRRPR",
            "RRPPRRPPRPPR",
            "PRPRRPRRPPRP",
            "RPRRPRPRPRPP",
            "PRRPPRRPRPPR",
            "PRPPRPPRRPRR",
            "RPPRRPRRPRPP",
            "PPRRPRRPPRRP",
        ],
    ),
];

fn stay_section() {
    const CHUNKS: usize = 40;
    const PER_CHUNK: usize = 250;
    let proposals = chain_proposals(12);
    println!("== stay: chains that start on a board of 12x12 without a switch move ==");
    println!();
    println!(
        "{} chains per board, each of the {proposals} proposals of the sampler. A board",
        CHUNKS * PER_CHUNK
    );
    println!("without a switch move is left by a cycle move only, and one proposal makes a");
    println!("given cycle move with the probability 1 / (48 * 220^2). `expected` is the");
    println!("share of chains that should make none of them, `never left` the share of");
    println!("these chains that made no move at all, and `there` the share that is on the");
    println!("board in the end. A chain leads from a board to another as often as back,");
    println!("so the sampler, which starts elsewhere, draws such a board about that much");
    println!("less often than the others.");
    println!();
    println!("cycle moves  left once in  expected  never left    there");
    for (number, (cycles, rows)) in (0..).zip(STUCK_BOARDS) {
        let rows: Vec<u16> = rows
            .iter()
            .map(|row| {
                let papers = row.bytes().enumerate().filter(|&(_, hand)| hand == b'P');
                papers.map(|(col, _)| 1 << col).sum()
            })
            .collect();
        let start = SwitchChain::new(&solution_of_rows(12, &rows));
        let lines = || (0..12).flat_map(|a| (a + 1..12).map(move |b| [a, b]));
        let switches = lines()
            .flat_map(|rows| lines().map(move |cols| (rows, cols)))
            .filter(|&(rows, cols)| start.clone().switch(rows, cols))
            .count();
        assert_eq!(switches, 0, "the board has no switch move");
        assert_eq!(cycle_moves(12, &rows), cycles);
        let parts = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new((1_200 + number) << 32 | chunk as u64);
            let (mut never_left, mut there) = (0_u32, 0_u32);
            for _ in 0..PER_CHUNK {
                let mut chain = start.clone();
                let accepted = chain.run(&mut rng, proposals);
                never_left += u32::from(accepted == 0);
                there += u32::from(chain == start);
            }
            (never_left, there)
        });
        let chains = (CHUNKS * PER_CHUNK) as f64;
        let never_left = f64::from(parts.iter().map(|part| part.0).sum::<u32>()) / chains;
        let there = f64::from(parts.iter().map(|part| part.1).sum::<u32>()) / chains;
        let once_in = 48.0 * 220.0 * 220.0 / cycles as f64;
        let expected = (1.0 - 1.0 / once_in).powf(f64::from(proposals));
        println!(
            "{cycles:>11} {once_in:>13.0} {:>8.2}% {:>10.2}% {:>7.2}%",
            100.0 * expected,
            100.0 * never_left,
            100.0 * there
        );
    }
    println!();
}

// ----------------------------------------------------------------------
// speed
// ----------------------------------------------------------------------

fn speed_section() {
    println!("== speed: the time of sample_solution per board ==");
    println!();
    // The squares are counted once, so this has to come first.
    let clock = Instant::now();
    black_box(FrequencySquares::get(9));
    println!(
        "Counting the squares of 9x9, unless an earlier section did it: {:.1} milliseconds.",
        clock.elapsed().as_secs_f64() * 1e3
    );
    println!();
    println!("hands  size  method      proposals  milliseconds");
    for hands in [Hands::Two, Hands::Three] {
        let rules = Rules { hands };
        for &size in sampled_sizes(rules) {
            let boards = if (hands, size) == (Hands::Two, 8) {
                50
            } else {
                200
            };
            let mut rng = GameRng::new(u64::from(size));
            let clock = Instant::now();
            for _ in 0..boards {
                let board = sample_solution(&mut rng, rules, black_box(size));
                black_box(board).expect("the size is sampled");
            }
            let millis = clock.elapsed().as_secs_f64() * 1e3 / f64::from(boards);
            let (method, proposals) = if !exact_sizes(rules).contains(&size) {
                ("chain", chain_proposals(size).to_string())
            } else if (hands, size) == (Hands::Three, 9) {
                ("squares", "-".to_string())
            } else {
                ("rows", "-".to_string())
            };
            println!("{hands:>5} {size:>5}  {method:<9} {proposals:>11}  {millis:>12.3}");
        }
    }
    println!();
}
