//! Random full boards.

use guchopa_core::{Cell, Grid, Hands, MAX_SIZE, Rules, Solution};
use guchopa_solver::LineTable;
use rand_core::Rng;

use crate::GenerateError;
use crate::rng::Draw;

/// The board sizes of the two-hand game that [`sample_solution`] draws.
const TWO_HAND_SIZES: [u8; 3] = [4, 6, 8];

/// The board sizes of the three-hand game that [`sample_solution`] draws.
const THREE_HAND_SIZES: [u8; 1] = [6];

/// The board sizes for which [`sample_solution`] draws full boards under
/// `rules`, in ascending order: 4, 6 and 8 with two hands, and 6 with three.
///
/// These are the sizes at which drawing rows until a whole board fits is
/// fast: a board takes about 14 attempts at 4x4 and about 700 at 6x6 with
/// two hands, 144,000 at 8x8 and 15,000 at 6x6 with three hands. The
/// number grows too fast for the sizes after these.
pub const fn sampled_sizes(rules: Rules) -> &'static [u8] {
    match rules.hands {
        Hands::Two => &TWO_HAND_SIZES,
        Hands::Three => &THREE_HAND_SIZES,
    }
}

/// Draws a full board of size `size` that keeps `rules`, every such board
/// with the same probability.
///
/// # Method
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
/// The number of attempts has no upper limit, but the chance to need many
/// more than the numbers that [`sampled_sizes`] quotes falls exponentially.
/// A generator that does not behave like a source of random numbers, such
/// as one that always returns the same number, can keep the function busy
/// for ever.
///
/// # Errors
///
/// Returns [`GenerateError::Unsupported`] when `size` is not one of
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
/// assert!(sample_solution(&mut rng, rules, 10).is_err());
/// ```
pub fn sample_solution<R: Rng + ?Sized>(
    rng: &mut R,
    rules: Rules,
    size: u8,
) -> Result<Solution, GenerateError> {
    if !sampled_sizes(rules).contains(&size) {
        return Err(GenerateError::Unsupported { rules, size });
    }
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
    Ok(Solution::new(rules, &grid).expect("every row and every column is a valid line"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use guchopa_core::Hand;

    use super::*;
    use crate::rng::GameRng;

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// The rows of a board as text, such as `RRPP`.
    fn rows(solution: &Solution) -> Vec<String> {
        (0..solution.size())
            .map(|row| {
                (0..solution.size())
                    .map(|col| solution.get(Cell::new(row, col)).letter())
                    .collect()
            })
            .collect()
    }

    /// Draws `draws` boards and counts how often each one comes up.
    fn histogram(seed: u64, rules: Rules, size: u8, draws: u32) -> BTreeMap<Vec<String>, i64> {
        let mut rng = GameRng::new(seed);
        let mut counts = BTreeMap::new();
        for _ in 0..draws {
            let solution = sample_solution(&mut rng, rules, size).unwrap();
            *counts.entry(rows(&solution)).or_insert(0) += 1;
        }
        counts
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
                for _ in 0..3 {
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
        assert_eq!(sampled_sizes(TWO), [4, 6, 8]);
        assert_eq!(sampled_sizes(THREE), [6]);
        for rules in [TWO, THREE] {
            for &size in sampled_sizes(rules) {
                assert_eq!(rules.check_size(size), Ok(()));
            }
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
                    Err(GenerateError::Unsupported { rules, size }),
                );
            }
        }
        // A refusal takes no random number.
        assert_eq!(rng, before);
    }

    #[test]
    fn the_boards_of_a_seed_are_pinned() {
        let cases: [(Rules, u8, u64, &[&str]); 5] = [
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
        ];
        for (rules, size, seed, expected) in cases {
            let solution = sample_solution(&mut GameRng::new(seed), rules, size).unwrap();
            assert_eq!(rows(&solution), expected, "{rules:?}, {size}, seed {seed}");
        }
    }

    #[test]
    fn a_generator_gives_one_board_after_the_other() {
        let mut rng = GameRng::new(1);
        let first = sample_solution(&mut rng, TWO, 6).unwrap();
        let second = sample_solution(&mut rng, TWO, 6).unwrap();
        assert_ne!(first, second);
        assert_eq!(
            first,
            sample_solution(&mut GameRng::new(1), TWO, 6).unwrap()
        );
    }

    #[test]
    fn the_90_boards_of_size_4_are_equally_likely() {
        // 9,000 draws, 100 expected for each board. With 89 degrees of
        // freedom the chi-square statistic has the mean 89, and a value
        // above 135.98 has a probability of one in a thousand. The seed is
        // fixed, so the test cannot flicker.
        let counts = histogram(4, TWO, 4, 9_000);
        assert_eq!(counts.len(), 90);
        let expected = 100;
        let squares = squares(&counts, expected);
        assert!(
            squares * 100 <= 13_598 * expected,
            "chi-square {squares}/100"
        );
    }

    #[test]
    fn three_hands_come_up_equally_often_in_every_cell() {
        // The boards of the three-hand game are too many to count each,
        // but every cell of a uniform board holds every hand with the same
        // probability, because renaming the hands in a circle maps valid
        // boards to valid boards.
        let mut rng = GameRng::new(3);
        let mut counts = [[0_i64; 3]; 36];
        let draws = 300;
        for _ in 0..draws {
            let solution = sample_solution(&mut rng, THREE, 6).unwrap();
            for (cell, hand) in solution.iter() {
                counts[cell.index(6)][hand.index()] += 1;
            }
        }
        // Per cell: 2 degrees of freedom, where a chi-square above 21 has
        // a probability below 0.00003, or 0.1 % for one of the 36 cells.
        let expected = draws / 3;
        for (index, cell) in counts.iter().enumerate() {
            let squares: i64 = cell.iter().map(|count| (count - expected).pow(2)).sum();
            assert!(squares <= 21 * expected, "cell {index}: {cell:?}");
        }
        assert!(counts.iter().all(|cell| cell[Hand::Scissors.index()] > 0));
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
        let counts = histogram(6, TWO, 6, draws);
        let boards = 11_222_i64;
        assert!(counts.len() as i64 > boards - 10, "{} boards", counts.len());
        // chi-square = sum(count^2) * boards / draws - draws, which needs
        // no fraction for the expected count and no entry for a board that
        // did not come up.
        let draws = i64::from(draws);
        let sum: i64 = counts.values().map(|count| count * count).sum();
        let chi_square = sum * boards / draws - draws;
        assert!(
            (chi_square - 11_221).abs() <= 4 * 150,
            "chi-square {chi_square}"
        );
    }
}
