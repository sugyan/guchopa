//! Marks: what the steps of a solution have ruled out without filling a
//! cell.

use guchopa_core::{Cell, Hand, HandSet};

use super::step::{Action, Step};

/// The hands that the earlier steps of a solution have ruled out in cells
/// that they left empty.
///
/// In the three-hand game a cell that does not hold a hand still has two
/// hands left, so a step can learn something about a cell without filling
/// it: [`Action::Eliminate`]. The solver remembers such an elimination as a
/// *mark*, and a later step may rest on it ([`Exclusion::Noted`]). The
/// placed cells and the marks together are all that the solver carries from
/// one step to the next.
///
/// A mark is never taken back. Once its cell is placed it says nothing any
/// more, and nobody reads it. The two-hand game has no marks: a hand that is
/// ruled out there fills the cell with the other one.
///
/// [`Exclusion::Noted`]: crate::logic::Exclusion::Noted
///
/// ```
/// use guchopa_core::{Cell, Hand};
/// use guchopa_solver::logic::Marks;
///
/// let cell = Cell::new(1, 4);
/// let mut marks = Marks::new(6);
/// assert!(marks.insert(cell, Hand::Rock));
/// assert!(marks.contains(cell, Hand::Rock));
/// assert!(!marks.contains(cell, Hand::Paper));
/// assert_eq!(marks.iter().collect::<Vec<_>>(), [(cell, Hand::Rock)]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Marks {
    n: u8,
    /// The hands that are ruled out in every cell, in row-major order.
    cells: Vec<HandSet>,
}

impl Marks {
    /// No mark on a board of size `n`.
    pub fn new(n: u8) -> Marks {
        Marks {
            n,
            cells: vec![HandSet::EMPTY; Cell::count(n)],
        }
    }

    /// The size of the board.
    pub fn size(&self) -> u8 {
        self.n
    }

    /// Rules `hand` out in `cell` and returns whether that is new.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn insert(&mut self, cell: Cell, hand: Hand) -> bool {
        self.cells[cell.index(self.n)].insert(hand)
    }

    /// Whether `hand` is ruled out in `cell`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn contains(&self, cell: Cell, hand: Hand) -> bool {
        self.cells[cell.index(self.n)].contains(hand)
    }

    /// Marks every elimination among the actions of `step`.
    ///
    /// # Panics
    ///
    /// Panics if such an action is about a cell that is not on the board.
    pub fn record(&mut self, step: &Step) {
        for action in &step.actions {
            if let Action::Eliminate { cell, hand } = *action {
                self.insert(cell, hand);
            }
        }
    }

    /// Iterates over the marks: by cell in row-major order and, for one
    /// cell, rock before paper before scissors.
    pub fn iter(&self) -> impl Iterator<Item = (Cell, Hand)> + Clone + '_ {
        Cell::all(self.n)
            .zip(&self.cells)
            .flat_map(|(cell, hands)| hands.iter().map(move |hand| (cell, hand)))
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};

    use super::*;
    use crate::logic::step::{Reason, Technique};

    #[test]
    fn marks_are_a_set_of_cells_and_hands_in_order() {
        let mut marks = Marks::new(6);
        assert_eq!((marks.size(), marks.iter().count()), (6, 0));
        for (row, col, hand) in [(5, 5, R), (0, 3, S), (0, 3, R), (2, 0, P)] {
            assert!(marks.insert(Cell::new(row, col), hand));
        }
        assert!(!marks.insert(Cell::new(0, 3), S));
        let listed: Vec<(Cell, Hand)> = marks.iter().collect();
        assert_eq!(
            listed,
            [
                (Cell::new(0, 3), R),
                (Cell::new(0, 3), S),
                (Cell::new(2, 0), P),
                (Cell::new(5, 5), R),
            ]
        );
        for (cell, hand) in listed {
            assert!(marks.contains(cell, hand));
        }
        assert!(!marks.contains(Cell::new(0, 3), P));
        assert!(!marks.contains(Cell::new(3, 0), R));
    }

    #[test]
    fn the_eliminations_of_a_step_become_marks_and_its_placements_do_not() {
        let cell = Cell::new(1, 2);
        let other = Cell::new(1, 3);
        let step = Step {
            technique: Technique::LineFit,
            actions: vec![
                Action::Place { cell, hand: R },
                Action::Eliminate {
                    cell: other,
                    hand: P,
                },
            ],
            reason: Reason::LineFit {
                line: guchopa_core::Line::Row(1),
                total: 0,
                completions: vec![],
                excluded: vec![],
            },
        };
        let mut marks = Marks::new(6);
        marks.record(&step);
        assert_eq!(marks.iter().collect::<Vec<_>>(), [(other, P)]);
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn a_mark_outside_the_board_panics() {
        Marks::new(6).insert(Cell::new(6, 0), R);
    }
}
