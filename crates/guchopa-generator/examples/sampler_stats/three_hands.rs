//! The sections for the three-hand game: the chain of switch moves and
//! trades, which draws the boards of 12x12 for `sample_solution`, and the
//! frequency squares, from which it draws those of 9x9.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use guchopa_core::{Cell, Grid, Hand, Hands, Puzzle, Rules, Signs, Solution};
use guchopa_generator::{
    Draw, FrequencySquares, GameRng, SwitchChain, chain_proposals, diagonal_board, sample_solution,
};
use guchopa_solver::{ExactSolver, LineTable};

use crate::{
    ChiSquare, Graph, Part, decay_time, distance, in_parallel, largest, second_eigenvalue,
};

const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// The largest number of rows of a board of three hands.
const LINES: usize = 12;

// ----------------------------------------------------------------------
// Helpers
// ----------------------------------------------------------------------

/// The hands of a board: 0 for rock, 1 for paper and 2 for scissors.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Cells {
    size: usize,
    hands: [[u8; LINES]; LINES],
}

impl Cells {
    /// A board of rocks, to be filled.
    fn empty(size: usize) -> Cells {
        let hands = [[0; LINES]; LINES];
        Cells { size, hands }
    }

    /// The board of a chain.
    fn of(chain: &SwitchChain) -> Cells {
        let mut cells = Cells::empty(usize::from(chain.size()));
        for cell in Cell::all(chain.size()) {
            cells.set(cell.row.into(), cell.col.into(), chain.get(cell) as u8);
        }
        cells
    }

    fn set(&mut self, row: usize, col: usize, hand: u8) {
        self.hands[row][col] = hand;
    }

    /// A chain that starts at this board.
    fn chain(&self) -> SwitchChain {
        let size = u8::try_from(self.size).expect("a small board");
        let mut grid = Grid::new(size);
        for cell in Cell::all(size) {
            let hand = self.hands[usize::from(cell.row)][usize::from(cell.col)];
            grid.set(cell, Hand::from_index(hand.into()));
        }
        SwitchChain::new(&Solution::new(THREE, &grid).expect("a full board"))
    }

    /// The board with its rows and columns exchanged.
    fn transposed(&self) -> Cells {
        let mut cells = Cells::empty(self.size);
        for (row, hands) in self.hands[..self.size].iter().enumerate() {
            for (col, &hand) in hands[..self.size].iter().enumerate() {
                cells.set(col, row, hand);
            }
        }
        cells
    }

    fn rows(&self) -> &[[u8; LINES]] {
        &self.hands[..self.size]
    }

    /// In how many cells two boards hold the same hand.
    fn agreement(&self, other: &Cells) -> u32 {
        let mut agreeing = 0;
        for (row, other) in self.rows().iter().zip(other.rows()) {
            agreeing += equal_places(&row[..self.size], &other[..self.size]);
        }
        agreeing
    }

    /// In how many pairs of neighbouring cells two boards hold the same
    /// two hands.
    fn agreeing_pairs(&self, other: &Cells) -> u32 {
        let mut agreeing = [[false; LINES + 1]; LINES + 1];
        for (row, agreeing) in agreeing.iter_mut().enumerate().take(self.size) {
            for (col, agreeing) in agreeing.iter_mut().enumerate().take(self.size) {
                *agreeing = self.hands[row][col] == other.hands[row][col];
            }
        }
        let mut pairs = 0;
        for row in 0..self.size {
            for col in 0..self.size {
                if agreeing[row][col] {
                    pairs += u32::from(agreeing[row][col + 1]) + u32::from(agreeing[row + 1][col]);
                }
            }
        }
        pairs
    }

    /// How many pairs of neighbouring cells hold the same hand.
    fn equal_neighbours(&self) -> u32 {
        let n = self.size;
        let mut equal = 0;
        for (row, hands) in self.rows().iter().enumerate() {
            equal += equal_places(&hands[..n - 1], &hands[1..n]);
            if row + 1 < n {
                equal += equal_places(&hands[..n], &self.hands[row + 1][..n]);
            }
        }
        equal
    }
}

/// In how many places two lines hold the same hand.
fn equal_places(line: &[u8], other: &[u8]) -> u32 {
    line.iter().zip(other).map(|(a, b)| u32::from(a == b)).sum()
}

/// The chain at the board where every chain starts.
fn start_of(size: u8) -> SwitchChain {
    SwitchChain::new(&diagonal_board(THREE, size).expect("the size is allowed"))
}

/// A board from the sampler.
fn sampled(rng: &mut GameRng, size: u8) -> SwitchChain {
    let board = sample_solution(rng, THREE, size).expect("the size is sampled");
    SwitchChain::new(&board)
}

/// The board after `proposals` proposals from `start`.
fn sample(rng: &mut GameRng, start: &SwitchChain, proposals: u32) -> Cells {
    let mut chain = start.clone();
    chain.run(rng, proposals);
    Cells::of(&chain)
}

/// The first board of 12x12 that the exact solver finds when it tries its
/// choices in a random order. Such boards are random and not uniform.
fn solver_board(rng: &mut GameRng) -> SwitchChain {
    let empty = Puzzle::new(THREE, Grid::new(12), Signs::new(12)).expect("an empty board");
    let boards = ExactSolver::new().solve_with(&empty, 1, |choices| {
        rng.below(u32::try_from(choices).expect("few choices")) as usize
    });
    SwitchChain::new(&boards[0])
}

/// Every pair of two different lines of a board, the lower one first.
fn pairs(size: u8) -> impl Iterator<Item = [u8; 2]> + Clone {
    (0..size).flat_map(move |first| (first + 1..size).map(move |second| [first, second]))
}

/// Every set of three different lines of a board, in ascending order.
fn triples(size: u8) -> impl Iterator<Item = [u8; 3]> + Clone {
    pairs(size).flat_map(move |[i, j]| (j + 1..size).map(move |k| [i, j, k]))
}

/// Calls `found` with the board after every accepted switch move of a
/// chain, or after every accepted trade, and takes each move back.
fn visit(chain: &mut SwitchChain, trades: bool, mut found: impl FnMut(&SwitchChain)) {
    let size = chain.size();
    for pair in pairs(size) {
        if !trades {
            for cols in pairs(size) {
                if chain.switch(pair, cols) {
                    found(chain);
                    assert!(chain.switch(pair, cols), "a move leads back");
                }
            }
            continue;
        }
        for places in triples(size) {
            if chain.trade_rows(pair, places) {
                found(chain);
                assert!(chain.trade_rows(pair, places), "a move leads back");
            }
            if chain.trade_cols(places, pair) {
                found(chain);
                assert!(chain.trade_cols(places, pair), "a move leads back");
            }
        }
    }
}

/// How many switch moves of a board are accepted, or how many trades.
fn moves(chain: &SwitchChain, trades: bool) -> usize {
    let mut count = 0;
    visit(&mut chain.clone(), trades, |_| count += 1);
    count
}

/// The numbers of pairs and of sets of three lines.
fn sets(size: u8) -> [f64; 2] {
    let n = f64::from(size);
    let pairs = n * (n - 1.0) / 2.0;
    [pairs, pairs * (n - 2.0) / 3.0]
}

/// The probabilities with which one proposal makes a given switch move and
/// a given trade when one proposal in `trade_one_in` is a trade; with 4 it
/// is the chain of the crate.
fn weights(size: u8, trade_one_in: f64) -> [f64; 2] {
    let [pairs, triples] = sets(size);
    [
        (1.0 - 1.0 / trade_one_in) / (pairs * pairs),
        1.0 / (2.0 * trade_one_in * pairs * triples),
    ]
}

// ----------------------------------------------------------------------
// All boards of 6x6
// ----------------------------------------------------------------------

/// The number of boards of 6x6, which the tests of `guchopa-solver` count
/// with the exact solver.
const BOARDS: u32 = 35_599_500;

/// The first five rows of a board of 6x6 as a number, with two bits for
/// every hand; the last row is what is left of every column.
fn key_of(rows: &[u16; 6]) -> u64 {
    rows[..5]
        .iter()
        .fold(0, |key, &row| key << 12 | u64::from(row))
}

/// The board of 6x6 with the given number.
fn board_of_key(key: u64) -> Cells {
    let mut cells = Cells::empty(6);
    for col in 0..6 {
        // Two of each hand: 0 + 0 + 1 + 1 + 2 + 2.
        let mut left = 6;
        for row in 0..5 {
            let hand = (key >> (12 * (4 - row) + 2 * col) & 3) as u8;
            cells.set(row, col, hand);
            left -= hand;
        }
        cells.set(5, col, left);
    }
    cells
}

/// How many symmetries [`images`] goes through: 36 that move the remainders
/// of the lines modulo 3, and for each of them 64 that exchange lines with
/// the same remainder.
const SYMMETRIES: u32 = 36 * 64;

/// Calls `found` with images of a board of 6x6 under the symmetries that
/// keep the board where the chain starts, as its rows with two bits for
/// every hand.
///
/// No line of this size can hold three equal hands, so any exchange of two
/// rows or of two columns gives a board, as do exchanging rows with columns
/// and renaming the hands. The start has the hand `r + c mod 3` in the row
/// `r` and the column `c`. It stays the same when `r` becomes `e * r + a`,
/// `c` becomes `e * c + b` and the hand `h` becomes `e * h + a + b`, all
/// modulo 3 and with `e` one or minus one; when the rows and the columns are
/// exchanged, before that; and when two rows or two columns with the same
/// remainder change places. The chain treats all rows alike, all columns
/// alike, rows and columns alike and all hands alike, so each of these maps
/// a run of the chain from the start to an equally likely run.
///
/// With `remainders`, all 36 maps of the remainders are used and otherwise
/// only the one that keeps them. The three exchanges of rows are left to
/// the caller.
fn images(cells: &Cells, remainders: bool, mut found: impl FnMut([u16; 6])) {
    let transposed = cells.transposed();
    for symmetry in 0..if remainders { 36 } else { 1 } {
        let cells = if symmetry % 2 == 1 {
            &transposed
        } else {
            cells
        };
        let e = 1 + symmetry / 2 % 2;
        let (a, b) = (symmetry / 4 % 3, symmetry / 12);
        let to = |line: usize, by: usize| (e * line + by) % 3 + line / 3 * 3;
        let mut image = [0; 6];
        for (row, hands) in cells.rows().iter().enumerate() {
            for (col, &hand) in hands[..6].iter().enumerate() {
                let hand = (e * usize::from(hand) + a + b) % 3;
                image[to(row, a)] |= (hand as u16) << (2 * to(col, b));
            }
        }
        for exchanged in 0..8 {
            let mut image = image;
            for row in &mut image {
                for col in (0..3).filter(|col| exchanged >> col & 1 == 1) {
                    // Exchanges the hands of the columns `col` and `col + 3`.
                    let differ = (*row >> (2 * col) ^ *row >> (2 * col + 6)) & 3;
                    *row ^= differ << (2 * col) | differ << (2 * col + 6);
                }
            }
            found(image);
        }
    }
}

/// The number of the least of the images of a board of 6x6, and how many
/// of the symmetries give this image.
fn least_image(cells: &Cells, remainders: bool) -> (u64, u32) {
    let mut least = (u64::MAX, 0);
    images(cells, remainders, |mut image| {
        let mut same = 1;
        for row in 0..3 {
            if image[row] > image[row + 3] {
                image.swap(row, row + 3);
            } else if image[row] == image[row + 3] {
                same *= 2;
            }
        }
        let key = key_of(&image);
        if key < least.0 {
            least = (key, 0);
        }
        if key == least.0 {
            least.1 += same;
        }
    });
    least
}

/// The boards of 6x6 that switch moves and trades reach from the start, as
/// a folded graph: one board of every class of [`images`]. With
/// `remainders` false, the classes are those of the 64 exchanges of lines
/// with the same remainder alone.
fn small_graph(remainders: bool) -> Graph {
    const CHUNK: usize = 1 << 10;
    let order = if remainders { SYMMETRIES } else { 64 };
    let (first, _) = least_image(&Cells::of(&start_of(6)), remainders);
    // The classes that are reached, in this order, and the moves of each.
    let mut seen = BTreeSet::from([first]);
    let mut boards = vec![first];
    let mut lists: Vec<(u32, [Vec<u64>; 2])> = Vec::new();
    while lists.len() < boards.len() {
        let open = &boards[lists.len()..];
        let parts = in_parallel(open.len().div_ceil(CHUNK), |part| {
            let chunk = open.iter().skip(part * CHUNK).take(CHUNK);
            chunk
                .map(|&key| {
                    let cells = board_of_key(key);
                    let class = order / least_image(&cells, remainders).1;
                    let mut chain = cells.chain();
                    let mut others = [Vec::new(), Vec::new()];
                    for (trades, others) in [false, true].into_iter().zip(&mut others) {
                        visit(&mut chain, trades, |chain| {
                            others.push(least_image(&Cells::of(chain), remainders).0);
                        });
                    }
                    (class, others)
                })
                .collect::<Vec<_>>()
        });
        for (class, others) in parts.into_iter().flatten() {
            for &other in others.iter().flatten() {
                if seen.insert(other) {
                    boards.push(other);
                }
            }
            lists.push((class, others));
        }
    }
    // The graph keeps its boards in ascending order.
    let mut order: Vec<usize> = (0..boards.len()).collect();
    order.sort_unstable_by_key(|&index| boards[index]);
    let sorted: Vec<u64> = seen.into_iter().collect();
    let index_of = |key: &u64| sorted.binary_search(key).expect("a class") as u32;
    let mut part = Part::default();
    let mut classes = Vec::new();
    for index in order {
        let (class, [switches, trades]) = &lists[index];
        classes.push(*class);
        part.switch_counts.push(switches.len());
        part.switches.extend(switches.iter().map(index_of));
        part.other_counts.push(trades.len());
        part.others.extend(trades.iter().map(index_of));
    }
    let start = sorted.binary_search(&first).expect("the start");
    Graph::join(6, sorted, classes, start, weights(6, 4.0), vec![part])
}

/// The total variation distances to the uniform distribution after 0, 1,
/// ... `horizon` proposals from the start of the chain.
fn distances(graph: &Graph, horizon: usize) -> Vec<f64> {
    let mut now = vec![0.0; graph.len()];
    now[graph.start] = 1.0 / f64::from(graph.classes[graph.start]);
    let mut next = now.clone();
    let mut distances = Vec::new();
    for _ in 0..=horizon {
        distances.push(distance(graph, &now));
        graph.step(&now, &mut next);
        std::mem::swap(&mut now, &mut next);
    }
    distances
}

pub(crate) fn graph3_section() {
    println!("== graph3: all boards of three hands at 6x6 and their moves ==");
    println!();
    let graph = small_graph(true);
    let boards: u32 = graph.classes.iter().sum();
    println!(
        "The boards are taken together in classes, which are the images of a board under\n\
         the {SYMMETRIES} symmetries of the start. Switch moves and trades lead from the start\n\
         to {} classes of {boards} boards, and there are {BOARDS} boards.",
        graph.len()
    );
    assert_eq!(boards, BOARDS);
    // The same with the trades alone.
    let mut seen = vec![false; graph.len()];
    seen[graph.start] = true;
    let mut frontier = vec![graph.start];
    let (mut reached, mut steps) = (0, 0);
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &board in &frontier {
            reached += graph.classes[board];
            for &other in graph.others(board) {
                if !std::mem::replace(&mut seen[other as usize], true) {
                    next.push(other as usize);
                }
            }
        }
        steps += usize::from(!next.is_empty());
        frontier = next;
    }
    println!("The trades alone lead to {reached} boards, to each in at most {steps} moves.");
    println!();
    println!("          moves of a board: least (boards with it)     mean  most  at the start");
    for (name, of) in [
        ("switch", Graph::switches as fn(&Graph, usize) -> &[u32]),
        ("trade", Graph::others),
    ] {
        let counts: Vec<usize> = (0..graph.len())
            .map(|board| of(&graph, board).len())
            .collect();
        let least = *counts.iter().min().expect("there are boards");
        let most = counts.iter().max().expect("there are boards");
        let with = |least: usize| -> u32 {
            let classes = counts.iter().zip(&graph.classes);
            classes
                .filter(|&(&count, _)| count == least)
                .map(|(_, class)| class)
                .sum()
        };
        let total: f64 = counts
            .iter()
            .zip(&graph.classes)
            .map(|(&count, &class)| count as f64 * f64::from(class))
            .sum();
        println!(
            "{name:<8} {least:>23} {:>19} {:>9.2} {most:>5} {:>13}",
            format!("({})", with(least)),
            total / f64::from(boards),
            counts[graph.start]
        );
    }
    println!();
}

// ----------------------------------------------------------------------
// mixing3
// ----------------------------------------------------------------------

/// The classes of the boards from `draw`: how many of `chunks` times
/// `per_chunk` boards are in every class.
fn class_counts(
    graph: &Graph,
    seed: u64,
    chunks: usize,
    per_chunk: usize,
    draw: impl Fn(&mut GameRng) -> Cells + Sync,
) -> Vec<u64> {
    let parts = in_parallel(chunks, |chunk| {
        let mut rng = GameRng::new(seed << 32 | chunk as u64);
        (0..per_chunk)
            .map(|_| {
                let (key, _) = least_image(&draw(&mut rng), true);
                graph.boards.binary_search(&key).expect("a class")
            })
            .collect::<Vec<_>>()
    });
    let mut counts = vec![0; graph.len()];
    for class in parts.into_iter().flatten() {
        counts[class] += 1;
    }
    counts
}

pub(crate) fn mixing3_section() {
    const HORIZON: usize = 1_000;
    const PROPOSALS: usize = 36;
    println!("== mixing3: the exact distribution after t proposals, three hands at 6x6 ==");
    println!();
    let graph = small_graph(true);
    // The computation against the chain that runs.
    let mut exact = vec![0.0; graph.len()];
    exact[graph.start] = 1.0;
    let mut next = exact.clone();
    for _ in 0..PROPOSALS {
        graph.step(&exact, &mut next);
        std::mem::swap(&mut exact, &mut next);
    }
    for (probability, &class) in exact.iter_mut().zip(&graph.classes) {
        *probability *= f64::from(class);
    }
    let start = start_of(6);
    let counts = class_counts(&graph, 3, 64, 25_000, |rng| {
        sample(rng, &start, PROPOSALS as u32)
    });
    let check = ChiSquare::against(&counts, &exact);
    println!(
        "The computation against the chain itself: 1600000 chains of {PROPOSALS} proposals give a\n\
         chi-square of {:.0} with {} degrees of freedom against the exact distribution\n\
         over the classes (z = {:.1}).",
        check.value,
        check.freedom,
        check.z()
    );
    println!();
    let time = |graph: &Graph| {
        let (value, _) = second_eigenvalue(graph, 1_000_000).expect("the value settles");
        println!(
            "  {value:.6}, a relaxation time of {:.1} proposals",
            1.0 / (1.0 - value)
        );
    };
    println!("The second eigenvalue among the functions that are the same on");
    println!("- all boards of a class ({} classes):", graph.len());
    time(&graph);
    let wide = small_graph(false);
    println!(
        "- all boards that exchanges of the lines i and i + 3 give ({} classes):",
        wide.len()
    );
    time(&wide);
    drop(wide);
    println!();
    println!("total variation distance to the uniform distribution from the start:");
    let distances = distances(&graph, HORIZON);
    for t in (0..=HORIZON).step_by(50) {
        println!("{t:>6} {:>11.3e}", distances[t]);
    }
    println!();
    println!("first t with a distance below");
    for limit in [1e-2, 1e-3, 1e-4, 1e-6] {
        let first = distances.iter().position(|&distance| distance < limit);
        println!("{limit:>6.0e} {:>7}", first.expect("the distance falls"));
    }
    println!();
}

// ----------------------------------------------------------------------
// compare3 and compare9
// ----------------------------------------------------------------------

/// The patterns of the lines of a size: the index of a line in the line
/// table by the number that its hands are in base three.
struct Patterns {
    count: usize,
    index: Vec<u16>,
}

impl Patterns {
    fn new(size: u8) -> Patterns {
        let table = LineTable::get(THREE, size).expect("the size is allowed");
        let mut index = vec![u16::MAX; 3_usize.pow(size.into())];
        for number in 0..table.len() {
            let code = table
                .hands(number)
                .fold(0, |code, hand| 3 * code + hand.index());
            index[code] = u16::try_from(number).expect("fewer than 2^16 patterns");
        }
        let count = table.len();
        Patterns { count, index }
    }

    fn of(&self, line: &[u8]) -> usize {
        let code = line
            .iter()
            .fold(0, |code, &hand| 3 * code + usize::from(hand));
        usize::from(self.index[code])
    }
}

/// How many numbers a [`Look`] has.
const NUMBERS: usize = 5;

/// Counts of what the boards of a size look like.
#[derive(Clone)]
struct Look {
    size: usize,
    patterns: usize,
    /// For every line, rows first: how often it has each pattern.
    lines: Vec<u64>,
    /// For every line but the last row and the last column: how often it
    /// and the next line hold the same hand in each number of places.
    next: Vec<u64>,
    /// How often each number of neighbouring cells hold the same hand.
    equal: Vec<u64>,
    /// How often each number of cells agrees with the start.
    agreement: Vec<u64>,
    /// How often each number of switch moves is accepted.
    switches: Vec<u64>,
}

impl Look {
    fn new(size: usize, patterns: &Patterns) -> Look {
        let patterns = patterns.count;
        Look {
            size,
            patterns,
            lines: vec![0; 2 * size * patterns],
            next: vec![0; 2 * size * (size + 1)],
            equal: vec![0; 2 * size * size],
            agreement: vec![0; size * size + 1],
            switches: vec![0; size * size * 4],
        }
    }

    /// Counts a board with `switches` accepted switch moves `times` times.
    fn add(
        &mut self,
        (cells, switches): (&Cells, usize),
        patterns: &Patterns,
        start: &Cells,
        times: u64,
    ) {
        let n = self.size;
        for (kind, board) in [*cells, cells.transposed()].iter().enumerate() {
            for (row, line) in board.rows().iter().enumerate() {
                let index = kind * n + row;
                self.lines[index * self.patterns + patterns.of(&line[..n])] += times;
                if row + 1 < n {
                    let same = equal_places(&line[..n], &board.rows()[row + 1][..n]);
                    self.next[index * (n + 1) + same as usize] += times;
                }
            }
        }
        self.equal[cells.equal_neighbours() as usize] += times;
        self.agreement[cells.agreement(start) as usize] += times;
        self.switches[switches] += times;
    }

    fn merge(&mut self, other: &Look) {
        for (into, from) in [
            (&mut self.lines, &other.lines),
            (&mut self.next, &other.next),
            (&mut self.equal, &other.equal),
            (&mut self.agreement, &other.agreement),
            (&mut self.switches, &other.switches),
        ] {
            into.iter_mut().zip(from).for_each(|(a, b)| *a += b);
        }
    }

    /// The mean number of equal neighbours and its standard error.
    fn mean_equal(&self) -> [f64; 2] {
        let sum = |of: &dyn Fn(f64) -> f64| -> f64 {
            let counts = self.equal.iter().enumerate();
            counts
                .map(|(equal, &count)| count as f64 * of(equal as f64))
                .sum()
        };
        let boards = sum(&|_| 1.0);
        let mean = sum(&|equal| equal) / boards;
        let variance = sum(&|equal| (equal - mean).powi(2)) / boards;
        [mean, (variance / boards).sqrt()]
    }

    /// The largest z over the lines, the largest over the pairs of
    /// neighbouring lines, and the z of the three numbers of a whole board,
    /// where `z` compares the counts of this look with those of `other`.
    fn against(&self, other: &Look, z: impl Fn(&[u64], &[u64]) -> f64) -> [f64; NUMBERS] {
        let n = self.size;
        let part = |of: &[u64], index: usize, width: usize| of[index * width..][..width].to_vec();
        let lines = (0..2 * n).map(|line| {
            let width = self.patterns;
            z(
                &part(&self.lines, line, width),
                &part(&other.lines, line, width),
            )
        });
        let next = (0..2 * n).filter(|line| line % n != n - 1);
        let next = next.map(|line| {
            z(
                &part(&self.next, line, n + 1),
                &part(&other.next, line, n + 1),
            )
        });
        [
            largest(lines),
            largest(next),
            z(&self.equal, &other.equal),
            z(&self.agreement, &other.agreement),
            z(&self.switches, &other.switches),
        ]
    }
}

/// The names of the numbers of a [`Look`], as the heads of a table.
const HEADS: &str = "    lines     next    equal  agreement  switches";

fn numbers(values: [f64; NUMBERS]) -> String {
    let [lines, next, equal, agreement, switches] = values;
    format!("{lines:>9.1} {next:>8.1} {equal:>8.1} {agreement:>10.1} {switches:>9.1}")
}

/// Looks at `chunks` times `per_chunk` boards from `draw`. Every chunk has
/// its own generator, seeded with `seed` and its number.
fn look(
    size: u8,
    patterns: &Patterns,
    seed: u64,
    chunks: usize,
    per_chunk: usize,
    draw: impl Fn(&mut GameRng) -> Cells + Sync,
) -> Look {
    let start = Cells::of(&start_of(size));
    let parts = in_parallel(chunks, |chunk| {
        let mut rng = GameRng::new(seed << 32 | chunk as u64);
        let mut look = Look::new(size.into(), patterns);
        for _ in 0..per_chunk {
            let cells = draw(&mut rng);
            let switches = moves(&cells.chain(), false);
            look.add((&cells, switches), patterns, &start, 1);
        }
        look
    });
    let mut total = Look::new(size.into(), patterns);
    for part in &parts {
        total.merge(part);
    }
    total
}

/// The z of the chi-square statistic of some counts against exact ones.
fn against_exact(counts: &[u64], exact: &[u64]) -> f64 {
    let total = exact.iter().sum::<u64>() as f64;
    let shares: Vec<f64> = exact.iter().map(|&count| count as f64 / total).collect();
    ChiSquare::against(counts, &shares).z()
}

/// The z of the chi-square statistic of the counts of two samples. Classes
/// that hold fewer than ten boards of the smaller sample, going by both,
/// count as one.
fn against_sample(counts: &[u64], other: &[u64]) -> f64 {
    let sizes = [counts, other].map(|counts| counts.iter().sum::<u64>() as f64);
    let share = sizes[0].min(sizes[1]) / (sizes[0] + sizes[1]);
    let (mut first, mut second) = (vec![0], vec![0]);
    for (&a, &b) in counts.iter().zip(other) {
        let (a, b) = (a as u32, b as u32);
        if f64::from(a + b) * share < 10.0 {
            first[0] += a;
            second[0] += b;
        } else {
            first.push(a);
            second.push(b);
        }
    }
    ChiSquare::between(&first, &second).z()
}

/// What the numbers of the two sections that compare boards stand for.
fn explain_numbers() {
    println!("Each number is a chi-square statistic on the scale of a standard normal");
    println!("variable (z):");
    println!("  - `lines`: the patterns of a line, the largest z of all rows and columns;");
    println!("  - `next`: in how many places a line and the next one hold the same hand, the");
    println!("    largest z of all pairs of neighbouring lines;");
    println!("  - `equal`: how many pairs of neighbouring cells hold the same hand;");
    println!("  - `agreement`: how many cells agree with the start;");
    println!("  - `switches`: how many switch moves of the board are accepted.");
}

pub(crate) fn compare3_section() {
    const CHUNKS: usize = 100;
    const PER_CHUNK: usize = 2_000;
    const SIZE: u8 = 6;
    println!("== compare3: boards of the chain against all boards, three hands at 6x6 ==");
    println!();
    let graph = small_graph(true);
    let patterns = Patterns::new(SIZE);
    let start = start_of(SIZE);
    let begin = Cells::of(&start);
    // The symmetries give every board of a class equally often, so with the
    // size of the class as its weight an image counts as much as any other
    // board. The three exchanges of rows are the ones that `images` leaves
    // out.
    let parts = in_parallel(CHUNKS, |chunk| {
        let mut look = Look::new(SIZE.into(), &patterns);
        for class in (chunk..graph.len()).step_by(CHUNKS) {
            let times = u64::from(graph.classes[class]);
            // The images of a board have as many moves as the board.
            let switches = graph.switches(class).len();
            images(&board_of_key(graph.boards[class]), true, |image| {
                for exchanged in 0..8 {
                    let mut image = image;
                    for row in (0..3).filter(|row| exchanged >> row & 1 == 1) {
                        image.swap(row, row + 3);
                    }
                    let cells = board_of_key(key_of(&image));
                    look.add((&cells, switches), &patterns, &begin, times);
                }
            });
        }
        look
    });
    let mut exact = Look::new(SIZE.into(), &patterns);
    for part in &parts {
        exact.merge(part);
    }
    let counted: u64 = exact.equal.iter().sum();
    assert_eq!(counted, u64::from(BOARDS) * u64::from(SYMMETRIES));

    println!(
        "{} boards per row, against the exact frequencies in all {BOARDS} boards.",
        CHUNKS * PER_CHUNK
    );
    explain_numbers();
    println!("  - `class`: the class of the board under the symmetries of the start, of");
    println!(
        "    which there are {}. The boards of a class are equally likely after any",
        graph.len()
    );
    println!("    number of proposals, so this sees every difference that there can be.");
    println!("`distance` is the exact total variation distance of these boards.");
    println!();
    println!("proposals  distance {HEADS}     class");
    let distances = distances(&graph, 1_000);
    let class_shares: Vec<f64> = graph
        .classes
        .iter()
        .map(|&class| f64::from(class) / f64::from(BOARDS))
        .collect();
    let formula = chain_proposals(SIZE);
    for (seed, proposals) in (1..).zip([50, 100, 150, 200, 250, 300, 400, formula]) {
        let counts = look(SIZE, &patterns, 60 + seed, CHUNKS, PER_CHUNK, |rng| {
            sample(rng, &start, proposals)
        });
        let classes = class_counts(&graph, 60 + seed, CHUNKS, PER_CHUNK, |rng| {
            sample(rng, &start, proposals)
        });
        let distance = distances
            .get(proposals as usize)
            .map_or("below 1e-6".to_string(), |distance| {
                format!("{distance:.1e}")
            });
        println!(
            "{proposals:>9} {distance:>10} {} {:>9.1}",
            numbers(counts.against(&exact, against_exact)),
            ChiSquare::against(&classes, &class_shares).z()
        );
    }
    // The method that draws the boards of 9x9, at this size.
    let squares = FrequencySquares::get(SIZE).expect("the squares are counted");
    let square = |rng: &mut GameRng| {
        let board = squares.draw(rng).expect("every square of 6x6 is a board");
        Cells::of(&SwitchChain::new(&board))
    };
    let counts = look(SIZE, &patterns, 81, CHUNKS, PER_CHUNK, square);
    let classes = class_counts(&graph, 81, CHUNKS, PER_CHUNK, square);
    println!(
        "  squares            {} {:>9.1}",
        numbers(counts.against(&exact, against_exact)),
        ChiSquare::against(&classes, &class_shares).z()
    );
    // The sampler of this size is slow, so it draws a fifth of the boards; z
    // is on the same scale for any number of boards.
    let counts = look(SIZE, &patterns, 80, CHUNKS, PER_CHUNK / 5, |rng| {
        Cells::of(&sampled(rng, SIZE))
    });
    println!(
        "     rows            {}",
        numbers(counts.against(&exact, against_exact))
    );
    println!();
    println!("The last two rows are the methods that are exact: boards drawn as squares,");
    println!(
        "which is how the sampler draws 9x9, and {} boards drawn row by row, which is",
        CHUNKS * PER_CHUNK / 5
    );
    println!("how it draws this size.");
    println!();
}

pub(crate) fn compare9_section() {
    const CHUNKS: usize = 200;
    const PER_CHUNK: usize = 1_000;
    const CONTROLS: u64 = 5;
    const SIZE: u8 = 9;
    println!("== compare9: boards of the chain against the sampler, three hands at 9x9 ==");
    println!();
    let patterns = Patterns::new(SIZE);
    let start = start_of(SIZE);
    let uniform = |seed: u64, per_chunk: usize| {
        look(SIZE, &patterns, seed, CHUNKS, per_chunk, |rng| {
            Cells::of(&sampled(rng, SIZE))
        })
    };
    let reference = uniform(90, 5 * PER_CHUNK);
    println!(
        "{} boards of the chain per row, against {} boards of the sampler,",
        CHUNKS * PER_CHUNK,
        5 * CHUNKS * PER_CHUNK
    );
    println!("which draws this size from the frequency squares, exactly uniformly. The two");
    println!("methods have nothing in common.");
    explain_numbers();
    println!();
    println!("proposals {HEADS}");
    let formula = chain_proposals(SIZE);
    let mut equal = [0.0; 2];
    for (seed, proposals) in (1..).zip([250, 500, 1_000, 1_500, 2_000, 3_000, 4_000, formula]) {
        let counts = look(SIZE, &patterns, 90 + seed, CHUNKS, PER_CHUNK, |rng| {
            sample(rng, &start, proposals)
        });
        println!(
            "{proposals:>9} {}",
            numbers(counts.against(&reference, against_sample))
        );
        equal = counts.mean_equal();
    }
    let controls: Vec<[f64; NUMBERS]> = (0..CONTROLS)
        .map(|control| uniform(100 + control, PER_CHUNK).against(&reference, against_sample))
        .collect();
    let column = |index: usize| controls.iter().map(move |control| control[index]);
    let mean = |index: usize| column(index).sum::<f64>() / CONTROLS as f64;
    println!("controls:");
    println!("     mean {}", numbers(std::array::from_fn(mean)));
    println!(
        "  largest {}",
        numbers(std::array::from_fn(|index| largest(column(index))))
    );
    println!();
    println!(
        "The controls are {CONTROLS} times {} other uniform boards against the same ones.",
        CHUNKS * PER_CHUNK
    );
    let [uniform, error] = reference.mean_equal();
    println!();
    println!(
        "Equal neighbours of a board on average: {uniform:.3} +- {error:.3} for the uniform boards"
    );
    println!(
        "and {:.3} +- {:.3} for the boards after {formula} proposals.",
        equal[0], equal[1]
    );
    println!();
}

// ----------------------------------------------------------------------
// count3
// ----------------------------------------------------------------------

/// An estimate of the number of boards of a size with its standard error:
/// rows are drawn from the lines that fit below the rows so far, and the
/// product of the numbers of these lines is the number of boards on
/// average.
fn estimate(size: u8, chunks: usize, per_chunk: usize) -> [f64; 2] {
    let table = LineTable::get(THREE, size).expect("the size is allowed");
    let masks: Vec<[u16; 3]> = (0..table.len()).map(|index| table.masks(index)).collect();
    let quota = u32::from(THREE.quota(size));
    let parts = in_parallel(chunks, |chunk| {
        let mut rng = GameRng::new(u64::from(size) << 40 | chunk as u64);
        let mut sums = [0.0; 2];
        for _ in 0..per_chunk {
            let mut rows: Vec<[u16; 3]> = Vec::new();
            let mut product = 1.0;
            for _ in 0..size {
                // For every hand, the columns that cannot take it.
                let closed: [u16; 3] = std::array::from_fn(|hand| {
                    let holds = |col: u8| {
                        let held = rows.iter().filter(|row| row[hand] >> col & 1 == 1);
                        held.count() as u32
                    };
                    let full: u16 = (0..size)
                        .filter(|&col| holds(col) == quota)
                        .map(|col| 1 << col)
                        .sum();
                    match rows[..] {
                        [.., above, last] => full | above[hand] & last[hand],
                        _ => full,
                    }
                });
                let fitting: Vec<&[u16; 3]> = masks
                    .iter()
                    .filter(|row| (0..3).all(|hand| row[hand] & closed[hand] == 0))
                    .collect();
                product *= fitting.len() as f64;
                if fitting.is_empty() {
                    break;
                }
                rows.push(*fitting[rng.below(fitting.len() as u32) as usize]);
            }
            sums[0] += product;
            sums[1] += product * product;
        }
        sums
    });
    let count = (chunks * per_chunk) as f64;
    let mean = parts.iter().map(|sums| sums[0]).sum::<f64>() / count;
    let square = parts.iter().map(|sums| sums[1]).sum::<f64>() / count;
    [mean, ((square - mean * mean) / count).sqrt()]
}

pub(crate) fn count3_section() {
    const CHUNKS: usize = 100;
    println!("== count3: how many boards of three hands there are ==");
    println!();
    println!("A frequency square holds every hand equally often in every line and is a");
    println!("board when no line holds three equal hands in a row. The squares are counted");
    println!("exactly, and the boards among them are the share of the squares, drawn");
    println!("uniformly, that are boards. The sampler draws squares until one is a board, so");
    println!("the last two columns are the number of squares that it takes for a board, on");
    println!("average and at most.");
    println!();
    println!(
        "size                 squares      share of boards       boards     drawn  mean  most"
    );
    for (size, per_chunk) in [(6_u8, 100), (9, 2_000)] {
        let squares = FrequencySquares::get(size).expect("the squares are counted");
        let attempts: Vec<u64> = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new(u64::from(size) << 36 | chunk as u64);
            (0..per_chunk)
                .map(|_| {
                    let thrown_away = std::iter::repeat_with(|| squares.draw(&mut rng))
                        .take_while(Option::is_none);
                    thrown_away.count() as u64 + 1
                })
                .collect::<Vec<_>>()
        })
        .concat();
        if size == 6 {
            assert_eq!(squares.count(), u128::from(BOARDS));
        }
        let boards = attempts.len() as f64;
        let mean = attempts.iter().sum::<u64>() as f64 / boards;
        let share = 1.0 / mean;
        println!(
            "{size:>4} {:>23} {share:>9.6} +- {:.6} {:>12.4e} {boards:>9} {mean:>5.1} {:>5}",
            squares.count(),
            share * ((1.0 - share) / boards).sqrt(),
            squares.count() as f64 * share,
            attempts.iter().max().expect("boards")
        );
    }
    println!();
    println!("The number of boards by drawing rows from the lines that still fit, which also");
    println!("works at 12x12:");
    println!();
    println!("size        boards  standard error");
    for (size, per_chunk) in [(6, 10_000), (9, 10_000), (12, 1_000)] {
        let [mean, error] = estimate(size, CHUNKS, per_chunk);
        println!("{size:>4} {mean:>13.4e} {error:>15.1e}");
    }
    println!();
}

// ----------------------------------------------------------------------
// decay3 and shares3
// ----------------------------------------------------------------------

/// How many points in time a run of `decays` looks at.
const POINTS: usize = 50;

/// What the runs of one part of `decays` add up to. Every sum has one entry
/// per point in time.
struct Decay {
    /// From the start: the cells that agree with the start.
    start: [f64; POINTS],
    /// From a late board: the cells and the pairs of neighbouring cells
    /// that agree with it, and the number of equal neighbours times that of
    /// the late board.
    cells: [f64; POINTS],
    pairs: [f64; POINTS],
    equal: [f64; POINTS],
    products: [f64; POINTS],
    /// The pairs of neighbouring cells in which two late boards agree that
    /// are far apart.
    by_chance: f64,
    /// The number of equal neighbours of the late boards, and its square.
    late_equal: [f64; 2],
}

/// The times `tau` of the decays of a chain in which `advance` makes the
/// proposals: the cells that agree with the start, late (3 to 0.3 %) and
/// early (30 to 3 %), and from late boards the agreeing cells, the
/// agreeing pairs (both 3 to 0.3 %) and the correlation of the number of
/// equal neighbours (30 to 3 %).
fn decays(
    size: u8,
    seed: u64,
    runs: usize,
    advance: impl Fn(&mut SwitchChain, &mut GameRng, u32) + Sync,
) -> [Option<f64>; 5] {
    const CHUNKS: usize = 100;
    let start = start_of(size);
    let begin = Cells::of(&start);
    let cells = f64::from(size) * f64::from(size);
    let step = u32::from(size).pow(4) / 80;
    let parts = in_parallel(CHUNKS, |chunk| {
        let mut rng = GameRng::new(seed << 32 | chunk as u64);
        let mut sums = Decay {
            start: [0.0; POINTS],
            cells: [0.0; POINTS],
            pairs: [0.0; POINTS],
            equal: [0.0; POINTS],
            products: [0.0; POINTS],
            by_chance: 0.0,
            late_equal: [0.0; 2],
        };
        // One long chain: every board in which a run ends is the first
        // board of the next run.
        let mut late = start.clone();
        advance(&mut late, &mut rng, chain_proposals(size));
        for _ in 0..runs / CHUNKS {
            let mut chain = start.clone();
            for sum in &mut sums.start {
                advance(&mut chain, &mut rng, step);
                *sum += f64::from(Cells::of(&chain).agreement(&begin));
            }
            // The chain from the start is as good as unrelated to the late
            // board after its last point.
            let first = Cells::of(&late);
            sums.by_chance += f64::from(Cells::of(&chain).agreeing_pairs(&first));
            let first_equal = f64::from(first.equal_neighbours());
            sums.late_equal[0] += first_equal;
            sums.late_equal[1] += first_equal * first_equal;
            for point in 0..POINTS {
                advance(&mut late, &mut rng, step);
                let now = Cells::of(&late);
                let equal = f64::from(now.equal_neighbours());
                sums.cells[point] += f64::from(now.agreement(&first));
                sums.pairs[point] += f64::from(now.agreeing_pairs(&first));
                sums.equal[point] += equal;
                sums.products[point] += equal * first_equal;
            }
        }
        sums
    });
    let mean = |of: &dyn Fn(&Decay) -> f64| parts.iter().map(of).sum::<f64>() / runs as f64;
    let curve = |share: &dyn Fn(usize) -> f64| -> Vec<(f64, f64)> {
        let time = |point: usize| f64::from(step) * (point + 1) as f64;
        (0..POINTS)
            .map(|point| (time(point), share(point)))
            .collect()
    };
    let by_chance = mean(&|part| part.by_chance);
    let all_pairs = 2.0 * cells - 2.0 * f64::from(size);
    let equal = mean(&|part| part.late_equal[0]);
    let variance = mean(&|part| part.late_equal[1]) - equal * equal;
    let excess =
        |agreeing: f64, by_chance: f64, all: f64| (agreeing - by_chance) / (all - by_chance);
    let from_start = curve(&|p| excess(mean(&|part| part.start[p]), cells / 3.0, cells));
    let late_cells = curve(&|p| excess(mean(&|part| part.cells[p]), cells / 3.0, cells));
    let late_pairs = curve(&|p| excess(mean(&|part| part.pairs[p]), by_chance, all_pairs));
    let late_equal = curve(&|p| {
        (mean(&|part| part.products[p]) - equal * mean(&|part| part.equal[p])) / variance
    });
    [
        decay_time(&from_start, 0.03, 0.3),
        decay_time(&from_start, 0.003, 0.03),
        decay_time(&late_cells, 0.003, 0.03),
        decay_time(&late_pairs, 0.003, 0.03),
        decay_time(&late_equal, 0.03, 0.3),
    ]
}

/// About how many boards there are at 6x6, at 9x9 and at 12x12: what the
/// section `count3` prints.
const COUNTS: [f64; 3] = [3.55995e7, 1.46e19, 1.2e37];

pub(crate) fn decay3_section() {
    const RUNS: usize = 100_000;
    println!("== decay3: how fast the chain of three hands forgets a board ==");
    println!();
    println!("{RUNS} runs per size and kind, each of 0.6 n^4 proposals. Each column is the");
    println!("time tau of a decay like exp(-t / tau), fitted where the share that is left");
    println!("is in the given range:");
    println!("  - `start`: from the start of the chain, the excess of the cells that agree");
    println!("    with it over a third of the cells, which agree by chance;");
    println!("  - `late, cells`: the same from a board that a chain has reached after");
    println!("    n^5 proposals and more, which stands for any board;");
    println!("  - `late, pairs`: the same for the pairs of neighbouring cells that agree in");
    println!("    both cells;");
    println!("  - `late, equal`: the correlation of the number of equal neighbours with its");
    println!("    value on the late board.");
    println!("`accepted` is the share of accepted proposals in the long run.");
    println!();
    println!("                   start           late, cells  late, pairs  late, equal");
    println!("size  accepted   30-3%  3-0.3%       3-0.3%       3-0.3%        30-3%   slowest");
    let mut slowest_times = Vec::new();
    for &size in THREE.sizes() {
        let mut rng = GameRng::new(size.into());
        let mut chain = start_of(size);
        chain.run(&mut rng, 1_000_000);
        let accepted = f64::from(chain.run(&mut rng, 2_000_000)) / 2e6;
        let times = decays(
            size,
            300 + u64::from(size),
            RUNS,
            |chain, rng, proposals| {
                chain.run(rng, proposals);
            },
        );
        let slowest = largest(times.iter().flatten().copied());
        let text = times.map(|time| time.map_or("-".to_string(), |time| format!("{time:.0}")));
        println!(
            "{size:>4} {accepted:>9.4} {:>7} {:>7} {:>12} {:>12} {:>12} {slowest:>9.0}",
            text[0], text[1], text[2], text[3], text[4]
        );
        slowest_times.push(slowest);
    }
    println!();
    println!("If the slowest decay of anything on N boards has the time tau, a chain from");
    println!("any board is closer than 0.001 to uniform after ln(500 sqrt(N)) tau proposals.");
    println!("This is a theorem about chains like this one; that nothing decays more slowly");
    println!("than the columns above is not known. `enough` is that number for the slowest");
    println!("time above, and the last column the largest tau for which n^5 proposals would");
    println!("still be enough, in units of the slowest time above.");
    println!();
    println!("size         N  times tau    enough  proposals  / slowest  largest tau");
    for ((&size, count), slowest) in THREE.sizes().iter().zip(COUNTS).zip(slowest_times) {
        let times = (500.0 * count.sqrt()).ln();
        let proposals = f64::from(chain_proposals(size));
        println!(
            "{size:>4} {count:>9.1e} {times:>10.1} {:>9.0} {proposals:>10} {:>10.0} {:>12.1}",
            times * slowest,
            proposals / slowest,
            proposals / times / slowest
        );
    }
    println!();
}

pub(crate) fn shares3_section() {
    const RUNS: usize = 100_000;
    println!("== shares3: other shares of trades in the chain of three hands ==");
    println!();
    println!("`exact` is the first t with a total variation distance below 0.001 from the");
    println!("start at 6x6. The other columns are times of decays as in the section `decay3`,");
    println!("from {RUNS} runs: from the start, and the agreement with late boards in");
    println!("cells.");
    println!();
    println!("                 6x6         9x9              12x12");
    println!("trades         exact   start  late      start  late");
    let mut graph = small_graph(true);
    let sizes = [9, 12].map(|size| {
        let pairs: Vec<[u8; 2]> = pairs(size).collect();
        let triples: Vec<[u8; 3]> = triples(size).collect();
        (size, pairs, triples)
    });
    for one_in in [2, 4, 8, 16] {
        graph.weights = weights(6, f64::from(one_in));
        let exact = distances(&graph, 1_000)
            .iter()
            .position(|&distance| distance < 1e-3);
        print!(
            "one in {one_in:<2} {:>10}",
            exact.expect("the distance falls")
        );
        for (size, pairs, triples) in &sizes {
            let advance = |chain: &mut SwitchChain, rng: &mut GameRng, proposals: u32| {
                for _ in 0..proposals {
                    let trade = rng.below(2 * one_in);
                    let pair = pairs[rng.below(pairs.len() as u32) as usize];
                    if trade >= 2 {
                        chain.switch(pair, pairs[rng.below(pairs.len() as u32) as usize]);
                        continue;
                    }
                    let places = triples[rng.below(triples.len() as u32) as usize];
                    if trade == 0 {
                        chain.trade_rows(pair, places);
                    } else {
                        chain.trade_cols(places, pair);
                    }
                }
            };
            let seed = 400 + u64::from(one_in) * 16 + u64::from(*size);
            let [_, start, late, _, _] = decays(*size, seed, RUNS, advance);
            let text =
                |time: Option<f64>| time.map_or("-".to_string(), |time| format!("{time:.0}"));
            print!("     {:>5} {:>5}", text(start), text(late));
        }
        println!();
    }
    println!();
}

// ----------------------------------------------------------------------
// reach3
// ----------------------------------------------------------------------

/// Leads the board of a chain to the diagonal board by accepted switch
/// moves and trades. Returns how many moves it took, or `None` when it does
/// not arrive within `limit` tries.
///
/// A try takes a cell with a wrong hand and draws a move that would put it
/// right. A move that loses agreement elsewhere is kept one time in four
/// for every cell lost, so that the walk does not get stuck.
fn walk(chain: &mut SwitchChain, rng: &mut GameRng, limit: u32) -> Option<u32> {
    let size = chain.size();
    let (n, quota) = (u32::from(size), u32::from(THREE.quota(size)));
    let goal = Cells::of(&start_of(size));
    let mut now = Cells::of(chain);
    let mut agreeing = now.agreement(&goal);
    let mut made = 0;
    for _ in 0..limit {
        if agreeing == n * n {
            return Some(made);
        }
        let (row, col) = (rng.below(n) as u8, rng.below(n) as u8);
        let at = |row: u8, col: u8| now.hands[usize::from(row)][usize::from(col)];
        let wanted = goal.hands[usize::from(row)][usize::from(col)];
        let holds = at(row, col);
        if holds == wanted {
            continue;
        }
        // One of the places of the row or of the column with a hand.
        let mut in_row = |hand: u8| {
            let mut places = (0..size).filter(|&other| at(row, other) == hand);
            places
                .nth(rng.below(quota) as usize)
                .expect("every line holds every hand")
        };
        let (col2, col3) = (in_row(wanted), in_row(3 - wanted - holds));
        let mut in_col = |hand: u8| {
            let mut places = (0..size).filter(|&other| at(other, col) == hand);
            places
                .nth(rng.below(quota) as usize)
                .expect("every line holds every hand")
        };
        let (row2, row3) = (in_col(wanted), in_col(3 - wanted - holds));
        let before = chain.clone();
        let accepted = match rng.below(4) {
            0 => chain.trade_rows([row, row2], [col, col2, col3]),
            1 => chain.trade_cols([row, row2, row3], [col, col2]),
            _ => chain.switch([row, row2], [col, col2]),
        };
        if !accepted {
            continue;
        }
        let after = Cells::of(chain);
        let agreement = after.agreement(&goal);
        if (agreement..agreeing).all(|_| rng.below(4) == 0) {
            (now, agreeing) = (after, agreement);
            made += 1;
        } else {
            *chain = before;
        }
    }
    None
}

pub(crate) fn reach3_section() {
    const CHUNKS: usize = 200;
    const LIMIT: u32 = 100_000_000;
    println!("== reach3: boards of three hands that are led to the start ==");
    println!();
    println!("Every board is led to the board where the chain starts by accepted switch");
    println!("moves and trades. The moves back are the same, so the chain can reach every");
    println!("board that arrives. At 9x9 the sampler draws the boards exactly uniformly, so");
    println!("when all of n boards arrive, at least the share 1 - 3 / n of all boards can be");
    println!("reached, at a confidence of 95 %. At 12x12 the boards are the first ones that");
    println!("the exact solver finds in a random order, which are not uniform, so there no");
    println!("such share follows.");
    println!();
    println!("size    boards  arrived  moves of a walk on average");
    for (size, per_chunk) in [(9_u8, 5_000), (12, 50)] {
        let parts = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new(u64::from(500 + u32::from(size)) << 32 | chunk as u64);
            let mut sums = [0_u64; 2];
            for _ in 0..per_chunk {
                let mut chain = if size == 9 {
                    sampled(&mut rng, size)
                } else {
                    solver_board(&mut rng)
                };
                if let Some(made) = walk(&mut chain, &mut rng, LIMIT) {
                    sums[0] += 1;
                    sums[1] += u64::from(made);
                }
            }
            sums
        });
        let arrived: u64 = parts.iter().map(|sums| sums[0]).sum();
        let made: u64 = parts.iter().map(|sums| sums[1]).sum();
        println!(
            "{size:>4} {:>9} {arrived:>8} {:>27.0}",
            CHUNKS * per_chunk,
            made as f64 / arrived as f64
        );
    }
    println!();
}

// ----------------------------------------------------------------------
// stuck3
// ----------------------------------------------------------------------

/// A line of 9x9: for every hand, the places that hold it.
type Line = [u16; 3];

/// Whether three neighbouring places are all among `places`.
fn holds_three(places: u16) -> bool {
    places & places >> 1 & places >> 2 != 0
}

/// The places of the bits that are set in `mask`, from the lowest, each as
/// a mask of its own.
fn places(mask: u16) -> impl Iterator<Item = u16> {
    (0..16)
        .map(|place| 1 << place)
        .filter(move |place| mask & place != 0)
}

/// The switch moves and the trades of two rows, each as the set of the
/// columns in which the rows exchange their hands. Those after which one of
/// the two rows holds three equal hands in a row are left out; what the
/// columns say is not looked at.
fn exchanges(a: Line, b: Line) -> Vec<u16> {
    // The columns with the hand `x` in the one row and `y` in the other.
    let between = |x: usize, y: usize| places(a[x] & b[y]);
    let mut found = Vec::new();
    for (x, y) in [(0, 1), (0, 2), (1, 2)] {
        for first in between(x, y) {
            found.extend(between(y, x).map(|second| first | second));
        }
    }
    for (x, y, z) in [(0, 1, 2), (0, 2, 1)] {
        for first in between(x, y) {
            for second in between(y, z) {
                found.extend(between(z, x).map(|third| first | second | third));
            }
        }
    }
    found.retain(|&cols| {
        (0..3).all(|hand| {
            let changes = (a[hand] ^ b[hand]) & cols;
            !holds_three(a[hand] ^ changes) && !holds_three(b[hand] ^ changes)
        })
    });
    found
}

/// The columns in which the rows `upper` and `lower` can exchange their
/// hands whatever the rows below the placed `rows` will hold: no three
/// equal hands stand in a row afterwards, and the rows below cannot
/// complete them. `lower` is the one of the two that is further down.
///
/// There are two ways to complete them. The next row can do it when the
/// last two placed rows hold the same hand. The next two rows can do it when
/// the last placed row holds a hand that no other placed row holds in the
/// column; otherwise the column, which holds every hand three times, has too
/// few of it left. The first way is taken for possible even where the
/// column already holds the hand three times: that only calls fewer
/// exchanges certain than there are. Three equal hands that do not reach into `upper` or `lower` are
/// none of the exchange's doing, and the board does not have them.
///
/// Once two more rows are placed below `lower`, or when the board is full,
/// these are exactly the columns that allow the exchange.
fn certain_columns(rows: &[Line], upper: usize, lower: usize) -> u16 {
    let filled = rows.len();
    let mut after = [[0; 3]; 9];
    after[..filled].copy_from_slice(rows);
    after.swap(upper, lower);
    let after = &after[..filled];
    let mut refused = 0;
    for hand in 0..3 {
        for three in after.windows(3) {
            refused |= three[0][hand] & three[1][hand] & three[2][hand];
        }
        let last = after[filled - 1][hand];
        if filled <= 8 && lower + 2 >= filled {
            refused |= after[filled - 2][hand] & last;
        }
        if filled <= 7 && lower + 1 == filled {
            let above = after[..filled - 1]
                .iter()
                .fold(0, |cols, row| cols | row[hand]);
            refused |= last & !above;
        }
    }
    !refused & 0x1ff
}

/// All lines of 9x9, and the exchanges of every two of them.
struct Rows {
    lines: Vec<Line>,
    /// The exchanges of the lines `a` and `b` are those from
    /// `starts[a * lines.len() + b]` up to the next start.
    starts: Vec<usize>,
    exchanges: Vec<u16>,
}

impl Rows {
    fn new() -> Rows {
        let table = LineTable::get(THREE, 9).expect("the size is allowed");
        let lines: Vec<Line> = (0..table.len()).map(|index| table.masks(index)).collect();
        let mut starts = vec![0];
        let mut found = Vec::new();
        for &a in &lines {
            for &b in &lines {
                found.extend(exchanges(a, b));
                starts.push(found.len());
            }
        }
        Rows {
            lines,
            starts,
            exchanges: found,
        }
    }

    /// The exchanges of the lines with the numbers `a` and `b`.
    fn between(&self, a: usize, b: usize) -> &[u16] {
        let pair = a * self.lines.len() + b;
        &self.exchanges[self.starts[pair]..self.starts[pair + 1]]
    }
}

/// A search through all boards of 9x9 for one without an accepted switch
/// move or trade of two rows, row by row from the top. It turns back as
/// soon as two of the placed rows have a move that is accepted whatever the
/// rows below hold.
struct Search<'a> {
    all: &'a Rows,
    /// The placed rows, and their numbers among all lines.
    rows: Vec<Line>,
    numbers: Vec<usize>,
    /// How many partial boards were placed with every number of rows, and
    /// how many of them have no certain move.
    placed: [u64; 9],
    kept: [u64; 9],
}

impl Search<'_> {
    /// Searches the boards whose first row is the line with the number
    /// `first`.
    fn new(all: &Rows, first: usize) -> Search<'_> {
        let mut search = Search {
            all,
            rows: Vec::new(),
            numbers: Vec::new(),
            placed: [0; 9],
            kept: [0; 9],
        };
        search.place(first);
        search
    }

    /// Whether two of the placed rows have a certain move that the rows
    /// above the last one did not have.
    fn has_new_move(&self) -> bool {
        // The columns of two rows are decided once two more rows are placed
        // below them, so only the moves of the last three rows can be new.
        let last = self.rows.len() - 1;
        (last.saturating_sub(2)..=last).rev().any(|lower| {
            (0..lower).any(|upper| {
                let certain = certain_columns(&self.rows, upper, lower);
                self.all
                    .between(self.numbers[upper], self.numbers[lower])
                    .iter()
                    .any(|cols| cols & !certain == 0)
            })
        })
    }

    /// For every hand, the columns in which the next row cannot hold it:
    /// they hold it three times, or in the last two rows.
    fn closed(&self) -> Line {
        std::array::from_fn(|hand| {
            let (mut once, mut twice, mut thrice) = (0, 0, 0);
            for row in &self.rows {
                thrice |= twice & row[hand];
                twice |= once & row[hand];
                once |= row[hand];
            }
            match self.rows[..] {
                [.., above, last] => thrice | above[hand] & last[hand],
                _ => thrice,
            }
        })
    }

    /// Places the line with the given number, which fits, as the next row
    /// and goes on from there.
    fn place(&mut self, number: usize) {
        let row = self.rows.len();
        self.rows.push(self.all.lines[number]);
        self.numbers.push(number);
        self.placed[row] += 1;
        if !self.has_new_move() {
            self.kept[row] += 1;
            if row < 8 {
                let closed = self.closed();
                for (next, line) in self.all.lines.iter().enumerate() {
                    if (0..3).all(|hand| line[hand] & closed[hand] == 0) {
                        self.place(next);
                    }
                }
            }
        }
        self.rows.pop();
        self.numbers.pop();
    }
}

pub(crate) fn stuck3_section() {
    println!("== stuck3: the boards of 9x9 without a move ==");
    println!();
    let all = Rows::new();
    // Renaming the hands and mirroring keep the number of moves, so the
    // first row can be the least of its class.
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let firsts: Vec<usize> = (0..all.lines.len())
        .filter(|&number| {
            let line = all.lines[number];
            orders.iter().all(|order| {
                let renamed = order.map(|hand| line[hand]);
                let mirrored = renamed.map(|places| places.reverse_bits() >> 7);
                line <= renamed && line <= mirrored
            })
        })
        .collect();
    let clock = Instant::now();
    let done = AtomicUsize::new(0);
    let parts = in_parallel(firsts.len(), |part| {
        let search = Search::new(&all, firsts[part]);
        eprintln!(
            "{} of {} first rows after {:.0} s",
            done.fetch_add(1, Ordering::Relaxed) + 1,
            firsts.len(),
            clock.elapsed().as_secs_f64()
        );
        [search.placed, search.kept]
    });
    let total = |kind: usize, rows: usize| parts.iter().map(|part| part[kind][rows]).sum::<u64>();
    println!("A search through all boards of 9x9, row by row, for a board in which no switch");
    println!("move and no trade of two rows is accepted. It turns back when the rows that are");
    println!("placed have a move that is accepted whatever the rows below hold; the first rows");
    println!(
        "are {} of {}, the others being their images under renaming the hands and",
        firsts.len(),
        all.lines.len()
    );
    println!("mirroring.");
    println!();
    println!("rows      placed  without a certain move");
    for rows in 0..9 {
        println!(
            "{:>4} {:>11} {:>23}",
            rows + 1,
            total(0, rows),
            total(1, rows)
        );
    }
    println!();
    println!("Boards of 9x9 without such a move: {}.", total(1, 8));
    println!();
}

// ----------------------------------------------------------------------
// moves3
// ----------------------------------------------------------------------

pub(crate) fn moves3_section() {
    const CHUNKS: usize = 100;
    println!("== moves3: how many moves the boards of three hands have ==");
    println!();
    println!("Moves of boards from the sampler, which are exactly uniform at 9x9 and come from");
    println!("the chain at 12x12, and the share of proposals that a board accepts:");
    println!();
    println!("size   boards   switch moves           trades          accepted");
    println!("                least    mean    least    mean    least    mean  at the start");
    for (size, per_chunk) in [(9_u8, 1_000), (12, 100)] {
        let begin = start_of(size);
        let [switch, trade] = weights(size, 4.0);
        let accepts =
            |[switches, trades]: [usize; 2]| switch * switches as f64 + trade * trades as f64;
        let counts: Vec<[usize; 2]> = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new(u64::from(600 + u32::from(size)) << 32 | chunk as u64);
            (0..per_chunk)
                .map(|_| {
                    let chain = sampled(&mut rng, size);
                    [false, true].map(|trades| moves(&chain, trades))
                })
                .collect::<Vec<_>>()
        })
        .concat();
        let boards = counts.len() as f64;
        let least = |kind: usize| {
            counts
                .iter()
                .map(|count| count[kind])
                .min()
                .expect("boards")
        };
        let mean =
            |kind: usize| counts.iter().map(|count| count[kind]).sum::<usize>() as f64 / boards;
        let accepted: Vec<f64> = counts.iter().map(|&count| accepts(count)).collect();
        println!(
            "{size:>4} {boards:>8} {:>7} {:>7.1} {:>8} {:>7.1} {:>8.4} {:>7.4} {:>13.4}",
            least(0),
            mean(0),
            least(1),
            mean(1),
            -largest(accepted.iter().map(|share| -share)),
            accepted.iter().sum::<f64>() / boards,
            accepts([false, true].map(|trades| moves(&begin, trades)))
        );
    }
    println!();
}

// ----------------------------------------------------------------------
// diagnostics12
// ----------------------------------------------------------------------

/// What the boards of a sample at 12x12 look like: for every line, which of
/// its neighbours hold the same hand, as the bits of a number; and the
/// numbers of cells that agree with the start and of equal neighbours.
struct Sketch {
    lines: Vec<Vec<u64>>,
    agreement: Vec<u64>,
    equal: Vec<u64>,
}

impl Sketch {
    fn draw(seed: u64, per_chunk: usize, draw: impl Fn(&mut GameRng) -> Cells + Sync) -> Sketch {
        const CHUNKS: usize = 100;
        let empty = || Sketch {
            lines: vec![vec![0; 1 << 11]; 24],
            agreement: vec![0; 145],
            equal: vec![0; 265],
        };
        let start = Cells::of(&start_of(12));
        let parts = in_parallel(CHUNKS, |chunk| {
            let mut rng = GameRng::new(seed << 32 | chunk as u64);
            let mut sketch = empty();
            for _ in 0..per_chunk {
                let cells = draw(&mut rng);
                let both = [cells, cells.transposed()];
                let lines = both.iter().flat_map(Cells::rows);
                for (line, counts) in lines.zip(&mut sketch.lines) {
                    let equal = line
                        .windows(2)
                        .map(|hands| usize::from(hands[0] == hands[1]));
                    counts[equal.fold(0, |bits, equal| 2 * bits + equal)] += 1;
                }
                sketch.agreement[cells.agreement(&start) as usize] += 1;
                sketch.equal[cells.equal_neighbours() as usize] += 1;
            }
            sketch
        });
        let mut total = empty();
        for part in &parts {
            let lines = total.lines.iter_mut().zip(&part.lines);
            let others = [
                (&mut total.agreement, &part.agreement),
                (&mut total.equal, &part.equal),
            ];
            for (into, from) in lines.chain(others) {
                into.iter_mut().zip(from).for_each(|(a, b)| *a += b);
            }
        }
        total
    }

    /// The mean number of cells that agree with the start, less a third of
    /// the cells, in standard errors.
    fn excess(&self) -> f64 {
        let (mut boards, mut sum, mut squares) = (0.0, 0.0, 0.0);
        for (agreeing, &count) in self.agreement.iter().enumerate() {
            let excess = agreeing as f64 - 48.0;
            boards += count as f64;
            sum += count as f64 * excess;
            squares += count as f64 * excess * excess;
        }
        let mean = sum / boards;
        mean / ((squares / boards - mean * mean) / boards).sqrt()
    }

    /// The largest z between two samples over the lines, and the z of the
    /// two numbers of a whole board.
    fn against(&self, other: &Sketch) -> [f64; 3] {
        let lines = self.lines.iter().zip(&other.lines);
        [
            largest(lines.map(|(a, b)| against_sample(a, b))),
            against_sample(&self.equal, &other.equal),
            against_sample(&self.agreement, &other.agreement),
        ]
    }
}

pub(crate) fn diagnostics12_section() {
    const PER_CHUNK: usize = 200;
    println!("== diagnostics12: boards of three hands at 12x12 ==");
    println!();
    println!(
        "Nothing exact is known at this size. {} boards per row from each of two kinds",
        100 * PER_CHUNK
    );
    println!("of first boards: the start of the chain, and the first board that the exact");
    println!("solver finds in a random order, which is another one for every chain and holds");
    println!("more equal neighbours than uniform boards do. Each number is on the scale of a");
    println!("standard normal variable:");
    println!("  - `excess`: from the start, the mean number of cells that agree with it, less");
    println!("    the third of the cells that uniform boards agree in;");
    println!("  - the boards from the two kinds of first boards against each other: `lines`");
    println!("    by which neighbours in a line hold the same hand, the largest z of the 24");
    println!("    lines, `equal` by the number of equal neighbours of the whole board, and");
    println!("    `agreement` by the number of cells that agree with the start.");
    println!();
    println!("proposals          excess     lines     equal  agreement");
    let start = start_of(12);
    let formula = chain_proposals(12);
    for (seed, divisor) in (0..).zip([256, 128, 64, 32, 16, 1]) {
        let proposals = formula / divisor;
        let first = Sketch::draw(700 + 2 * seed, PER_CHUNK, |rng| {
            sample(rng, &start, proposals)
        });
        let other = Sketch::draw(701 + 2 * seed, PER_CHUNK, |rng| {
            let start = solver_board(rng);
            sample(rng, &start, proposals)
        });
        let [lines, equal, agreement] = first.against(&other);
        let note = match divisor {
            1 => "(n^5)".to_string(),
            _ => format!("(1/{divisor})"),
        };
        println!(
            "{proposals:>9} {note:<7} {:>7.1} {lines:>9.1} {equal:>9.1} {agreement:>10.1}",
            first.excess()
        );
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The columns in a set, in increasing order.
    fn columns(cols: u16) -> Vec<u8> {
        (0..9).filter(|&col| cols >> col & 1 == 1).collect()
    }

    /// Whether the chain accepts the exchange of two rows in `cols`, which
    /// are two columns for a switch move and three for a trade.
    fn accepted(chain: &SwitchChain, pair: [usize; 2], cols: u16) -> bool {
        let pair = pair.map(|row| u8::try_from(row).expect("a row"));
        let mut chain = chain.clone();
        match columns(cols)[..] {
            [first, second] => chain.switch(pair, [first, second]),
            [first, second, third] => chain.trade_rows(pair, [first, second, third]),
            _ => panic!("a move has two or three columns"),
        }
    }

    /// The rows of a board as the search holds them.
    fn rows_of(chain: &SwitchChain) -> Vec<Line> {
        let mut rows = vec![[0; 3]; 9];
        for cell in Cell::all(9) {
            rows[usize::from(cell.row)][chain.get(cell) as usize] |= 1 << cell.col;
        }
        rows
    }

    /// Whether the exchange is certain on the first `filled` rows.
    fn certain(rows: &[Line], filled: usize, [upper, lower]: [usize; 2], cols: u16) -> bool {
        cols & !certain_columns(&rows[..filled], upper, lower) == 0
    }

    /// The number of switch moves and trades of two rows that the chain
    /// accepts, by trying every set of two and of three columns.
    fn row_moves(chain: &SwitchChain) -> usize {
        let sets = |&cols: &u16| matches!(cols.count_ones(), 2 | 3);
        (0..9)
            .flat_map(|lower| (0..lower).map(move |upper| [upper, lower]))
            .map(|pair| {
                let sets = (0..1 << 9).filter(sets);
                sets.filter(|&cols| accepted(chain, pair, cols)).count()
            })
            .sum()
    }

    #[test]
    fn a_move_that_two_later_rows_refuse_is_not_certain() {
        let text = [
            "PRSRPSSRP",
            "SSPPRPRSR",
            "SRPRRPSPS",
            "PRRPSSRSP",
            "RSSPSRRPP",
            "RPSSRRPPS",
            "PSPRSPSRR",
            "SPRSPSPRR",
            "RPRSPRPSS",
        ];
        let mut cells = Cells::empty(9);
        for (row, line) in text.iter().enumerate() {
            for (col, hand) in line.chars().enumerate() {
                let hand = "RPS".find(hand).expect("a hand");
                cells.set(row, col, u8::try_from(hand).expect("a small number"));
            }
        }
        // The switch move puts the rock of the first row into the second
        // one, and the third and the fourth row hold a rock there as well.
        let chain = cells.chain();
        let (rows, pair, cols) = (rows_of(&chain), [0, 1], 1 << 1 | 1 << 6);
        assert!(exchanges(rows[0], rows[1]).contains(&cols));
        assert!(!accepted(&chain, pair, cols));
        for filled in 2..=9 {
            assert!(
                !certain(&rows, filled, pair, cols),
                "with {filled} rows placed"
            );
        }
    }

    #[test]
    fn the_chain_accepts_every_certain_move_and_no_other_in_the_end() {
        let mut rng = GameRng::new(9);
        let mut early = 0;
        for _ in 0..20 {
            let board = sample_solution(&mut rng, THREE, 9).expect("the size is sampled");
            let chain = SwitchChain::new(&board);
            let rows = rows_of(&chain);
            let mut known = 0;
            for lower in 1..9 {
                for upper in 0..lower {
                    let pair = [upper, lower];
                    for cols in exchanges(rows[upper], rows[lower]) {
                        let accepted = accepted(&chain, pair, cols);
                        known += usize::from(accepted);
                        for filled in lower + 1..=9 {
                            let certain = certain(&rows, filled, pair, cols);
                            let decided = filled == 9 || filled >= lower + 3;
                            assert!(
                                if decided {
                                    certain == accepted
                                } else {
                                    certain <= accepted
                                },
                                "rows {pair:?}, columns {:?}, {filled} rows placed: certain is \
                                 {certain}, accepted is {accepted}",
                                columns(cols)
                            );
                            early += usize::from(certain && !decided);
                        }
                    }
                }
            }
            assert_eq!(known, row_moves(&chain), "the moves of two rows");
        }
        assert!(early > 0, "no move is certain early");
    }
}
