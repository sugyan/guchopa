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
//! - [`lines`]: sets of lines, and how many cells of a set every line has.
//! - [`state`]: the [`State`], which is what the solver carries from step
//!   to step: the placed cells and the marks, which are the eliminations of
//!   the earlier steps.
//! - [`table`]: the exclusion [`Table`], which hands the empty cells of one
//!   state cannot hold, with a certificate for each on demand. It is made
//!   anew for every state, as far as a technique looks.
//! - [`techniques`]: the scan of every technique, which reports its
//!   instances in the order of the solver, and the [`Instance`].
//! - [`what_if`]: the search for the what-if of a board, which the solver
//!   asks for where no technique has an instance.
//! - [`hint`]: the step that a player with notes sees next.
//! - [`comfort`]: whether a puzzle leaves more than one place to look.
//! - this module: the [`Sheet`], a state together with its table, and the
//!   [`Driver`], which takes the first instance of the cheapest technique,
//!   or else the shortest what-if, applies it and starts over.
//!
//! # The order of the instances
//!
//! The *driver order* of the instances of a state is by technique in the
//! order of the ladder and, within a technique, in the order of its scan:
//! `sign` by line, the rows before the columns, and position; the
//! `last-hand` forms by cell in row-major order; the `last-place` forms,
//! `line-count` and `hand-fit` by line and then by hand; `line-fit` and
//! `long-line-fit` by line. The step of the solver is the first instance in
//! this order. The what-ifs have an order of their own.

use std::ops::ControlFlow;

use guchopa_core::{Grid, Puzzle, Solution};

use super::LogicConfig;
use super::marks::Marks;
use super::step::{Action, Step, Technique};

pub(super) mod cells;
pub(super) mod comfort;
pub(super) mod hint;
pub(super) mod lines;
#[cfg(test)]
mod oracle;
pub(super) mod state;
pub(super) mod table;
pub(super) mod techniques;
#[cfg(test)]
pub(super) mod testing;
pub(super) mod what_if;

use state::State;
use table::Table;
use techniques::{Instance, Limits, ON_BOARD, Visit};
use what_if::{Refutation, Search};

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
            if config.allows(technique) {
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

    /// Does what was found on this sheet.
    fn apply(&mut self, found: &Found) {
        match found {
            Found::OnBoard(instance) => instance.apply(&mut self.state),
            Found::WhatIf(refutation) => self.state.mark(refutation.cell, refutation.assumed),
        }
        self.table.clear();
    }
}

/// What the solver finds to do on a board.
#[derive(Debug, Clone, Copy)]
pub(super) enum Found {
    /// An instance of a technique that concludes from the board as it is.
    OnBoard(Instance),
    /// A hand that a cell cannot hold, because it leads to a
    /// contradiction.
    WhatIf(Refutation),
}

impl Found {
    /// Iterates over the actions of the step that it makes, in their order.
    fn actions(&self) -> impl Iterator<Item = Action> + use<> {
        let (instance, refutation) = match *self {
            Found::OnBoard(instance) => (Some(instance), None),
            Found::WhatIf(refutation) => (None, Some(refutation)),
        };
        let on_board = instance.into_iter().flat_map(|instance| instance.actions());
        on_board.chain(refutation.map(|refutation| refutation.action()))
    }
}

/// The solver on its way through the boards of one puzzle.
#[derive(Debug)]
pub(super) struct Driver<'a> {
    puzzle: &'a Puzzle,
    config: LogicConfig,
    search: Search<'a>,
}

impl<'a> Driver<'a> {
    /// The solver with the configuration `config` on boards of `puzzle`.
    pub(super) fn new(puzzle: &'a Puzzle, config: LogicConfig) -> Driver<'a> {
        Driver {
            puzzle,
            config,
            search: Search::new(puzzle),
        }
    }

    /// What the solver does first on the board, among the techniques that
    /// the configuration allows: the first instance in the driver order, or
    /// else the shortest what-if.
    pub(super) fn first(&mut self, sheet: &mut Sheet) -> Option<Found> {
        if let Some(instance) = sheet.first(&self.config) {
            return Some(Found::OnBoard(instance));
        }
        let limit = self.config.longest_chain()?;
        self.search.shortest(sheet, limit).map(Found::WhatIf)
    }

    /// What a hint shows on the board: what the solver does first there, or,
    /// where that is nothing, the shortest what-if however long it is, if the
    /// configuration allows [`Technique::WhatIfLong`].
    fn first_for_a_hint(&mut self, sheet: &mut Sheet) -> Option<Found> {
        let found = self.first(sheet);
        if found.is_some() || !self.config.allows(Technique::WhatIfLong) {
            return found;
        }
        // Longer than every what-if that `first` looked for, so the step is a
        // long one.
        self.search.shortest(sheet, usize::MAX).map(Found::WhatIf)
    }

    /// The technique of the step that `found` makes.
    pub(super) fn technique(&self, found: &Found) -> Technique {
        match found {
            Found::OnBoard(instance) => instance.technique(),
            Found::WhatIf(refutation) => self.config.what_if(refutation.length),
        }
    }

    /// The step that `found` makes on the board of `sheet`, where the solver
    /// found it.
    pub(super) fn step(&mut self, sheet: &Sheet, found: &Found) -> Step {
        match found {
            Found::OnBoard(instance) => sheet.step(instance),
            Found::WhatIf(refutation) => Step {
                technique: self.technique(found),
                actions: vec![refutation.action()],
                reason: self.search.reason(sheet, refutation),
            },
        }
    }

    /// Applies one step after the other to the givens of the puzzle, each
    /// time the first one that the solver finds, and calls `record` with
    /// each and with the sheet that it was found on. Returns the solution
    /// when the board is full and solves the puzzle, and nothing when
    /// `record` ends the way before that.
    pub(super) fn run(
        &mut self,
        mut record: impl FnMut(&mut Driver<'a>, &Sheet, &Found) -> ControlFlow<()>,
    ) -> Option<Solution> {
        let puzzle = self.puzzle;
        let mut sheet = Sheet::new(puzzle, puzzle.givens(), &Marks::new(puzzle.size()));
        while !sheet.state.is_full() {
            let found = self.first(&mut sheet)?;
            if record(self, &sheet, &found).is_break() {
                return None;
            }
            // A step fills an empty cell or takes away one of the hands
            // that an empty cell has left, so this ends.
            sheet.apply(&found);
        }
        let solution = Solution::new(puzzle.rules(), &sheet.state.to_grid()).ok();
        solution.filter(|solution| solution.satisfies(puzzle))
    }
}
