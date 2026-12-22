//! Random full boards.

use std::fmt;

use guchopa_core::{Cell, Grid, Hands, MAX_SIZE, Rules, Solution};
use guchopa_solver::LineTable;
use rand_core::Rng;

use crate::chain::{SwitchChain, chain_proposals, diagonal_board};
use crate::rng::Draw;
use crate::squares::FrequencySquares;

/// The board sizes of the two-hand game that [`sample_solution`] draws.
const TWO_HAND_SIZES: [u8; 7] = [4, 6, 8, 10, 12, 14, 16];

/// How many of the sizes of the two-hand game, from the smallest, are
/// drawn exactly.
const TWO_HAND_EXACT: usize = 3;

/// The board sizes of the three-hand game that [`sample_solution`] draws.
const THREE_HAND_SIZES: [u8; 3] = [6, 9, 12];

/// How many of the sizes of the three-hand game, from the smallest, are
/// drawn exactly.
const THREE_HAND_EXACT: usize = 2;

/// The board sizes for which [`sample_solution`] draws full boards under
/// `rules`, in ascending order: the even sizes from 4 to 16 with two hands,
/// and 6, 9 and 12 with three.
pub const fn sampled_sizes(rules: Rules) -> &'static [u8] {
    match rules.hands {
        Hands::Two => &TWO_HAND_SIZES,
        Hands::Three => &THREE_HAND_SIZES,
    }
}

/// The board sizes at which the boards of [`sample_solution`] are exactly
/// uniformly distributed, in ascending order: 4, 6 and 8 with two hands,
/// and 6 and 9 with three.
pub const fn exact_sizes(rules: Rules) -> &'static [u8] {
    match rules.hands {
        Hands::Two => TWO_HAND_SIZES.split_at(TWO_HAND_EXACT).0,
        Hands::Three => THREE_HAND_SIZES.split_at(THREE_HAND_EXACT).0,
    }
}

/// The error of [`sample_solution`]: it draws no boards of this size for
/// these rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NotSampled {
    /// The rules that were asked for.
    pub rules: Rules,
    /// The number of rows and columns that was asked for.
    pub size: u8,
}

impl fmt::Display for NotSampled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "full boards of size {} with {} hands are not drawn",
            self.size, self.rules.hands
        )
    }
}

impl std::error::Error for NotSampled {}

/// Draws a random full board of size `size` that keeps `rules`.
///
/// At the [`exact_sizes`] every board has the same probability. At the
/// other [`sampled_sizes`], which are 10x10 to 16x16 with two hands and
/// 12x12 with three, the board comes from a chain of random moves: it is
/// randomised, and its distribution is close to the uniform one as far as
/// that can be measured, but not proven to be.
///
/// # Rows by rejection: up to 8x8 with two hands, 6x6 with three
///
/// The rows of a board are valid lines, and the [`LineTable`] lists them.
/// An attempt draws the rows from the top, each uniformly from the table
/// and independently of the others, and gives up at the first row that
/// breaks a column: one that puts a hand into a column that already holds
/// its share of that hand, or a third equal hand below two others. A board
/// whose last row is placed is returned, because a column that never holds
/// too much of a hand ends with exactly its share of every hand.
///
/// With `L` lines in the table, an attempt produces every valid board with
/// the same probability `L^-n`, so the boards that are returned are
/// uniformly distributed. This is exact; it does not depend on how many
/// attempts are made.
///
/// A board takes about 14 attempts at 4x4 and about 700 at 6x6 with two
/// hands, 144,000 at 8x8 and 15,000 at 6x6 with three hands. The number
/// grows too fast for the sizes after these.
///
/// # Squares by rejection: 9x9 with three hands
///
/// An attempt draws one of the [`FrequencySquares`], which hold every hand
/// three times in every line, each with the same probability, and gives up
/// when some line holds three equal hands in a row. The squares that are
/// left are the boards, so the boards are uniformly distributed as well,
/// and this is just as exact. A board takes about 71 attempts.
///
/// The first board of this size in a process waits until the squares are
/// counted, which takes nearly two thousand times as long as drawing a
/// board.
///
/// # A chain: from 10x10 with two hands, 12x12 with three
///
/// A [`SwitchChain`] starts at the [`diagonal_board`], makes
/// [`chain_proposals`] proposals and returns the board it has reached.
/// The number of proposals depends on the size alone, and a proposal draws
/// three numbers with [`Draw::below`]. Each of them takes one random
/// number, and another one when `below` has to replace it, which happens
/// to fewer than one random number in a million. So a board takes three
/// random numbers per proposal and hardly ever more.
///
/// # The random numbers
///
/// The number of attempts has no upper limit, but the chance to need many
/// more than the numbers above falls exponentially. A generator that does
/// not behave like a source of random numbers, such as one that always
/// returns the same number, can keep the function busy for ever, at any
/// size.
///
/// # Errors
///
/// Returns [`NotSampled`] when `size` is not one of
/// [`sampled_sizes`], and so also when the rules do not allow the size.
///
/// ```
/// use guchopa_core::{Hands, Rules};
/// use guchopa_generator::{GameRng, sample_solution};
///
/// let rules = Rules { hands: Hands::Two };
/// let mut rng = GameRng::new(1);
/// let solution = sample_solution(&mut rng, rules, 6).expect("the size is sampled");
/// assert_eq!(solution.size(), 6);
/// let solution = sample_solution(&mut rng, rules, 12).expect("the size is sampled");
/// assert_eq!(solution.size(), 12);
/// assert!(sample_solution(&mut rng, rules, 18).is_err());
///
/// let rules = Rules { hands: Hands::Three };
/// let solution = sample_solution(&mut rng, rules, 9).expect("the size is sampled");
/// assert_eq!(solution.size(), 9);
/// ```
pub fn sample_solution<R: Rng + ?Sized>(
    rng: &mut R,
    rules: Rules,
    size: u8,
) -> Result<Solution, NotSampled> {
    match (rules.hands, size) {
        (Hands::Two, 4 | 6 | 8) | (Hands::Three, 6) => Ok(by_rows(rng, rules, size)),
        (Hands::Three, 9) => Ok(by_squares(rng, size)),
        (Hands::Two, 10 | 12 | 14 | 16) | (Hands::Three, 12) => Ok(by_chain(rng, rules, size)),
        _ => Err(NotSampled { rules, size }),
    }
}

/// A uniformly drawn board of the three-hand game: one square after the
/// other, until one is a board.
fn by_squares<R: Rng + ?Sized>(rng: &mut R, size: u8) -> Solution {
    let squares = FrequencySquares::get(size).expect("the squares of 6x6 and 9x9 are counted");
    loop {
        if let Some(board) = squares.draw(rng) {
            break board;
        }
    }
}

/// The board of a [`SwitchChain`] after the proposals of its size.
fn by_chain<R: Rng + ?Sized>(rng: &mut R, rules: Rules, size: u8) -> Solution {
    let start = diagonal_board(rules, size).expect("the rules allow every sampled size");
    let mut chain = SwitchChain::new(&start);
    chain.run(rng, chain_proposals(size));
    chain.solution()
}

/// A uniformly drawn board: rows from the line table, starting over at the
/// first row that breaks a column.
fn by_rows<R: Rng + ?Sized>(rng: &mut R, rules: Rules, size: u8) -> Solution {
    let table = LineTable::get(rules, size).expect("the rules allow every sampled size");
    let patterns = u32::try_from(table.len()).expect("a table has fewer than 2^32 lines");
    let n = usize::from(size);
    let quota = rules.quota(size);

    // The indices of the lines that the rows of the current attempt hold.
    let mut rows = [0; MAX_SIZE as usize];
    'attempt: loop {
        // For every hand: how often each column holds it so far, the
        // columns that hold their share of it, and the columns in which
        // the last row and the one before it hold it.
        let mut counts = [[0_u8; MAX_SIZE as usize]; 3];
        let mut full = [0_u16; 3];
        let mut above = [0_u16; 3];
        let mut twice_above = [0_u16; 3];
        for row in &mut rows[..n] {
            let index = rng.below(patterns) as usize;
            let masks = table.masks(index);
            for hand in rules.hands {
                let (h, mask) = (hand.index(), masks[hand.index()]);
                if mask & (full[h] | above[h] & twice_above[h]) != 0 {
                    continue 'attempt;
                }
                let mut columns = mask;
                while columns != 0 {
                    let col = columns.trailing_zeros() as usize;
                    columns &= columns - 1;
                    counts[h][col] += 1;
                    if counts[h][col] == quota {
                        full[h] |= 1 << col;
                    }
                }
            }
            twice_above = above;
            above = masks;
            *row = index;
        }
        break;
    }

    let mut grid = Grid::new(size);
    for (row, &index) in (0..size).zip(&rows) {
        for (col, hand) in (0..size).zip(table.hands(index)) {
            grid.set(Cell::new(row, col), Some(hand));
        }
    }
    Solution::new(rules, &grid).expect("every row and every column is a valid line")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use guchopa_core::{Hand, Line, Puzzle, Signs};
    use guchopa_solver::ExactSolver;

    use super::*;
    use crate::rng::GameRng;
    use crate::testing::{Counting, fit_each_other, pairs, rows};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// Draws `draws` boards with `draw` and counts how often each one comes
    /// up.
    fn histogram(
        seed: u64,
        draws: u32,
        draw: impl Fn(&mut GameRng) -> Solution,
    ) -> BTreeMap<Vec<String>, i64> {
        let mut rng = GameRng::new(seed);
        let mut counts = BTreeMap::new();
        for _ in 0..draws {
            *counts.entry(rows(&draw(&mut rng))).or_insert(0) += 1;
        }
        counts
    }

    /// The chi-square statistic of `draws` draws against the same chance
    /// for each of `boards` boards: `sum(count^2) * boards / draws - draws`,
    /// which needs no fraction for the expected count and no entry for a
    /// board that did not come up.
    fn chi_square(counts: &BTreeMap<Vec<String>, i64>, boards: i64, draws: u32) -> i64 {
        let draws = i64::from(draws);
        let sum: i64 = counts.values().map(|count| count * count).sum();
        sum * boards / draws - draws
    }

    /// The sum of the squared differences between the counts and the count
    /// that is expected for each board. Divided by the expected count, this
    /// is the chi-square statistic.
    fn squares(counts: &BTreeMap<Vec<String>, i64>, expected: i64) -> i64 {
        counts.values().map(|count| (count - expected).pow(2)).sum()
    }

    #[test]
    fn every_sampled_size_gives_boards_of_that_size_and_game() {
        for rules in [TWO, THREE] {
            for &size in sampled_sizes(rules) {
                let mut rng = GameRng::new(u64::from(size));
                // A board of the chain takes a while without optimisation.
                let boards = if exact_sizes(rules).contains(&size) {
                    3
                } else {
                    1
                };
                for _ in 0..boards {
                    // A `Solution` cannot hold a board that breaks a rule.
                    let solution = sample_solution(&mut rng, rules, size).unwrap();
                    assert_eq!(solution.rules(), rules);
                    assert_eq!(solution.size(), size);
                }
            }
        }
    }

    #[test]
    fn the_sampled_sizes_are_allowed_by_the_rules() {
        assert_eq!(sampled_sizes(TWO), [4, 6, 8, 10, 12, 14, 16]);
        assert_eq!(sampled_sizes(THREE), [6, 9, 12]);
        for rules in [TWO, THREE] {
            for &size in sampled_sizes(rules) {
                assert_eq!(rules.check_size(size), Ok(()));
            }
        }
    }

    #[test]
    fn the_exact_sizes_are_the_small_ones_among_the_sampled_sizes() {
        assert_eq!(exact_sizes(TWO), [4, 6, 8]);
        assert_eq!(exact_sizes(THREE), [6, 9]);
        for rules in [TWO, THREE] {
            let sampled = sampled_sizes(rules);
            assert_eq!(exact_sizes(rules), &sampled[..exact_sizes(rules).len()]);
        }
    }

    #[test]
    fn other_sizes_are_refused() {
        let mut rng = GameRng::new(0);
        let before = rng.clone();
        for rules in [TWO, THREE] {
            for size in 0..=u8::MAX {
                if sampled_sizes(rules).contains(&size) {
                    continue;
                }
                assert_eq!(
                    sample_solution(&mut rng, rules, size),
                    Err(NotSampled { rules, size }),
                );
            }
        }
        // A refusal takes no random number.
        assert_eq!(rng, before);
        let error = NotSampled {
            rules: THREE,
            size: 15,
        };
        assert_eq!(
            error.to_string(),
            "full boards of size 15 with 3 hands are not drawn"
        );
    }

    #[test]
    fn the_boards_of_a_seed_are_pinned() {
        let cases: [(Rules, u8, u64, &[&str]); 13] = [
            (TWO, 4, 0, &["PPRR", "RRPP", "RPPR", "PRRP"]),
            (
                TWO,
                6,
                0,
                &["PPRRPR", "RRPPRP", "PRPRPR", "PPRPRR", "RPRRPP", "RRPPRP"],
            ),
            (
                TWO,
                6,
                1,
                &["RPPRRP", "RRPRPP", "PPRPRR", "RPPRRP", "PRRPPR", "PRRPPR"],
            ),
            (
                TWO,
                8,
                0,
                &[
                    "PRRPRRPP", "RPPRPPRR", "RPPRPRPR", "PRRPRPRP", "PPRPRPRR", "RRPRPRPP",
                    "RPRPPRPR", "PRPRRPRP",
                ],
            ),
            (
                THREE,
                6,
                0,
                &["RSRPPS", "PRSPSR", "PPSRRS", "SRPSRP", "SSRRPP", "RPPSSR"],
            ),
            // The boards from the squares: a change to the order of the
            // choices or to the order of the draws shows here.
            (
                THREE,
                9,
                0,
                &[
                    "SPSRSPPRR",
                    "SRRPRPPSS",
                    "RSRSPSRPP",
                    "PPSPSRSRR",
                    "SRPPRSPRS",
                    "RSSRPRSPP",
                    "PSPSRPRSR",
                    "RPPRSRSSP",
                    "PRRSPSRPS",
                ],
            ),
            (
                THREE,
                9,
                1,
                &[
                    "RSRPSRPPS",
                    "RPPSRPSSR",
                    "SRPRPPSRS",
                    "PPRSPSRRS",
                    "RRSPRSPSP",
                    "SSPRPRPSR",
                    "SRSPSPRRP",
                    "PPSRRSSPR",
                    "PSRSSRRPP",
                ],
            ),
            (
                THREE,
                9,
                2,
                &[
                    "PSPRSRSRP",
                    "RPRRSPSPS",
                    "RPSSPSRRP",
                    "SRPRPSPSR",
                    "SRRPSPRSP",
                    "PSPSRSPRR",
                    "RRSSPRPPS",
                    "SPSPRPRSR",
                    "PSRPRRSPS",
                ],
            ),
            // The boards of the chain: a change to its moves, to the order
            // of its draws, to its start or to the number of its proposals
            // shows here.
            (
                TWO,
                10,
                0,
                &[
                    "RPPRPRPRPR",
                    "PRRPRPRPPR",
                    "PRPRPRPRRP",
                    "RPPRRPPRPR",
                    "PRRPRPRPRP",
                    "PPRRPRRPRP",
                    "RRPPRPPRPR",
                    "PRPRPPRRPR",
                    "RPRPPRRPRP",
                    "RPRPRRPPRP",
                ],
            ),
            (
                TWO,
                10,
                1,
                &[
                    "PRPRPRPRPR",
                    "RPRPRPRRPP",
                    "RPPRPPRPRR",
                    "PRRPRRPPRP",
                    "PPRRPPRRPR",
                    "RRPPRRPPRP",
                    "RPPRPRPRRP",
                    "PRRPRPRPPR",
                    "RPPRRPPRPR",
                    "PRRPPRRPRP",
                ],
            ),
            (
                TWO,
                12,
                0,
                &[
                    "PRPRPRPPRRPR",
                    "PPRPRPRRPPRR",
                    "RRPPRPRPRRPP",
                    "PPRRPRPRPPRR",
                    "RRPPRPRPRPPR",
                    "PPRRPRRPPRRP",
                    "PPRPRRPRPRPR",
                    "RRPPRPPRRPRP",
                    "RPRRPRRPPRPP",
                    "PRRPRPPRRPPR",
                    "RRPRPPRPRPRP",
                    "RPPRPRPRPRRP",
                ],
            ),
            (
                THREE,
                12,
                0,
                &[
                    "PPRRSRSRPSSP",
                    "PSPSRSRSRRPP",
                    "RSPRSPPSPSRR",
                    "RPRSPSRPSRPS",
                    "SRSRSPSPRPPR",
                    "SPRRPRPRSPSS",
                    "PRSPPSSRPRRS",
                    "RSRPRSPPRSSP",
                    "PRSSRPRPSRPS",
                    "SRPPSRSSPPRR",
                    "RSSPRRPSRPSP",
                    "SPPSPPRRSSRR",
                ],
            ),
            (
                THREE,
                12,
                1,
                &[
                    "PRSPRSPSRSPR",
                    "RPRRPSPPSSRS",
                    "PPSPSRSRPRSR",
                    "SSPSRPRSPRPR",
                    "RPPSSRSRRPSP",
                    "PSRRPRSPSSRP",
                    "RSRPRPRSPPSS",
                    "PRPRPSRSSRPS",
                    "SSPSSPPRRPRR",
                    "RPRRPSSRPSPS",
                    "SRSSRPRPSPRP",
                    "SRSPSRPPRRSP",
                ],
            ),
        ];
        for (rules, size, seed, expected) in cases {
            let solution = sample_solution(&mut GameRng::new(seed), rules, size).unwrap();
            assert_eq!(rows(&solution), expected, "{rules:?}, {size}, seed {seed}");
        }
    }

    #[test]
    fn the_boards_of_2000_seeds_with_three_hands_at_size_9_are_pinned() {
        // The hands of all boards as one number, by the hash FNV-1a, and
        // each board once more against the rules in plain words.
        let mut digest = 0xcbf2_9ce4_8422_2325_u64;
        for seed in 0..2_000 {
            let board = sample_solution(&mut GameRng::new(seed), THREE, 9).unwrap();
            for (_, hand) in board.iter() {
                digest = (digest ^ hand as u64).wrapping_mul(0x0100_0000_01b3);
            }
            for line in Line::all(9) {
                let line: String = board.line(line).map(Hand::letter).collect();
                for hand in ["R", "P", "S"] {
                    assert_eq!(line.matches(hand).count(), 3, "seed {seed}: {line}");
                    assert!(!line.contains(&hand.repeat(3)), "seed {seed}: {line}");
                }
            }
        }
        assert_eq!(digest, 0x53b2_772c_1f2c_4bc5);
    }

    #[test]
    fn a_board_of_the_chain_takes_three_numbers_per_proposal() {
        // `below` replaces at most 256 of the 2^32 random numbers for the
        // bounds of a proposal at these sizes, and none of them comes up
        // for these seeds.
        for (rules, seed, size) in [
            (TWO, 0, 6),
            (TWO, 1, 6),
            (TWO, 0, 10),
            (THREE, 0, 6),
            (THREE, 0, 9),
            (THREE, 0, 12),
        ] {
            let mut rng = Counting::new(GameRng::new(seed));
            let board = if exact_sizes(rules).contains(&size) {
                by_chain(&mut rng, rules, size)
            } else {
                sample_solution(&mut rng, rules, size).unwrap()
            };
            assert_eq!(rng.taken(), 3 * chain_proposals(size), "{size}, {seed}");
            assert_ne!(board, diagonal_board(rules, size).unwrap());
        }
    }

    #[test]
    fn a_generator_gives_one_board_after_the_other() {
        for (rules, size) in [(TWO, 6), (THREE, 9)] {
            let mut rng = GameRng::new(1);
            let first = sample_solution(&mut rng, rules, size).unwrap();
            let second = sample_solution(&mut rng, rules, size).unwrap();
            assert_ne!(first, second);
            let mut rng = GameRng::new(1);
            assert_eq!(sample_solution(&mut rng, rules, size).unwrap(), first);
            assert_eq!(sample_solution(&mut rng, rules, size).unwrap(), second);
        }
    }

    #[test]
    fn the_90_boards_of_size_4_are_equally_likely() {
        // 9,000 draws, 100 expected for each board. With 89 degrees of
        // freedom the chi-square statistic has the mean 89, and a value
        // above 135.98 has a probability of one in a thousand. The seed is
        // fixed, so the test cannot flicker.
        let counts = histogram(4, 9_000, |rng| sample_solution(rng, TWO, 4).unwrap());
        assert_eq!(counts.len(), 90);
        let expected = 100;
        let squares = squares(&counts, expected);
        assert!(
            squares * 100 <= 13_598 * expected,
            "chi-square {squares}/100"
        );
    }

    /// Of the 395,550 boards of the three-hand game at 6x6 that share a
    /// first row, how many hold the same hand as that row in 0, 1, ... 6
    /// columns of the second row.
    ///
    /// A line of this size holds every hand twice, so three equal hands
    /// never meet, and exchanging two rows or two columns of a board gives
    /// a board. The numbers are therefore the same for every first row, and
    /// they describe any two rows of a board that is drawn uniformly.
    const BOARDS_BY_EQUAL_HANDS: [i64; 7] = [111_720, 148_608, 92_952, 29_568, 12_384, 0, 318];

    /// In how many columns two rows of a board hold the same hand.
    fn equal_hands(solution: &Solution, upper: u8, lower: u8) -> usize {
        (0..solution.size())
            .filter(|&col| {
                solution.get(Cell::new(upper, col)) == solution.get(Cell::new(lower, col))
            })
            .count()
    }

    /// Holds 300 boards of the three-hand game at 6x6 from `draw` to
    /// properties of uniformly drawn boards.
    ///
    /// The boards of this game are too many to count each, so two
    /// properties stand in.
    fn have_the_statistics_of_uniform_boards(draw: impl Fn(&mut GameRng) -> Solution) {
        let mut rng = GameRng::new(3);
        let draws = 300;
        let mut hands = [[0_i64; 3]; 36];
        // For the first two rows and for the last two: how many boards
        // have 0, 1, 2, 3, or more columns with the same hand in both.
        let row_pairs = [(0, 1), (4, 5)];
        let mut equal = [[0_i64; 5]; 2];
        for _ in 0..draws {
            let solution = draw(&mut rng);
            for (cell, hand) in solution.iter() {
                hands[cell.index(6)][hand.index()] += 1;
            }
            for (counts, (upper, lower)) in equal.iter_mut().zip(row_pairs) {
                counts[equal_hands(&solution, upper, lower).min(4)] += 1;
            }
        }

        // Every cell holds every hand with the same probability, because
        // renaming the hands in a circle maps valid boards to valid boards.
        // Per cell: 2 degrees of freedom, where a chi-square above 21 has
        // a probability below 0.00003, or 0.1 % for one of the 36 cells.
        let expected = draws / 3;
        for (index, cell) in hands.iter().enumerate() {
            let squares: i64 = cell.iter().map(|count| (count - expected).pow(2)).sum();
            assert!(squares <= 21 * expected, "cell {index}: {cell:?}");
        }
        assert!(hands.iter().all(|cell| cell[Hand::Scissors.index()] > 0));

        // The hands of a cell alone come out right for every sampler that
        // treats the hands alike, also for one that prefers some boards.
        // How well two rows agree tells these apart: a sampler that draws
        // a row again when it does not fit, instead of starting over,
        // makes the second row independent of the first, and then only a
        // ninth of the boards has no column with the same hand in both,
        // not the 28 % of the uniform boards.
        //
        // The expected count of a class is `draws * boards / total`, so
        // chi-square is the sum of `(count * total - draws * boards)^2 /
        // (draws * boards * total)`. Five classes leave 4 degrees of
        // freedom, where a value above 18.47 has a probability of 0.1 %.
        let total: i64 = BOARDS_BY_EQUAL_HANDS.iter().sum();
        let mut boards = [0_i64; 5];
        for (hands, count) in BOARDS_BY_EQUAL_HANDS.iter().enumerate() {
            boards[hands.min(4)] += count;
        }
        for (counts, rows) in equal.iter().zip(row_pairs) {
            assert_eq!(counts.iter().sum::<i64>(), draws);
            let hundredths: i128 = counts
                .iter()
                .zip(boards)
                .map(|(&count, boards)| {
                    let difference = i128::from(count * total - draws * boards);
                    difference * difference * 100 / i128::from(draws * boards * total)
                })
                .sum();
            assert!(hundredths <= 1_847, "rows {rows:?}: {counts:?}");
        }
    }

    #[test]
    fn boards_of_three_hands_have_the_statistics_of_uniform_ones() {
        have_the_statistics_of_uniform_boards(|rng| sample_solution(rng, THREE, 6).unwrap());
    }

    #[test]
    fn boards_from_the_squares_have_the_same_statistics() {
        // The method of 9x9, at the size at which every square is a board.
        have_the_statistics_of_uniform_boards(|rng| by_squares(rng, 6));
    }

    #[test]
    fn boards_of_the_chain_with_three_hands_have_the_same_statistics() {
        // The chain as it runs for the large boards of three hands, at the
        // size at which these statistics are known.
        have_the_statistics_of_uniform_boards(|rng| by_chain(rng, THREE, 6));
    }

    /// Holds 100,000 boards of the three-hand game at 6x6 from `draw` to
    /// the exact numbers of the patterns of every line and of the equal
    /// hands in every two neighbouring lines.
    fn have_the_lines_of_uniform_boards(draw: impl Fn(&mut GameRng) -> Solution) {
        // No line of this size can hold three equal hands, so exchanging
        // columns and renaming the hands turns every pattern of a row into
        // every other, and the 90 patterns of a line are equally likely.
        // They leave 89 degrees of freedom, where a chi-square above 150
        // has a probability below 0.0001, or 0.1 % for one of the 12
        // lines. The numbers of equal hands in two neighbouring lines
        // leave 5, where one above 30 has a probability of 0.000015.
        let draws = 100_000;
        let mut rng = GameRng::new(36);
        let mut patterns = BTreeMap::new();
        let mut equal = [[0_i64; 7]; 10];
        for _ in 0..draws {
            let solution = draw(&mut rng);
            for line in Line::all(6) {
                let pattern: String = solution.line(line).map(Hand::letter).collect();
                *patterns.entry((line, pattern)).or_insert(0_i64) += 1;
            }
            let lines: Vec<Vec<Hand>> = Line::all(6).map(|l| solution.line(l).collect()).collect();
            for (pair, counts) in equal.iter_mut().enumerate() {
                // The five pairs of rows and then those of columns.
                let first = pair + pair / 5;
                let same = lines[first].iter().zip(&lines[first + 1]);
                counts[same.filter(|(a, b)| a == b).count()] += 1;
            }
        }
        for line in Line::all(6) {
            let counts = patterns.iter().filter(|((counted, _), _)| *counted == line);
            let sum: i64 = counts.map(|(_, count)| count * count).sum();
            let statistic = sum * 90 / draws - draws;
            assert!(statistic < 150, "{line:?}: chi-square {statistic}");
        }
        let total: i64 = BOARDS_BY_EQUAL_HANDS.iter().sum();
        for (pair, counts) in equal.iter().enumerate() {
            let statistic: f64 = counts
                .iter()
                .zip(BOARDS_BY_EQUAL_HANDS)
                .filter(|&(_, boards)| boards > 0)
                .map(|(&count, boards)| {
                    let expected = draws as f64 * boards as f64 / total as f64;
                    (count as f64 - expected).powi(2) / expected
                })
                .sum();
            assert_eq!(counts[5], 0, "five equal hands force the sixth");
            assert!(statistic < 30.0, "pair {pair}: chi-square {statistic}");
        }
    }

    #[test]
    #[ignore = "draws 100,000 boards of size 6 with the chain, which takes minutes without optimisation"]
    fn the_chain_draws_the_lines_of_three_hands_at_size_6_evenly() {
        have_the_lines_of_uniform_boards(|rng| by_chain(rng, THREE, 6));
    }

    #[test]
    #[ignore = "draws 100,000 boards of size 6 from the squares, which takes several seconds without optimisation"]
    fn the_squares_draw_the_lines_of_size_6_evenly() {
        have_the_lines_of_uniform_boards(|rng| by_squares(rng, 6));
    }

    #[test]
    #[ignore = "draws 4,000,000 boards of size 6, which takes a minute without optimisation"]
    fn the_squares_draw_the_35599500_boards_of_size_6_equally_often() {
        // Every single board is a class of this chi-square statistic, and
        // as fewer than one draw is expected for each, it counts how often
        // two draws give the same board. With 35,599,499 degrees of freedom
        // it has the mean 35,599,499 and the standard deviation 8,438, and
        // four of these are allowed: about 224,700 pairs of equal boards are
        // expected, and 474 is the standard deviation of their number. If the
        // chances of the boards had a standard deviation of a tenth of their
        // mean, there would be a hundredth more pairs, which is 4.7 of
        // these standard deviations.
        let (boards, draws) = (35_599_500_i64, 4_000_000_i64);
        let mut rng = GameRng::new(66);
        let mut drawn: Vec<u128> = (0..draws)
            .map(|_| {
                let board = by_squares(&mut rng, 6);
                board
                    .iter()
                    .fold(0, |key, (_, hand)| key << 2 | hand as u128)
            })
            .collect();
        drawn.sort_unstable();
        let counts = drawn.chunk_by(|a, b| a == b).map(|same| same.len() as i64);
        let sum: i64 = counts.map(|count| count * count).sum();
        let statistic =
            i128::from(sum) * i128::from(boards) / i128::from(draws) - i128::from(draws);
        let mean = i128::from(boards - 1);
        assert!(
            (statistic - mean).abs() <= 4 * 8_438,
            "chi-square {statistic}"
        );
    }

    #[test]
    #[ignore = "counts 800,000 boards, which takes several seconds without optimisation"]
    fn the_numbers_of_boards_by_equal_hands_are_exact() {
        let table = LineTable::get(THREE, 6).unwrap();
        let solver = ExactSolver::new();
        for first in [0, table.len() - 1] {
            let mut boards = [0_i64; 7];
            for second in 0..table.len() {
                let mut grid = Grid::new(6);
                for (row, index) in [(0, first), (1, second)] {
                    for (col, hand) in (0..6).zip(table.hands(index)) {
                        grid.set(Cell::new(row, col), Some(hand));
                    }
                }
                let puzzle = Puzzle::new(THREE, grid, Signs::new(6)).unwrap();
                let equal = table
                    .hands(first)
                    .zip(table.hands(second))
                    .filter(|(above, below)| above == below)
                    .count();
                boards[equal] += i64::try_from(solver.count(&puzzle, usize::MAX)).unwrap();
            }
            assert_eq!(boards, BOARDS_BY_EQUAL_HANDS, "first row {first}");
        }
        // The boards of the game, shared evenly among the 90 first rows.
        assert_eq!(BOARDS_BY_EQUAL_HANDS.iter().sum::<i64>() * 90, 35_599_500);
    }

    #[test]
    #[ignore = "draws 110,000 boards of size 6, which takes minutes without optimisation"]
    fn the_11222_boards_of_size_6_are_equally_likely() {
        // About 9.8 draws are expected for each board, so a few boards may
        // not come up at all. With 11,221 degrees of freedom the chi-square
        // statistic has the mean 11,221 and the standard deviation 150;
        // four standard deviations from the mean have a probability of
        // about 0.00006.
        let draws = 110_000;
        let counts = histogram(6, draws, |rng| sample_solution(rng, TWO, 6).unwrap());
        assert!(counts.len() > 11_222 - 10, "{} boards", counts.len());
        let statistic = chi_square(&counts, 11_222, draws);
        assert!(
            (statistic - 11_221).abs() <= 4 * 150,
            "chi-square {statistic}"
        );
    }

    #[test]
    fn the_chain_draws_the_boards_of_size_6_evenly() {
        // The chain as it runs for the large boards, on a board that is
        // small enough to count: 500 draws for 11,222 boards. Most boards
        // do not come up, and the statistic counts how often two draws give
        // the same board, which happens about 11 times. It has the mean
        // 11,221 and the standard deviation 150 as with many draws.
        //
        // This is a coarse check. A chain that stops before about 60
        // proposals comes back to the same boards often enough to fail it,
        // and one that stops later does not, although its boards are far
        // from evenly drawn until some hundred proposals. What a single
        // proposal does is tested in `chain.rs`, against the exact
        // distribution of short chains, and the number of proposals of the
        // large boards in `a_chain_that_stops_early_remembers_its_start`.
        let draws = 500;
        let counts = histogram(6, draws, |rng| by_chain(rng, TWO, 6));
        let statistic = chi_square(&counts, 11_222, draws);
        assert!(
            (statistic - 11_221).abs() <= 4 * 150,
            "chi-square {statistic}"
        );

        let early = histogram(6, draws, |rng| {
            let mut chain = SwitchChain::new(&diagonal_board(TWO, 6).unwrap());
            chain.run(rng, 20);
            chain.solution()
        });
        let early = chi_square(&early, 11_222, draws);
        assert!(early > 11_221 + 20 * 150, "chi-square {early}");
    }

    #[test]
    #[ignore = "draws 110,000 boards of size 6 with the chain, which takes minutes without optimisation"]
    fn the_chain_draws_the_11222_boards_of_size_6_equally_often() {
        // As for the exact sampler: 9.8 draws are expected for each board,
        // and four standard deviations are allowed.
        let draws = 110_000;
        let counts = histogram(6, draws, |rng| by_chain(rng, TWO, 6));
        assert!(counts.len() > 11_222 - 10, "{} boards", counts.len());
        let statistic = chi_square(&counts, 11_222, draws);
        assert!(
            (statistic - 11_221).abs() <= 4 * 150,
            "chi-square {statistic}"
        );
    }

    #[test]
    #[ignore = "draws 20,000 boards of size 8, which takes minutes even with optimisation"]
    fn the_chain_and_the_exact_sampler_agree_at_size_8() {
        // For every line of the board: how often each pattern comes up in
        // 10,000 boards of the chain and in 10,000 boards of the exact
        // sampler. The 34 patterns of a line leave 33 degrees of freedom,
        // where a chi-square above 70 has a probability below 0.0002, or
        // 0.3 % for one of the 16 lines.
        let draws = 10_000;
        let mut counts = BTreeMap::new();
        let mut count = |sampler: usize, solution: &Solution| {
            for line in Line::all(8) {
                let pattern: String = solution.line(line).map(Hand::letter).collect();
                counts.entry((line, pattern)).or_insert([0_i32; 2])[sampler] += 1;
            }
        };
        let mut rng = GameRng::new(8);
        for _ in 0..draws {
            count(0, &by_chain(&mut rng, TWO, 8));
            count(1, &by_rows(&mut rng, TWO, 8));
        }
        for line in Line::all(8) {
            let chi_square: f64 = counts
                .iter()
                .filter(|((counted, _), _)| *counted == line)
                .map(|(_, &[chain, exact])| {
                    f64::from((chain - exact).pow(2)) / f64::from(chain + exact)
                })
                .sum();
            assert!(chi_square < 70.0, "{line:?}: chi-square {chi_square}");
        }
    }

    /// How well `draws` boards from `first` and as many from `second` fit
    /// each other in what they look like, on the scale of a standard normal
    /// variable.
    ///
    /// The four numbers are the one for the patterns of a line, the largest
    /// over all lines; the one for the number of places in which a line and
    /// the next one hold the same hand, the largest over all such pairs; the
    /// one for the number of neighbouring cells with the same hand; and the
    /// one for the number of accepted switch moves.
    fn compared(
        size: u8,
        draws: u32,
        first: impl Fn(&mut GameRng) -> Solution,
        second: impl Fn(&mut GameRng) -> Solution,
    ) -> [f64; 4] {
        // By the number of the four, the line and the value.
        let mut counts = BTreeMap::new();
        let mut rng = GameRng::new(size.into());
        for _ in 0..draws {
            for (sampler, board) in [first(&mut rng), second(&mut rng)].iter().enumerate() {
                let mut count = |number: usize, line: usize, value: usize| {
                    counts.entry([number, line, value]).or_insert([0; 2])[sampler] += 1;
                };
                let lines: Vec<Vec<Hand>> = Line::all(size)
                    .map(|line| board.line(line).collect())
                    .collect();
                let mut equal = 0;
                for (index, line) in lines.iter().enumerate() {
                    let pattern = line.iter().fold(0, |code, hand| 3 * code + hand.index());
                    count(0, index, pattern);
                    // The rows come first, and then the columns.
                    if index % usize::from(size) != 0 {
                        let pairs = line.iter().zip(&lines[index - 1]);
                        count(1, index, pairs.filter(|(a, b)| a == b).count());
                    }
                    equal += line.windows(2).filter(|pair| pair[0] == pair[1]).count();
                }
                count(2, 0, equal);
                let chain = SwitchChain::new(board);
                let switches =
                    pairs(size).flat_map(|rows| pairs(size).map(move |cols| (rows, cols)));
                let accepted = switches.filter(|&(rows, cols)| chain.clone().switch(rows, cols));
                count(3, 0, accepted.count());
            }
        }
        let counts: Vec<([usize; 3], [u32; 2])> = counts.into_iter().collect();
        let mut largest = [f64::NEG_INFINITY; 4];
        for values in counts.chunk_by(|(a, _), (b, _)| a[..2] == b[..2]) {
            let fit = fit_each_other(values.iter().map(|&(_, counts)| counts));
            let [number, ..] = values[0].0;
            largest[number] = largest[number].max(fit);
        }
        largest
    }

    // At 9x9 the four numbers are the largest of 18, of 16, of one and of
    // one. Two samplers with the same distribution give a number above 4 once
    // in 30,000 times for each of these 36, so once in 900 times for any.

    #[test]
    #[ignore = "draws 20,000 boards of size 6 row by row, which takes minutes without optimisation"]
    fn the_squares_and_the_rows_give_the_same_boards_at_size_6() {
        // Two exact samplers that have nothing in common but the random
        // numbers.
        let fits = compared(
            6,
            20_000,
            |rng| by_squares(rng, 6),
            |rng| by_rows(rng, THREE, 6),
        );
        assert!(fits.iter().all(|&fit| fit < 4.0), "{fits:?}");
    }

    #[test]
    #[ignore = "draws 10,000 boards of size 9 with the chain, which takes minutes without optimisation"]
    fn the_squares_and_the_chain_give_the_same_boards_at_size_9() {
        // The boards from the squares are uniformly distributed, and those
        // of the chain are as far as can be measured. The two methods have
        // nothing in common, so a mistake in one of them shows here when it
        // moves one of the four numbers far enough. Drawing a row again when
        // it does not fit, instead of the whole square, is such a mistake.
        let fits = compared(
            9,
            10_000,
            |rng| sample_solution(rng, THREE, 9).unwrap(),
            |rng| by_chain(rng, THREE, 9),
        );
        assert!(fits.iter().all(|&fit| fit < 4.0), "{fits:?}");
        // The boards of a chain that stops early are different, and all of
        // the four numbers can tell.
        let early = compared(
            9,
            10_000,
            |rng| sample_solution(rng, THREE, 9).unwrap(),
            |rng| {
                let mut chain = SwitchChain::new(&diagonal_board(THREE, 9).unwrap());
                chain.run(rng, 100);
                chain.solution()
            },
        );
        assert!(early.iter().all(|&fit| fit > 8.0), "{early:?}");
    }

    /// The mean number of cells in which the board of a chain agrees with
    /// the board it started from, less what two boards without a relation
    /// agree in, which is half the cells with two hands and a third of them
    /// with three; in standard errors of `boards` boards.
    fn agreement(rules: Rules, size: u8, proposals: u32, boards: u32, seed: u64) -> f64 {
        let start = diagonal_board(rules, size).unwrap();
        let by_chance = f64::from(size) * f64::from(size) / rules.hands.count() as f64;
        let mut rng = GameRng::new(seed);
        let (mut sum, mut squares) = (0.0, 0.0);
        for _ in 0..boards {
            let mut chain = SwitchChain::new(&start);
            chain.run(&mut rng, proposals);
            let agreeing = start.iter().filter(|&(cell, hand)| chain.get(cell) == hand);
            let excess = agreeing.count() as f64 - by_chance;
            sum += excess;
            squares += excess * excess;
        }
        let mean = sum / f64::from(boards);
        let variance = squares / f64::from(boards) - mean * mean;
        mean / (variance / f64::from(boards)).sqrt()
    }

    #[test]
    fn a_chain_that_stops_early_remembers_its_start() {
        // Exchanging two hands, or renaming three in a circle, maps boards
        // to boards, so a uniformly drawn board agrees with any fixed board
        // in half or in a third of its cells on average. After a sixteenth
        // of the proposals of the sampler the boards still do, within four
        // standard errors, and after one in 500 of them they clearly do
        // not: the measure can tell the difference.
        for (rules, size, seed) in [(TWO, 10, 10), (THREE, 9, 12)] {
            let proposals = chain_proposals(size);
            let late = agreement(rules, size, proposals / 16, 300, seed);
            assert!(late.abs() < 4.0, "{size}: {late}");
            let early = agreement(rules, size, proposals / 500, 300, seed + 1);
            assert!(early > 20.0, "{size}: {early}");
        }
    }

    #[test]
    #[ignore = "draws 1,000 large boards of every size, which takes minutes even with optimisation"]
    fn large_boards_agree_with_their_start_as_often_as_by_chance() {
        let two = [10, 12, 14, 16].map(|size| (TWO, size));
        let three = [9, 12].map(|size| (THREE, size));
        for (seed, (rules, size)) in (0..).zip(two.into_iter().chain(three)) {
            let proposals = chain_proposals(size);
            let sampled = agreement(rules, size, proposals, 1_000, 2 * seed);
            assert!(sampled.abs() < 4.0, "{size}: {sampled}");
            let early = agreement(rules, size, proposals / 256, 1_000, 2 * seed + 1);
            assert!(early > 20.0, "{size}: {early}");
        }
    }
}
