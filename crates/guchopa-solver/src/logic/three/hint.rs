//! Hints with three hands: the step that a player sees next, whose notes say
//! which hands they have ruled out already.
//!
//! The steps of this game do not only fill cells, so the filled cells of a
//! board do not tell how far a player has come. The notes do: a note is the
//! set of hands that the player still holds possible in a cell, and it
//! *shows* the elimination of every hand that it does not hold. An empty
//! note says nothing, and the note of a filled cell is not read.
//!
//! Nothing is ever concluded from a note. It only decides which of the
//! solver's own eliminations the player already has:
//!
//! 1. The solver goes through the puzzle from its givens, as for a rating.
//!    An elimination of one of these steps that the notes show is a mark from
//!    the start, if its cell is empty on the board.
//! 2. On the board with these marks the solver looks for its first step, or
//!    failing that for the shortest what-if of any length. When all actions
//!    of the step are eliminations that the notes show, the player has the
//!    step already: it is applied, its eliminations become marks, and the
//!    solver looks again. Any other step is the hint, as a whole.
//!
//! So every mark of the board on which a hint is found is one that the notes
//! show, and a reader of the hint can check a certificate
//! [`Noted`](crate::logic::Exclusion::Noted) there.
//!
//! The first point is what keeps the hints of a game with the rating. The
//! marks of a board decide what the solver finds on it, so a hint that
//! started from the filled cells alone could be another step than the one
//! that the rating took on the same board, and a harder one. A player who
//! takes every hint and writes down its eliminations goes through the steps
//! of the rating one by one.
//!
//! The notes are read at these two points and nowhere else. After an entry
//! of the player, and on a puzzle without a rating once the way of the first
//! point has ended, a hint can be found on a board that this way does not
//! pass, and it can rule a hand out that no step of the way rules out. When
//! the solver finds another step first on a later board, the note of that
//! elimination is not read, and the hint can be harder than the notes would
//! allow. The record of the calibration says how often that was seen.

use std::ops::ControlFlow;

use guchopa_core::{Board, Cell, Hand, Puzzle};

use super::{Driver, Sheet};
use crate::logic::step::{Action, Step};
use crate::logic::{LogicConfig, Marks};

/// The step of a hint for `board`, which is a board of `puzzle` without a
/// wrong hand, or `None` when the solver with the configuration `config` is
/// stuck there or the board is full.
pub(crate) fn step(puzzle: &Puzzle, board: &Board, config: &LogicConfig) -> Option<Step> {
    let shown = |cell: Cell, hand: Hand| {
        let note = board.note(cell);
        board.get(cell).is_none() && !note.is_empty() && !note.contains(hand)
    };
    let is_shown = |action: Action| match action {
        Action::Place { .. } => false,
        Action::Eliminate { cell, hand } => shown(cell, hand),
    };

    let mut driver = Driver::new(puzzle, *config);
    let mut marks = Marks::new(puzzle.size());
    // Without a note that says something the way of the rating is not needed.
    if Cell::all(puzzle.size()).any(|cell| Hand::ALL.iter().any(|&hand| shown(cell, hand))) {
        driver.run(|_, _, found| {
            for action in found.actions().filter(|&action| is_shown(action)) {
                marks.insert(action.cell(), action.hand());
            }
            ControlFlow::Continue(())
        });
    }
    let mut sheet = Sheet::new(puzzle, board.cells(), &marks);
    loop {
        let found = driver.first_for_a_hint(&mut sheet)?;
        if !found.actions().all(is_shown) {
            return Some(driver.step(&sheet, &found));
        }
        // Each of the eliminations takes a candidate away, so this ends.
        sheet.apply(&found);
    }
}
