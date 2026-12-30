//! Comfort: whether a puzzle leaves more than one place to look.
//!
//! A puzzle that keeps as few clues as its tier allows often has one
//! single place to go on at a time, and a player who misses it is stuck.
//! A generator can ask more of a puzzle: that it is *comfortable*. The
//! condition is stated with the instances of the techniques that look at
//! one line, so it lives here; which puzzles have to meet it is the
//! business of the generator.
//!
//! On a board, the *instances* are those of the techniques that look at
//! one line and that the configuration allows, in the order of the solver
//! ([`LogicSolver::instances`]). The *width* of a board is the number of
//! cells that at least one instance fills. A board is a *bottleneck* when
//! it has two or more empty cells and every instance fills the same set of
//! cells: there is one place to look, however many techniques see it. Two
//! instances that fill different sets are two places, also when one set
//! contains the other. A *walk* starts from the givens and applies one
//! instance after the other, the one that it *picks* on each board; it
//! fails on a board that is not full and has no instance, and on a
//! bottleneck.
//!
//! A puzzle is comfortable when
//!
//! 1. the width of its givens is at least three, or the number of its
//!    empty cells if that is smaller,
//! 2. the walk that picks the first instance of every board gets to the
//!    full board, and
//! 3. so does the walk that picks the last instance.
//!
//! The first instance is the step of the solver, so the first walk is the
//! path of [`LogicSolver::solve_with_difficulty`] as long as that path
//! needs no `rectangle` and no what-if. The last instance belongs to the
//! last technique of the ladder that has one, in the last line that has
//! one, and is the last in the order in which the technique scans the
//! line.
//!
//! With three hands an instance can rule a hand out instead of filling a
//! cell; there the cells of an instance are all cells to which it does
//! something. The condition is the same. How it is found on the boards of
//! that game is the business of `logic::three::comfort`.
//!
//! This is a filter on two orders of play and not a promise about every
//! order: a player who takes the deductions in another order can still
//! come to a board with one place to look. A `rectangle` and a what-if,
//! which look at more than one line, take no part: a board on which only
//! one of them helps has no instance, and a puzzle whose first walk gets
//! there is not comfortable.
//!
//! The search does not list every instance of every board. A walk needs
//! the instance that it picks and the answer to one question, whether
//! some instance fills another set of cells, which the first such
//! instance settles. The first walk therefore scans from the first
//! technique on and the last walk from the last one back, and both stop
//! as soon as they know. Only a bottleneck, which ends the walk, takes a
//! look at every instance.

use std::ops::ControlFlow;

use guchopa_core::{Hands, Line, MAX_SIZE, Puzzle};

use super::state::State;
use super::techniques::{self, IN_LINE, Instance};
use super::{LogicSolver, Unsupported, three};

/// Which instance of a board a walk applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pick {
    /// The first instance in the order of the solver.
    First,
    /// The last instance in the order of the solver.
    Last,
}

/// The cells that an instance fills, as a value that is equal for equal
/// sets of cells and for no others.
///
/// Two lines share one cell at most, so two instances fill the same cells
/// when they fill the same positions of the same line or the same single
/// cell. A single cell is told by its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Filled {
    line: Line,
    positions: u16,
}

impl Filled {
    fn of(instance: &Instance) -> Filled {
        let [rock, paper] = instance.places();
        let positions = rock | paper;
        match instance.line() {
            Line::Col(col) if positions.is_power_of_two() => Filled {
                line: Line::Row(positions.trailing_zeros() as u8),
                positions: 1 << col,
            },
            line => Filled { line, positions },
        }
    }
}

impl LogicSolver {
    /// Whether `puzzle` is comfortable for the techniques that the
    /// configuration allows: the givens open with at least three cells
    /// that a technique of a single line fills, or with every empty cell
    /// if there are fewer, and on two ways through the puzzle no board
    /// with two or more empty cells leaves a single place to look. The
    /// two ways are the one that always takes the first place where a
    /// technique applies, in the order of the solver, which is the path of
    /// [`LogicSolver::solve_with_difficulty`], and the one that always
    /// takes the last. A place to look is a set of cells that one look at
    /// one line fills; several techniques that fill the same cells are
    /// one place. In the three-hand game, where a step can also rule a hand
    /// out, it is the set of cells that one instance fills or takes a hand
    /// from.
    ///
    /// The answer says nothing about the other orders in which a player
    /// can fill the board. Only the techniques that look at one line
    /// count, so a puzzle that needs a `rectangle` or a what-if is never
    /// comfortable, and neither is one that no technique solves. Whether the
    /// full board at the end of a walk solves the puzzle is not asked: on
    /// a puzzle with one solution it does, because every step of such a
    /// technique is sound.
    ///
    /// A generator asks this of a puzzle that is wanted easy or medium,
    /// with a solver that stops at that tier.
    ///
    /// ```
    /// use guchopa_core::Puzzle;
    /// use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver};
    ///
    /// let solver = LogicSolver::new(LogicConfig {
    ///     max_tier: Difficulty::Easy,
    ///     ..LogicConfig::default()
    /// });
    /// let puzzle = |text: &str| text.parse::<Puzzle>().expect("the text is a puzzle");
    ///
    /// // The papers of the second row and of the second column give four
    /// // cells at once, and there is a second place to look all the way.
    /// let open = puzzle(
    ///     "
    ///     +---------+
    ///     | . P . . |
    ///     |         |
    ///     | . P . P |
    ///     |         |
    ///     | . . . . |
    ///     |         |
    ///     | . . R . |
    ///     +---------+",
    /// );
    /// assert_eq!(solver.solvable(&open), Ok(true));
    /// assert_eq!(solver.comfortable(&open), Ok(true));
    ///
    /// // The solver fills this board as well, but the single rock opens
    /// // it with two cells only, the ends of its two signs.
    /// let narrow = puzzle(
    ///     "
    ///     +---------+
    ///     | . . . . |
    ///     |         |
    ///     | . . .=. |
    ///     |         |
    ///     | . . .=. |
    ///     |     =   |
    ///     | . . R=. |
    ///     +---------+",
    /// );
    /// assert_eq!(solver.solvable(&narrow), Ok(true));
    /// assert_eq!(solver.comfortable(&narrow), Ok(false));
    /// ```
    ///
    /// # Errors
    ///
    /// Does not fail: the condition is defined for both games. The error is
    /// for a game that the solver would not know.
    pub fn comfortable(&self, puzzle: &Puzzle) -> Result<bool, Unsupported> {
        if puzzle.rules().hands == Hands::Three {
            return Ok(three::comfort::is_comfortable(puzzle, &self.config));
        }
        let givens = State::new(puzzle, puzzle.givens());
        Ok(self.width(&givens) >= givens.empty_cells().min(3)
            && self.walk(givens.clone(), Pick::First)
            && self.walk(givens, Pick::Last))
    }

    /// The number of cells of the board that at least one instance fills.
    fn width(&self, state: &State) -> u32 {
        let mut rows = [0_u16; MAX_SIZE as usize];
        let _ = techniques::scan(state, &self.config, &mut |instance| {
            for (cell, _) in instance.placements() {
                rows[usize::from(cell.row)] |= 1 << cell.col;
            }
            ControlFlow::Continue(())
        });
        rows.iter().map(|row| row.count_ones()).sum()
    }

    /// Whether the walk that applies the instance of `pick` on every
    /// board, from the board of `state` on, fills the board without
    /// coming to a board that has no instance or is a bottleneck.
    fn walk(&self, mut state: State, pick: Pick) -> bool {
        loop {
            let empty = state.empty_cells();
            if empty == 0 {
                return true;
            }
            // A board with one empty cell is never a bottleneck.
            let asked = empty >= 2;
            let Some((instance, elsewhere)) = self.look(&state, pick, asked) else {
                return false;
            };
            if asked && !elsewhere {
                return false;
            }
            // An instance fills at least one empty cell, so this ends.
            for (cell, hand) in instance.placements() {
                state.place(cell, hand);
            }
        }
    }

    /// The instance of `pick` on the board, or `None` when the board has
    /// no instance, and, if `asked`, whether some instance of the board
    /// fills another set of cells than that one, which is the same as
    /// whether two instances of the board fill different sets.
    ///
    /// The scan goes through the techniques and the lines in the order of
    /// the solver for the first instance and in the opposite order for
    /// the last, so that the line with the instance of `pick` comes
    /// first; an instance of a later line then only has to be compared
    /// with it, and the first one that differs ends the scan.
    fn look(&self, state: &State, pick: Pick, asked: bool) -> Option<(Instance, bool)> {
        let max_completions = usize::from(self.config.max_completions);
        let lines = 2 * usize::from(state.size());
        let backwards = pick == Pick::Last;
        let mut picked: Option<(Instance, Filled)> = None;
        let mut elsewhere = false;
        for at in 0..IN_LINE.len() {
            let at = if backwards {
                IN_LINE.len() - 1 - at
            } else {
                at
            };
            let technique = IN_LINE[at];
            if technique.difficulty() > self.config.max_tier {
                continue;
            }
            for index in 0..lines {
                let index = if backwards { lines - 1 - index } else { index };
                let view = state.view(Line::from_index(index, state.size()));
                if let Some((_, filled)) = picked {
                    let flow =
                        techniques::scan_line(technique, &view, max_completions, &mut |instance| {
                            if Filled::of(instance) == filled {
                                ControlFlow::Continue(())
                            } else {
                                ControlFlow::Break(())
                            }
                        });
                    elsewhere = flow.is_break();
                } else {
                    // The first line with an instance: it has the one of
                    // the pick, at its start or at its end. If its
                    // instances do not all fill the same cells, one of
                    // them differs from that one, whichever it is.
                    let mut ends: Option<(Instance, Instance)> = None;
                    let mut varied = false;
                    let _ =
                        techniques::scan_line(technique, &view, max_completions, &mut |instance| {
                            let first = ends.map_or(*instance, |(first, _)| first);
                            varied |= Filled::of(&first) != Filled::of(instance);
                            ends = Some((first, *instance));
                            ControlFlow::Continue(())
                        });
                    picked = ends.map(|(first, last)| {
                        let instance = if backwards { last } else { first };
                        (instance, Filled::of(&instance))
                    });
                    elsewhere = varied;
                }
                if picked.is_some() && (elsewhere || !asked) {
                    return picked.map(|(instance, _)| (instance, elsewhere));
                }
            }
        }
        picked.map(|(instance, _)| (instance, elsewhere))
    }
}

#[cfg(test)]
mod tests;
