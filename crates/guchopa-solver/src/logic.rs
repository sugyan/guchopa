//! The logic solver: it solves a puzzle the way a person does, one explained
//! step after the other, and tells how hard that was.
//!
//! The solver knows a ladder of *techniques*, each a piece of reasoning that
//! a person can follow, from the cheapest to the most demanding; see
//! [`Technique`]. It looks for the first place where the cheapest technique
//! applies, fills the cells that follow there, and starts over. Every such
//! [`Step`] carries a [`Reason`] that is enough to check it. The
//! [`Difficulty`] of a puzzle is the highest tier among the techniques that
//! its solution used.
//!
//! A step never relies on the solution of the puzzle or on a search: what
//! the solver concludes follows from the premise that its reason names.
//!
//! Each of the two games has a ladder of its own, and the solver uses the
//! one of the puzzle that it is given.
//!
//! # Two hands
//!
//! The techniques up to [`Technique::LineEnumeration`] look at a single
//! row or column. Where none of them applies, the solver looks for a
//! rectangle of empty cells three of whose sides settle the fourth one:
//! whether the two cells of a line hold the same hand or different hands can
//! be seen from three other lines, and that narrows down the ways to complete
//! it. This is [`Technique::Rectangle`], and each of the three sides comes
//! with a [`Link`] that shows it.
//!
//! Where there is no such rectangle either, the solver tries a hand in
//! an empty cell and follows the moves that this forces: if they end in a
//! contradiction, the cell holds the other hand. Such a what-if is a step
//! of [`Technique::WhatIfShort`] or [`Technique::WhatIfLong`], by the
//! number of [`deductions`] that its reason has to show: a deduction is
//! one look at one line and counts once, however many cells it fills. The
//! solver follows a chain however long it is. A puzzle on which even this
//! fails is unrated.
//!
//! The same solver gives hints: [`LogicSolver::hint`] takes the board of a
//! player and answers with a [`Hint`], which is the step that the solver
//! takes first there, unless the board holds a mistake or is solved.
//!
//! # Three hands
//!
//! A cell that does not hold a hand still has two left in this game, so its
//! techniques reason about what a cell *cannot* hold. Before they look at a
//! board, the solver notes for every empty cell the hands that are ruled
//! out there, each with a certificate, an [`Exclusion`]. A cell may lose a
//! hand to the placed cells of its row and column, or because a sign would
//! ask an empty neighbour for a hand that is ruled out there; the *reach* of
//! an exclusion is the number of signs that it looks through, and it
//! decides how demanding a technique is.
//!
//! The techniques that look at a line as a whole, which are of the hard tier
//! or above it, can also rule a hand out without filling the cell. A solution
//! carries these eliminations along as [`Marks`]. Two of these techniques
//! speak of the [`Unit`]s of a line, the empty cells that signs tie together.
//!
//! A what-if of this game rules the assumed hand out and leaves the cell
//! with the others. It follows the techniques of the easy and the medium
//! tier, and it can also end in a cell without a hand or in a line without
//! enough places for a hand; what is excluded then is written out in its
//! [`Contradiction`].
//!
//! A hint reads the notes of a player in this game, because these are where
//! the eliminations of earlier steps can be seen; [`LogicSolver::hint`] says
//! how. Where the solver finds no step on the board of a player, a hint can
//! still show by a what-if one of the hands that the solver has ruled out on
//! its way from the givens.

use std::fmt;
use std::ops::ControlFlow;

use guchopa_core::{Grid, Hands, Puzzle, Rules, Solution};

mod chain;
mod comfort;
mod hint;
mod marks;
mod rectangle;
#[cfg(feature = "serde")]
mod serde_impl;
mod state;
mod step;
mod techniques;
mod three;
#[cfg(any(test, feature = "testing"))]
pub mod verify;

pub use hint::{Hint, HintError, InvalidBoard};
pub use marks::Marks;
pub use step::{
    Action, Blocked, CappedPair, Contradiction, Difficulty, Excluded, Exclusion, Implication, Link,
    Reason, Relation, Side, Step, Technique, Unit, UnitState, UnitStatus, Witness, chain_length,
    deductions,
};

use chain::{Refutation, Search};
use rectangle::Rectangle;
use state::{State, other};
use techniques::Instance;
use three::{Driver, Sheet};

/// What a [`LogicSolver`] is allowed to do.
///
/// The default configuration uses every technique and follows a what-if of
/// any length:
///
/// ```
/// use guchopa_solver::logic::{Difficulty, LogicConfig};
///
/// let config = LogicConfig::default();
/// assert_eq!(config.max_tier, Difficulty::Master);
/// assert_eq!((config.short_chain, config.long_chain), (4, None));
/// assert_eq!((config.max_completions, config.max_fits), (3, 3));
/// assert_eq!(config.max_long_completions, 6);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LogicConfig {
    /// The highest tier whose techniques the solver uses. A solver with a
    /// lower limit gives up where a harder technique would be needed.
    pub max_tier: Difficulty,
    /// The longest chain, by its [`chain_length`], that makes a step of
    /// [`Technique::WhatIfShort`].
    pub short_chain: u8,
    /// The longest chain, by its [`chain_length`], that makes a step of
    /// [`Technique::WhatIfLong`], or `None` for no limit. A chain that is
    /// longer than this limit and than `short_chain` makes no step, neither
    /// for a rating nor for a hint.
    pub long_chain: Option<u8>,
    /// The largest number of completions of a line that a step of
    /// [`Technique::LineEnumeration`] or [`Technique::LineFit`] lists. A
    /// line with more completions makes no such step. A step of
    /// [`Technique::Rectangle`] lists as many at most, those of its line that
    /// are left and those of a [`Link::List`] alike.
    pub max_completions: u8,
    /// The largest number of completions of a line that a step of
    /// [`Technique::LongLineFit`] lists. It has more of them than
    /// `max_completions` allows, so with a value that is not above that one
    /// there is no such step. Only the three-hand game has the technique.
    pub max_long_completions: u8,
    /// The largest number of ways to put a hand into a line that a step of
    /// [`Technique::HandFit`] lists. A line with more of them makes no such
    /// step for that hand. Only the three-hand game has the technique.
    pub max_fits: u8,
}

impl Default for LogicConfig {
    fn default() -> LogicConfig {
        LogicConfig {
            max_tier: Difficulty::Master,
            short_chain: step::SHORT_CHAIN,
            long_chain: step::LONG_CHAIN,
            max_completions: step::MAX_COMPLETIONS,
            max_long_completions: step::MAX_LONG_COMPLETIONS,
            max_fits: step::MAX_FITS,
        }
    }
}

impl LogicConfig {
    /// Whether the configuration allows `technique`.
    fn allows(&self, technique: Technique) -> bool {
        technique.difficulty() <= self.max_tier
    }

    /// The longest chain of a what-if that the configuration allows, which is
    /// `usize::MAX` where it sets no limit, or `None` when it allows no
    /// what-if at all. The two what-if techniques have the same tier, so it
    /// allows both or neither.
    fn longest_chain(&self) -> Option<usize> {
        let longest = self.long_chain.map_or(usize::MAX, |long_chain| {
            usize::from(long_chain.max(self.short_chain))
        });
        self.allows(Technique::WhatIfShort).then_some(longest)
    }

    /// The technique of a what-if of the length `length`.
    fn what_if(&self, length: usize) -> Technique {
        if length <= usize::from(self.short_chain) {
            Technique::WhatIfShort
        } else {
            Technique::WhatIfLong
        }
    }
}

/// A solver that fills a board step by step with the techniques of the
/// ladder; the [module](self) describes how.
///
/// ```
/// use guchopa_core::Puzzle;
/// use guchopa_solver::logic::{Difficulty, LogicSolver, Technique};
///
/// let puzzle: Puzzle = "
///     +---------+
///     | .=. . . |
///     |         |
///     | .xR . . |
///     |         |
///     | . . . . |
///     |       x |
///     | P . . . |
///     +---------+"
///     .parse()
///     .expect("the text is a puzzle");
///
/// let solver = LogicSolver::default();
/// let result = solver.solve_with_difficulty(&puzzle).expect("a puzzle with two hands");
/// let solution = result.solution.expect("the techniques solve the puzzle");
/// assert!(solution.satisfies(&puzzle));
/// assert_eq!(result.difficulty, Some(Difficulty::Easy));
/// // The sign beside the rock comes first: it makes its other end a paper.
/// assert_eq!(result.steps[0].technique, Technique::Sign);
/// assert_eq!(solver.solvable(&puzzle), Ok(true));
/// ```
#[derive(Debug, Clone, Default)]
pub struct LogicSolver {
    config: LogicConfig,
}

impl LogicSolver {
    /// A solver that works within `config`.
    pub fn new(config: LogicConfig) -> LogicSolver {
        LogicSolver { config }
    }

    /// The configuration of the solver.
    pub fn config(&self) -> LogicConfig {
        self.config
    }

    /// Solves `puzzle` as far as the techniques reach, starting from its
    /// givens, and rates it.
    ///
    /// The result lists every step in the order in which it was taken. It
    /// has a solution and a difficulty when the steps fill the whole board
    /// and the board solves the puzzle. A puzzle with several solutions
    /// never gets that far, and one without a solution ends on a board
    /// that breaks a rule or where no technique applies.
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    pub fn solve_with_difficulty(&self, puzzle: &Puzzle) -> Result<SolveResult, Unsupported> {
        let mut steps = Vec::new();
        let solution = match puzzle.rules().hands {
            Hands::Two => self.run(puzzle, |found, state, search| {
                steps.push(self.step(found, state, search));
                ControlFlow::Continue(())
            }),
            Hands::Three => Driver::new(puzzle, self.config).run(|driver, sheet, found| {
                steps.push(driver.step(sheet, found));
                ControlFlow::Continue(())
            }),
        };
        let difficulty = solution.as_ref().map(|_| {
            let tiers = steps.iter().map(|step| step.technique.difficulty());
            tiers.max().unwrap_or(Difficulty::Easy)
        });
        Ok(SolveResult {
            solution,
            difficulty,
            steps,
        })
    }

    /// Whether the techniques solve `puzzle`: whether
    /// [`LogicSolver::solve_with_difficulty`] would return a solution.
    ///
    /// This is the cheap form of the question. It stops at the first board
    /// where no technique of the allowed tiers applies, and it does not
    /// build the steps and their reasons. [`LogicSolver::count_steps`] is as
    /// cheap and also tells which techniques the solver used.
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    pub fn solvable(&self, puzzle: &Puzzle) -> Result<bool, Unsupported> {
        Ok(self.count_steps(puzzle)?.solved)
    }

    /// Whether the techniques solve `puzzle`, and how often each of them
    /// makes a step on the way: the steps of
    /// [`LogicSolver::solve_with_difficulty`], counted by their technique.
    ///
    /// Like [`LogicSolver::solvable`], it does not build the steps and their
    /// reasons, so a generator can ask it about every puzzle that it tries.
    /// On a puzzle that the techniques do not solve, the steps up to the
    /// board where the solver stops are counted.
    ///
    /// ```
    /// use guchopa_core::Puzzle;
    /// use guchopa_solver::logic::{LogicSolver, Technique};
    ///
    /// let puzzle: Puzzle = "
    ///     +---------+
    ///     | .=. . . |
    ///     |         |
    ///     | .xR . . |
    ///     |         |
    ///     | . . . . |
    ///     |       x |
    ///     | P . . . |
    ///     +---------+"
    ///     .parse()
    ///     .expect("the text is a puzzle");
    ///
    /// let solver = LogicSolver::default();
    /// let counts = solver.count_steps(&puzzle).expect("a puzzle with two hands");
    /// assert!(counts.solved);
    /// // The steps at the three signs. Nothing has to be assumed.
    /// assert_eq!(counts.of(Technique::Sign), 3);
    /// assert_eq!(counts.of(Technique::WhatIfShort), 0);
    /// ```
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    pub fn count_steps(&self, puzzle: &Puzzle) -> Result<StepCounts, Unsupported> {
        Ok(self.counted(puzzle, |_| ControlFlow::Continue(())))
    }

    /// The answer of [`LogicSolver::count_steps`] for a caller that wants
    /// `technique` to make `most` steps at most.
    ///
    /// The solver gives up as soon as the technique makes one step more. The
    /// puzzle counts as not solved then, and the counts end with that step.
    /// A puzzle that never gets there has the answer of
    /// [`LogicSolver::count_steps`].
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    pub fn count_steps_up_to(
        &self,
        puzzle: &Puzzle,
        technique: Technique,
        most: u32,
    ) -> Result<StepCounts, Unsupported> {
        Ok(self.counted(puzzle, |counts| {
            if counts.of(technique) <= most {
                ControlFlow::Continue(())
            } else {
                ControlFlow::Break(())
            }
        }))
    }

    /// Counts the steps of the solver on its way through `puzzle` and asks
    /// `go_on` after each of them whether it may take another one.
    fn counted(
        &self,
        puzzle: &Puzzle,
        go_on: impl Fn(&StepCounts) -> ControlFlow<()>,
    ) -> StepCounts {
        let mut counts = StepCounts {
            solved: false,
            steps: [0; Technique::ALL.len()],
        };
        let mut count = |technique: Technique| {
            counts.steps[technique as usize] += 1;
            go_on(&counts)
        };
        let solution = match puzzle.rules().hands {
            Hands::Two => self.run(puzzle, |found, _, _| count(self.technique(found))),
            Hands::Three => {
                let mut driver = Driver::new(puzzle, self.config);
                driver.run(|driver, _, found| count(driver.technique(found)))
            }
        };
        counts.solved = solution.is_some();
        counts
    }

    /// The step that the solver takes first on the board of `puzzle` when
    /// the cells of `placed` are known, or `None` when no technique applies,
    /// which is also the case on a full board.
    ///
    /// `placed` holds everything that is known: the givens of the puzzle
    /// count only if they are part of it. The step is sound when the placed
    /// cells agree with a solution of the puzzle; on a board with a mistake
    /// it may conclude anything.
    ///
    /// The three-hand game knows more about a board than its placed cells;
    /// see [`LogicSolver::next_step_with_marks`]. This method finds the step
    /// on the board without a mark.
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    ///
    /// # Panics
    ///
    /// Panics if `placed` and the puzzle differ in size, or if `placed`
    /// holds a hand that is not in play.
    pub fn next_step(&self, puzzle: &Puzzle, placed: &Grid) -> Result<Option<Step>, Unsupported> {
        self.next_step_with_marks(puzzle, placed, &Marks::new(puzzle.size()))
    }

    /// The step that the solver takes first on the board of `puzzle` when
    /// the cells of `placed` are known and earlier steps have ruled out the
    /// hands of `marks`, or `None` when no technique applies.
    ///
    /// This is [`LogicSolver::next_step`] in the middle of a solution of the
    /// three-hand game, whose steps can rule a hand out without filling a
    /// cell. A mark on a placed cell says nothing. The step is sound when a
    /// solution of the puzzle agrees with the placed cells and with the
    /// marks. The two-hand game has no marks, and none are read there.
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    ///
    /// # Panics
    ///
    /// Panics if `placed` or, with three hands, `marks` and the puzzle
    /// differ in size, or if `placed` holds a hand that is not in play.
    pub fn next_step_with_marks(
        &self,
        puzzle: &Puzzle,
        placed: &Grid,
        marks: &Marks,
    ) -> Result<Option<Step>, Unsupported> {
        Ok(match puzzle.rules().hands {
            Hands::Two => self.step_on(puzzle, placed),
            Hands::Three => {
                let mut sheet = Sheet::new(puzzle, placed, marks);
                let mut driver = Driver::new(puzzle, self.config);
                let first = driver.first(&mut sheet);
                first.map(|found| driver.step(&sheet, &found))
            }
        })
    }

    /// Every place on the board of `puzzle` where a technique applies that
    /// concludes from the board as it is, when the cells of `placed` are
    /// known: each instance of these techniques, which are all but
    /// `rectangle` and the two what-if techniques, as the step that it would
    /// make, in the order of the solver. That order is by technique from the
    /// cheapest on and then the order in which the technique goes through
    /// the board: line by line with the rows before the columns, or, for the
    /// forms of `last-hand`, cell by cell in row-major order.
    ///
    /// The first entry is the step of [`LogicSolver::next_step`]. Where
    /// the list is empty, that step is a rectangle or a what-if or there is
    /// none; neither of the two is ever listed here. Every entry is found on
    /// the board as it is, so several of them can fill the same cell. The
    /// techniques are those that the configuration allows, and a line whose
    /// completions, or whose ways to put a hand into it, are more than it
    /// allows has no instance of the technique that lists them.
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    ///
    /// # Panics
    ///
    /// Panics if `placed` and the puzzle differ in size, or if `placed`
    /// holds a hand that is not in play.
    pub fn instances(&self, puzzle: &Puzzle, placed: &Grid) -> Result<Vec<Step>, Unsupported> {
        self.instances_with_marks(puzzle, placed, &Marks::new(puzzle.size()))
    }

    /// The list of [`LogicSolver::instances`] on a board on which earlier
    /// steps have ruled out the hands of `marks`, as
    /// [`LogicSolver::next_step_with_marks`] reads them.
    ///
    /// # Errors
    ///
    /// Does not fail: the solver knows techniques of both games. The error
    /// is for a game that it would not know.
    ///
    /// # Panics
    ///
    /// Panics if `placed` or, with three hands, `marks` and the puzzle
    /// differ in size, or if `placed` holds a hand that is not in play.
    pub fn instances_with_marks(
        &self,
        puzzle: &Puzzle,
        placed: &Grid,
        marks: &Marks,
    ) -> Result<Vec<Step>, Unsupported> {
        Ok(match puzzle.rules().hands {
            Hands::Two => {
                let state = State::new(puzzle, placed);
                let mut steps = Vec::new();
                let _ = techniques::scan(&state, &self.config, &mut |instance| {
                    steps.push(instance.step());
                    ControlFlow::Continue(())
                });
                steps
            }
            Hands::Three => {
                let mut sheet = Sheet::new(puzzle, placed, marks);
                let instances = sheet.instances(&self.config);
                instances
                    .iter()
                    .map(|instance| sheet.step(instance))
                    .collect()
            }
        })
    }

    /// The step of [`LogicSolver::next_step`] on a board of the two-hand
    /// game.
    fn step_on(&self, puzzle: &Puzzle, placed: &Grid) -> Option<Step> {
        let state = State::new(puzzle, placed);
        let mut search = Search::new(puzzle);
        let found = self.first(&state, &mut search)?;
        Some(self.step(&found, &state, &mut search))
    }

    /// Applies one step after the other to the givens of `puzzle`, a puzzle
    /// of the two-hand game, each time the first one that the solver finds,
    /// and calls `record` with each, with the board that it was found on and
    /// with the search that can explain a what-if. Returns the solution when
    /// the board is full and solves the puzzle, and nothing when `record`
    /// ends the way before that.
    fn run(
        &self,
        puzzle: &Puzzle,
        mut record: impl FnMut(&Found, &State, &mut Search<'_>) -> ControlFlow<()>,
    ) -> Option<Solution> {
        let mut state = State::new(puzzle, puzzle.givens());
        let mut search = Search::new(puzzle);
        while !state.is_full() {
            let found = self.first(&state, &mut search)?;
            if record(&found, &state, &mut search).is_break() {
                return None;
            }
            // A step fills at least one empty cell, so this ends.
            match found {
                Found::Line(instance) => {
                    for (cell, hand) in instance.placements() {
                        state.place(cell, hand);
                    }
                }
                Found::Rectangle(rectangle) => {
                    for (cell, hand) in rectangle.placements() {
                        state.place(cell, hand);
                    }
                }
                Found::WhatIf(refutation) => {
                    state.place(refutation.cell, other(refutation.assumed));
                }
            }
        }
        let solution = Solution::new(puzzle.rules(), &state.to_grid()).ok();
        solution.filter(|solution| solution.satisfies(puzzle))
    }

    /// What the solver does first on the board, among the techniques that
    /// the configuration allows: the first instance of the cheapest
    /// technique that looks at one line, or else the first rectangle, or else
    /// the what-if with the shortest chain.
    fn first(&self, state: &State, search: &mut Search<'_>) -> Option<Found> {
        let mut first = None;
        let _ = techniques::scan(state, &self.config, &mut |instance| {
            first = Some(*instance);
            ControlFlow::Break(())
        });
        if let Some(instance) = first {
            return Some(Found::Line(instance));
        }
        if self.config.allows(Technique::Rectangle) {
            if let Some(found) = rectangle::first(state, self.max_completions()) {
                return Some(Found::Rectangle(found));
            }
        }
        let refutation = search.shortest(state, self.config.longest_chain()?)?;
        Some(Found::WhatIf(refutation))
    }

    /// The largest number of completions of a line that a step of the two-hand
    /// game lists.
    fn max_completions(&self) -> usize {
        usize::from(self.config.max_completions)
    }

    /// The technique of the step that `found` makes.
    fn technique(&self, found: &Found) -> Technique {
        match found {
            Found::Line(instance) => instance.technique(),
            Found::Rectangle(_) => Technique::Rectangle,
            Found::WhatIf(refutation) => self.config.what_if(refutation.length),
        }
    }

    /// The step that `found` makes on the board of `state`, where the
    /// solver found it.
    fn step(&self, found: &Found, state: &State, search: &mut Search<'_>) -> Step {
        match found {
            Found::Line(instance) => instance.step(),
            Found::Rectangle(rectangle) => rectangle.step(state, self.max_completions()),
            Found::WhatIf(refutation) => Step {
                technique: self.technique(found),
                actions: vec![Action::Place {
                    cell: refutation.cell,
                    hand: other(refutation.assumed),
                }],
                reason: search.reason(state, refutation),
            },
        }
    }
}

/// What the solver finds to do on a board.
#[derive(Debug, Clone, Copy)]
enum Found {
    /// An instance of a technique that looks at one line.
    Line(Instance),
    /// Four empty cells of which three sides settle the fourth one, and what
    /// that leaves of its line.
    Rectangle(Rectangle),
    /// A hand that a cell cannot hold, because it leads to a
    /// contradiction.
    WhatIf(Refutation),
}

/// What a [`LogicSolver`] made of a puzzle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolveResult {
    /// The solution, if the steps fill the board and the full board solves
    /// the puzzle.
    pub solution: Option<Solution>,
    /// The highest tier among the techniques of the steps, or
    /// [`Difficulty::Easy`] when the givens leave nothing to do. `None`
    /// means that the puzzle is unrated: the solver did not solve it.
    pub difficulty: Option<Difficulty>,
    /// The steps in the order in which the solver took them, also when
    /// they do not lead to a solution.
    pub steps: Vec<Step>,
}

/// How often each technique makes a step on the way of a [`LogicSolver`]
/// through a puzzle, as [`LogicSolver::count_steps`] counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StepCounts {
    /// Whether the steps lead to a solution of the puzzle.
    pub solved: bool,
    /// The steps of every technique, in the order of [`Technique::ALL`].
    steps: [u32; Technique::ALL.len()],
}

impl StepCounts {
    /// The number of steps that `technique` makes. It is 0 for a technique
    /// that the game of the puzzle does not have.
    pub fn of(&self, technique: Technique) -> u32 {
        self.steps[technique as usize]
    }
}

/// The error of a [`LogicSolver`] that is asked for something that it does
/// not have for the game of the puzzle. It has everything for the two games
/// of today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Unsupported {
    /// The rules of the puzzle that the solver refused.
    pub rules: Rules,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the logic solver does not support the game with {} hands",
            self.rules.hands
        )
    }
}

impl std::error::Error for Unsupported {}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Cell, Dir, Edge, Hand, Line, Sign, Signs, Violation};

    use super::*;

    /// The rules of the two-hand game.
    const TWO: Rules = Rules { hands: Hands::Two };

    /// The solver that stops after the techniques of the lowest tier.
    fn easy_solver() -> LogicSolver {
        LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Easy,
            ..LogicConfig::default()
        })
    }

    fn puzzle(text: &str) -> Puzzle {
        text.parse().expect("the text draws a puzzle")
    }

    /// The puzzle of size `n` without any clue.
    fn blank(rules: Rules, n: u8) -> Puzzle {
        Puzzle::new(rules, Grid::new(n), Signs::new(n)).expect("a size of the game")
    }

    fn place(row: u8, col: u8, hand: Hand) -> Action {
        let cell = Cell::new(row, col);
        Action::Place { cell, hand }
    }

    /// Puts the hands of the actions of `step` into `placed`.
    fn apply(placed: &mut Grid, step: &Step) {
        for action in &step.actions {
            assert_eq!(placed.get(action.cell()), None, "{step:?}");
            placed.set(action.cell(), Some(action.hand()));
        }
    }

    /// A puzzle with one solution that the techniques of the lowest tier
    /// find.
    const SMALL: &str = "
        +---------+
        | .=. . . |
        |         |
        | .xR . . |
        |         |
        | . . . . |
        |       x |
        | P . . . |
        +---------+";

    #[test]
    fn every_question_is_answered_for_both_games() {
        let three = Rules {
            hands: Hands::Three,
        };
        for rules in [TWO, three] {
            // Nothing follows from a board without a clue, and many boards
            // solve it.
            let puzzle = blank(rules, 6);
            let solver = LogicSolver::default();
            assert_eq!(solver.solvable(&puzzle), Ok(false));
            assert_eq!(solver.comfortable(&puzzle), Ok(false));
            assert_eq!(solver.next_step(&puzzle, puzzle.givens()), Ok(None));
            assert_eq!(solver.instances(&puzzle, puzzle.givens()), Ok(vec![]));
            let board = guchopa_core::Board::new(Grid::new(6));
            assert_eq!(solver.hint(&puzzle, &board), Err(HintError::NotUnique));
        }
        assert_eq!(
            Unsupported { rules: three }.to_string(),
            "the logic solver does not support the game with 3 hands"
        );
    }

    #[test]
    fn a_puzzle_is_solved_by_the_techniques_of_its_game() {
        // The same clues in both games: with two hands the cell between the
        // two rocks is paper, with three it can be scissors as well.
        let clues = "
            +-------------+
            | R . R . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+";
        let solver = LogicSolver::default();
        let two = puzzle(clues);
        let step = solver.next_step(&two, two.givens()).unwrap().unwrap();
        assert_eq!(step.technique, Technique::Sandwich);
        let three = puzzle(&format!("hands=3{clues}"));
        assert_eq!(solver.next_step(&three, three.givens()), Ok(None));
        assert_eq!(solver.instances(&three, three.givens()), Ok(vec![]));

        // A mark leaves the cell with one hand in the three-hand game. The
        // two-hand game does not read it.
        let cell = Cell::new(0, 1);
        let mut marks = Marks::new(6);
        marks.insert(cell, P);
        let next = |puzzle: &Puzzle| solver.next_step_with_marks(puzzle, puzzle.givens(), &marks);
        assert_eq!(next(&two), Ok(Some(step)));
        let step = next(&three).unwrap().unwrap();
        assert_eq!(step.technique, Technique::LastHand);
        assert_eq!(step.actions, [place(0, 1, Hand::Scissors)]);
        // The row has three completions then, which agree on that cell.
        let listed = solver.instances_with_marks(&three, three.givens(), &marks);
        let [first, second] = listed.as_deref().unwrap() else {
            panic!("the row has two instances: {listed:?}");
        };
        assert_eq!(first, &step);
        assert_eq!(second.technique, Technique::LineFit);
        assert_eq!(second.actions, step.actions);
        let result = solver.solve_with_difficulty(&three).unwrap();
        assert_eq!((result.steps, result.solution), (vec![], None));
    }

    #[test]
    fn a_full_board_is_easy_and_takes_no_step() {
        let puzzle = puzzle(
            "
            +---------+
            | R R P P |
            |         |
            | P R P R |
            |         |
            | R P R P |
            |         |
            | P P R R |
            +---------+",
        );
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();

        assert_eq!(
            result.solution.map(|solution| solution.to_grid()).as_ref(),
            Some(puzzle.givens())
        );
        assert_eq!(result.difficulty, Some(Difficulty::Easy));
        assert_eq!(result.steps, []);
        assert_eq!(solver.solvable(&puzzle), Ok(true));
        assert_eq!(solver.next_step(&puzzle, puzzle.givens()), Ok(None));
    }

    #[test]
    fn a_full_board_that_breaks_a_rule_is_no_solution() {
        let puzzle = puzzle(
            "
            +---------+
            | R R P P |
            |         |
            | P R P R |
            |         |
            | R P R P |
            |         |
            | P P R P |
            +---------+",
        );
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();

        assert_eq!((result.solution, result.difficulty), (None, None));
        assert_eq!(result.steps, []);
        assert_eq!(solver.solvable(&puzzle), Ok(false));
    }

    #[test]
    fn a_board_without_a_clue_is_unrated() {
        let puzzle = blank(TWO, 6);
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();

        assert_eq!((result.solution, result.difficulty), (None, None));
        assert_eq!(result.steps, []);
        assert_eq!(solver.solvable(&puzzle), Ok(false));
        assert_eq!(solver.next_step(&puzzle, puzzle.givens()), Ok(None));
    }

    #[test]
    fn the_solver_starts_over_at_the_first_line_after_every_step() {
        let puzzle = puzzle(
            "
            +-------------+
            | R R . . . . |
            |             |
            | . . P . . . |
            |             |
            | . . . R . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . P |
            |             |
            | . . . . . P |
            +-------------+",
        );
        // The pair of the first row comes before the pair of the last
        // column. It makes a pair in the third column, which makes one in
        // the third row, and only then is it the turn of the last column.
        let expected = [
            vec![place(0, 2, P)],
            vec![place(2, 2, R)],
            vec![place(2, 1, P), place(2, 4, P)],
            vec![place(3, 5, R)],
        ];

        let solver = LogicSolver::default();
        let mut placed = puzzle.givens().clone();
        for actions in &expected {
            let step = solver.next_step(&puzzle, &placed).unwrap();
            let step = step.expect("the board has a pair");
            assert_eq!(step.technique, Technique::Pair);
            assert_eq!(&step.actions, actions);
            apply(&mut placed, &step);
        }

        // A solution starts with the same steps. The puzzle has many
        // solutions, so the solver cannot arrive at one.
        let result = solver.solve_with_difficulty(&puzzle).unwrap();
        let first: Vec<Vec<Action>> = result
            .steps
            .iter()
            .take(expected.len())
            .map(|step| step.actions.clone())
            .collect();
        assert_eq!(first, expected);
        assert_eq!((result.solution, result.difficulty), (None, None));
        assert_eq!(solver.solvable(&puzzle), Ok(false));
    }

    #[test]
    fn the_next_step_reads_the_placed_cells_and_not_the_givens() {
        let puzzle = puzzle(
            "
            +---------+
            | R R . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let solver = LogicSolver::default();
        assert_eq!(solver.next_step(&puzzle, &Grid::new(4)), Ok(None));

        // Without the givens, what a player entered is all there is.
        let mut placed = Grid::new(4);
        placed.set(Cell::new(3, 2), Some(P));
        placed.set(Cell::new(3, 3), Some(P));
        let step = solver.next_step(&puzzle, &placed).unwrap().unwrap();
        assert_eq!(step.technique, Technique::Pair);
        assert_eq!(step.actions, [place(3, 1, R)]);
    }

    #[test]
    #[should_panic(expected = "the grid and the puzzle differ in size")]
    fn the_next_step_of_a_board_of_another_size_panics() {
        let _ = LogicSolver::default().next_step(&blank(TWO, 4), &Grid::new(6));
    }

    #[test]
    fn the_small_example_is_easy() {
        let puzzle = puzzle(SMALL);
        let result = LogicSolver::default()
            .solve_with_difficulty(&puzzle)
            .unwrap();

        let solution = result.solution.as_ref().expect("the puzzle is solved");
        assert!(solution.satisfies(&puzzle));
        let rows: Vec<String> = (0..4)
            .map(|row| {
                let hands = solution.line(Line::Row(row));
                hands.map(|hand| hand.letter()).collect()
            })
            .collect();
        assert_eq!(rows, ["RRPP", "PRPR", "RPRP", "PPRR"]);

        assert_eq!(result.difficulty, Some(Difficulty::Easy));
        assert_eq!(result.steps.len(), 14);
        assert!(result.steps.iter().all(|step| step.actions.len() == 1));
        let first = Step {
            technique: Technique::Sign,
            actions: vec![place(1, 0, P)],
            reason: Reason::Sign {
                edge: Edge::new(Cell::new(1, 0), Dir::Right),
                sign: Sign::Differ,
                from: Cell::new(1, 1),
                hand: R,
            },
        };
        assert_eq!(result.steps[0], first);
        // The cap on the tier changes nothing for an easy puzzle.
        assert_eq!(easy_solver().solve_with_difficulty(&puzzle), Ok(result));
        assert_eq!(easy_solver().solvable(&puzzle), Ok(true));
    }

    #[test]
    fn the_steps_of_a_solution_are_the_next_steps_of_its_boards() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();

        let mut placed = puzzle.givens().clone();
        for step in &result.steps {
            assert_eq!(
                solver.next_step(&puzzle, &placed).unwrap().as_ref(),
                Some(step)
            );
            apply(&mut placed, step);
        }
        assert!(placed.is_full());
        assert_eq!(solver.next_step(&puzzle, &placed), Ok(None));
        assert_eq!(
            Some(placed),
            result.solution.map(|solution| solution.to_grid())
        );
    }

    #[test]
    fn the_instances_of_a_board_start_with_its_next_step() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();
        let mut placed = puzzle.givens().clone();
        let mut most = 0;
        for step in &result.steps {
            let instances = solver.instances(&puzzle, &placed).unwrap();
            assert_eq!(instances.first(), Some(step));
            // Each is found on the board as it is and fills empty cells.
            for instance in &instances {
                assert!(!instance.actions.is_empty());
                for action in &instance.actions {
                    assert_eq!(placed.get(action.cell()), None);
                }
            }
            most = most.max(instances.len());
            apply(&mut placed, step);
        }
        assert!(most > 1);
        assert_eq!(solver.instances(&puzzle, &placed), Ok(vec![]));
    }

    #[test]
    fn the_instances_are_those_of_the_allowed_techniques_of_a_line() {
        // The pair of `=` beside the rock holds two papers, and three
        // techniques say so: the rock is its cap; the row lacks two
        // rocks, which would stand in a row with the first as the pair;
        // and the row has two completions, R P P R R P and R P P R P R,
        // which also agree on the rock behind the pair.
        let capped = puzzle(
            "
            +-------------+
            | R .=. . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let listed = |max_tier| {
            let solver = LogicSolver::new(LogicConfig {
                max_tier,
                ..LogicConfig::default()
            });
            let found = solver.instances(&capped, capped.givens()).unwrap();
            let rows: Vec<_> = found
                .iter()
                .map(|step| (step.technique, step.actions.len()))
                .collect();
            rows
        };
        let all = [
            (Technique::EqualPairCapped, 2),
            (Technique::LastPair, 2),
            (Technique::LineEnumeration, 3),
        ];
        assert_eq!(listed(Difficulty::Master), all);
        assert_eq!(listed(Difficulty::Hard), all);
        assert_eq!(listed(Difficulty::Medium), all[..2]);
        assert_eq!(listed(Difficulty::Easy), []);

        // A what-if is a step of the solver and no instance of a line.
        let puzzle = puzzle(NEEDS_A_WHAT_IF);
        let solver = LogicSolver::default();
        assert_eq!(solver.instances(&puzzle, puzzle.givens()), Ok(vec![]));
        assert!(
            solver
                .next_step(&puzzle, puzzle.givens())
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn steps_that_end_on_a_wrong_board_give_no_solution() {
        // The sign asks for a third paper in the last row.
        let puzzle = puzzle(
            "
            +---------+
            | R R P P |
            |         |
            | P P R R |
            |         |
            | R P R P |
            |         |
            | P R P=. |
            +---------+",
        );
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();

        assert_eq!((result.solution, result.difficulty), (None, None));
        let technique = Technique::Sign;
        let actions = vec![place(3, 3, P)];
        assert!(matches!(
            &result.steps[..],
            [step] if step.technique == technique && step.actions == actions
        ));
        assert_eq!(solver.solvable(&puzzle), Ok(false));
    }

    #[test]
    fn the_solver_stops_at_the_tier_of_its_configuration() {
        let puzzle = puzzle(
            "
            +-------------+
            | R .=. . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let step = Step {
            technique: Technique::EqualPairCapped,
            actions: vec![place(0, 1, P), place(0, 2, P)],
            reason: Reason::EqualPairCapped {
                line: Line::Row(0),
                edge: Edge::new(Cell::new(0, 1), Dir::Right),
                cap: Cell::new(0, 0),
                hand: R,
            },
        };

        let solver = LogicSolver::default();
        assert_eq!(solver.config(), LogicConfig::default());
        assert_eq!(
            solver.next_step(&puzzle, puzzle.givens()),
            Ok(Some(step.clone()))
        );
        // Both solvers get stuck, the one with every technique a step later.
        let result = solver.solve_with_difficulty(&puzzle).unwrap();
        assert_eq!((result.solution, result.difficulty), (None, None));
        assert_eq!(result.steps.first(), Some(&step));

        let easy = easy_solver();
        assert_eq!(easy.config().max_tier, Difficulty::Easy);
        assert_eq!(easy.next_step(&puzzle, puzzle.givens()), Ok(None));
        assert_eq!(easy.solve_with_difficulty(&puzzle).unwrap().steps, []);
    }

    #[test]
    fn the_difficulty_is_the_highest_tier_of_the_steps() {
        // The equal pair of the first row needs its cap; everything else
        // is easy.
        let puzzle = puzzle(
            "
            +---------+
            | R .=. . |
            |         |
            | . . . . |
            |         |
            | P R P R |
            |         |
            | R P R P |
            +---------+",
        );
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();

        assert!(result.solution.is_some());
        assert_eq!(result.difficulty, Some(Difficulty::Medium));
        let tiers: Vec<Difficulty> = result
            .steps
            .iter()
            .map(|step| step.technique.difficulty())
            .collect();
        assert_eq!(tiers.iter().max(), Some(&Difficulty::Medium));
        assert!(tiers.contains(&Difficulty::Easy));
        assert_eq!(solver.solvable(&puzzle), Ok(true));
        assert_eq!(easy_solver().solvable(&puzzle), Ok(false));
    }

    #[test]
    fn a_balanced_block_is_hard() {
        let puzzle = puzzle(
            "
            +-------------+
            | . .=. . R . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let step = Step {
            technique: Technique::BalancedBlock,
            actions: vec![place(0, 5, P)],
            reason: Reason::BalancedBlock {
                line: Line::Row(0),
                blocks: vec![Edge::new(Cell::new(0, 1), Dir::Right)],
                pairs: vec![],
                hand: R,
                cells: vec![Cell::new(0, 4)],
            },
        };
        let solver = LogicSolver::default();
        assert_eq!(solver.next_step(&puzzle, puzzle.givens()), Ok(Some(step)));

        // No cheaper technique has anything to say about the board.
        let medium = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Medium,
            ..LogicConfig::default()
        });
        assert_eq!(medium.next_step(&puzzle, puzzle.givens()), Ok(None));
        assert_eq!(Technique::BalancedBlock.difficulty(), Difficulty::Hard);
    }

    #[test]
    fn a_line_enumeration_is_hard_and_lists_no_more_than_the_cap() {
        // The second row has three completions, R P P R P P R R,
        // R P R R P R P P and R R P R P R P P, and the fifth cell holds a
        // paper in all of them.
        let puzzle = puzzle(
            "
            +-----------------+
            | . . . . . . . . |
            |                 |
            | R . . R . . .=. |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        let hard = |max_completions| {
            LogicSolver::new(LogicConfig {
                max_tier: Difficulty::Hard,
                max_completions,
                ..LogicConfig::default()
            })
        };

        let step = hard(3).next_step(&puzzle, puzzle.givens()).unwrap();
        let step = step.expect("the row has few enough completions");
        assert_eq!(step.technique, Technique::LineEnumeration);
        assert_eq!(step.technique.difficulty(), Difficulty::Hard);
        assert_eq!(step.actions, [place(1, 4, P)]);
        let Reason::LineEnumeration {
            line,
            total,
            completions,
        } = &step.reason
        else {
            panic!("{step:?}");
        };
        assert_eq!((*line, *total, completions.len()), (Line::Row(1), 3, 3));
        assert_eq!(LogicConfig::default().max_completions, 3);

        // One completion less in the cap, and the row is too much to list.
        assert_eq!(hard(2).next_step(&puzzle, puzzle.givens()), Ok(None));
        // No cheaper technique has anything to say about the board.
        let medium = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Medium,
            ..LogicConfig::default()
        });
        assert_eq!(medium.next_step(&puzzle, puzzle.givens()), Ok(None));
    }

    /// A board on which no technique of a single line has anything to say.
    /// A paper in the fifth cell of the second row fills the row, the signs
    /// copy its two rocks into the first row, and three rocks are in a row
    /// there.
    const NEEDS_A_WHAT_IF: &str = "
        +-------------+
        | . . . R . . |
        |   = =       |
        | P . . P . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";

    /// The what-if of [`NEEDS_A_WHAT_IF`] as a step of `technique`.
    fn what_if(technique: Technique) -> Step {
        let cell = Cell::new;
        let implication = |round, action, reason| Implication {
            round,
            action,
            reason,
        };
        // The two papers at the end of the row make the third cell a rock
        // as well, but the full row gives both rocks of the chain, and the
        // chain takes one deduction for the two.
        let full = Reason::QuotaFull {
            line: Line::Row(1),
            hand: P,
            cells: vec![cell(1, 0), cell(1, 3), cell(1, 4)],
        };
        let copy = |col| Reason::Sign {
            edge: Edge::new(cell(0, col), Dir::Down),
            sign: Sign::Same,
            from: cell(1, col),
            hand: R,
        };
        Step {
            technique,
            actions: vec![place(1, 4, R)],
            reason: Reason::WhatIf {
                cell: cell(1, 4),
                assumed: P,
                chain: vec![
                    implication(1, place(1, 1, R), full.clone()),
                    implication(1, place(1, 2, R), full),
                    implication(2, place(0, 1, R), copy(1)),
                    implication(2, place(0, 2, R), copy(2)),
                ],
                contradiction: Contradiction::Rule {
                    violation: Violation::Triple {
                        line: Line::Row(0),
                        start: 1,
                        hand: R,
                    },
                },
            },
        }
    }

    /// The solver with the given limits.
    fn limited(max_tier: Difficulty, short_chain: u8, long_chain: Option<u8>) -> LogicSolver {
        LogicSolver::new(LogicConfig {
            max_tier,
            short_chain,
            long_chain,
            ..LogicConfig::default()
        })
    }

    #[test]
    fn the_length_of_its_chain_decides_which_technique_a_what_if_is() {
        let puzzle = puzzle(NEEDS_A_WHAT_IF);
        let next = |solver: LogicSolver| solver.next_step(&puzzle, puzzle.givens()).unwrap();
        let short = what_if(Technique::WhatIfShort);
        let long = what_if(Technique::WhatIfLong);
        // The chain fills four cells in three deductions, and the
        // deductions count: it is short by default.
        let Reason::WhatIf { chain, .. } = &short.reason else {
            panic!("the reason of a what-if");
        };
        assert_eq!((chain.len(), deductions(chain).count()), (4, 3));
        assert_eq!(next(LogicSolver::default()), Some(short.clone()));
        assert_eq!(
            next(limited(Difficulty::Master, 3, Some(3))),
            Some(short.clone())
        );
        assert_eq!(
            next(limited(Difficulty::Master, 2, Some(12))),
            Some(long.clone())
        );
        assert_eq!(
            next(limited(Difficulty::Master, 0, Some(3))),
            Some(long.clone())
        );
        // No chain of the board is shorter, so a lower limit leaves
        // nothing.
        assert_eq!(next(limited(Difficulty::Master, 2, Some(2))), None);
        assert_eq!(next(limited(Difficulty::Master, 0, Some(0))), None);

        // The larger limit counts, whichever it is.
        assert_eq!(
            next(limited(Difficulty::Master, 3, Some(0))),
            Some(short.clone())
        );

        // Without a limit on the long chain only the technique is left to
        // decide.
        assert_eq!(next(limited(Difficulty::Master, 3, None)), Some(short));
        assert_eq!(next(limited(Difficulty::Master, 2, None)), Some(long));

        // Both are of the tier master, so below it the limits do not matter.
        for max_tier in [Difficulty::Expert, Difficulty::Hard] {
            for (short_chain, long_chain) in [(4, None), (3, Some(0)), (u8::MAX, Some(u8::MAX))] {
                assert_eq!(next(limited(max_tier, short_chain, long_chain)), None);
            }
        }
    }

    #[test]
    fn a_what_if_may_be_as_long_as_the_larger_limit_or_have_any_length() {
        let longest = |solver: LogicSolver| solver.config().longest_chain();
        assert_eq!(longest(LogicSolver::default()), Some(usize::MAX));
        assert_eq!(longest(limited(Difficulty::Master, 4, Some(12))), Some(12));
        assert_eq!(longest(limited(Difficulty::Master, 4, Some(3))), Some(4));
        assert_eq!(longest(limited(Difficulty::Expert, 4, None)), None);
    }

    #[test]
    fn a_what_if_is_a_step_like_any_other() {
        let puzzle = puzzle(NEEDS_A_WHAT_IF);
        let solver = LogicSolver::default();
        let result = solver.solve_with_difficulty(&puzzle).unwrap();
        assert_eq!(result.steps.first(), Some(&what_if(Technique::WhatIfShort)));

        // The steps after it start from the board with its hand.
        let mut placed = puzzle.givens().clone();
        for step in &result.steps {
            assert_eq!(solver.next_step(&puzzle, &placed), Ok(Some(step.clone())));
            apply(&mut placed, step);
        }
        assert_eq!(placed.get(Cell::new(1, 4)), Some(R));
        assert_eq!(solver.next_step(&puzzle, &placed), Ok(None));
        // The board has many solutions, so the solver stops short of one.
        assert!(result.steps.len() > 1);
        assert_eq!((result.solution, result.difficulty), (None, None));
        assert_eq!(solver.solvable(&puzzle), Ok(false));
    }

    #[test]
    fn a_cheaper_technique_comes_before_an_earlier_line() {
        let puzzle = puzzle(
            "
            +---------+
            | R . R . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . P P . |
            +---------+",
        );
        let step = LogicSolver::default()
            .next_step(&puzzle, puzzle.givens())
            .unwrap()
            .expect("the board has a pair and a sandwich");
        assert_eq!(step.technique, Technique::Pair);
        assert_eq!(step.actions, [place(3, 0, R), place(3, 3, R)]);
    }
}
