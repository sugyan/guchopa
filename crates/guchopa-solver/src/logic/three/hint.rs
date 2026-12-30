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
//! 2. On the board with these marks the solver looks for its first step. When
//!    all actions of the step are eliminations that the notes show, the player
//!    has the step already: it is applied, its eliminations become marks, and
//!    the solver looks again. Any other step is the hint, as a whole.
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
//!
//! # The look of last resort
//!
//! A right entry of the player can leave the solver without a step on a board
//! of a puzzle that it solves from the givens. On its way a step has ruled a
//! hand out of a cell, and a later what-if rests on that mark. After the entry
//! the exclusion table of the board has the same hand there, through one or
//! more signs. No step says once more what the table has, so the mark never
//! comes, and a chain looks through one sign at most, so the what-if can be
//! lost.
//!
//! That is what the third point is for. It applies only where the second one
//! has found no hint and only if the configuration allows a what-if:
//!
//! 3. The solver goes through the puzzle from its givens once more, with the
//!    same configuration, as far as it gets. An elimination of one of these
//!    steps is *hidden* on the board that the second point has come to when
//!    the table of that board excludes the hand in the cell at the level
//!    [`Level::Full`] and not at the level [`Level::Direct`]: the cell is
//!    empty, the hand is no mark there, and it takes a look through one sign
//!    or more at an empty neighbour to see that it is ruled out. The hint is
//!    the what-if of the first hidden elimination, in the order of the steps
//!    and of their actions, that leads to a contradiction on that board with a
//!    chain that is no longer than the configuration allows. It does nothing
//!    but rule that hand out.
//!
//! This is a what-if like any other but for its assumption, which the solver
//! would not try because the table has it. It is as sound, it tells the player
//! something that the notes do not show, and once it is in the notes it is a
//! mark by the first point.
//!
//! It is no guarantee. A chain that runs into the cell of a mark puts the hand
//! there that the mark rules out and goes on, so a hidden elimination need not
//! have a what-if. Boards are known on which none has: they hold right entries
//! and lack notes that a game of hints would have left, because the player
//! has erased them or the page does not keep them. There is no hint then. Nor
//! does the look lead any further than the solver: where its way ends without
//! a solution, a player who has written down all of its eliminations has none
//! that is hidden.

use std::ops::ControlFlow;

use guchopa_core::{Board, Cell, Hand, Puzzle};

use super::table::Level;
use super::what_if::Refutation;
use super::{Driver, Found, Sheet};
use crate::logic::step::{Action, Step};
use crate::logic::{LogicConfig, Marks};

/// The step of a hint for `board`, which is a board of `puzzle` without a
/// wrong hand, or `None` when the solver with the configuration `config` is
/// stuck there and the look of last resort finds nothing, or when the board
/// is full.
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
    while let Some(found) = driver.first(&mut sheet) {
        if !found.actions().all(is_shown) {
            return Some(driver.step(&sheet, &found));
        }
        // Each of the eliminations takes a candidate away, so this ends.
        sheet.apply(&found);
    }
    let hidden = hidden_elimination(&mut driver, &mut sheet)?;
    Some(driver.step(&sheet, &Found::WhatIf(hidden)))
}

/// The look of last resort on the board of `sheet`, where the solver finds no
/// step: the what-if of the first elimination on the way of `driver` from the
/// givens that is hidden on the board and has one there. The
/// [module](self#the-look-of-last-resort) has the definition.
fn hidden_elimination(driver: &mut Driver<'_>, sheet: &mut Sheet) -> Option<Refutation> {
    let limit = driver.config.longest_chain()?;
    sheet.table.raise(&sheet.state, Level::Full);
    let sheet = &*sheet;
    let is_hidden = |action: &Action| match *action {
        Action::Place { .. } => false,
        Action::Eliminate { cell, hand } => {
            let is_in = |level| sheet.table.excluded(level)[hand.index()].contains(cell);
            is_in(Level::Full) && !is_in(Level::Direct)
        }
    };
    let mut first = None;
    driver.run(|driver, _, found| {
        let search = &mut driver.search;
        first = found.actions().filter(is_hidden).find_map(|action| {
            let (cell, hand) = (action.cell(), action.hand());
            search.refutation(sheet, cell, hand, limit)
        });
        match first {
            Some(_) => ControlFlow::Break(()),
            None => ControlFlow::Continue(()),
        }
    });
    first
}

#[cfg(test)]
mod tests;
