//! Sets of lines of a whole board, and how many cells of a set every line
//! has.
//!
//! Much of what a technique asks about a line is a number: does the line
//! hold a hand as often as it may, or has it exactly as many cells for the
//! hand as it needs. A [`Tally`] counts the cells of a set in all lines at
//! once, and answers with the lines that have a given number of them.

use std::ops::{BitAnd, BitOr};

use guchopa_core::Line;

use super::cells::{Cells, FIRST_COL, ROW_BITS, ROWS, WORDS, gathered};
use crate::logic::techniques::bits;

/// A set of lines of one board: the numbers of its rows and those of its
/// columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Lines {
    rows: u16,
    cols: u16,
}

impl Lines {
    /// Every line of a board of size `n`.
    pub(crate) fn all(n: u8) -> Lines {
        let within = u16::MAX >> (u16::BITS - u32::from(n));
        Lines {
            rows: within,
            cols: within,
        }
    }

    /// Adds `line`.
    pub(crate) fn insert(&mut self, line: Line) {
        match line {
            Line::Row(row) => self.rows |= 1 << row,
            Line::Col(col) => self.cols |= 1 << col,
        }
    }

    /// Takes `line` away.
    pub(crate) fn remove(&mut self, line: Line) {
        match line {
            Line::Row(row) => self.rows &= !(1 << row),
            Line::Col(col) => self.cols &= !(1 << col),
        }
    }

    /// Whether `line` is in the set.
    pub(crate) fn contains(self, line: Line) -> bool {
        let (set, number) = match line {
            Line::Row(row) => (self.rows, row),
            Line::Col(col) => (self.cols, col),
        };
        set >> number & 1 != 0
    }

    /// The lines of the set that are not in `other`.
    pub(crate) fn without(self, other: Lines) -> Lines {
        Lines {
            rows: self.rows & !other.rows,
            cols: self.cols & !other.cols,
        }
    }

    /// Every cell of the rows of the set, up to the last column that a set
    /// of cells has room for.
    pub(crate) fn rows(self) -> Cells {
        Cells::of_rows(self.rows)
    }

    /// Every cell of the columns of the set, down to the last row that a set
    /// of cells has room for.
    pub(crate) fn cols(self) -> Cells {
        Cells::of_cols(self.cols)
    }

    /// Iterates over the lines of the set in the order of [`Line::all`]: the
    /// rows and then the columns.
    pub(crate) fn iter(self) -> impl Iterator<Item = Line> {
        let rows = bits(self.rows).map(Line::Row);
        rows.chain(bits(self.cols).map(Line::Col))
    }
}

impl BitAnd for Lines {
    type Output = Lines;

    fn bitand(self, other: Lines) -> Lines {
        Lines {
            rows: self.rows & other.rows,
            cols: self.cols & other.cols,
        }
    }
}

impl BitOr for Lines {
    type Output = Lines;

    fn bitor(self, other: Lines) -> Lines {
        Lines {
            rows: self.rows | other.rows,
            cols: self.cols | other.cols,
        }
    }
}

/// How many cells of a set every line has.
///
/// The cells of a row stand side by side in a word, so its number is found
/// in place, by adding up neighbouring groups of bits. The numbers of the
/// columns are added up digit by digit, for all columns at once: `cols[d]`
/// has, for every column, the binary digit of its number that counts for
/// `2^d`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tally {
    /// For every row its number, in the bits that the row has in a set of
    /// cells.
    rows: [u64; WORDS],
    /// The four digits of the number of every column.
    cols: [u16; 4],
}

/// The digits of the sum of three binary digits, for every place of a word:
/// the one that counts once and the one that counts twice.
fn added(a: u64, b: u64, c: u64) -> (u64, u64) {
    (a ^ b ^ c, a & b | (a ^ b) & c)
}

/// The lower and the upper half of the lowest `2 * width` bits of a word.
fn halves(word: u64, width: usize) -> (u64, u64) {
    (word & ((1 << width) - 1), word >> width)
}

impl Tally {
    /// Counts the cells of `cells` in every line.
    pub(crate) fn of(cells: Cells) -> Tally {
        let words = cells.words();
        let rows = words.map(|word| {
            let pairs = word - (word >> 1 & 0x5555_5555_5555_5555);
            let fours = (pairs & 0x3333_3333_3333_3333) + (pairs >> 2 & 0x3333_3333_3333_3333);
            let eights = (fours + (fours >> 4)) & 0x0f0f_0f0f_0f0f_0f0f;
            (eights + (eights >> 8)) & 0x00ff_00ff_00ff_00ff
        });

        // Three rows at a time are added up, four such sums side by side,
        // which are then added up in pairs.
        let (ones, twos) = added(words[0], words[1], words[2]);
        let half = 2 * ROW_BITS;
        let ((a, b), (c, d)) = (halves(ones, half), halves(twos, half));
        let (ones, carry) = added(a, b, 0);
        let (twos, fours) = added(c, d, carry);
        let ((a, b), (c, d)) = (halves(ones, ROW_BITS), halves(twos, ROW_BITS));
        let (e, f) = halves(fours, ROW_BITS);
        let (ones, carry) = added(a, b, 0);
        let (twos, carry) = added(c, d, carry);
        let (fours, eights) = added(e, f, carry);
        Tally {
            rows,
            cols: [ones, twos, fours, eights].map(|digits| digits as u16),
        }
    }

    /// The lines with exactly `number` cells of the set. A number other than
    /// 0 leaves out what lies beyond a smaller board.
    pub(crate) fn exactly(&self, number: u8) -> Lines {
        let mut cols = u16::MAX;
        for (digit, &with_it) in self.cols.iter().enumerate() {
            cols &= if number >> digit & 1 != 0 {
                with_it
            } else {
                !with_it
            };
        }
        // A row differs from the number in one of the lowest four bits, and
        // then 15 more carry into the next one.
        let number = u64::from(number) * FIRST_COL;
        let rows = self.rows_where(|row| !((row ^ number) + 0xf * FIRST_COL));
        Lines { rows, cols }
    }

    /// The lines with fewer than `number` cells of the set, among them what
    /// lies beyond a smaller board.
    pub(crate) fn fewer_than(&self, number: u8) -> Lines {
        // From the lowest digit to the highest: a column is below the number
        // when the digit is, or when the digit is the same and what comes
        // before it is below.
        let mut cols = 0;
        for (digit, &with_it) in self.cols.iter().enumerate() {
            cols = if number >> digit & 1 != 0 {
                cols | !with_it
            } else {
                cols & !with_it
            };
        }
        let missing = u64::from(16 - number) * FIRST_COL;
        let rows = self.rows_where(|row| !(row + missing));
        Lines { rows, cols }
    }

    /// The rows for which `asked` sets the fifth bit of the row.
    fn rows_where(&self, asked: impl Fn(u64) -> u64) -> u16 {
        let mut rows = 0;
        for (index, &word) in self.rows.iter().enumerate() {
            rows |= gathered(asked(word) >> 4 & FIRST_COL) << (ROWS * index);
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Cell;

    use super::*;
    use crate::testing::Lcg;

    /// The sizes of the boards of the three-hand game.
    const SIZES: [u8; 3] = [6, 9, 12];

    /// A random part of the lines of a board of size `n`, as a set of this
    /// module and as a list.
    fn drawn(rng: &mut Lcg, n: u8) -> (Lines, Vec<Line>) {
        let percent = rng.below(101);
        let listed: Vec<Line> = Line::all(n).filter(|_| rng.chance(percent)).collect();
        let mut lines = Lines::default();
        for &line in &listed {
            lines.insert(line);
        }
        (lines, listed)
    }

    #[test]
    fn a_set_holds_the_lines_that_were_put_in() {
        let mut rng = Lcg(1);
        for n in SIZES {
            assert!(Lines::all(n).iter().eq(Line::all(n)));
            for _ in 0..40 {
                let (mut lines, mut listed) = drawn(&mut rng, n);
                assert!(lines.iter().eq(listed.iter().copied()), "in their order");
                for line in Line::all(n) {
                    assert_eq!(lines.contains(line), listed.contains(&line));
                }
                for cell in Cell::all(n) {
                    let [row, col] = cell.lines();
                    assert_eq!(lines.rows().contains(cell), listed.contains(&row));
                    assert_eq!(lines.cols().contains(cell), listed.contains(&col));
                }
                if let Some(line) = listed.pop() {
                    lines.remove(line);
                    assert!(lines.iter().eq(listed));
                }
            }
        }
    }

    #[test]
    fn the_operations_are_those_of_sets() {
        let mut rng = Lcg(2);
        for n in SIZES {
            for _ in 0..40 {
                let (a, b) = (drawn(&mut rng, n), drawn(&mut rng, n));
                for line in Line::all(n) {
                    let (in_a, in_b) = (a.1.contains(&line), b.1.contains(&line));
                    assert_eq!((a.0 & b.0).contains(line), in_a && in_b);
                    assert_eq!((a.0 | b.0).contains(line), in_a || in_b);
                    assert_eq!(a.0.without(b.0).contains(line), in_a && !in_b);
                }
            }
        }
    }

    #[test]
    fn a_tally_counts_the_cells_of_every_line() {
        let mut rng = Lcg(3);
        for n in SIZES {
            // The empty and the full board, and parts of a board.
            for percent in (0..=100).step_by(4) {
                let mut cells = Cells::EMPTY;
                for cell in Cell::all(n).filter(|_| rng.chance(percent)) {
                    cells.insert(cell);
                }
                let tally = Tally::of(cells);
                for number in 0..=n + 1 {
                    let (exactly, fewer) = (tally.exactly(number), tally.fewer_than(number));
                    for line in Line::all(n) {
                        let count = cells.line(line).count_ones();
                        let context = format!("{line:?} {count} {number}");
                        assert_eq!(
                            exactly.contains(line),
                            count == u32::from(number),
                            "{context}"
                        );
                        assert_eq!(fewer.contains(line), count < u32::from(number), "{context}");
                    }
                    if number > 0 {
                        assert_eq!(exactly.without(Lines::all(n)), Lines::default());
                    }
                }
            }
        }
    }
}
