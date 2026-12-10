//! Board geometry: cells, lines, directions and the edges between cells.
//!
//! A board of size `n` has `n * n` cells, `2 * n` lines (its rows and
//! columns) and `2 * n * (n - 1)` edges between neighbouring cells. Each kind
//! is enumerated in one fixed order, and every item has an index in it:
//!
//! - cells in row-major order: `row * n + col`;
//! - lines: the rows from top to bottom with the indices `0..n`, then the
//!   columns from left to right with the indices `n..2 * n`;
//! - edges: first the edges that point right, in row-major order of their
//!   first cell (`row * (n - 1) + col`), then the edges that point down, in
//!   the same order (`n * (n - 1) + row * n + col`).
//!
//! Sizes and coordinates are `u8`, indices are `usize`, and every index is
//! computed in `usize`: the 256 cells of a board of size 16 do not fit into
//! `u8`.

use std::cmp::Ordering;
use std::fmt;

/// A cell of the board.
///
/// Cells are ordered in row-major order, the order of [`Cell::all`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Cell {
    /// The row, counted from the top and starting at 0.
    pub row: u8,
    /// The column, counted from the left and starting at 0.
    pub col: u8,
}

impl Cell {
    /// The cell in the given row and column.
    pub const fn new(row: u8, col: u8) -> Cell {
        Cell { row, col }
    }

    /// The number of cells of a board of size `n`.
    pub const fn count(n: u8) -> usize {
        n as usize * n as usize
    }

    /// Iterates over the cells of a board of size `n` in row-major order.
    pub fn all(n: u8) -> impl DoubleEndedIterator<Item = Cell> + ExactSizeIterator + Clone {
        (0..Cell::count(n)).map(move |index| Cell::from_index(index, n))
    }

    /// Whether the cell lies on a board of size `n`.
    pub const fn is_inside(self, n: u8) -> bool {
        self.row < n && self.col < n
    }

    /// The index of the cell in row-major order on a board of size `n`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub const fn index(self, n: u8) -> usize {
        assert!(self.is_inside(n), "the cell is outside the board");
        self.row as usize * n as usize + self.col as usize
    }

    /// The cell with the given row-major index on a board of size `n`.
    ///
    /// # Panics
    ///
    /// Panics if the board has no cell with this index.
    pub const fn from_index(index: usize, n: u8) -> Cell {
        assert!(
            index < Cell::count(n),
            "the cell index is outside the board"
        );
        let n = n as usize;
        Cell {
            row: (index / n) as u8,
            col: (index % n) as u8,
        }
    }

    /// The two lines through the cell: its row, then its column.
    ///
    /// The position of the cell is `col` in its row and `row` in its column.
    pub const fn lines(self) -> [Line; 2] {
        [Line::Row(self.row), Line::Col(self.col)]
    }

    /// Iterates over the edges that touch the cell on a board of size `n`:
    /// the edges to its left, right, upper and lower neighbour, in this
    /// order and as far as they exist. This is also the order of their
    /// indices.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn edges(self, n: u8) -> impl Iterator<Item = Edge> + Clone {
        assert!(self.is_inside(n), "the cell is outside the board");
        let Cell { row, col } = self;
        let left = (col > 0).then(|| Edge::new(Cell::new(row, col - 1), Dir::Right));
        let right = (col < n - 1).then(|| Edge::new(self, Dir::Right));
        let up = (row > 0).then(|| Edge::new(Cell::new(row - 1, col), Dir::Down));
        let down = (row < n - 1).then(|| Edge::new(self, Dir::Down));
        [left, right, up, down].into_iter().flatten()
    }
}

/// A row or a column of the board.
///
/// The cells of a line have positions `0..n`: from left to right in a row
/// and from top to bottom in a column. Lines are ordered rows first, the
/// order of [`Line::all`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Line {
    /// The row with this number, counted from the top and starting at 0.
    Row(u8),
    /// The column with this number, counted from the left and starting at 0.
    Col(u8),
}

impl Line {
    /// The number of lines of a board of size `n`.
    pub const fn count(n: u8) -> usize {
        2 * n as usize
    }

    /// Iterates over the lines of a board of size `n`: its rows from top to
    /// bottom, then its columns from left to right.
    pub fn all(n: u8) -> impl DoubleEndedIterator<Item = Line> + ExactSizeIterator + Clone {
        (0..Line::count(n)).map(move |index| Line::from_index(index, n))
    }

    /// Whether the line belongs to a board of size `n`.
    pub const fn is_inside(self, n: u8) -> bool {
        match self {
            Line::Row(number) | Line::Col(number) => number < n,
        }
    }

    /// The index of the line on a board of size `n`: rows come first.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub const fn index(self, n: u8) -> usize {
        assert!(self.is_inside(n), "the line is outside the board");
        match self {
            Line::Row(row) => row as usize,
            Line::Col(col) => n as usize + col as usize,
        }
    }

    /// The line with the given index on a board of size `n`.
    ///
    /// # Panics
    ///
    /// Panics if the board has no line with this index.
    pub const fn from_index(index: usize, n: u8) -> Line {
        assert!(
            index < Line::count(n),
            "the line index is outside the board"
        );
        let n = n as usize;
        if index < n {
            Line::Row(index as u8)
        } else {
            Line::Col((index - n) as u8)
        }
    }

    /// The direction in which the positions of the line grow: right in a
    /// row, down in a column.
    pub const fn dir(self) -> Dir {
        match self {
            Line::Row(_) => Dir::Right,
            Line::Col(_) => Dir::Down,
        }
    }

    /// The cell at position `pos` of the line.
    pub const fn cell(self, pos: u8) -> Cell {
        match self {
            Line::Row(row) => Cell { row, col: pos },
            Line::Col(col) => Cell { row: pos, col },
        }
    }

    /// Iterates over the cells of the line on a board of size `n`, in the
    /// order of their positions.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub fn cells(self, n: u8) -> impl DoubleEndedIterator<Item = Cell> + ExactSizeIterator + Clone {
        assert!(self.is_inside(n), "the line is outside the board");
        (0..n).map(move |pos| self.cell(pos))
    }

    /// The position of `cell` in the line, or `None` when the cell is not on
    /// the line.
    pub const fn position(self, cell: Cell) -> Option<u8> {
        match self {
            Line::Row(row) if cell.row == row => Some(cell.col),
            Line::Col(col) if cell.col == col => Some(cell.row),
            _ => None,
        }
    }

    /// The edge between the positions `pos` and `pos + 1` of the line. Its
    /// first cell is the one at `pos`.
    pub const fn edge(self, pos: u8) -> Edge {
        Edge {
            cell: self.cell(pos),
            dir: self.dir(),
        }
    }

    /// Iterates over the `n - 1` edges inside the line on a board of size
    /// `n`, in the order of their positions.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub fn edges(self, n: u8) -> impl DoubleEndedIterator<Item = Edge> + ExactSizeIterator + Clone {
        assert!(self.is_inside(n), "the line is outside the board");
        (0..n - 1).map(move |pos| self.edge(pos))
    }
}

/// The direction from the first cell of an edge to its second cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Dir {
    /// Towards the neighbour on the right, along a row.
    Right,
    /// Towards the neighbour below, along a column.
    Down,
}

/// The border between two neighbouring cells, the place of a sign.
///
/// An edge is named by its first cell and the direction towards its second
/// cell, so the first cell is the left one of a horizontal pair and the upper
/// one of a vertical pair. Both cells lie on one line, and the first cell has
/// the lower position in it.
///
/// Edges are ordered like their indices, the order of [`Edge::all`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Edge {
    /// The first cell of the edge.
    pub cell: Cell,
    /// The direction from the first cell to the second cell.
    pub dir: Dir,
}

impl Edge {
    /// The edge from `cell` to its neighbour in direction `dir`.
    pub const fn new(cell: Cell, dir: Dir) -> Edge {
        Edge { cell, dir }
    }

    /// The number of edges of a board of size `n`.
    pub const fn count(n: u8) -> usize {
        2 * n as usize * (n as usize).saturating_sub(1)
    }

    /// Iterates over the edges of a board of size `n`: the edges that point
    /// right in row-major order, then the edges that point down in row-major
    /// order.
    pub fn all(n: u8) -> impl DoubleEndedIterator<Item = Edge> + ExactSizeIterator + Clone {
        (0..Edge::count(n)).map(move |index| Edge::from_index(index, n))
    }

    /// Whether both cells of the edge lie on a board of size `n`.
    pub const fn is_inside(self, n: u8) -> bool {
        let (row, col, n) = (self.cell.row as usize, self.cell.col as usize, n as usize);
        match self.dir {
            Dir::Right => row < n && col + 1 < n,
            Dir::Down => row + 1 < n && col < n,
        }
    }

    /// The index of the edge on a board of size `n`: edges that point right
    /// come first.
    ///
    /// # Panics
    ///
    /// Panics if the edge is not on the board.
    pub const fn index(self, n: u8) -> usize {
        assert!(self.is_inside(n), "the edge is outside the board");
        let (row, col, n) = (self.cell.row as usize, self.cell.col as usize, n as usize);
        match self.dir {
            Dir::Right => row * (n - 1) + col,
            Dir::Down => n * (n - 1) + row * n + col,
        }
    }

    /// The edge with the given index on a board of size `n`.
    ///
    /// # Panics
    ///
    /// Panics if the board has no edge with this index.
    pub const fn from_index(index: usize, n: u8) -> Edge {
        assert!(
            index < Edge::count(n),
            "the edge index is outside the board"
        );
        let n = n as usize;
        let right_edges = n * (n - 1);
        if index < right_edges {
            Edge {
                cell: Cell {
                    row: (index / (n - 1)) as u8,
                    col: (index % (n - 1)) as u8,
                },
                dir: Dir::Right,
            }
        } else {
            let index = index - right_edges;
            Edge {
                cell: Cell {
                    row: (index / n) as u8,
                    col: (index % n) as u8,
                },
                dir: Dir::Down,
            }
        }
    }

    /// The first cell of the edge: the left or the upper one.
    pub const fn first(self) -> Cell {
        self.cell
    }

    /// The second cell of the edge: the right or the lower one.
    ///
    /// # Panics
    ///
    /// Panics if the second cell would have a coordinate above 255. Such an
    /// edge is outside every board.
    pub const fn second(self) -> Cell {
        let Cell { row, col } = self.cell;
        match self.dir {
            Dir::Right => Cell {
                row,
                col: successor(col),
            },
            Dir::Down => Cell {
                row: successor(row),
                col,
            },
        }
    }

    /// The line that holds both cells of the edge.
    pub const fn line(self) -> Line {
        match self.dir {
            Dir::Right => Line::Row(self.cell.row),
            Dir::Down => Line::Col(self.cell.col),
        }
    }

    /// The position of the first cell in [`Edge::line`]; the second cell is
    /// at the next position. `edge.line().edge(edge.position())` is the edge
    /// itself.
    pub const fn position(self) -> u8 {
        match self.dir {
            Dir::Right => self.cell.col,
            Dir::Down => self.cell.row,
        }
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Edge) -> Ordering {
        (self.dir, self.cell).cmp(&(other.dir, other.cell))
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Edge) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The coordinate after `coordinate`.
const fn successor(coordinate: u8) -> u8 {
    match coordinate.checked_add(1) {
        Some(next) => next,
        None => panic!("the edge leaves the coordinate range"),
    }
}

/// Formats a cell for a message to a person, who counts rows and columns
/// from 1: `row 1, column 2` is `Cell { row: 0, col: 1 }`.
pub(crate) struct Place(pub(crate) Cell);

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Cell { row, col } = self.0;
        write!(
            f,
            "row {}, column {}",
            usize::from(row) + 1,
            usize::from(col) + 1
        )
    }
}

/// Formats the two cells of an edge for a message to a person: `row 1,
/// column 2 and row 1, column 3` is the edge from `Cell { row: 0, col: 1 }`
/// to the right.
///
/// Unlike [`Edge::second`], this works for every edge, also for one that
/// leaves the coordinate range.
pub(crate) struct Ends(pub(crate) Edge);

impl fmt::Display for Ends {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Edge { cell, dir } = self.0;
        let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
        let (next_row, next_col) = match dir {
            Dir::Right => (row, col + 1),
            Dir::Down => (row + 1, col),
        };
        write!(
            f,
            "row {row}, column {col} and row {next_row}, column {next_col}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Board sizes that the tests walk through completely: every size the
    /// rules allow, the degenerate ones and the largest representable one.
    const SIZES: [u8; 19] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 255,
    ];

    fn cell(row: u8, col: u8) -> Cell {
        Cell::new(row, col)
    }

    #[test]
    fn counts() {
        assert_eq!(Cell::count(0), 0);
        assert_eq!(Line::count(0), 0);
        assert_eq!(Edge::count(0), 0);
        assert_eq!(Cell::count(1), 1);
        assert_eq!(Line::count(1), 2);
        assert_eq!(Edge::count(1), 0);
        assert_eq!(Cell::count(6), 36);
        assert_eq!(Line::count(6), 12);
        assert_eq!(Edge::count(6), 60);
        assert_eq!(Cell::count(255), 65_025);
        assert_eq!(Line::count(255), 510);
        assert_eq!(Edge::count(255), 129_540);
    }

    #[test]
    fn size_16_does_not_overflow() {
        // 16 * 16 cells do not fit into a u8.
        assert_eq!(Cell::count(16), 256);
        assert_eq!(Line::count(16), 32);
        assert_eq!(Edge::count(16), 480);
        assert_eq!(cell(15, 15).index(16), 255);
        assert_eq!(cell(15, 0).index(16), 240);
        assert_eq!(Cell::from_index(255, 16), cell(15, 15));
        assert_eq!(Line::Col(15).index(16), 31);
        assert_eq!(Edge::new(cell(15, 14), Dir::Right).index(16), 239);
        assert_eq!(Edge::new(cell(0, 0), Dir::Down).index(16), 240);
        assert_eq!(Edge::new(cell(14, 15), Dir::Down).index(16), 479);
        assert_eq!(
            Edge::from_index(479, 16),
            Edge::new(cell(14, 15), Dir::Down)
        );
    }

    #[test]
    fn cells_are_enumerated_in_row_major_order() {
        let cells: Vec<Cell> = Cell::all(3).collect();
        let expected = [
            cell(0, 0),
            cell(0, 1),
            cell(0, 2),
            cell(1, 0),
            cell(1, 1),
            cell(1, 2),
            cell(2, 0),
            cell(2, 1),
            cell(2, 2),
        ];
        assert_eq!(cells, expected);
    }

    #[test]
    fn lines_are_enumerated_rows_first() {
        let lines: Vec<Line> = Line::all(3).collect();
        let expected = [
            Line::Row(0),
            Line::Row(1),
            Line::Row(2),
            Line::Col(0),
            Line::Col(1),
            Line::Col(2),
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn edges_are_enumerated_right_edges_first() {
        let edges: Vec<Edge> = Edge::all(3).collect();
        let expected = [
            Edge::new(cell(0, 0), Dir::Right),
            Edge::new(cell(0, 1), Dir::Right),
            Edge::new(cell(1, 0), Dir::Right),
            Edge::new(cell(1, 1), Dir::Right),
            Edge::new(cell(2, 0), Dir::Right),
            Edge::new(cell(2, 1), Dir::Right),
            Edge::new(cell(0, 0), Dir::Down),
            Edge::new(cell(0, 1), Dir::Down),
            Edge::new(cell(0, 2), Dir::Down),
            Edge::new(cell(1, 0), Dir::Down),
            Edge::new(cell(1, 1), Dir::Down),
            Edge::new(cell(1, 2), Dir::Down),
        ];
        assert_eq!(edges, expected);
    }

    #[test]
    fn indices_round_trip_for_every_size() {
        for n in SIZES {
            assert_eq!(Cell::all(n).len(), Cell::count(n));
            for (index, cell) in Cell::all(n).enumerate() {
                assert!(cell.is_inside(n));
                assert_eq!(cell.index(n), index);
                assert_eq!(Cell::from_index(index, n), cell);
            }
            assert_eq!(Line::all(n).len(), Line::count(n));
            for (index, line) in Line::all(n).enumerate() {
                assert!(line.is_inside(n));
                assert_eq!(line.index(n), index);
                assert_eq!(Line::from_index(index, n), line);
            }
            assert_eq!(Edge::all(n).len(), Edge::count(n));
            for (index, edge) in Edge::all(n).enumerate() {
                assert!(edge.is_inside(n));
                assert_eq!(edge.index(n), index);
                assert_eq!(Edge::from_index(index, n), edge);
            }
        }
    }

    #[test]
    fn orderings_agree_with_the_enumerations() {
        for n in SIZES {
            assert!(Cell::all(n).is_sorted_by(|a, b| a < b));
            assert!(Line::all(n).is_sorted_by(|a, b| a < b));
            assert!(Edge::all(n).is_sorted_by(|a, b| a < b));
        }
    }

    #[test]
    fn enumerations_run_backwards_too() {
        assert_eq!(Cell::all(4).next_back(), Some(cell(3, 3)));
        assert_eq!(Line::all(4).next_back(), Some(Line::Col(3)));
        assert_eq!(
            Edge::all(4).next_back(),
            Some(Edge::new(cell(2, 3), Dir::Down))
        );
        assert_eq!(Line::Row(1).cells(4).next_back(), Some(cell(1, 3)));
        assert_eq!(
            Line::Col(2).edges(4).next_back(),
            Some(Edge::new(cell(2, 2), Dir::Down))
        );
    }

    #[test]
    fn inside_checks() {
        assert!(cell(3, 3).is_inside(4));
        assert!(!cell(4, 0).is_inside(4));
        assert!(!cell(0, 4).is_inside(4));
        assert!(!cell(0, 0).is_inside(0));
        assert!(Line::Row(3).is_inside(4));
        assert!(Line::Col(3).is_inside(4));
        assert!(!Line::Row(4).is_inside(4));
        assert!(!Line::Col(4).is_inside(4));
        assert!(Edge::new(cell(3, 2), Dir::Right).is_inside(4));
        assert!(!Edge::new(cell(3, 3), Dir::Right).is_inside(4));
        assert!(!Edge::new(cell(4, 0), Dir::Right).is_inside(4));
        assert!(Edge::new(cell(2, 3), Dir::Down).is_inside(4));
        assert!(!Edge::new(cell(3, 3), Dir::Down).is_inside(4));
        assert!(!Edge::new(cell(0, 4), Dir::Down).is_inside(4));
        assert!(!Edge::new(cell(0, 0), Dir::Right).is_inside(1));
        assert!(!Edge::new(cell(255, 255), Dir::Right).is_inside(255));
        assert!(!Edge::new(cell(255, 255), Dir::Down).is_inside(255));
    }

    #[test]
    fn line_cells_and_positions() {
        let row: Vec<Cell> = Line::Row(1).cells(4).collect();
        assert_eq!(row, [cell(1, 0), cell(1, 1), cell(1, 2), cell(1, 3)]);
        let col: Vec<Cell> = Line::Col(2).cells(4).collect();
        assert_eq!(col, [cell(0, 2), cell(1, 2), cell(2, 2), cell(3, 2)]);
        assert_eq!(Line::Row(1).dir(), Dir::Right);
        assert_eq!(Line::Col(2).dir(), Dir::Down);

        for n in [1, 2, 6, 16] {
            for line in Line::all(n) {
                assert_eq!(line.cells(n).len(), usize::from(n));
                for (pos, cell) in (0..n).zip(line.cells(n)) {
                    assert!(cell.is_inside(n));
                    assert_eq!(line.cell(pos), cell);
                    assert_eq!(line.position(cell), Some(pos));
                }
                let on_line = Cell::all(n)
                    .filter(|&cell| line.position(cell).is_some())
                    .count();
                assert_eq!(on_line, usize::from(n));
            }
        }
        assert_eq!(Line::Row(1).position(cell(2, 1)), None);
        assert_eq!(Line::Col(1).position(cell(1, 2)), None);
    }

    #[test]
    fn cell_lines_are_its_row_and_its_column() {
        assert_eq!(cell(2, 5).lines(), [Line::Row(2), Line::Col(5)]);
        for cell in Cell::all(6) {
            let [row, col] = cell.lines();
            assert_eq!(row.position(cell), Some(cell.col));
            assert_eq!(col.position(cell), Some(cell.row));
            let through = Line::all(6)
                .filter(|line| line.position(cell).is_some())
                .collect::<Vec<_>>();
            assert_eq!(through, [row, col]);
        }
    }

    #[test]
    fn edge_ends_are_neighbours_on_one_line() {
        let right = Edge::new(cell(2, 3), Dir::Right);
        assert_eq!(right.first(), cell(2, 3));
        assert_eq!(right.second(), cell(2, 4));
        assert_eq!(right.line(), Line::Row(2));
        assert_eq!(right.position(), 3);
        let down = Edge::new(cell(2, 3), Dir::Down);
        assert_eq!(down.first(), cell(2, 3));
        assert_eq!(down.second(), cell(3, 3));
        assert_eq!(down.line(), Line::Col(3));
        assert_eq!(down.position(), 2);

        for n in [2, 3, 6, 16] {
            for edge in Edge::all(n) {
                let (first, second) = (edge.first(), edge.second());
                assert!(first.is_inside(n) && second.is_inside(n));
                let line = edge.line();
                let pos = edge.position();
                assert_eq!(line.dir(), edge.dir);
                assert_eq!(line.position(first), Some(pos));
                assert_eq!(line.position(second), Some(pos + 1));
                assert_eq!(line.edge(pos), edge);
            }
        }
    }

    #[test]
    fn line_edges_join_consecutive_positions() {
        let edges: Vec<Edge> = Line::Col(1).edges(3).collect();
        let expected = [
            Edge::new(cell(0, 1), Dir::Down),
            Edge::new(cell(1, 1), Dir::Down),
        ];
        assert_eq!(edges, expected);
        assert_eq!(Line::Row(0).edges(1).len(), 0);

        for n in [2, 5, 16] {
            let mut seen = Vec::new();
            for line in Line::all(n) {
                assert_eq!(line.edges(n).len(), usize::from(n) - 1);
                for (pos, edge) in (0..n).zip(line.edges(n)) {
                    assert_eq!(edge, line.edge(pos));
                    assert_eq!(edge.first(), line.cell(pos));
                    assert_eq!(edge.second(), line.cell(pos + 1));
                    assert_eq!(edge.line(), line);
                    seen.push(edge);
                }
            }
            // Every edge lies inside exactly one line.
            seen.sort();
            assert_eq!(seen, Edge::all(n).collect::<Vec<_>>());
        }
    }

    #[test]
    fn cell_edges_are_the_edges_that_touch_it() {
        let inner: Vec<Edge> = cell(1, 1).edges(3).collect();
        let expected = [
            Edge::new(cell(1, 0), Dir::Right),
            Edge::new(cell(1, 1), Dir::Right),
            Edge::new(cell(0, 1), Dir::Down),
            Edge::new(cell(1, 1), Dir::Down),
        ];
        assert_eq!(inner, expected);
        assert_eq!(cell(0, 0).edges(3).count(), 2);
        assert_eq!(cell(0, 1).edges(3).count(), 3);
        assert_eq!(cell(2, 2).edges(3).count(), 2);
        assert_eq!(cell(0, 0).edges(1).count(), 0);

        for n in [1, 2, 3, 6, 16] {
            for cell in Cell::all(n) {
                let touching: Vec<Edge> = Edge::all(n)
                    .filter(|edge| edge.first() == cell || edge.second() == cell)
                    .collect();
                assert_eq!(cell.edges(n).collect::<Vec<_>>(), touching);
            }
        }
    }

    #[test]
    fn places_count_from_one() {
        assert_eq!(Place(cell(0, 1)).to_string(), "row 1, column 2");
        assert_eq!(Place(cell(255, 255)).to_string(), "row 256, column 256");
    }

    #[test]
    fn ends_name_both_cells_of_an_edge() {
        let right = Edge::new(cell(0, 1), Dir::Right);
        assert_eq!(
            Ends(right).to_string(),
            "row 1, column 2 and row 1, column 3"
        );
        let down = Edge::new(cell(4, 0), Dir::Down);
        assert_eq!(
            Ends(down).to_string(),
            "row 5, column 1 and row 6, column 1"
        );
        for edge in Edge::all(5) {
            let expected = format!("{} and {}", Place(edge.first()), Place(edge.second()));
            assert_eq!(Ends(edge).to_string(), expected);
        }
        // An edge without a second cell still has a name.
        let outside = Edge::new(cell(255, 255), Dir::Down);
        assert_eq!(
            Ends(outside).to_string(),
            "row 256, column 256 and row 257, column 256"
        );
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn cell_index_rejects_a_column_beyond_the_board() {
        // Without the check this cell would alias (1, 0).
        cell(0, 4).index(4);
    }

    #[test]
    #[should_panic(expected = "the cell index is outside the board")]
    fn cell_from_index_rejects_a_large_index() {
        Cell::from_index(16, 4);
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn cell_edges_reject_a_cell_beyond_the_board() {
        let _ = cell(4, 0).edges(4);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn line_index_rejects_a_line_beyond_the_board() {
        Line::Col(4).index(4);
    }

    #[test]
    #[should_panic(expected = "the line index is outside the board")]
    fn line_from_index_rejects_a_large_index() {
        Line::from_index(8, 4);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn line_cells_reject_a_line_beyond_the_board() {
        let _ = Line::Row(4).cells(4);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn line_edges_reject_a_line_beyond_the_board() {
        let _ = Line::Row(0).edges(0);
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn edge_index_rejects_an_edge_that_leaves_the_board() {
        // Without the check this edge would alias the first edge of row 1.
        Edge::new(cell(0, 3), Dir::Right).index(4);
    }

    #[test]
    #[should_panic(expected = "the edge index is outside the board")]
    fn edge_from_index_rejects_a_large_index() {
        Edge::from_index(24, 4);
    }

    #[test]
    #[should_panic(expected = "the edge index is outside the board")]
    fn edge_from_index_rejects_a_board_without_edges() {
        Edge::from_index(0, 1);
    }

    #[test]
    #[should_panic(expected = "the edge leaves the coordinate range")]
    fn second_cell_rejects_a_coordinate_overflow() {
        Edge::new(cell(0, 255), Dir::Right).second();
    }
}
