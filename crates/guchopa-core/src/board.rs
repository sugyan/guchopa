//! The state of a board that is being played.

use std::fmt;

use crate::geom::Cell;
use crate::grid::Grid;
use crate::hand::{Hand, HandSet};

/// The state of a board that is being played: the hands in the cells and
/// the notes of the player.
///
/// The cells hold the givens of the puzzle together with the hands that the
/// player has entered. A note is a set of hands that the player still
/// considers for a cell; notes are a memory aid and never count as facts.
///
/// A board does not know the puzzle it belongs to. Code that receives a
/// board from outside checks it against the puzzle before using it, for
/// example by building a [`Puzzle`](crate::Puzzle) with the cells as givens.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Board {
    cells: Grid,
    /// One note per cell in row-major order.
    notes: Vec<HandSet>,
}

impl Board {
    /// A board with the given cells and no notes.
    pub fn new(cells: Grid) -> Board {
        let notes = vec![HandSet::EMPTY; Cell::count(cells.size())];
        Board { cells, notes }
    }

    /// A board with the given cells and notes. `notes` holds one set per
    /// cell in row-major order.
    ///
    /// # Errors
    ///
    /// Returns [`BoardError::NotesLength`] when the number of notes differs
    /// from the number of cells.
    pub fn with_notes(cells: Grid, notes: Vec<HandSet>) -> Result<Board, BoardError> {
        let expected = Cell::count(cells.size());
        if notes.len() == expected {
            Ok(Board { cells, notes })
        } else {
            Err(BoardError::NotesLength {
                cells: expected,
                notes: notes.len(),
            })
        }
    }

    /// The number of rows, which is also the number of columns.
    pub fn size(&self) -> u8 {
        self.cells.size()
    }

    /// The hands in the cells.
    pub fn cells(&self) -> &Grid {
        &self.cells
    }

    /// The hand in `cell`, or `None` when the cell is empty.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn get(&self, cell: Cell) -> Option<Hand> {
        self.cells.get(cell)
    }

    /// Puts `hand` into `cell`, or empties the cell with `None`. The note of
    /// the cell stays as it is.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn set(&mut self, cell: Cell, hand: Option<Hand>) {
        self.cells.set(cell, hand);
    }

    /// The notes of all cells in row-major order.
    pub fn notes(&self) -> &[HandSet] {
        &self.notes
    }

    /// The note of `cell`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn note(&self, cell: Cell) -> HandSet {
        self.notes[cell.index(self.size())]
    }

    /// Replaces the note of `cell`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn set_note(&mut self, cell: Cell, note: HandSet) {
        let index = cell.index(self.size());
        self.notes[index] = note;
    }
}

/// The reason why the parts of a board do not fit together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardError {
    /// The number of notes differs from the number of cells.
    NotesLength {
        /// The number of cells of the board.
        cells: usize,
        /// The number of notes that were passed.
        notes: usize,
    },
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            BoardError::NotesLength { cells, notes } => {
                write!(f, "the board has {cells} cells but {notes} notes")
            }
        }
    }
}

impl std::error::Error for BoardError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::Hands;

    fn cells() -> Grid {
        let mut cells = Grid::new(4);
        cells.set(Cell::new(0, 1), Some(Hand::Rock));
        cells.set(Cell::new(3, 3), Some(Hand::Paper));
        cells
    }

    #[test]
    fn new_board_has_no_notes() {
        let board = Board::new(cells());
        assert_eq!(board.size(), 4);
        assert_eq!(board.cells(), &cells());
        assert_eq!(board.notes(), [HandSet::EMPTY; 16]);
        assert_eq!(board.get(Cell::new(0, 1)), Some(Hand::Rock));
        assert_eq!(board.get(Cell::new(0, 0)), None);
    }

    #[test]
    fn with_notes_keeps_the_notes() {
        let mut notes = vec![HandSet::EMPTY; 16];
        notes[6] = HandSet::full(Hands::Two);
        notes[15] = HandSet::only(Hand::Scissors);
        let board = Board::with_notes(cells(), notes.clone()).unwrap();
        assert_eq!(board.notes(), notes);
        assert_eq!(board.note(Cell::new(1, 2)), HandSet::full(Hands::Two));
        assert_eq!(board.note(Cell::new(3, 3)), HandSet::only(Hand::Scissors));
        assert_eq!(board.note(Cell::new(0, 0)), HandSet::EMPTY);
        assert_eq!(
            Board::with_notes(cells(), vec![HandSet::EMPTY; 16]),
            Ok(Board::new(cells()))
        );
    }

    #[test]
    fn with_notes_rejects_a_wrong_number_of_notes() {
        for len in [0, 15, 17, 36] {
            let result = Board::with_notes(cells(), vec![HandSet::EMPTY; len]);
            let expected = BoardError::NotesLength {
                cells: 16,
                notes: len,
            };
            assert_eq!(result, Err(expected));
        }
    }

    #[test]
    fn cells_and_notes_change_independently() {
        let mut board = Board::new(cells());
        let cell = Cell::new(2, 0);
        board.set_note(cell, HandSet::full(Hands::Three));
        assert_eq!(board.note(cell), HandSet::full(Hands::Three));
        assert_eq!(board.get(cell), None);
        assert_eq!(board.notes()[8], HandSet::full(Hands::Three));

        board.set(cell, Some(Hand::Scissors));
        assert_eq!(board.get(cell), Some(Hand::Scissors));
        assert_eq!(board.cells().get(cell), Some(Hand::Scissors));
        assert_eq!(board.note(cell), HandSet::full(Hands::Three));

        board.set(cell, None);
        board.set_note(cell, HandSet::EMPTY);
        assert_eq!(board, Board::new(cells()));
    }

    #[test]
    fn size_16_has_a_note_for_each_of_256_cells() {
        let mut board = Board::new(Grid::new(16));
        assert_eq!(board.notes().len(), 256);
        let last = Cell::new(15, 15);
        board.set(last, Some(Hand::Rock));
        board.set_note(last, HandSet::only(Hand::Paper));
        assert_eq!(board.get(last), Some(Hand::Rock));
        assert_eq!(board.note(last), HandSet::only(Hand::Paper));
        assert_eq!(board.notes()[255], HandSet::only(Hand::Paper));
        assert!(Board::with_notes(Grid::new(16), vec![HandSet::EMPTY; 256]).is_ok());
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn note_rejects_a_cell_beyond_the_board() {
        Board::new(cells()).note(Cell::new(0, 4));
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn set_note_rejects_a_cell_beyond_the_board() {
        Board::new(cells()).set_note(Cell::new(4, 0), HandSet::EMPTY);
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn set_rejects_a_cell_beyond_the_board() {
        Board::new(cells()).set(Cell::new(4, 4), None);
    }

    #[test]
    fn error_message() {
        let error = BoardError::NotesLength {
            cells: 16,
            notes: 15,
        };
        assert_eq!(error.to_string(), "the board has 16 cells but 15 notes");
    }
}
