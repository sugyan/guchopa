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

/// A full board that changes by *switch moves*, each of which turns a valid
/// board into another valid board.
///
/// # The move
///
/// A switch move names two rows and two columns. It is *accepted* when
///
/// 1. the four cells at their crossings form a checkerboard: the first row
///    holds a hand `x` in the first column and another hand `y` in the
///    second, and the second row holds `y` in the first column and `x` in
///    the second;
/// 2. after exchanging `x` and `y` in both rows, neither of the two rows
///    and neither of the two columns holds three equal hands in a row.
///
/// An accepted move makes the exchange, and any other move leaves the board
/// as it is. The exchange keeps how often every row and every column holds
/// every hand, so the board stays valid. Making the same move again takes
/// an accepted move back.
///
/// # The chain
///
/// [`SwitchChain::propose`] draws the two rows and the two columns at
/// random and makes that move. Every pair of rows and every pair of
/// columns is equally likely whatever the board holds, so a board `a`
/// turns into a board `b` with the same probability as `b` into `a`. A
/// chain of such proposals therefore visits all the boards that it can
/// reach from its start equally often in the long run.
///
/// Which boards those are is known for the two-hand game up to 8x8, where
/// the moves connect all boards. They do not connect all boards of every
/// game and size: some boards of the two-hand game at 12x12 have no
/// accepted move at all, and neither has the [`diagonal_board`] of the
/// three-hand game.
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
        assert!(
            rows.iter().chain(&cols).all(|&line| line < self.size),
            "the line is outside the board"
        );
        self.switch_at(rows.map(usize::from), cols.map(usize::from))
    }

    /// Draws a switch move and makes it; tells whether it was accepted.
    ///
    /// A proposal makes two calls of [`Draw::below`], both with the number
    /// of pairs of lines, `n * (n - 1) / 2` for a board of size `n`: the
    /// first result is the number of the pair of rows and the second the
    /// number of the pair of columns. The pairs `(i, j)` of two lines with
    /// `i < j` are numbered from zero in ascending order of `j` and then
    /// of `i`: `(0, 1)`, `(0, 2)`, `(1, 2)`, `(0, 3)` and so on.
    ///
    /// Both numbers are drawn whatever the board holds.
    pub fn propose<R: Rng + ?Sized>(&mut self, rng: &mut R) -> bool {
        let pairs = u32::from(self.size) * (u32::from(self.size) - 1) / 2;
        let rows = PAIRS[rng.below(pairs) as usize];
        let cols = PAIRS[rng.below(pairs) as usize];
        self.switch_at(rows.map(usize::from), cols.map(usize::from))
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

    /// [`SwitchChain::switch`] for lines that are known to be on the board.
    fn switch_at(&mut self, [r1, r2]: [usize; 2], [c1, c2]: [usize; 2]) -> bool {
        let x = self.hand(r1, c1);
        let y = self.hand(r1, c2);
        // Two different hands in the first row rule out that the columns
        // are the same, and the other hand below each of them rules out
        // that the rows are.
        if x == y || self.hand(r2, c1) != y || self.hand(r2, c2) != x {
            return false;
        }
        // Each of the four lines loses one of the two hands in one place
        // and gains it in the other.
        let in_rows = 1 << c1 | 1 << c2;
        let in_cols = 1 << r1 | 1 << r2;
        let rows = [(x, r1), (y, r1), (x, r2), (y, r2)];
        let cols = [(x, c1), (y, c1), (x, c2), (y, c2)];
        let new_rows = rows.map(|(hand, row)| self.rows[hand][row] ^ in_rows);
        let new_cols = cols.map(|(hand, col)| self.cols[hand][col] ^ in_cols);
        if new_rows.into_iter().chain(new_cols).any(holds_three) {
            return false;
        }
        for ((hand, row), new) in rows.into_iter().zip(new_rows) {
            self.rows[hand][row] = new;
        }
        for ((hand, col), new) in cols.into_iter().zip(new_cols) {
            self.cols[hand][col] = new;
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
/// chain after any number of proposals is known exactly. Its total
/// variation distance to the uniform distribution falls below 0.001 after
/// 35 proposals at 4x4, after 352 at 6x6 and after 2,143 at 8x8. What
/// fades last in these distributions is the memory of the start: the
/// number of cells that still agree with it, beyond the half that agrees
/// by chance. That excess falls like `exp(-t / tau)`, and the distance of
/// 0.001 is reached after 7, 8 and 10 times `tau`.
///
/// The same `tau` can be measured on every board, and from 6x6 to 16x16 it
/// grows like `size^5`: the proposals of this function are 150 to 200
/// times `tau` at each of these sizes, 22 times what 6x6 needs and 15 times
/// what 8x8 needs. How many times `tau` a larger board needs is not known;
/// the margin is there because that number grows with the board.
///
/// [`sample_solution`]: crate::sample_solution
pub const fn switch_proposals(size: u8) -> u32 {
    (size as u32).pow(5)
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
    #[should_panic(expected = "the line is outside the board")]
    fn a_move_outside_the_board_panics() {
        SwitchChain::new(&diagonal_board(TWO, 4).unwrap()).switch([0, 1], [3, 4]);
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
    fn a_proposal_draws_the_rows_and_then_the_columns() {
        let start = SwitchChain::new(&diagonal_board(TWO, 6).unwrap());
        // A board of size 6 has 15 pairs of lines. The script gives the
        // numbers 0 and 2: the rows 0 and 1 and the columns 1 and 2.
        let mut rng = Scripted::new([1, 0x2222_2223]);
        let mut chain = start.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 2);
        let mut expected = start.clone();
        assert!(expected.switch([0, 1], [1, 2]));
        assert_eq!(chain, expected);

        // 5 and 14: the rows 2 and 3 and the columns 4 and 5.
        let mut rng = Scripted::new([0x5555_5556, 0xeeee_eeef]);
        let mut chain = start.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 2);
        let mut expected = start.clone();
        assert!(expected.switch([2, 3], [4, 5]));
        assert_eq!(chain, expected);

        // A proposal that is refused takes its two numbers as well: 0 and
        // 3 are the rows 0 and 1 and the columns 0 and 3.
        let mut rng = Scripted::new([1, 0x3333_3334]);
        let mut chain = start.clone();
        assert!(!chain.propose(&mut rng));
        assert_eq!(rng.taken(), 2);
        assert_eq!(chain, start);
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
        let solver = ExactSolver::new();
        for rules in [TWO, THREE] {
            for &size in rules.sizes() {
                let mut rng = GameRng::new(u64::from(size));
                // With three hands the diagonal board has no move, so a
                // board of a search with random branches stands in.
                let start = match rules.hands {
                    Hands::Two => diagonal_board(rules, size).unwrap(),
                    Hands::Three => {
                        let empty = Puzzle::new(rules, Grid::new(size), Signs::new(size)).unwrap();
                        let first = |hands: usize| rng.below(hands as u32) as usize;
                        solver.solve_with(&empty, 1, first).remove(0)
                    }
                };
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
    fn the_diagonal_board_of_three_hands_has_no_move() {
        // Two rows of the board are the same or shifted against each
        // other, so no two of them cross two columns in a checkerboard.
        for &size in THREE.sizes() {
            let mut chain = SwitchChain::new(&diagonal_board(THREE, size).unwrap());
            for rows in pairs(size) {
                for cols in pairs(size) {
                    assert!(!chain.switch(rows, cols), "{size}: {rows:?}, {cols:?}");
                }
            }
        }
    }

    #[test]
    fn a_board_of_size_12_has_no_move() {
        // The chain cannot reach this board and could not leave it: not
        // every board of a large size can come out of the sampler. A search
        // through the boards with few moves found it; there is no such
        // board at 10x10 or below.
        let stuck = board(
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
        );
        let mut chain = SwitchChain::new(&stuck);
        for rows in pairs(12) {
            for cols in pairs(12) {
                assert!(!chain.switch(rows, cols), "{rows:?}, {cols:?}");
            }
        }
    }

    #[test]
    fn the_chain_reaches_every_board_of_size_4() {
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
    }

    #[test]
    fn the_chain_reaches_every_board_of_size_6() {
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
