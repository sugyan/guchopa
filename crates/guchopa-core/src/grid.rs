//! Dense storage for the hands in the cells and the signs on the edges.

use std::fmt;

use crate::geom::{Cell, Edge, Line};
use crate::hand::Hand;
use crate::sign::Sign;

/// The hands in the cells of a square board, where a cell may be empty.
///
/// A grid is a plain container. It knows its size but no rules, so it can
/// hold the givens of a puzzle as well as a board that is being filled in.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid {
    n: u8,
    /// The cells in row-major order.
    cells: Vec<Option<Hand>>,
}

impl Grid {
    /// An empty grid with `n` rows and `n` columns.
    pub fn new(n: u8) -> Grid {
        Grid {
            n,
            cells: vec![None; Cell::count(n)],
        }
    }

    /// The number of rows, which is also the number of columns.
    pub fn size(&self) -> u8 {
        self.n
    }

    /// The hand in `cell`, or `None` when the cell is empty.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn get(&self, cell: Cell) -> Option<Hand> {
        self.cells[cell.index(self.n)]
    }

    /// Puts `hand` into `cell`, or empties the cell with `None`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn set(&mut self, cell: Cell, hand: Option<Hand>) {
        let index = cell.index(self.n);
        self.cells[index] = hand;
    }

    /// The number of cells that hold a hand.
    pub fn count(&self) -> usize {
        self.cells.iter().flatten().count()
    }

    /// Whether every cell holds a hand.
    pub fn is_full(&self) -> bool {
        self.cells.iter().all(Option::is_some)
    }

    /// Iterates over all cells in row-major order, with their contents.
    pub fn iter(
        &self,
    ) -> impl DoubleEndedIterator<Item = (Cell, Option<Hand>)> + ExactSizeIterator + Clone {
        Cell::all(self.n).zip(self.cells.iter().copied())
    }

    /// Iterates over the cells that hold a hand, in row-major order.
    pub fn filled(&self) -> impl Iterator<Item = (Cell, Hand)> + Clone {
        self.iter()
            .filter_map(|(cell, hand)| hand.map(|hand| (cell, hand)))
    }

    /// Iterates over the contents of the cells of `line`, in the order of
    /// their positions.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub fn line(
        &self,
        line: Line,
    ) -> impl DoubleEndedIterator<Item = Option<Hand>> + ExactSizeIterator + Clone {
        assert!(line.is_inside(self.n), "the line is outside the board");
        let n = usize::from(self.n);
        let (start, step) = match line {
            Line::Row(row) => (usize::from(row) * n, 1),
            Line::Col(col) => (usize::from(col), n),
        };
        (0..n).map(move |pos| self.cells[start + pos * step])
    }
}

/// Formats the grid as a list of its rows, each row a string with one
/// character per cell: the letter of the hand, or `.` for an empty cell.
impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows = (0..self.n).map(|row| {
            self.line(Line::Row(row))
                .map(|hand| hand.map_or('.', Hand::letter))
                .collect::<String>()
        });
        f.write_str("Grid ")?;
        f.debug_list().entries(rows).finish()
    }
}

/// The signs on the edges of a square board, where an edge may be unsigned.
///
/// Like [`Grid`], this is a plain container without rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Signs {
    n: u8,
    /// The signs in the order of [`Edge::index`].
    signs: Vec<Option<Sign>>,
}

impl Signs {
    /// A board with `n` rows and `n` columns that carries no sign.
    pub fn new(n: u8) -> Signs {
        Signs {
            n,
            signs: vec![None; Edge::count(n)],
        }
    }

    /// The number of rows, which is also the number of columns, of the
    /// board.
    pub fn size(&self) -> u8 {
        self.n
    }

    /// The sign on `edge`, or `None` when the edge is unsigned.
    ///
    /// # Panics
    ///
    /// Panics if the edge is not on the board.
    pub fn get(&self, edge: Edge) -> Option<Sign> {
        self.signs[edge.index(self.n)]
    }

    /// Puts `sign` on `edge`, or removes the sign with `None`.
    ///
    /// # Panics
    ///
    /// Panics if the edge is not on the board.
    pub fn set(&mut self, edge: Edge, sign: Option<Sign>) {
        let index = edge.index(self.n);
        self.signs[index] = sign;
    }

    /// The number of edges that carry a sign.
    pub fn count(&self) -> usize {
        self.signs.iter().flatten().count()
    }

    /// Iterates over all edges in the order of [`Edge::all`], with their
    /// signs.
    pub fn iter(
        &self,
    ) -> impl DoubleEndedIterator<Item = (Edge, Option<Sign>)> + ExactSizeIterator + Clone {
        Edge::all(self.n).zip(self.signs.iter().copied())
    }

    /// Iterates over the edges that carry a sign, in the order of
    /// [`Edge::all`].
    pub fn placed(&self) -> impl Iterator<Item = (Edge, Sign)> + Clone {
        self.iter()
            .filter_map(|(edge, sign)| sign.map(|sign| (edge, sign)))
    }

    /// Iterates over the signs on the `n - 1` edges inside `line`, in the
    /// order of their positions: the item at position `pos` sits between the
    /// cells at `pos` and `pos + 1`, and the cell at `pos` is its first cell.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub fn line(
        &self,
        line: Line,
    ) -> impl DoubleEndedIterator<Item = Option<Sign>> + ExactSizeIterator + Clone {
        assert!(line.is_inside(self.n), "the line is outside the board");
        let n = usize::from(self.n);
        let (start, step) = match line {
            Line::Row(row) => (usize::from(row) * (n - 1), 1),
            Line::Col(col) => (n * (n - 1) + usize::from(col), n),
        };
        (0..n - 1).map(move |pos| self.signs[start + pos * step])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Dir;

    fn cell(row: u8, col: u8) -> Cell {
        Cell::new(row, col)
    }

    /// A hand or an empty cell that depends on the index, so that a mix-up of
    /// two cells shows.
    fn hand_for(index: usize) -> Option<Hand> {
        [
            Some(Hand::Rock),
            None,
            Some(Hand::Paper),
            Some(Hand::Scissors),
            Some(Hand::Paper),
        ][index % 5]
    }

    /// The same for signs.
    fn sign_for(index: usize) -> Option<Sign> {
        [
            Some(Sign::Same),
            Some(Sign::FirstWins),
            None,
            Some(Sign::Differ),
            Some(Sign::SecondWins),
        ][index % 5]
    }

    fn patterned_grid(n: u8) -> Grid {
        let mut grid = Grid::new(n);
        for (index, cell) in Cell::all(n).enumerate() {
            grid.set(cell, hand_for(index));
        }
        grid
    }

    fn patterned_signs(n: u8) -> Signs {
        let mut signs = Signs::new(n);
        for (index, edge) in Edge::all(n).enumerate() {
            signs.set(edge, sign_for(index));
        }
        signs
    }

    #[test]
    fn new_grid_is_empty() {
        let grid = Grid::new(6);
        assert_eq!(grid.size(), 6);
        assert_eq!(grid.count(), 0);
        assert!(!grid.is_full());
        assert!(grid.iter().all(|(_, hand)| hand.is_none()));
        assert_eq!(grid.iter().len(), 36);
        assert_eq!(grid.filled().count(), 0);
    }

    #[test]
    fn grid_cells_are_independent() {
        for n in [1, 2, 4, 9, 16] {
            let grid = patterned_grid(n);
            for (index, cell) in Cell::all(n).enumerate() {
                assert_eq!(grid.get(cell), hand_for(index), "size {n}, {cell:?}");
            }
        }
    }

    #[test]
    fn grid_set_overwrites_and_clears() {
        let mut grid = Grid::new(4);
        grid.set(cell(1, 2), Some(Hand::Rock));
        assert_eq!(grid.get(cell(1, 2)), Some(Hand::Rock));
        grid.set(cell(1, 2), Some(Hand::Paper));
        assert_eq!(grid.get(cell(1, 2)), Some(Hand::Paper));
        assert_eq!(grid.count(), 1);
        grid.set(cell(1, 2), None);
        assert_eq!(grid.get(cell(1, 2)), None);
        assert_eq!(grid, Grid::new(4));
    }

    #[test]
    fn grid_counts_filled_cells() {
        let mut grid = Grid::new(4);
        for (filled, cell) in Cell::all(4).enumerate() {
            assert_eq!(grid.count(), filled);
            assert!(!grid.is_full());
            grid.set(cell, Some(Hand::Paper));
        }
        assert_eq!(grid.count(), 16);
        assert!(grid.is_full());
    }

    #[test]
    fn grid_iterates_in_row_major_order() {
        let grid = patterned_grid(4);
        let all: Vec<(Cell, Option<Hand>)> = grid.iter().collect();
        assert_eq!(all.len(), 16);
        for (index, &(cell, hand)) in all.iter().enumerate() {
            assert_eq!(cell, Cell::from_index(index, 4));
            assert_eq!(hand, hand_for(index));
        }
        let filled: Vec<(Cell, Hand)> = grid.filled().collect();
        let expected: Vec<(Cell, Hand)> = all
            .iter()
            .filter_map(|&(cell, hand)| Some((cell, hand?)))
            .collect();
        assert_eq!(filled, expected);
        assert_eq!(filled.len(), grid.count());
        assert_eq!(grid.iter().next_back(), Some((cell(3, 3), hand_for(15))));
    }

    #[test]
    fn grid_lines_follow_the_positions() {
        let mut grid = Grid::new(4);
        grid.set(cell(1, 0), Some(Hand::Rock));
        grid.set(cell(1, 3), Some(Hand::Paper));
        grid.set(cell(3, 3), Some(Hand::Scissors));
        let row: Vec<Option<Hand>> = grid.line(Line::Row(1)).collect();
        assert_eq!(row, [Some(Hand::Rock), None, None, Some(Hand::Paper)]);
        let col: Vec<Option<Hand>> = grid.line(Line::Col(3)).collect();
        assert_eq!(col, [None, Some(Hand::Paper), None, Some(Hand::Scissors)]);
        let reversed: Vec<Option<Hand>> = grid.line(Line::Col(3)).rev().collect();
        assert_eq!(
            reversed,
            [Some(Hand::Scissors), None, Some(Hand::Paper), None]
        );

        for n in [1, 5, 16] {
            let grid = patterned_grid(n);
            for line in Line::all(n) {
                assert_eq!(grid.line(line).len(), usize::from(n));
                let expected: Vec<Option<Hand>> =
                    line.cells(n).map(|cell| grid.get(cell)).collect();
                assert_eq!(grid.line(line).collect::<Vec<_>>(), expected);
            }
        }
    }

    #[test]
    fn grid_of_size_16_uses_all_256_cells() {
        let mut grid = Grid::new(16);
        grid.set(cell(15, 15), Some(Hand::Scissors));
        grid.set(cell(15, 0), Some(Hand::Paper));
        grid.set(cell(0, 15), Some(Hand::Rock));
        assert_eq!(grid.iter().len(), 256);
        assert_eq!(grid.count(), 3);
        assert_eq!(grid.get(cell(15, 15)), Some(Hand::Scissors));
        assert_eq!(grid.get(cell(15, 0)), Some(Hand::Paper));
        assert_eq!(grid.get(cell(0, 15)), Some(Hand::Rock));
        assert_eq!(grid.get(cell(0, 0)), None);
        assert_eq!(grid.line(Line::Row(15)).flatten().count(), 2);
        assert_eq!(grid.line(Line::Col(15)).flatten().count(), 2);
    }

    #[test]
    fn grid_without_cells() {
        let grid = Grid::new(0);
        assert_eq!(grid.size(), 0);
        assert_eq!(grid.count(), 0);
        assert!(grid.is_full());
        assert_eq!(grid.iter().len(), 0);
    }

    #[test]
    fn grid_debug_shows_the_rows() {
        let mut grid = Grid::new(3);
        grid.set(cell(0, 0), Some(Hand::Rock));
        grid.set(cell(1, 1), Some(Hand::Paper));
        grid.set(cell(2, 0), Some(Hand::Scissors));
        assert_eq!(format!("{grid:?}"), r#"Grid ["R..", ".P.", "S.."]"#);
        assert_eq!(format!("{:?}", Grid::new(0)), "Grid []");
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn grid_get_rejects_a_cell_beyond_the_board() {
        Grid::new(4).get(cell(0, 4));
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn grid_set_rejects_a_cell_beyond_the_board() {
        Grid::new(4).set(cell(4, 0), Some(Hand::Rock));
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn grid_line_rejects_a_line_beyond_the_board() {
        let grid = Grid::new(4);
        let _ = grid.line(Line::Col(4));
    }

    #[test]
    fn new_signs_are_empty() {
        let signs = Signs::new(6);
        assert_eq!(signs.size(), 6);
        assert_eq!(signs.count(), 0);
        assert_eq!(signs.iter().len(), 60);
        assert!(signs.iter().all(|(_, sign)| sign.is_none()));
        assert_eq!(signs.placed().count(), 0);
    }

    #[test]
    fn signs_on_edges_are_independent() {
        for n in [2, 3, 4, 9, 16] {
            let signs = patterned_signs(n);
            for (index, edge) in Edge::all(n).enumerate() {
                assert_eq!(signs.get(edge), sign_for(index), "size {n}, {edge:?}");
            }
        }
    }

    #[test]
    fn signs_set_overwrites_and_clears() {
        let mut signs = Signs::new(4);
        let edge = Edge::new(cell(2, 1), Dir::Down);
        signs.set(edge, Some(Sign::Same));
        assert_eq!(signs.get(edge), Some(Sign::Same));
        // The edge with the same first cell in the other direction is a
        // different edge.
        assert_eq!(signs.get(Edge::new(cell(2, 1), Dir::Right)), None);
        signs.set(edge, Some(Sign::Differ));
        assert_eq!(signs.get(edge), Some(Sign::Differ));
        assert_eq!(signs.count(), 1);
        signs.set(edge, None);
        assert_eq!(signs, Signs::new(4));
    }

    #[test]
    fn signs_iterate_in_edge_order() {
        let signs = patterned_signs(4);
        let all: Vec<(Edge, Option<Sign>)> = signs.iter().collect();
        assert_eq!(all.len(), 24);
        for (index, &(edge, sign)) in all.iter().enumerate() {
            assert_eq!(edge, Edge::from_index(index, 4));
            assert_eq!(sign, sign_for(index));
        }
        let placed: Vec<(Edge, Sign)> = signs.placed().collect();
        let expected: Vec<(Edge, Sign)> = all
            .iter()
            .filter_map(|&(edge, sign)| Some((edge, sign?)))
            .collect();
        assert_eq!(placed, expected);
        assert_eq!(placed.len(), signs.count());
    }

    #[test]
    fn signs_in_a_line_follow_the_positions() {
        let mut signs = Signs::new(4);
        signs.set(Edge::new(cell(2, 0), Dir::Right), Some(Sign::Same));
        signs.set(Edge::new(cell(2, 2), Dir::Right), Some(Sign::Differ));
        signs.set(Edge::new(cell(0, 2), Dir::Down), Some(Sign::FirstWins));
        signs.set(Edge::new(cell(2, 2), Dir::Down), Some(Sign::SecondWins));
        let row: Vec<Option<Sign>> = signs.line(Line::Row(2)).collect();
        assert_eq!(row, [Some(Sign::Same), None, Some(Sign::Differ)]);
        let col: Vec<Option<Sign>> = signs.line(Line::Col(2)).collect();
        assert_eq!(col, [Some(Sign::FirstWins), None, Some(Sign::SecondWins)]);
        let reversed: Vec<Option<Sign>> = signs.line(Line::Col(2)).rev().collect();
        assert_eq!(
            reversed,
            [Some(Sign::SecondWins), None, Some(Sign::FirstWins)]
        );

        for n in [1, 2, 5, 16] {
            let signs = patterned_signs(n);
            for line in Line::all(n) {
                assert_eq!(signs.line(line).len(), usize::from(n) - 1);
                let expected: Vec<Option<Sign>> =
                    line.edges(n).map(|edge| signs.get(edge)).collect();
                assert_eq!(signs.line(line).collect::<Vec<_>>(), expected);
            }
        }
    }

    #[test]
    fn signs_of_size_16_use_all_480_edges() {
        let mut signs = Signs::new(16);
        let last_right = Edge::new(cell(15, 14), Dir::Right);
        let first_down = Edge::new(cell(0, 0), Dir::Down);
        let last_down = Edge::new(cell(14, 15), Dir::Down);
        signs.set(last_right, Some(Sign::Same));
        signs.set(first_down, Some(Sign::Differ));
        signs.set(last_down, Some(Sign::FirstWins));
        assert_eq!(signs.iter().len(), 480);
        assert_eq!(signs.count(), 3);
        assert_eq!(signs.get(last_right), Some(Sign::Same));
        assert_eq!(signs.get(first_down), Some(Sign::Differ));
        assert_eq!(signs.get(last_down), Some(Sign::FirstWins));
        assert_eq!(
            signs.line(Line::Row(15)).next_back(),
            Some(Some(Sign::Same))
        );
        assert_eq!(signs.line(Line::Col(0)).next(), Some(Some(Sign::Differ)));
        assert_eq!(
            signs.line(Line::Col(15)).next_back(),
            Some(Some(Sign::FirstWins))
        );
    }

    #[test]
    fn signs_of_boards_without_edges() {
        for n in [0, 1] {
            let signs = Signs::new(n);
            assert_eq!(signs.size(), n);
            assert_eq!(signs.count(), 0);
            assert_eq!(signs.iter().len(), 0);
        }
        assert_eq!(Signs::new(1).line(Line::Row(0)).len(), 0);
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn signs_get_rejects_an_edge_that_leaves_the_board() {
        Signs::new(4).get(Edge::new(cell(0, 3), Dir::Right));
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn signs_set_rejects_an_edge_that_leaves_the_board() {
        Signs::new(4).set(Edge::new(cell(3, 0), Dir::Down), Some(Sign::Same));
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn signs_line_rejects_a_line_beyond_the_board() {
        let signs = Signs::new(4);
        let _ = signs.line(Line::Row(4));
    }
}
