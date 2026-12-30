//! Hints: what a player who is in the middle of a puzzle should look at
//! next.

use std::fmt;

use guchopa_core::{Board, Cell, Hands, Puzzle};

use super::step::Step;
use super::{LogicSolver, Unsupported, three};
use crate::exact::{ExactSolver, Uniqueness};

/// What [`LogicSolver::hint`] tells a player about a board.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Hint {
    /// Some filled cells do not hold the hand of the solution. No step is
    /// looked for on such a board, because it could conclude anything.
    Mistakes {
        /// The cells that hold a wrong hand, in row-major order. There is
        /// at least one.
        cells: Vec<Cell>,
    },
    /// The step that the solver takes first on the board. In the three-hand
    /// game it can also be the what-if that the look of last resort has found,
    /// on a board on which the solver has no step; [`LogicSolver::hint`] says
    /// what that is.
    ///
    /// In the three-hand game a step can rule hands out without filling a
    /// cell. A step that does nothing else and that the notes of the board
    /// show already is not repeated.
    Step(Step),
    /// Every cell is filled and the board is the solution.
    Solved,
    /// No technique that the solver may use applies to the board, and in the
    /// three-hand game the look of last resort has found nothing either;
    /// [`LogicSolver::hint`] says what that is. This happens with a solver
    /// whose configuration allows less than the default one, and on boards
    /// that take more than one assumption at a time. Every puzzle with one
    /// solution that the solver does not rate has such a board. A puzzle with
    /// a rating can have one as well, once the player has filled cells that
    /// the solver would have come to later. With the default configuration
    /// such boards of generated puzzles are known in the three-hand game, and
    /// all of them lack notes that the hints up to there would have left.
    Stuck,
}

/// Why [`LogicSolver::hint`] has no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HintError {
    /// The puzzle belongs to a game that the solver gives no hints for. It
    /// gives hints for both games of today.
    Unsupported(Unsupported),
    /// The board is not a board of the puzzle.
    InvalidBoard(InvalidBoard),
    /// The puzzle contradicts itself: no board solves it.
    NoSolution,
    /// The puzzle has more than one solution, so that a cell may be right
    /// with more than one hand.
    NotUnique,
}

impl fmt::Display for HintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HintError::Unsupported(unsupported) => unsupported.fmt(f),
            HintError::InvalidBoard(invalid) => invalid.fmt(f),
            HintError::NoSolution => f.write_str("the puzzle has no solution"),
            HintError::NotUnique => f.write_str("the puzzle has more than one solution"),
        }
    }
}

impl std::error::Error for HintError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HintError::Unsupported(unsupported) => Some(unsupported),
            HintError::InvalidBoard(invalid) => Some(invalid),
            HintError::NoSolution | HintError::NotUnique => None,
        }
    }
}

impl From<Unsupported> for HintError {
    fn from(unsupported: Unsupported) -> HintError {
        HintError::Unsupported(unsupported)
    }
}

impl From<InvalidBoard> for HintError {
    fn from(invalid: InvalidBoard) -> HintError {
        HintError::InvalidBoard(invalid)
    }
}

/// Why a board is not a board of a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvalidBoard {
    /// The board and the puzzle differ in size.
    Size {
        /// The size of the board.
        board: u8,
        /// The size of the puzzle.
        puzzle: u8,
    },
    /// The board does not hold a given of the puzzle: the cell is empty or
    /// holds another hand. A board shows the givens together with the
    /// entries of the player, who cannot change a given.
    Given {
        /// The first such cell in row-major order.
        cell: Cell,
    },
}

impl fmt::Display for InvalidBoard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            InvalidBoard::Size { board, puzzle } => write!(
                f,
                "the board has {board} rows and columns, but the puzzle has {puzzle}"
            ),
            // People count rows and columns from 1.
            InvalidBoard::Given { cell } => write!(
                f,
                "the board does not hold the given hand of the puzzle in row {}, column {}",
                usize::from(cell.row) + 1,
                usize::from(cell.col) + 1
            ),
        }
    }
}

impl std::error::Error for InvalidBoard {}

impl LogicSolver {
    /// What a player should do next on `board`, a board of `puzzle` in
    /// progress: the givens together with the entries of the player.
    ///
    /// The answer is found in this order:
    ///
    /// 1. The exact solver solves the puzzle, which has to have exactly one
    ///    solution.
    /// 2. If filled cells of the board differ from the solution, the hint
    ///    is [`Hint::Mistakes`] with these cells.
    /// 3. If the board is full, the hint is [`Hint::Solved`].
    /// 4. Otherwise the hint is the step that the solver takes first when
    ///    every filled cell of the board is known, as
    ///    [`LogicSolver::next_step`] returns it. With three hands the notes of
    ///    the board count as well, as told below.
    /// 5. If there is no such step, a solver that may use a what-if takes a
    ///    look of last resort in the three-hand game, which can find one more
    ///    what-if. It is told below, too.
    /// 6. If there is still nothing, the hint is [`Hint::Stuck`].
    ///
    /// Nothing is ever concluded from the notes of the board, and they are
    /// never a mistake: they tell what the player thinks. With two hands
    /// they are not read at all, and the step is found on the filled cells
    /// alone.
    ///
    /// # Hints and the rating of the puzzle
    ///
    /// The rating of a puzzle speaks of the order in which the solver fills
    /// the board. A player who only follows the hints keeps to that order and
    /// gets no hint that is harder than the rating. Entries of the player that
    /// the solver would have made later lead to boards that are not on its way,
    /// and there the rating is no promise about the hints, in either game:
    ///
    /// - On a puzzle that is rated easy, medium, hard or expert, no hint of a
    ///   higher tier than the rating is known. The tests look for one in many
    ///   games with such entries and find none, which is no proof that there
    ///   is none.
    /// - Master is the last tier, so no hint is above that rating by its tier.
    ///   A hint on a master puzzle can still be a what-if with a longer chain
    ///   than any step on the way of the solver has: the chain of a what-if
    ///   can grow when more cells are known.
    ///
    /// There may also be no hint at all on such a board, as
    /// [`Hint::Stuck`] tells.
    ///
    /// # Notes with three hands
    ///
    /// In the three-hand game a step can rule a hand out without filling the
    /// cell, and the filled cells do not tell whether the player knows that
    /// already. The notes do. A note is the set of hands that the player still
    /// holds possible in an empty cell, and it *shows* the elimination of
    /// every hand that it does not hold; an empty note shows nothing. The
    /// solver finds its eliminations itself, and the notes only decide which
    /// of them the player has:
    ///
    /// - Those of [`LogicSolver::solve_with_difficulty`] on the way from the
    ///   givens that the notes show are in force from the start.
    /// - A step all of whose actions are eliminations that the notes show is
    ///   applied and not returned, and the solver looks for the next one. A
    ///   step of which the notes show only a part is returned as a whole.
    ///
    /// So an [`Exclusion::Noted`](super::Exclusion::Noted) in a hint speaks of
    /// a hand that the note of its cell does not hold. In a game in which
    /// the player follows every hint, and takes the hand of an elimination
    /// out of the note of the cell, the hints are the steps of
    /// [`LogicSolver::solve_with_difficulty`] one by one, and none is harder
    /// than the rating. An empty note, or one that would become empty, then
    /// has to be set to the two other hands.
    ///
    /// A note is read in these two places and nowhere else. After an entry of
    /// the player, and on a puzzle without a rating once the way from the
    /// givens has ended, a hint can be found on a board that this way does
    /// not pass, and it can rule a hand out that no step of the way rules
    /// out. When the solver finds another step first on a later board, the
    /// note of that elimination is not read, and the hint can be harder than
    /// the notes would allow.
    ///
    /// # A look of last resort with three hands
    ///
    /// The solver keeps a table of the hands that the filled cells, the signs
    /// and the eliminations that are in force rule out in the empty cells of a
    /// board, each with the number of signs that one has to look through to see
    /// it. No step says once more what the table has, and a technique uses only
    /// what is near enough for it. So a hand that a step has ruled out on the
    /// way from the givens can be in the table already on a board on which the
    /// player has filled another cell. No step says it there, and a later
    /// what-if that needs it can be out of reach. This is how a player can come
    /// from a puzzle that the solver solves to a board on which it has no step.
    ///
    /// There, and only there, the hint is looked for once more. The solver
    /// goes through the puzzle from its givens again, as
    /// [`LogicSolver::solve_with_difficulty`] does, and the look takes the
    /// eliminations of these steps in their order. It considers those whose
    /// hand the board rules out in the cell only by a look through a sign at
    /// an empty neighbour, or through several: not directly, which is by a
    /// note of the cell, by a row or a column that holds the hand as often as
    /// it may, by two filled cells with which it would make three in a row, or
    /// by a filled neighbour with that hand across an `x`. The first one of
    /// them that also leads to a contradiction when the hand is assumed on the
    /// board is the hint. It is a step of
    /// [`Technique::WhatIfShort`](super::Technique::WhatIfShort) or
    /// [`Technique::WhatIfLong`](super::Technique::WhatIfLong), by its length,
    /// and its one action is to rule this hand out. The chain uses the
    /// techniques and ends in the contradictions of every other what-if, and
    /// it is the shortest that the solver finds for this hand. Once the player
    /// has written it down, the solver has the elimination from the start, as
    /// told above.
    ///
    /// The configuration holds here as everywhere. A solver whose
    /// [`max_tier`](super::LogicConfig::max_tier) is below master takes no
    /// such look, a limit on the length of a chain
    /// ([`long_chain`](super::LogicConfig::long_chain)) holds for this what-if
    /// as for any other, and the way from the givens is that of the solver
    /// with the same configuration.
    ///
    /// Such a hint says nothing that is wrong, but the look need not find one.
    /// Boards of puzzles with a rating are known on which it does not: their
    /// entries are right, and they lack notes that a game of hints would have
    /// left. On a puzzle that the solver does not solve, the look leads no
    /// further than the solver gets on its way.
    ///
    /// Neither the first step of the solver nor the rating of a puzzle knows
    /// of this look: where [`LogicSolver::next_step_with_marks`] returns
    /// nothing, a hint may still be there.
    ///
    /// # Errors
    ///
    /// Returns [`HintError::InvalidBoard`] for a board of another size or
    /// one that does not hold every given of the puzzle, and
    /// [`HintError::NoSolution`] or [`HintError::NotUnique`] for a puzzle
    /// that does not have exactly one solution. They are checked in this
    /// order.
    pub fn hint(&self, puzzle: &Puzzle, board: &Board) -> Result<Hint, HintError> {
        check_board(puzzle, board)?;
        let solution = match ExactSolver::new().uniqueness(puzzle) {
            Uniqueness::Unique(solution) => solution,
            Uniqueness::NoSolution => return Err(HintError::NoSolution),
            Uniqueness::Multiple => return Err(HintError::NotUnique),
        };
        let cells = board.cells();
        let wrong = cells
            .filled()
            .filter(|&(cell, hand)| hand != solution.get(cell));
        let wrong: Vec<Cell> = wrong.map(|(cell, _)| cell).collect();
        if !wrong.is_empty() {
            return Ok(Hint::Mistakes { cells: wrong });
        }
        if cells.is_full() {
            return Ok(Hint::Solved);
        }
        // Every filled cell holds a hand of the solution, so none of them
        // is a hand that is not in play.
        let step = match puzzle.rules().hands {
            Hands::Two => self.step_on(puzzle, cells),
            Hands::Three => three::hint::step(puzzle, board, &self.config),
        };
        Ok(step.map_or(Hint::Stuck, Hint::Step))
    }
}

/// Checks that `board` is a board of `puzzle`: of its size and with its
/// givens.
fn check_board(puzzle: &Puzzle, board: &Board) -> Result<(), InvalidBoard> {
    if board.size() != puzzle.size() {
        return Err(InvalidBoard::Size {
            board: board.size(),
            puzzle: puzzle.size(),
        });
    }
    let mut givens = puzzle.givens().filled();
    match givens.find(|&(cell, hand)| board.get(cell) != Some(hand)) {
        Some((cell, _)) => Err(InvalidBoard::Given { cell }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Dir, Edge, Grid, Hand, HandSet, Hands, Rules, Sign, Signs};

    use super::super::verify::verify_step;
    use super::super::{Action, Difficulty, LogicConfig, Reason, Technique, deductions};
    use super::*;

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

    /// The solution of [`SMALL`].
    const SMALL_SOLUTION: [[Hand; 4]; 4] = [[R, R, P, P], [P, R, P, R], [R, P, R, P], [P, P, R, R]];

    fn puzzle(text: &str) -> Puzzle {
        text.parse().expect("the text draws a puzzle")
    }

    /// The board of `puzzle` before the first entry.
    fn start(puzzle: &Puzzle) -> Board {
        Board::new(puzzle.givens().clone())
    }

    /// The board of [`SMALL`] with the hands of its solution in `cells`
    /// next to the givens.
    fn entered(cells: &[(u8, u8)]) -> Board {
        let mut board = start(&puzzle(SMALL));
        for &(row, col) in cells {
            let hand = SMALL_SOLUTION[usize::from(row)][usize::from(col)];
            board.set(Cell::new(row, col), Some(hand));
        }
        board
    }

    /// The step that the solver takes first on the givens of [`SMALL`].
    fn first_step() -> Step {
        Step {
            technique: Technique::Sign,
            actions: vec![Action::Place {
                cell: Cell::new(1, 0),
                hand: P,
            }],
            reason: Reason::Sign {
                edge: Edge::new(Cell::new(1, 0), Dir::Right),
                sign: Sign::Differ,
                from: Cell::new(1, 1),
                hand: R,
            },
        }
    }

    #[test]
    fn the_hint_on_the_givens_is_the_first_step_of_the_solver() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        let hint = solver.hint(&puzzle, &start(&puzzle));
        assert_eq!(hint, Ok(Hint::Step(first_step())));
        let steps = solver.solve_with_difficulty(&puzzle).unwrap().steps;
        assert_eq!(hint, Ok(Hint::Step(steps[0].clone())));
    }

    #[test]
    fn the_hint_follows_the_entries_of_the_player() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        // The player has filled the cell of the first hint and one that the
        // solver comes to much later.
        let board = entered(&[(1, 0), (2, 2)]);
        let hint = solver.hint(&puzzle, &board).unwrap();
        assert_eq!(
            Some(&hint),
            solver
                .next_step(&puzzle, board.cells())
                .unwrap()
                .map(Hint::Step)
                .as_ref()
        );
        let Hint::Step(step) = hint else {
            panic!("the board has a step: {hint:?}");
        };
        assert_ne!(step, first_step());
        for action in &step.actions {
            let cell = action.cell();
            assert_eq!(board.get(cell), None, "{step:?}");
            let solved = SMALL_SOLUTION[usize::from(cell.row)][usize::from(cell.col)];
            assert_eq!(action.hand(), solved, "{step:?}");
        }
    }

    #[test]
    fn wrong_entries_are_listed_in_row_major_order_before_any_step() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        let mut board = entered(&[(0, 0), (2, 1)]);
        // Three wrong entries, entered from the bottom up.
        for (row, col) in [(3, 2), (1, 3), (1, 0)] {
            let solved = SMALL_SOLUTION[usize::from(row)][usize::from(col)];
            let wrong = if solved == R { P } else { R };
            board.set(Cell::new(row, col), Some(wrong));
        }
        let cells = vec![Cell::new(1, 0), Cell::new(1, 3), Cell::new(3, 2)];
        assert_eq!(solver.hint(&puzzle, &board), Ok(Hint::Mistakes { cells }));

        // One wrong entry on an otherwise full board is still a mistake.
        let all: Vec<(u8, u8)> = Cell::all(4).map(|cell| (cell.row, cell.col)).collect();
        let mut full = entered(&all);
        full.set(Cell::new(2, 3), Some(R));
        let cells = vec![Cell::new(2, 3)];
        assert_eq!(solver.hint(&puzzle, &full), Ok(Hint::Mistakes { cells }));
    }

    #[test]
    fn a_wrong_entry_need_not_break_a_rule() {
        let puzzle = puzzle(SMALL);
        // A rock in the last cell of the first row breaks nothing that the
        // board shows, but the solution has a paper there.
        let mut board = start(&puzzle);
        board.set(Cell::new(0, 3), Some(R));
        assert_eq!(guchopa_core::violations(&puzzle, board.cells()), []);
        let cells = vec![Cell::new(0, 3)];
        let hint = LogicSolver::default().hint(&puzzle, &board);
        assert_eq!(hint, Ok(Hint::Mistakes { cells }));
    }

    #[test]
    fn a_hand_that_is_not_in_play_is_a_mistake() {
        let puzzle = puzzle(SMALL);
        let mut board = start(&puzzle);
        board.set(Cell::new(2, 2), Some(S));
        let cells = vec![Cell::new(2, 2)];
        let hint = LogicSolver::default().hint(&puzzle, &board);
        assert_eq!(hint, Ok(Hint::Mistakes { cells }));
    }

    #[test]
    fn the_full_board_of_the_solution_is_solved() {
        let puzzle = puzzle(SMALL);
        let all: Vec<(u8, u8)> = Cell::all(4).map(|cell| (cell.row, cell.col)).collect();
        let hint = LogicSolver::default().hint(&puzzle, &entered(&all));
        assert_eq!(hint, Ok(Hint::Solved));

        // A puzzle that gives every cell is solved from the start.
        let full = Puzzle::new(puzzle.rules(), entered(&all).cells().clone(), Signs::new(4));
        let full = full.unwrap();
        let hint = LogicSolver::default().hint(&full, &start(&full));
        assert_eq!(hint, Ok(Hint::Solved));
    }

    #[test]
    fn notes_do_not_change_the_hint() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        let plain = entered(&[(1, 0)]);
        let expected = solver.hint(&puzzle, &plain).unwrap();
        assert!(matches!(expected, Hint::Step(_)));

        // Notes of every kind: the right hand, the wrong hand, both and a
        // hand that is not in play, also on the cells of the step.
        let notes = [
            HandSet::only(R),
            HandSet::only(P),
            HandSet::full(Hands::Two),
            HandSet::only(S),
        ];
        for shift in 0..notes.len() {
            let mut board = plain.clone();
            for (index, cell) in Cell::all(4).enumerate() {
                board.set_note(cell, notes[(index + shift) % notes.len()]);
            }
            assert_eq!(solver.hint(&puzzle, &board).as_ref(), Ok(&expected));
        }
    }

    #[test]
    fn a_solver_without_the_technique_is_stuck() {
        // An easy step fills a cell, and then the equal pair of the first
        // row needs its cap, which is a technique of the second tier.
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
        assert_eq!(result.difficulty, Some(Difficulty::Medium));

        let easy = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Easy,
            ..LogicConfig::default()
        });
        // Follow the easy steps to the board where they end.
        let mut board = start(&puzzle);
        let mut steps = 0;
        loop {
            match easy.hint(&puzzle, &board).unwrap() {
                Hint::Step(step) => {
                    assert_eq!(step.technique.difficulty(), Difficulty::Easy);
                    for action in &step.actions {
                        board.set(action.cell(), Some(action.hand()));
                    }
                    steps += 1;
                }
                Hint::Stuck => break,
                hint => panic!("the easy steps do not solve the puzzle: {hint:?}"),
            }
        }
        assert!(0 < steps && steps < result.steps.len());
        assert!(!board.cells().is_full());
        // The solver with every technique goes on from there.
        let hint = solver.hint(&puzzle, &board).unwrap();
        assert!(
            matches!(&hint, Hint::Step(step) if step.technique.difficulty() == Difficulty::Medium),
            "{hint:?}"
        );
    }

    /// A puzzle with signs only but for one hand, rated master. Its first
    /// step is a what-if with a chain of eleven deductions.
    const LONG: &str = "
        +-------------+
        | . . . . . . |
        |             |
        | . . .=. . . |
        |             |
        | . . R . . . |
        | x         x |
        | . . . . . . |
        |             |
        | . .x. . . . |
        |   =   = x   |
        | .x. . .x. . |
        +-------------+";

    /// Another one, whose first step is a what-if with a chain of eleven
    /// deductions as well.
    const LONGER: &str = "
        +-------------+
        | . . . .=. . |
        |     =       |
        | . .x. . . . |
        |   =   x     |
        | . . . . . . |
        |         =   |
        | . . . . . . |
        |             |
        | . . . . . . |
        |       x   x |
        | P .x. . . . |
        +-------------+";

    #[test]
    fn a_hint_is_a_what_if_of_any_length() {
        let solver = LogicSolver::default();
        let config = solver.config();
        // Each puzzle with a cell that the player fills with the hand of
        // the solution, and the lengths of the chain of the first hint
        // before and after that, in deductions. The entry leaves only
        // chains of more than twelve deductions.
        let games = [
            (LONG, Cell::new(2, 4), P, 11, 13),
            (LONGER, Cell::new(4, 0), R, 11, 14),
        ];
        for (text, cell, hand, before, after) in games {
            let puzzle = puzzle(text);
            let Uniqueness::Unique(solution) = ExactSolver::new().uniqueness(&puzzle) else {
                panic!("the puzzle has one solution:\n{puzzle}");
            };
            assert_eq!(solution.get(cell), hand);
            let rated = solver.solve_with_difficulty(&puzzle).unwrap();
            assert_eq!(rated.difficulty, Some(Difficulty::Master));

            let chain_of = |step: &Step| match &step.reason {
                Reason::WhatIf { chain, .. } => deductions(chain).count(),
                reason => panic!("the step is a what-if: {reason:?}"),
            };
            let mut board = start(&puzzle);
            let Ok(Hint::Step(step)) = solver.hint(&puzzle, &board) else {
                panic!("the givens have a step:\n{puzzle}");
            };
            assert_eq!(step, rated.steps[0]);
            assert_eq!(
                (step.technique, chain_of(&step)),
                (Technique::WhatIfLong, before)
            );
            assert_eq!(verify_step(&puzzle, board.cells(), &step, &config), Ok(()));

            board.set(cell, Some(hand));
            let Ok(Hint::Step(step)) = solver.hint(&puzzle, &board) else {
                panic!("the board has a hint:\n{puzzle}");
            };
            assert_eq!(
                (step.technique, chain_of(&step)),
                (Technique::WhatIfLong, after)
            );
            let [Action::Place { cell, hand }] = step.actions[..] else {
                panic!("a what-if fills one cell: {step:?}");
            };
            assert_eq!(board.get(cell), None);
            assert_eq!(solution.get(cell), hand);
            assert_eq!(verify_step(&puzzle, board.cells(), &step, &config), Ok(()));
            // The hint is the step of the solver, and the puzzle that has
            // the entry as a given is rated with it.
            let next = solver.next_step(&puzzle, board.cells());
            assert_eq!(next, Ok(Some(step.clone())));
            let further = Puzzle::new(
                puzzle.rules(),
                board.cells().clone(),
                puzzle.signs().clone(),
            )
            .expect("the entry fits the signs");
            let rated = solver.solve_with_difficulty(&further).unwrap();
            assert_eq!(rated.difficulty, Some(Difficulty::Master));
            assert_eq!(rated.solution, Some(solution));
            assert_eq!(rated.steps[0], step);

            // A limit holds for the step, for the rating and for the hint
            // alike: where every chain is longer, there is nothing.
            let limited = |long_chain| {
                LogicSolver::new(LogicConfig {
                    long_chain: Some(long_chain),
                    ..config
                })
            };
            for limit in [12, after as u8 - 1] {
                let hasty = limited(limit);
                assert_eq!(hasty.next_step(&puzzle, board.cells()), Ok(None));
                let rated = hasty.solve_with_difficulty(&further).unwrap();
                assert_eq!((rated.difficulty, rated.steps.len()), (None, 0));
                assert_eq!(hasty.hint(&puzzle, &board), Ok(Hint::Stuck));
            }
            let just = limited(after as u8).hint(&puzzle, &board);
            assert_eq!(just, Ok(Hint::Step(step)));

            // A solver that may not follow a what-if gives no such hint.
            let expert = LogicSolver::new(LogicConfig {
                max_tier: Difficulty::Expert,
                ..config
            });
            assert_eq!(expert.hint(&puzzle, &board), Ok(Hint::Stuck));
        }
    }

    #[test]
    fn a_board_without_any_what_if_is_stuck() {
        // The puzzle has one solution, but no technique of a line applies
        // to its givens and no hand in any cell forces its way to a
        // contradiction: it takes two assumptions at once.
        let puzzle = puzzle(
            "
            +-------------+
            | . . . .x. . |
            | =           |
            | . . . P . . |
            |             |
            | . . . . .x. |
            |             |
            | . .x. . . . |
            |           = |
            | . . . . .=. |
            |             |
            | . . R . . . |
            +-------------+",
        );
        let unique = ExactSolver::new().uniqueness(&puzzle);
        assert!(matches!(unique, Uniqueness::Unique(_)), "{unique:?}");
        let solver = LogicSolver::default();
        let board = start(&puzzle);
        assert_eq!(solver.hint(&puzzle, &board), Ok(Hint::Stuck));
        assert_eq!(solver.next_step(&puzzle, board.cells()), Ok(None));
        let rated = solver.solve_with_difficulty(&puzzle).unwrap();
        assert_eq!((rated.difficulty, rated.steps.len()), (None, 0));
    }

    #[test]
    fn a_puzzle_without_a_solution_has_no_hint() {
        // The first row asks for three rocks.
        let puzzle = puzzle(
            "
            +---------+
            | R=.=. . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let hint = LogicSolver::default().hint(&puzzle, &start(&puzzle));
        assert_eq!(hint, Err(HintError::NoSolution));
    }

    #[test]
    fn a_puzzle_with_several_solutions_has_no_hint() {
        let solver = LogicSolver::default();
        let blank = Puzzle::new(Rules { hands: Hands::Two }, Grid::new(4), Signs::new(4)).unwrap();
        assert_eq!(
            solver.hint(&blank, &start(&blank)),
            Err(HintError::NotUnique)
        );

        // Also when the entries of the player leave a single solution: the
        // puzzle is what counts.
        let small = puzzle(SMALL);
        let all: Vec<(u8, u8)> = Cell::all(4).map(|cell| (cell.row, cell.col)).collect();
        let board = entered(&all);
        assert_eq!(solver.hint(&blank, &board), Err(HintError::NotUnique));
        assert_eq!(solver.hint(&small, &board), Ok(Hint::Solved));
    }

    #[test]
    fn a_board_of_another_size_is_refused() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        for size in [0, 2, 6] {
            let board = Board::new(Grid::new(size));
            let invalid = InvalidBoard::Size {
                board: size,
                puzzle: 4,
            };
            assert_eq!(
                solver.hint(&puzzle, &board),
                Err(HintError::InvalidBoard(invalid))
            );
        }
    }

    #[test]
    fn a_board_without_a_given_is_refused() {
        let puzzle = puzzle(SMALL);
        let solver = LogicSolver::default();
        let refused = |cell| Err(HintError::InvalidBoard(InvalidBoard::Given { cell }));

        // Both givens are missing; the first one is reported.
        let empty = Board::new(Grid::new(4));
        assert_eq!(solver.hint(&puzzle, &empty), refused(Cell::new(1, 1)));

        // A given with the other hand is not a mistake of the player.
        let mut changed = start(&puzzle);
        changed.set(Cell::new(3, 0), Some(R));
        assert_eq!(solver.hint(&puzzle, &changed), refused(Cell::new(3, 0)));
    }

    #[test]
    fn the_errors_are_checked_in_a_fixed_order() {
        let solver = LogicSolver::default();
        let small = Board::new(Grid::new(4));

        // A wrong board comes before a puzzle without a solution.
        let impossible = puzzle(
            "
            +---------+
            | R=.=. . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let cell = Cell::new(0, 0);
        assert_eq!(
            solver.hint(&impossible, &small),
            Err(HintError::InvalidBoard(InvalidBoard::Given { cell }))
        );
    }

    #[test]
    fn the_errors_say_what_is_wrong() {
        let rules = Rules {
            hands: Hands::Three,
        };
        let unsupported = HintError::from(Unsupported { rules });
        assert_eq!(
            unsupported.to_string(),
            "the logic solver does not support the game with 3 hands"
        );
        assert!(unsupported.source().is_some());

        let size = InvalidBoard::Size {
            board: 4,
            puzzle: 6,
        };
        assert_eq!(
            size.to_string(),
            "the board has 4 rows and columns, but the puzzle has 6"
        );
        let given = InvalidBoard::Given {
            cell: Cell::new(0, 5),
        };
        assert_eq!(
            given.to_string(),
            "the board does not hold the given hand of the puzzle in row 1, column 6"
        );
        for invalid in [size, given] {
            let error = HintError::from(invalid);
            assert_eq!(error.to_string(), invalid.to_string());
            assert!(error.source().is_some());
        }

        assert_eq!(
            HintError::NoSolution.to_string(),
            "the puzzle has no solution"
        );
        assert_eq!(
            HintError::NotUnique.to_string(),
            "the puzzle has more than one solution"
        );
        assert!(HintError::NoSolution.source().is_none());
        assert!(HintError::NotUnique.source().is_none());
    }
}
