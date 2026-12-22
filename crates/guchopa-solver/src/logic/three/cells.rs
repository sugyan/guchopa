//! Sets of cells of a whole board, and the four sides of a cell.
//!
//! The bookkeeping of the three-hand game asks the same question of every
//! cell of a board, again and again: is a hand on that side of it, does its
//! row hold enough of the hand, is there a sign. A [`Cells`] answers it for
//! all of them at once: it is a bit set of three words, and a question
//! about the neighbours is a shift of the whole set.

use std::ops::{BitAnd, BitOr, BitOrAssign, BitXor};

use guchopa_core::{Cell, Hands, Line, Rules};

use crate::logic::techniques::bits;

/// The number of bits of a word that one row takes. A row of the largest
/// board has fewer cells, so the last bits of every row stay free and a
/// shift by a column cannot carry a cell into another row unseen.
pub(super) const ROW_BITS: usize = 16;

/// The number of rows that share a word.
pub(super) const ROWS: usize = 4;

/// The number of words of a set.
pub(super) const WORDS: usize = 3;

/// The size of the largest board that a set has room for.
pub(crate) const MAX_SIZE: u8 = (ROWS * WORDS) as u8;

// Every board of the three-hand game fits.
const _: () = {
    let sizes = Rules {
        hands: Hands::Three,
    }
    .sizes();
    let mut index = 0;
    while index < sizes.len() {
        assert!(sizes[index] <= MAX_SIZE);
        index += 1;
    }
};

/// The first bit of every row of a word.
pub(super) const FIRST_COL: u64 = 0x0001_0001_0001_0001;

/// The first bits of the four rows of a word, side by side. No other bit of
/// `word` may be set.
pub(super) fn gathered(word: u64) -> u16 {
    // The product brings the four bits, which stand 16 apart, into the bits
    // 48 to 51, and no two of its other terms meet, so nothing is carried
    // into these.
    (word.wrapping_mul(0x0001_0002_0004_0008) >> 48) as u16 & 0xf
}

/// A side of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Left,
    Right,
    Up,
    Down,
}

impl Side {
    /// The sides in the order in which the neighbours of a cell are always
    /// visited, which is also the order of [`Cell::edges`].
    pub(crate) const ALL: [Side; 4] = [Side::Left, Side::Right, Side::Up, Side::Down];

    /// The side across the cell.
    pub(crate) fn opposite(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
            Side::Up => Side::Down,
            Side::Down => Side::Up,
        }
    }

    /// Whether the neighbour on this side is in the same row; otherwise it
    /// is in the same column.
    pub(crate) fn is_in_row(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

/// A set of cells of one board.
///
/// The cell in row `r` and column `c` is bit `16 * (r % 4) + c` of word
/// `r / 4`. The size of the board is not part of the set: what lies beyond
/// the last row or column of a smaller board is a cell like any other, and
/// a set of neighbours can hold such cells. They disappear when the set is
/// intersected with cells of the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Cells([u64; WORDS]);

impl Cells {
    /// No cell.
    pub(crate) const EMPTY: Cells = Cells([0; WORDS]);

    /// The word of a cell and its bit there.
    fn place(cell: Cell) -> (usize, u64) {
        let row = usize::from(cell.row);
        let bit = ROW_BITS * (row % ROWS) + usize::from(cell.col);
        (row / ROWS, 1 << bit)
    }

    /// Adds `cell`.
    pub(crate) fn insert(&mut self, cell: Cell) {
        let (word, bit) = Cells::place(cell);
        self.0[word] |= bit;
    }

    /// Takes `cell` away.
    pub(crate) fn remove(&mut self, cell: Cell) {
        let (word, bit) = Cells::place(cell);
        self.0[word] &= !bit;
    }

    /// Whether `cell` is in the set.
    pub(crate) fn contains(self, cell: Cell) -> bool {
        let (word, bit) = Cells::place(cell);
        self.0[word] & bit != 0
    }

    /// The number of cells in the set.
    pub(crate) fn len(self) -> u32 {
        self.0.iter().map(|word| word.count_ones()).sum()
    }

    /// Whether the set has no cell.
    pub(crate) fn is_empty(self) -> bool {
        self == Cells::EMPTY
    }

    /// The cells of the set that are not in `other`.
    pub(crate) fn without(self, other: Cells) -> Cells {
        Cells(std::array::from_fn(|word| self.0[word] & !other.0[word]))
    }

    /// The words of the set.
    pub(super) fn words(self) -> [u64; WORDS] {
        self.0
    }

    /// The cells at `positions` in `line`.
    pub(crate) fn at(line: Line, positions: u16) -> Cells {
        match line {
            Line::Row(row) => {
                let row = usize::from(row);
                let mut cells = Cells::EMPTY;
                cells.0[row / ROWS] = u64::from(positions) << (ROW_BITS * (row % ROWS));
                cells
            }
            Line::Col(col) => Cells::of_rows(positions) & Cells::of_cols(1 << col),
        }
    }

    /// The positions in `line` of the cells of the set.
    pub(crate) fn line(self, line: Line) -> u16 {
        match line {
            Line::Row(row) => {
                let row = usize::from(row);
                (self.0[row / ROWS] >> (ROW_BITS * (row % ROWS))) as u16
            }
            Line::Col(col) => {
                let part = |word: u64| gathered(word >> col & FIRST_COL);
                let [top, middle, bottom] = self.0.map(part);
                top | middle << ROWS | bottom << (2 * ROWS)
            }
        }
    }

    /// Every cell of the rows in `rows`, a set of row numbers, up to the
    /// last column that a set has room for.
    pub(crate) fn of_rows(rows: u16) -> Cells {
        let mut cells = Cells::EMPTY;
        for row in bits(rows) {
            let row = usize::from(row);
            cells.0[row / ROWS] |= 0xffff << (ROW_BITS * (row % ROWS));
        }
        cells
    }

    /// Every cell of the columns in `cols`, a set of column numbers, down
    /// to the last row that a set has room for.
    pub(crate) fn of_cols(cols: u16) -> Cells {
        Cells([u64::from(cols) * FIRST_COL; WORDS])
    }

    /// Every cell of `line`, up to the last position that a set has room
    /// for.
    pub(crate) fn of_line(line: Line) -> Cells {
        match line {
            Line::Row(row) => Cells::of_rows(1 << row),
            Line::Col(col) => Cells::of_cols(1 << col),
        }
    }

    /// The cells whose neighbour on `side` is in the set.
    pub(crate) fn beside(self, side: Side) -> Cells {
        let [top, middle, bottom] = self.0;
        match side {
            // One column further on. The first column has no left
            // neighbour, and the last bit of a row no right one.
            Side::Left => Cells(self.0.map(|word| word << 1 & !FIRST_COL)),
            Side::Right => Cells(
                self.0
                    .map(|word| word >> 1 & !(FIRST_COL << (ROW_BITS - 1))),
            ),
            // One row further down or up, with a carry between the words.
            Side::Up => {
                let carry = u64::BITS as usize - ROW_BITS;
                Cells([
                    top << ROW_BITS,
                    middle << ROW_BITS | top >> carry,
                    bottom << ROW_BITS | middle >> carry,
                ])
            }
            Side::Down => {
                let carry = u64::BITS as usize - ROW_BITS;
                Cells([
                    top >> ROW_BITS | middle << carry,
                    middle >> ROW_BITS | bottom << carry,
                    bottom >> ROW_BITS,
                ])
            }
        }
    }

    /// Iterates over the cells of the set in row-major order.
    pub(crate) fn iter(self) -> impl Iterator<Item = Cell> {
        let mut rest = self.0;
        let mut index = 0;
        std::iter::from_fn(move || {
            while index < WORDS {
                let word = &mut rest[index];
                if *word != 0 {
                    let bit = word.trailing_zeros() as usize;
                    *word &= *word - 1;
                    let row = ROWS * index + bit / ROW_BITS;
                    return Some(Cell::new(row as u8, (bit % ROW_BITS) as u8));
                }
                index += 1;
            }
            None
        })
    }
}

impl BitAnd for Cells {
    type Output = Cells;

    fn bitand(self, other: Cells) -> Cells {
        Cells(std::array::from_fn(|word| self.0[word] & other.0[word]))
    }
}

impl BitOr for Cells {
    type Output = Cells;

    fn bitor(self, other: Cells) -> Cells {
        Cells(std::array::from_fn(|word| self.0[word] | other.0[word]))
    }
}

impl BitXor for Cells {
    type Output = Cells;

    fn bitxor(self, other: Cells) -> Cells {
        Cells(std::array::from_fn(|word| self.0[word] ^ other.0[word]))
    }
}

impl BitOrAssign for Cells {
    fn bitor_assign(&mut self, other: Cells) {
        *self = *self | other;
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::testing::Lcg;

    /// The sizes of the boards of the three-hand game.
    const SIZES: [u8; 3] = [6, 9, 12];

    /// A random part of the cells of a board of size `n`, as a set of this
    /// module and as a plain one.
    fn drawn(rng: &mut Lcg, n: u8) -> (Cells, BTreeSet<Cell>) {
        let percent = rng.below(101);
        let listed: BTreeSet<Cell> = Cell::all(n).filter(|_| rng.chance(percent)).collect();
        let mut cells = Cells::EMPTY;
        for &cell in &listed {
            cells.insert(cell);
        }
        (cells, listed)
    }

    /// The neighbour of `cell` on `side` on a board of size `n`.
    fn neighbour(cell: Cell, side: Side, n: u8) -> Option<Cell> {
        let Cell { row, col } = cell;
        let (row, col) = match side {
            Side::Left => (row, col.checked_sub(1)?),
            Side::Right => (row, col + 1),
            Side::Up => (row.checked_sub(1)?, col),
            Side::Down => (row + 1, col),
        };
        let neighbour = Cell::new(row, col);
        neighbour.is_inside(n).then_some(neighbour)
    }

    /// The cells of a board of size `n`.
    fn board(n: u8) -> Cells {
        let within = (1 << n) - 1;
        Cells::of_rows(within) & Cells::of_cols(within)
    }

    #[test]
    fn a_set_holds_the_cells_that_were_put_in() {
        let mut rng = Lcg(1);
        for n in SIZES {
            for _ in 0..40 {
                let (mut cells, mut listed) = drawn(&mut rng, n);
                assert_eq!(cells.iter().collect::<BTreeSet<_>>(), listed);
                assert!(cells.iter().is_sorted_by(|a, b| a < b), "row-major order");
                assert_eq!(cells.is_empty(), listed.is_empty());
                assert_eq!(cells.len() as usize, listed.len());
                for cell in Cell::all(n) {
                    assert_eq!(cells.contains(cell), listed.contains(&cell));
                }
                if let Some(cell) = listed.pop_first() {
                    cells.remove(cell);
                    assert_eq!(cells.iter().collect::<BTreeSet<_>>(), listed);
                }
            }
        }
    }

    #[test]
    fn a_line_shows_the_positions_of_its_cells() {
        let mut rng = Lcg(2);
        for n in SIZES {
            for _ in 0..40 {
                let (cells, listed) = drawn(&mut rng, n);
                for line in Line::all(n) {
                    // The way there and back, and the whole line at once.
                    let part = Cells::at(line, cells.line(line));
                    assert_eq!(part, cells & Cells::of_line(line), "{line:?}");
                    let expected = (0..n)
                        .filter(|&pos| listed.contains(&line.cell(pos)))
                        .fold(0, |set, pos| set | 1 << pos);
                    assert_eq!(cells.line(line), expected, "{line:?}");
                }
            }
        }
    }

    #[test]
    fn the_operations_are_those_of_sets() {
        let mut rng = Lcg(3);
        for n in SIZES {
            for _ in 0..40 {
                let (a, listed_a) = drawn(&mut rng, n);
                let (b, listed_b) = drawn(&mut rng, n);
                let list = |cells: Cells| cells.iter().collect::<BTreeSet<_>>();
                assert_eq!(list(a & b), &listed_a & &listed_b);
                assert_eq!(list(a | b), &listed_a | &listed_b);
                assert_eq!(list(a ^ b), &listed_a ^ &listed_b);
                assert_eq!(list(a.without(b)), &listed_a - &listed_b);
                let mut both = a;
                both |= b;
                assert_eq!(both, a | b);
            }
        }
    }

    #[test]
    fn a_set_moves_to_the_cells_beside_it() {
        let mut rng = Lcg(4);
        for n in SIZES {
            for _ in 0..40 {
                let (cells, listed) = drawn(&mut rng, n);
                for side in Side::ALL {
                    let expected: BTreeSet<Cell> = Cell::all(n)
                        .filter(|&cell| {
                            neighbour(cell, side, n).is_some_and(|other| listed.contains(&other))
                        })
                        .collect();
                    let found = cells.beside(side) & board(n);
                    assert_eq!(found.iter().collect::<BTreeSet<_>>(), expected, "{side:?}");
                }
            }
        }
    }

    #[test]
    fn whole_rows_and_columns_are_sets_too() {
        for n in SIZES {
            let (rows, cols) = (0b10_1001, 0b01_0110);
            for cell in Cell::all(n) {
                assert_eq!(
                    Cells::of_rows(rows).contains(cell),
                    rows >> cell.row & 1 != 0
                );
                assert_eq!(
                    Cells::of_cols(cols).contains(cell),
                    cols >> cell.col & 1 != 0
                );
            }
        }
    }

    #[test]
    fn the_sides_have_the_order_of_the_edges_of_a_cell() {
        let cell = Cell::new(3, 3);
        let across = cell.edges(6).map(|edge| {
            if edge.first() == cell {
                edge.second()
            } else {
                edge.first()
            }
        });
        let beside = Side::ALL.map(|side| neighbour(cell, side, 6));
        assert!(across.map(Some).eq(beside));
        for side in Side::ALL {
            assert_ne!(side, side.opposite());
            assert_eq!(side, side.opposite().opposite());
            assert_eq!(side.is_in_row(), side.opposite().is_in_row());
            let other = neighbour(cell, side, 6).unwrap();
            assert_eq!(other.row == cell.row, side.is_in_row());
            assert_eq!(neighbour(other, side.opposite(), 6), Some(cell));
        }
    }
}
