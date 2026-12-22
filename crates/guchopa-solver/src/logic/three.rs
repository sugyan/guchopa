//! The solver of the three-hand game.
//!
//! The two games share the types of a solution ([`Step`],
//! [`Reason`](super::Reason), [`Technique`](super::Technique) and what they
//! are made of), the configuration and
//! [`LogicSolver`](super::LogicSolver), which hands a puzzle to the solver
//! of its game. They share no scan, no state and no search: with three
//! hands a cell that does not hold a hand still has two left, so the
//! techniques reason about what a cell *cannot* hold, and a step can rule a
//! hand out without filling the cell.
//!
//! # What is where
//!
//! - [`cells`]: sets of cells of a board, on which everything below works,
//!   and the four sides of a cell.
//! - [`state`]: the [`State`], which is what the solver carries from step
//!   to step: the placed cells and the marks, which are the eliminations of
//!   the earlier steps.
//! - [`table`]: the exclusion [`Table`], which hands the empty cells of one
//!   state cannot hold, with a certificate for each on demand. It is made
//!   anew for every state, as far as a technique looks.
//! - [`techniques`]: the scan of every technique, which reports its
//!   instances in the order of the solver, and the [`Instance`].
//! - this module: the [`Sheet`], a state together with its table, and the
//!   driver, which takes the first instance of the cheapest technique,
//!   applies it and starts over.
//!
//! # The order of the instances
//!
//! The *driver order* of the instances of a state is by technique in the
//! order of the ladder and, within a technique, in the order of its scan:
//! `sign` by line, the rows before the columns, and position; the
//! `last-hand` forms by cell in row-major order; the `last-place` forms,
//! `line-count` and `hand-fit` by line and then by hand; `line-fit` by line.
//! The step of the solver is the first instance in this order.
//!
//! # What is missing
//!
//! The solver knows the first ten techniques of
//! [`Technique::THREE_HAND_LADDER`](super::Technique::THREE_HAND_LADDER),
//! which conclude from the board as it is, and not the two what-ifs. On a
//! board where only these have something to say it stops, as it does under a
//! cap that leaves them out, and the puzzle has no rating.

use std::ops::ControlFlow;

use guchopa_core::{Grid, Puzzle, Solution};

use super::LogicConfig;
use super::marks::Marks;
use super::step::Step;

pub(super) mod cells;
#[cfg(test)]
mod oracle;
pub(super) mod state;
pub(super) mod table;
pub(super) mod techniques;
#[cfg(test)]
pub(super) mod testing;

pub(super) use techniques::Instance;

use state::State;
use table::Table;
use techniques::{Limits, ON_BOARD, Visit};

/// A state with its exclusion table: what a player has on the sheet of
/// paper in front of them.
///
/// The two belong together. The table is made when a technique asks for it,
/// and it goes away when the state changes.
#[derive(Debug, Clone)]
pub(super) struct Sheet {
    state: State,
    table: Table,
}

impl Sheet {
    /// The sheet for the board of `puzzle` on which the cells of `placed`
    /// are known and the earlier steps have left `marks`.
    ///
    /// # Panics
    ///
    /// Panics if the puzzle is one of the two-hand game, or if `placed` or
    /// `marks` and the puzzle differ in size.
    pub(super) fn new(puzzle: &Puzzle, placed: &Grid, marks: &Marks) -> Sheet {
        Sheet {
            state: State::new(puzzle, placed, marks),
            table: Table::default(),
        }
    }

    /// Visits the instances of the techniques that `config` allows, in the
    /// driver order.
    fn scan(&mut self, config: &LogicConfig, visit: Visit<'_>) -> ControlFlow<()> {
        let limits = Limits::of(config);
        for technique in ON_BOARD {
            if technique.difficulty() <= config.max_tier {
                techniques::scan(technique, &self.state, &mut self.table, limits, visit)?;
            }
        }
        ControlFlow::Continue(())
    }

    /// The first instance in the driver order, which is the step of the
    /// solver.
    pub(super) fn first(&mut self, config: &LogicConfig) -> Option<Instance> {
        let mut first = None;
        let _ = self.scan(config, &mut |instance| {
            first = Some(*instance);
            ControlFlow::Break(())
        });
        first
    }

    /// Every instance in the driver order.
    pub(super) fn instances(&mut self, config: &LogicConfig) -> Vec<Instance> {
        let mut all = Vec::new();
        let _ = self.scan(config, &mut |instance| {
            all.push(*instance);
            ControlFlow::Continue(())
        });
        all
    }

    /// An instance of this sheet as a step, with its reason.
    pub(super) fn step(&self, instance: &Instance) -> Step {
        instance.step(&self.state, &self.table)
    }

    /// Does what an instance of this sheet says.
    fn apply(&mut self, instance: &Instance) {
        instance.apply(&mut self.state);
        self.table.clear();
    }
}

/// Applies one step after the other to the givens of `puzzle`, each time
/// the first one that the solver finds within `config`, and calls `record`
/// with each and with the sheet that it was found on. Returns the solution
/// when the board is full and solves the puzzle.
pub(super) fn run(
    puzzle: &Puzzle,
    config: &LogicConfig,
    mut record: impl FnMut(&Sheet, &Instance),
) -> Option<Solution> {
    let mut sheet = Sheet::new(puzzle, puzzle.givens(), &Marks::new(puzzle.size()));
    while !sheet.state.is_full() {
        let instance = sheet.first(config)?;
        record(&sheet, &instance);
        // An instance fills an empty cell or takes away one of the hands
        // that an empty cell has left, so this ends.
        sheet.apply(&instance);
    }
    let solution = Solution::new(puzzle.rules(), &sheet.state.to_grid()).ok();
    solution.filter(|solution| solution.satisfies(puzzle))
}
