//! A Markov chain on full boards, for the boards that are too large to be
//! drawn exactly.

use guchopa_core::{Cell, Grid, Hand, MAX_SIZE, Rules, RulesError, Solution};
use rand_core::Rng;

use crate::rng::Draw;

/// The largest number of rows of a board.
const LINES: usize = MAX_SIZE as usize;

/// The pairs `[i, j]` of two lines of the largest board with `i < j`, in
/// ascending order of `j` and then of `i`. The pairs of a board of size `n`
/// are the first `n * (n - 1) / 2` of them.
const PAIRS: [[u8; 2]; LINES * (LINES - 1) / 2] = {
    let mut pairs = [[0; 2]; LINES * (LINES - 1) / 2];
    let mut index = 0;
    let mut second = 1;
    while second < MAX_SIZE {
        let mut first = 0;
        while first < second {
            pairs[index] = [first, second];
            index += 1;
            first += 1;
        }
        second += 1;
    }
    pairs
};

/// The sets `[i, j, k]` of three lines of the largest board with
/// `i < j < k`, in ascending order of `k`, then of `j` and then of `i`. The
/// sets of a board of size `n` are the first `n * (n - 1) * (n - 2) / 6`.
const TRIPLES: [[u8; 3]; LINES * (LINES - 1) * (LINES - 2) / 6] = {
    let mut triples = [[0; 3]; LINES * (LINES - 1) * (LINES - 2) / 6];
    let mut index = 0;
    let mut third = 2;
    while third < MAX_SIZE {
        let mut second = 1;
        while second < third {
            let mut first = 0;
            while first < second {
                triples[index] = [first, second, third];
                index += 1;
                first += 1;
            }
            second += 1;
        }
        third += 1;
    }
    triples
};

/// The six orders of three things, as the places that the first, the
/// second and the third take, in lexicographic order.
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// One proposal in this many is a cycle move; the others are switch moves.
///
/// The cycle moves are the only way out of a board without a switch move,
/// and a single one of them is drawn far more rarely than a single switch
/// move. With one proposal in eight, the 12x12 boards without a switch move
/// are left once in 40,000 or once in 93,000 proposals, a few times within
/// the proposals of a sample. More of them would cost the other boards
/// more: at 6x6 the chain already needs an eighth more proposals than a
/// chain of switch moves alone.
const CYCLE_ONE_IN: u32 = 8;

/// A full board that changes by *switch moves* and *cycle moves*, each of
/// which turns a valid board into another valid board.
///
/// # The moves
///
/// A move names `k` rows `r0, r1, ...` and `k` columns `c0, c1, ...`: two
/// of each for a switch move and three of each for a cycle move. It is
/// *accepted* when
///
/// 1. the cells at the crossings alternate along a cycle: for every `i`,
///    the row `ri` holds a hand `x` in the column `ci` and another hand `y`
///    in the next column, `c(i+1)`, where the column after the last is
///    `c0`. For a switch move, these four cells form a checkerboard;
/// 2. after exchanging `x` and `y` in these `2k` cells, none of the rows
///    and columns of the move holds three equal hands in a row.
///
/// An accepted move makes the exchange, and any other move leaves the board
/// as it is. Each row and each column of the move loses one `x` and gains
/// one `y` in one cell, and the other way round in another, so the board
/// keeps how often every line holds every hand and stays valid. Making the
/// same move again takes an accepted move back.
///
/// # The chain
///
/// [`SwitchChain::propose`] draws a move at random, with probabilities
/// that do not depend on the board, and makes it. A move is a rule that
/// takes every board to one board, and making it twice gives the first
/// board again, whether it was accepted or not. So the moves that turn a
/// board `a` into a board `b` are the moves that turn `b` into `a`, and one
/// proposal leads from `a` to `b` with the same probability as from `b` to
/// `a`. Some proposals are always refused, so the chain can stay where it
/// is. A chain like this visits all the boards that it can reach from its
/// start equally often in the long run.
///
/// Which boards it can reach is known for the two-hand game up to 8x8,
/// where the boards can be listed: there the switch moves alone lead from
/// every board to every other. They do not at 12x12, where 32 boards have
/// no accepted switch move at all; a chain of switch moves alone could
/// neither reach nor leave them. The cycle moves are there for these
/// boards, which have 25 or 58 of them, and one proposal in eight is a
/// cycle move. Whether the two kinds of moves together connect all boards
/// of the sizes from 10x10 upwards is not known. With three hands nothing
/// is known, and the [`diagonal_board`] of that game has no accepted switch
/// move.
///
/// ```
/// use guchopa_core::{Hands, Rules};
/// use guchopa_generator::{GameRng, SwitchChain, diagonal_board};
///
/// let start = diagonal_board(Rules { hands: Hands::Two }, 10).expect("the size is allowed");
/// let mut chain = SwitchChain::new(&start);
/// // Exchange the hands at the crossings of the rows 0 and 1 with the
/// // columns 0 and 1, and take the move back.
/// assert!(chain.switch([0, 1], [0, 1]));
/// assert_ne!(chain.solution(), start);
/// assert!(chain.switch([0, 1], [0, 1]));
/// assert_eq!(chain.solution(), start);
///
/// let accepted = chain.run(&mut GameRng::new(1), 1_000);
/// assert!(accepted > 0);
/// assert_ne!(chain.solution(), start);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchChain {
    rules: Rules,
    size: u8,
    /// For every hand and every row: the columns in which the row holds
    /// the hand, as the bits of a number.
    rows: [[u16; LINES]; 3],
    /// For every hand and every column: the rows in which the column holds
    /// the hand.
    cols: [[u16; LINES]; 3],
}

impl SwitchChain {
    /// A chain that starts at `board`.
    pub fn new(board: &Solution) -> SwitchChain {
        let mut chain = SwitchChain {
            rules: board.rules(),
            size: board.size(),
            rows: [[0; LINES]; 3],
            cols: [[0; LINES]; 3],
        };
        for (cell, hand) in board.iter() {
            let (row, col) = (usize::from(cell.row), usize::from(cell.col));
            chain.rows[hand.index()][row] |= 1 << col;
            chain.cols[hand.index()][col] |= 1 << row;
        }
        chain
    }

    /// The rules that the board keeps.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The number of rows, which is also the number of columns.
    pub fn size(&self) -> u8 {
        self.size
    }

    /// The hand in `cell`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn get(&self, cell: Cell) -> Hand {
        assert!(cell.is_inside(self.size), "the cell is outside the board");
        let index = self.hand(usize::from(cell.row), usize::from(cell.col));
        Hand::from_index(index).expect("every cell holds one hand")
    }

    /// The board as it is now.
    pub fn solution(&self) -> Solution {
        let mut grid = Grid::new(self.size);
        for cell in Cell::all(self.size) {
            grid.set(cell, Some(self.get(cell)));
        }
        Solution::new(self.rules, &grid).expect("every move keeps the board valid")
    }

    /// Makes the switch move of the rows `rows` and the columns `cols` and
    /// tells whether it was accepted. The board is unchanged when it was
    /// not; that is always so when the two rows or the two columns are the
    /// same.
    ///
    /// # Panics
    ///
    /// Panics if a row or a column is not on the board.
    pub fn switch(&mut self, rows: [u8; 2], cols: [u8; 2]) -> bool {
        self.check(&rows, &cols);
        self.cycle_at(&rows.map(usize::from), &cols.map(usize::from))
    }

    /// Makes the cycle move of the rows `rows` and the columns `cols` and
    /// tells whether it was accepted: the row `rows[i]` must hold one hand
    /// in the column `cols[i]` and another hand in `cols[(i + 1) % 3]`. The
    /// board is unchanged when the move was not accepted; that is always so
    /// when two of the rows or two of the columns are the same.
    ///
    /// # Panics
    ///
    /// Panics if a row or a column is not on the board.
    pub fn cycle(&mut self, rows: [u8; 3], cols: [u8; 3]) -> bool {
        self.check(&rows, &cols);
        self.cycle_at(&rows.map(usize::from), &cols.map(usize::from))
    }

    /// Draws a move and makes it; tells whether it was accepted.
    ///
    /// With `p = n * (n - 1) / 2` pairs and `t = n * (n - 1) * (n - 2) / 6`
    /// sets of three lines on a board of size `n`, a proposal calls
    /// [`Draw::below`] three times, in this order:
    ///
    /// 1. `below(8)` for the kind of the move: zero is a cycle move, every
    ///    other result a switch move.
    /// 2. For a switch move, `below(p)` gives the number of its pair of
    ///    rows and then `below(p)` the number of its pair of columns; the
    ///    lower row and the lower column are `r0` and `c0`.
    /// 3. For a cycle move, `below(t)` gives the number of its set of rows,
    ///    in ascending order `r0 < r1 < r2`, and then `below(6 * t)` the
    ///    number `6 * s + o` of its columns: the set `s` of three columns
    ///    `a < b < c`, put into the order number `o` of the six orders
    ///    `abc`, `acb`, `bac`, `bca`, `cab`, `cba`.
    ///
    /// The pairs `(i, j)` of two lines with `i < j` are numbered from zero
    /// in ascending order of `j` and then of `i`: `(0, 1)`, `(0, 2)`,
    /// `(1, 2)`, `(0, 3)` and so on. The sets of three lines `(i, j, k)`
    /// with `i < j < k` are numbered in ascending order of `k`, then of `j`
    /// and then of `i`: `(0, 1, 2)`, `(0, 1, 3)`, `(0, 2, 3)`, `(1, 2, 3)`,
    /// `(0, 1, 4)` and so on.
    ///
    /// The numbers are drawn whatever the board holds. An alternating cycle
    /// of four or six cells comes out of exactly one result of the draws,
    /// so one proposal makes a given switch move with the probability
    /// `7 / (8 * p * p)` and a given cycle move with `1 / (48 * t * t)`.
    pub fn propose<R: Rng + ?Sized>(&mut self, rng: &mut R) -> bool {
        let n = u32::from(self.size);
        if rng.below(CYCLE_ONE_IN) != 0 {
            let pairs = n * (n - 1) / 2;
            let rows = PAIRS[rng.below(pairs) as usize];
            let cols = PAIRS[rng.below(pairs) as usize];
            self.cycle_at(&rows.map(usize::from), &cols.map(usize::from))
        } else {
            let triples = n * (n - 1) * (n - 2) / 6;
            let rows = TRIPLES[rng.below(triples) as usize];
            let ordered = rng.below(6 * triples) as usize;
            let set = TRIPLES[ordered / 6];
            let cols = ORDERS[ordered % 6].map(|place| set[place]);
            self.cycle_at(&rows.map(usize::from), &cols.map(usize::from))
        }
    }

    /// Makes `proposals` proposals, one after the other, and returns how
    /// many of them were accepted.
    pub fn run<R: Rng + ?Sized>(&mut self, rng: &mut R, proposals: u32) -> u32 {
        let mut accepted = 0;
        for _ in 0..proposals {
            accepted += u32::from(self.propose(rng));
        }
        accepted
    }

    /// The index of the hand in a cell.
    fn hand(&self, row: usize, col: usize) -> usize {
        usize::from(self.rows[1][row] >> col & 1) + 2 * usize::from(self.rows[2][row] >> col & 1)
    }

    /// Panics unless every line is on the board.
    fn check(&self, rows: &[u8], cols: &[u8]) {
        assert!(
            rows.iter().chain(cols).all(|&line| line < self.size),
            "the line is outside the board"
        );
    }

    /// Makes the move of the rows `rows` and the columns `cols`, two or
    /// three of each, which are known to be on the board; tells whether it
    /// was accepted.
    fn cycle_at(&mut self, rows: &[usize], cols: &[usize]) -> bool {
        let k = rows.len();
        let next = |i: usize| (i + 1) % k;
        let x = self.hand(rows[0], cols[0]);
        let y = self.hand(rows[0], cols[1]);
        if x == y
            || (0..k)
                .any(|i| self.hand(rows[i], cols[i]) != x || self.hand(rows[i], cols[next(i)]) != y)
        {
            return false;
        }
        // With at most three lines of each kind, two equal columns are
        // neighbours in the cycle, and a row of the move would need both
        // hands in one cell; the same holds for two equal rows. So the
        // lines are all different here. The row `ri` exchanges the hands
        // in the columns `ci` and `c(i+1)`, and the column `ci` in the rows
        // `ri` and `r(i-1)`.
        let mut new_rows = [[0; 2]; 3];
        let mut new_cols = [[0; 2]; 3];
        for i in 0..k {
            let in_row: u16 = 1 << cols[i] | 1 << cols[next(i)];
            let in_col: u16 = 1 << rows[i] | 1 << rows[(i + k - 1) % k];
            new_rows[i] = [x, y].map(|hand| self.rows[hand][rows[i]] ^ in_row);
            new_cols[i] = [x, y].map(|hand| self.cols[hand][cols[i]] ^ in_col);
        }
        let lines = new_rows[..k].iter().chain(&new_cols[..k]);
        if lines.flatten().any(|&places| holds_three(places)) {
            return false;
        }
        for i in 0..k {
            for (slot, hand) in [x, y].into_iter().enumerate() {
                self.rows[hand][rows[i]] = new_rows[i][slot];
                self.cols[hand][cols[i]] = new_cols[i][slot];
            }
        }
        true
    }
}

/// The number of proposals after which [`sample_solution`] takes the board
/// of a chain that started at the [`diagonal_board`] as its sample:
/// `size^5`, which is 100,000 at 10x10 and 1,048,576 at 16x16.
///
/// The number rests on measurements and not on a proof; the example
/// `sampler_stats` of this crate repeats them.
///
/// On the boards that are few enough to list, the distribution of the
/// chain after any number of proposals is known exactly. From the diagonal
/// board, its total variation distance to the uniform distribution falls
/// below 0.001 after 37 proposals at 4x4, after 395 at 6x6 and after 2,419
/// at 8x8.
///
/// How fast a chain forgets an earlier board can be measured at every
/// size: the number of cells that agree with that board falls to the half
/// that agrees by chance. The slowest decay that was found, late in a long
/// chain, is like `exp(-t / tau)` with `tau` at 98 proposals at 6x6, 428
/// at 8x8 and 14,308 at 16x16. The distance of 0.001 took 4.0 times `tau`
/// at 6x6 and 5.7 times `tau` at 8x8, and `size^5` proposals are between
/// 62 and 79 times `tau` at every size from 6x6 to 16x16.
///
/// What is not known is how many times `tau` a larger board needs, and
/// whether something that these measurements do not see fades more slowly.
/// The first grows with the board; if it grows from 8x8 on as it does from
/// 6x6 to 8x8, `size^5` is still six times what 16x16 needs.
///
/// # Panics
///
/// Panics if `size` is above 84, because the fifth power of such a size
/// does not fit into 32 bits. No board is larger than 16x16.
///
/// [`sample_solution`]: crate::sample_solution
pub const fn chain_proposals(size: u8) -> u32 {
    match (size as u32).checked_pow(5) {
        Some(proposals) => proposals,
        None => panic!("the number of proposals does not fit into 32 bits"),
    }
}

/// The full board whose cell in row `r` and column `c` holds the hand with
/// the index `(r + c) mod k`, where `k` is the number of hands in play.
///
/// With two hands this is the checkerboard that has rock in its top left
/// corner. Every line of the board repeats the hands in their order, so it
/// holds each of them equally often and never the same hand twice in a
/// row.
///
/// With three hands a [`SwitchChain`] cannot leave this board: its rows
/// are shifted copies of each other, and no two of them cross two columns
/// in a checkerboard.
///
/// # Errors
///
/// Returns [`RulesError::UnsupportedSize`] when the rules do not allow the
/// size.
pub fn diagonal_board(rules: Rules, size: u8) -> Result<Solution, RulesError> {
    rules.check_size(size)?;
    let mut grid = Grid::new(size);
    for cell in Cell::all(size) {
        let index = (usize::from(cell.row) + usize::from(cell.col)) % rules.hands.count();
        grid.set(cell, Hand::from_index(index));
    }
    Ok(Solution::new(rules, &grid).expect("every line repeats the hands in their order"))
}

/// Whether three neighbouring places of a line are all among `places`.
fn holds_three(places: u16) -> bool {
    places & places >> 1 & places >> 2 != 0
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use guchopa_core::{Hands, Puzzle, Signs};
    use guchopa_solver::{ExactSolver, Solver};

    use super::*;
    use crate::rng::GameRng;
    use crate::testing::{Scripted, board, rows};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// The board of a chain of the two-hand game up to 8x8 as a number: the
    /// bit `row * n + col` is set when the cell holds paper.
    fn key(chain: &SwitchChain) -> u64 {
        Cell::all(chain.size())
            .filter(|&cell| chain.get(cell) == Hand::Paper)
            .map(|cell| 1 << cell.index(chain.size()))
            .sum()
    }

    /// Every pair of two different lines of a board, the lower one first.
    fn pairs(size: u8) -> impl Iterator<Item = [u8; 2]> + Clone {
        (0..size).flat_map(move |first| (first + 1..size).map(move |second| [first, second]))
    }

    /// The boards that one accepted move away from the board of `chain`,
    /// as [`key`] numbers them, once for every move that leads there.
    fn neighbours(chain: &mut SwitchChain) -> Vec<u64> {
        let size = chain.size();
        let mut found = Vec::new();
        for rows in pairs(size) {
            for cols in pairs(size) {
                if chain.switch(rows, cols) {
                    found.push(key(chain));
                    assert!(chain.switch(rows, cols), "the same move leads back");
                }
            }
        }
        found
    }

    /// Every board of the two-hand game with its key, and the number of
    /// boards that the chain reaches from the diagonal board.
    fn reached(size: u8) -> (BTreeMap<u64, SwitchChain>, usize) {
        let empty = Puzzle::new(TWO, Grid::new(size), Signs::new(size)).unwrap();
        let mut boards: BTreeMap<u64, SwitchChain> = ExactSolver::new()
            .solve(&empty, usize::MAX)
            .iter()
            .map(|board| {
                let chain = SwitchChain::new(board);
                (key(&chain), chain)
            })
            .collect();
        let start = key(&SwitchChain::new(&diagonal_board(TWO, size).unwrap()));
        let mut seen = std::collections::BTreeSet::from([start]);
        let mut open = vec![start];
        while let Some(next) = open.pop() {
            let chain = boards.get_mut(&next).expect("a move leads to a board");
            for other in neighbours(chain) {
                if seen.insert(other) {
                    open.push(other);
                }
            }
        }
        (boards, seen.len())
    }

    #[test]
    fn the_diagonal_board_repeats_the_hands_along_every_line() {
        assert_eq!(
            rows(&diagonal_board(TWO, 4).unwrap()),
            ["RPRP", "PRPR", "RPRP", "PRPR"]
        );
        assert_eq!(
            rows(&diagonal_board(THREE, 6).unwrap()),
            ["RPSRPS", "PSRPSR", "SRPSRP", "RPSRPS", "PSRPSR", "SRPSRP"]
        );
        for rules in [TWO, THREE] {
            for size in 0..=u8::MAX {
                let board = diagonal_board(rules, size);
                assert_eq!(board.is_ok(), rules.check_size(size).is_ok());
                assert_eq!(board.err(), rules.check_size(size).err());
            }
        }
    }

    #[test]
    fn a_chain_starts_at_its_board() {
        let start = board(TWO, &["RRPP", "PPRR", "RPRP", "PRPR"]);
        let chain = SwitchChain::new(&start);
        assert_eq!((chain.rules(), chain.size()), (TWO, 4));
        assert_eq!(chain.solution(), start);
        for (cell, hand) in start.iter() {
            assert_eq!(chain.get(cell), hand);
        }
    }

    #[test]
    fn an_accepted_move_exchanges_the_hands_of_a_checkerboard() {
        let start = diagonal_board(TWO, 6).unwrap();
        let mut chain = SwitchChain::new(&start);
        assert!(chain.switch([0, 1], [1, 2]));
        assert_eq!(
            rows(&chain.solution()),
            ["RRPPRP", "PPRRPR", "RPRPRP", "PRPRPR", "RPRPRP", "PRPRPR"]
        );
        // The same move in another order of its lines takes it back.
        assert!(chain.switch([1, 0], [2, 1]));
        assert_eq!(chain.solution(), start);
    }

    #[test]
    fn a_move_without_a_checkerboard_is_refused() {
        let start = diagonal_board(TWO, 6).unwrap();
        let mut chain = SwitchChain::new(&start);
        // The same hand twice in the first row, the same row twice, the
        // same column twice, and two rows that are equal.
        for (rows, cols) in [
            ([0, 1], [0, 2]),
            ([2, 2], [0, 1]),
            ([0, 1], [3, 3]),
            ([0, 2], [0, 1]),
        ] {
            assert!(!chain.switch(rows, cols), "{rows:?}, {cols:?}");
            assert_eq!(chain.solution(), start);
        }
    }

    #[test]
    fn a_move_that_makes_three_equal_hands_is_refused() {
        let start = diagonal_board(TWO, 6).unwrap();
        let mut chain = SwitchChain::new(&start);
        // The first row would become PPRRRP.
        assert!(!chain.switch([0, 1], [0, 3]));
        // The first column would become PPRRRP.
        assert!(!chain.switch([0, 3], [0, 1]));
        assert_eq!(chain.solution(), start);
    }

    #[test]
    fn an_accepted_cycle_exchanges_the_hands_of_six_cells() {
        let start = board(
            TWO,
            &["RRPPRP", "PPRRPR", "RPRPRP", "PRPRPR", "RPRPRP", "PRPRPR"],
        );
        let mut chain = SwitchChain::new(&start);
        // The row 0 holds rock in the column 1 and paper in the column 2,
        // the row 1 rock in 2 and paper in 0, the row 2 rock in 0 and paper
        // in 1.
        assert!(chain.cycle([0, 1, 2], [1, 2, 0]));
        assert_eq!(
            crate::testing::rows(&chain.solution()),
            ["RPRPRP", "RPPRPR", "PRRPRP", "PRPRPR", "RPRPRP", "PRPRPR"]
        );
        // The same move takes it back.
        assert!(chain.cycle([0, 1, 2], [1, 2, 0]));
        assert_eq!(chain.solution(), start);
    }

    #[test]
    fn a_cycle_that_does_not_alternate_or_breaks_a_line_is_refused() {
        let start = board(
            TWO,
            &["RRPPRP", "PPRRPR", "RPRPRP", "PRPRPR", "RPRPRP", "PRPRPR"],
        );
        let mut chain = SwitchChain::new(&start);
        // The same hand twice in the first row, the cells of the move in
        // the other order, a row twice and a column twice.
        for (rows, cols) in [
            ([0, 1, 2], [0, 1, 2]),
            ([0, 1, 2], [0, 2, 1]),
            ([0, 0, 2], [1, 2, 0]),
            ([0, 1, 2], [1, 1, 0]),
        ] {
            assert!(!chain.cycle(rows, cols), "{rows:?}, {cols:?}");
        }
        // These cells alternate, but the row 1 would become PPPRRR.
        assert!(!chain.cycle([0, 1, 2], [1, 2, 4]));
        // Here the rows stay valid, but the column 0 would become PPRRRP.
        assert!(!chain.cycle([0, 1, 3], [0, 2, 1]));
        assert_eq!(chain.solution(), start);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn a_move_outside_the_board_panics() {
        SwitchChain::new(&diagonal_board(TWO, 4).unwrap()).switch([0, 1], [3, 4]);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn a_cycle_outside_the_board_panics() {
        SwitchChain::new(&diagonal_board(TWO, 4).unwrap()).cycle([0, 1, 4], [0, 1, 2]);
    }

    #[test]
    fn the_pairs_of_lines_are_numbered_by_their_second_line() {
        assert_eq!(PAIRS[..6], [[0, 1], [0, 2], [1, 2], [0, 3], [1, 3], [2, 3]]);
        assert_eq!(PAIRS[PAIRS.len() - 1], [14, 15]);
        // The pairs of a smaller board come first, each once.
        for size in 2..=MAX_SIZE {
            let count = usize::from(size) * (usize::from(size) - 1) / 2;
            let mut expected: Vec<[u8; 2]> = pairs(size).collect();
            expected.sort_by_key(|&[first, second]| [second, first]);
            assert_eq!(PAIRS[..count], expected, "{size}");
        }
    }

    #[test]
    fn the_sets_of_three_lines_are_numbered_by_their_last_line() {
        assert_eq!(
            TRIPLES[..5],
            [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3], [0, 1, 4]]
        );
        assert_eq!(TRIPLES[TRIPLES.len() - 1], [13, 14, 15]);
        // The sets of a smaller board come first, each once.
        for size in 3..=MAX_SIZE {
            let count = usize::from(size) * usize::from(size - 1) * usize::from(size - 2) / 6;
            let mut expected: Vec<[u8; 3]> = (0..size)
                .flat_map(|i| {
                    (i + 1..size).flat_map(move |j| (j + 1..size).map(move |k| [i, j, k]))
                })
                .collect();
            expected.sort_by_key(|&[i, j, k]| [k, j, i]);
            assert_eq!(TRIPLES[..count], expected, "{size}");
        }
        // The orders are the permutations in lexicographic order.
        let mut sorted = ORDERS;
        sorted.sort_unstable();
        assert_eq!(sorted, ORDERS);
        assert!(ORDERS.iter().all(|order| {
            let mut places = *order;
            places.sort_unstable();
            places == [0, 1, 2]
        }));
        assert!(ORDERS.windows(2).all(|pair| pair[0] != pair[1]));
    }

    /// A 32-bit number for which [`Draw::below`] with the bound `bound`
    /// returns `value` at once.
    fn word(value: u32, bound: u32) -> u32 {
        u32::try_from(((2 * u64::from(value) + 1) << 31) / u64::from(bound)).unwrap()
    }

    #[test]
    fn a_proposal_draws_its_kind_and_then_its_lines() {
        let start = SwitchChain::new(&diagonal_board(TWO, 6).unwrap());
        // Every first number but zero asks for a switch move. A board of
        // size 6 has 15 pairs of lines; 0 and 2 are the rows 0 and 1 and
        // the columns 1 and 2.
        let mut rng = Scripted::new([word(1, 8), word(0, 15), word(2, 15)]);
        let mut chain = start.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        let mut expected = start.clone();
        assert!(expected.switch([0, 1], [1, 2]));
        assert_eq!(chain, expected);

        // 5 and 14: the rows 2 and 3 and the columns 4 and 5.
        let mut rng = Scripted::new([word(7, 8), word(5, 15), word(14, 15)]);
        let mut chain = start.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        let mut expected = start.clone();
        assert!(expected.switch([2, 3], [4, 5]));
        assert_eq!(chain, expected);

        // A proposal that is refused takes its three numbers as well: 0
        // and 3 are the rows 0 and 1 and the columns 0 and 3.
        let mut rng = Scripted::new([word(4, 8), word(0, 15), word(3, 15)]);
        let mut chain = start.clone();
        assert!(!chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        assert_eq!(chain, start);
    }

    #[test]
    fn a_proposal_takes_another_number_for_one_that_is_replaced() {
        // 2^32 is one more than a multiple of 15, so `below(15)` replaces
        // the random number zero, and a proposal then takes four numbers.
        let start = SwitchChain::new(&diagonal_board(TWO, 6).unwrap());
        let mut rng = Scripted::new([word(1, 8), 0, word(0, 15), word(2, 15)]);
        let mut chain = start.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 4);
        let mut expected = start.clone();
        assert!(expected.switch([0, 1], [1, 2]));
        assert_eq!(chain, expected);
        // The kind is never drawn twice: 2^32 is a multiple of 8.
        let mut rng = Scripted::new([0, word(0, 20), word(0, 120)]);
        chain.propose(&mut rng);
        assert_eq!(rng.taken(), 3);
    }

    #[test]
    fn a_proposal_with_the_first_number_zero_draws_a_cycle() {
        // A board of size 12 has 220 sets of three lines. 207 is the set
        // of the rows 6, 9 and 11, and 896 = 6 * 149 + 2 is the set 149 of
        // the columns 1, 8 and 10 in the order number 2, which puts the
        // second first: 8, 1, 10.
        assert_eq!(
            (TRIPLES[207], TRIPLES[149], ORDERS[2]),
            ([6, 9, 11], [1, 8, 10], [1, 0, 2])
        );
        let start = SwitchChain::new(&stuck_board());
        let mut rng = Scripted::new([word(0, 8), word(207, 220), word(896, 1_320)]);
        let mut chain = start.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        let mut expected = start.clone();
        assert!(expected.cycle([6, 9, 11], [8, 1, 10]));
        assert_eq!(chain, expected);

        // The same draws take the move back.
        let mut rng = Scripted::new([word(0, 8), word(207, 220), word(896, 1_320)]);
        assert!(chain.propose(&mut rng));
        assert_eq!(chain, start);

        // The columns 1, 8 and 10 in their own order do not alternate.
        let mut rng = Scripted::new([word(0, 8), word(207, 220), word(894, 1_320)]);
        assert!(!chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        assert_eq!(chain, start);
    }

    #[test]
    fn one_first_number_in_eight_asks_for_a_cycle() {
        // The stuck board has no switch move, so only a cycle move is
        // accepted there, and the two numbers after the first are those of
        // an accepted cycle.
        let start = SwitchChain::new(&stuck_board());
        for kind in 0..8 {
            let mut rng = Scripted::new([word(kind, 8), word(207, 220), word(896, 1_320)]);
            let mut chain = start.clone();
            assert_eq!(chain.propose(&mut rng), kind == 0, "{kind}");
            assert_eq!(rng.taken(), 3);
        }
    }

    #[test]
    fn the_number_of_proposals_is_the_fifth_power_of_the_size() {
        let proposals: Vec<u32> = TWO.sizes().iter().map(|&n| chain_proposals(n)).collect();
        assert_eq!(
            proposals,
            [1_024, 7_776, 32_768, 100_000, 248_832, 537_824, 1_048_576]
        );
        // The largest size whose fifth power fits into 32 bits.
        assert_eq!(chain_proposals(0), 0);
        assert_eq!(chain_proposals(84), 4_182_119_424);
    }

    #[test]
    #[should_panic(expected = "the number of proposals does not fit into 32 bits")]
    fn the_number_of_proposals_of_a_size_above_84_panics() {
        chain_proposals(85);
    }

    #[test]
    fn a_run_counts_its_accepted_proposals() {
        let start = SwitchChain::new(&diagonal_board(TWO, 8).unwrap());
        let mut chain = start.clone();
        let mut rng = GameRng::new(1);
        assert_eq!(chain.run(&mut rng, 0), 0);
        assert_eq!(chain, start);
        let accepted = chain.run(&mut rng, 1_000);
        // A proposal alone gives the same boards as a run.
        let mut single = start.clone();
        let mut rng = GameRng::new(1);
        let count = (0..1_000).filter(|_| single.propose(&mut rng)).count();
        assert_eq!(accepted as usize, count);
        assert_eq!(chain, single);
        assert!(accepted > 0 && accepted < 1_000);
    }

    #[test]
    fn the_board_stays_valid_at_every_size_of_both_games() {
        for rules in [TWO, THREE] {
            for &size in rules.sizes() {
                let mut rng = GameRng::new(u64::from(size));
                let start = diagonal_board(rules, size).unwrap();
                let mut chain = SwitchChain::new(&start);
                let mut accepted = 0;
                for _ in 0..20 {
                    accepted += chain.run(&mut rng, 500);
                    // `solution` checks every rule, and a chain that is
                    // built from the board again has the same lines.
                    let board = chain.solution();
                    assert_eq!((board.rules(), board.size()), (rules, size));
                    assert_eq!(SwitchChain::new(&board), chain);
                }
                assert!(accepted > 0, "{rules:?}, {size}");
                assert_ne!(chain.solution(), start);
            }
        }
    }

    #[test]
    fn the_diagonal_board_of_three_hands_has_cycle_moves_only() {
        // Two rows of the board are the same or shifted against each
        // other, so no two of them cross two columns in a checkerboard. A
        // cycle of three rows and three columns can alternate.
        for (&size, expected) in THREE.sizes().iter().zip([192, 2_187, 12_288]) {
            let mut chain = SwitchChain::new(&diagonal_board(THREE, size).unwrap());
            for rows in pairs(size) {
                for cols in pairs(size) {
                    assert!(!chain.switch(rows, cols), "{size}: {rows:?}, {cols:?}");
                }
            }
            assert_eq!(cycles(&mut chain).len(), expected, "{size}");
        }
    }

    /// A board of size 12 without an accepted switch move. A search
    /// through the boards with few moves found it; there is no such board
    /// at 10x10 or below.
    fn stuck_board() -> Solution {
        board(
            TWO,
            &[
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
        )
    }

    /// The accepted cycle moves of the board of `chain`, as the rows in
    /// ascending order and the columns in the order of the move.
    fn cycles(chain: &mut SwitchChain) -> Vec<([u8; 3], [u8; 3])> {
        let size = usize::from(chain.size());
        let sets = size * (size - 1) * (size - 2) / 6;
        let mut found = Vec::new();
        for &rows in &TRIPLES[..sets] {
            for ordered in 0..6 * sets {
                let set = TRIPLES[ordered / 6];
                let cols = ORDERS[ordered % 6].map(|place| set[place]);
                if chain.cycle(rows, cols) {
                    found.push((rows, cols));
                    assert!(chain.cycle(rows, cols), "the same move leads back");
                }
            }
        }
        found
    }

    #[test]
    fn a_board_of_size_12_has_no_switch_move_but_cycle_moves() {
        // Without the cycle moves, the chain could neither reach this board
        // nor leave it.
        let start = stuck_board();
        let mut chain = SwitchChain::new(&start);
        for rows in pairs(12) {
            for cols in pairs(12) {
                assert!(!chain.switch(rows, cols), "{rows:?}, {cols:?}");
            }
        }
        let found = cycles(&mut chain);
        assert_eq!(found.len(), 58);
        assert_eq!(chain.solution(), start);
        // After a cycle move, the board has switch moves.
        let (rows, cols) = found[0];
        assert_eq!((rows, cols), ([0, 1, 2], [2, 1, 0]));
        assert!(chain.cycle(rows, cols));
        assert_eq!(
            crate::testing::rows(&chain.solution())[..3],
            ["PPRRPRPPRPRR", "PRPRRPRPPRRP", "RRPPRRPRPRPP"]
        );
        let switches = pairs(12)
            .flat_map(|rows| pairs(12).map(move |cols| (rows, cols)))
            .filter(|&(rows, cols)| chain.clone().switch(rows, cols))
            .count();
        assert!(switches > 0);
    }

    #[test]
    fn the_switch_moves_alone_reach_every_board_of_size_4() {
        let (mut boards, reached) = reached(4);
        assert_eq!((boards.len(), reached), (90, 90));
        // Three equal hands do not fit into a line of four, so every
        // checkerboard can be exchanged.
        let degrees: Vec<usize> = boards
            .values_mut()
            .map(|chain| neighbours(chain).len())
            .collect();
        assert_eq!(degrees.iter().min(), Some(&12));
        assert_eq!(degrees.iter().max(), Some(&16));
        // With the cycle moves a board has 16 to 28 moves. `cycles` checks
        // that each of them leads back.
        let degrees: Vec<usize> = boards
            .values_mut()
            .map(|chain| neighbours(chain).len() + cycles(chain).len())
            .collect();
        assert_eq!(degrees.iter().min(), Some(&16));
        assert_eq!(degrees.iter().max(), Some(&28));
    }

    #[test]
    fn the_switch_moves_alone_reach_every_board_of_size_6() {
        let (mut boards, reached) = reached(6);
        assert_eq!((boards.len(), reached), (11_222, 11_222));
        // No board has more accepted moves than the diagonal board, where
        // the chain starts, and every board has at least three.
        let start = key(&SwitchChain::new(&diagonal_board(TWO, 6).unwrap()));
        let degrees: BTreeMap<u64, usize> = boards
            .iter_mut()
            .map(|(&key, chain)| (key, neighbours(chain).len()))
            .collect();
        assert_eq!(degrees[&start], 36);
        assert_eq!(degrees.values().max(), Some(&36));
        assert_eq!(degrees.values().min(), Some(&3));
        // A move never leads to the same board as another one.
        for chain in boards.values_mut() {
            let mut others = neighbours(chain);
            let moves = others.len();
            others.sort_unstable();
            others.dedup();
            assert_eq!(others.len(), moves);
        }
    }
}
