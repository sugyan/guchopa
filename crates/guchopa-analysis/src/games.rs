//! Games of the three-hand game with hints.
//!
//! A step of this game can rule a hand out without filling a cell, and the
//! filled cells of a board do not tell whether the player knows it. The
//! solver reads that off the notes: the eliminations of its own way through
//! the puzzle that the notes show hold from the start. What this is worth
//! can only be measured against hints that start from the filled cells alone,
//! which nobody else needs. So the way to a hint is written down here once
//! more, for both, on the public parts of the solver; the tests hold the
//! first of the two to [`LogicSolver::hint`].
//!
//! Where the way to a hint leads to no step, [`LogicSolver::hint`] takes a look
//! of last resort, which can still find a what-if. That look is not written
//! down again: a game with the hints of the solver asks for the hint itself
//! there, and a game that starts from the filled cells alone ends.

use guchopa_core::{Board, Cell, Hand, Puzzle, Solution};
use guchopa_generator::{Draw, GameRng};
use guchopa_solver::logic::{Action, Hint, LogicSolver, Marks, Step};

use crate::profile::Position;

/// The shares of the turns, in percent, on which a player makes a move
/// without a hint.
pub const ENTRIES: [u32; 3] = [5, 15, 30];

/// What is known of a board besides its filled cells when a hint is looked
/// for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// The eliminations of the solver's way through the puzzle that the
    /// notes show, as in a hint of the solver.
    Notes,
    /// Nothing.
    Cells,
}

/// What became of some games.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Followed {
    /// The games.
    pub games: u64,
    /// The hints on all games together.
    pub hints: u64,
    /// The games whose hints are the steps of the rating one by one.
    pub on_the_path: u64,
    /// The games with a hint that is harder than the puzzle: of a higher tier
    /// than the rating.
    pub above: u64,
    /// The games with at least one hint of last resort: a what-if for a board
    /// on which the solver, with what a hint reads off the notes, has no step.
    /// [`LogicSolver::hint`] describes it.
    pub last_resort: u64,
    /// The games that ended on a board without a hint.
    pub stuck: u64,
}

impl Followed {
    /// Adds what became of other games.
    pub fn add(&mut self, other: Followed) {
        self.games += other.games;
        self.hints += other.hints;
        self.on_the_path += other.on_the_path;
        self.above += other.above;
        self.last_resort += other.last_resort;
        self.stuck += other.stuck;
    }
}

/// Plays a puzzle that the solver rates with hints alone.
///
/// # Panics
///
/// Panics if the solver does not rate the puzzle.
pub fn follow(puzzle: &Puzzle, start: Start) -> Followed {
    Way::through(puzzle).play(start, |_| None)
}

/// Plays a puzzle that the solver rates `games` times with the hints of the
/// solver, and on `percent` of the turns the player fills an empty cell with
/// the right hand in place of asking for one. The turns and the cells are
/// drawn from the random numbers of `u64::MAX - seed`.
///
/// # Panics
///
/// Panics if the solver does not rate the puzzle.
pub fn follow_with_entries(puzzle: &Puzzle, percent: u32, games: u64, seed: u64) -> Followed {
    let way = Way::through(puzzle);
    let mut rng = GameRng::new(u64::MAX - seed);
    let mut followed = Followed::default();
    for _ in 0..games {
        followed.add(way.play(Start::Notes, |board| {
            if rng.below(100) >= percent {
                return None;
            }
            let empty = empty_cells(board);
            let count = u32::try_from(empty.len()).expect("a board has few cells");
            Some(empty[rng.below(count) as usize])
        }));
    }
    followed
}

/// The way of the solver through a puzzle.
struct Way<'a> {
    puzzle: &'a Puzzle,
    steps: Vec<Step>,
    solution: Solution,
    /// The solver of the rating, which is that of a hint as well.
    solver: LogicSolver,
}

impl Way<'_> {
    fn through(puzzle: &Puzzle) -> Way<'_> {
        let solver = LogicSolver::default();
        let result = solver
            .solve_with_difficulty(puzzle)
            .expect("the solver knows both games");
        Way {
            puzzle,
            steps: result.steps,
            solution: result.solution.expect("the solver rates the puzzle"),
            solver,
        }
    }

    /// Plays the puzzle until the board is full or there is no hint for it.
    /// Before every hint, `entry` may name an empty cell that the player fills
    /// instead.
    fn play(&self, start: Start, mut entry: impl FnMut(&Board) -> Option<Cell>) -> Followed {
        let tier = |step: &Step| step.technique.difficulty();
        let rating = self.steps.iter().map(tier).max();
        let mut board = Board::new(self.puzzle.givens().clone());
        let mut hints = Vec::new();
        let mut is_above = false;
        let mut is_last_resort = false;
        let mut is_stuck = false;
        let mut before = None;
        while !board.cells().is_full() {
            // A game whose turns change nothing, or take back what others did,
            // could go on for ever.
            let now = Some(progress(&board));
            assert!(
                before < now,
                "the last turn changed nothing or took something back: {board:?}"
            );
            before = now;
            if let Some(cell) = entry(&board) {
                board.set(cell, Some(self.solution.get(cell)));
                continue;
            }
            let mut hint = self.step(&board, start);
            if hint.is_none() && start == Start::Notes {
                hint = self.last_resort(&board);
                is_last_resort |= hint.is_some();
            }
            let Some(step) = hint else {
                is_stuck = true;
                break;
            };
            accept(&mut board, &step);
            is_above |= Some(tier(&step)) > rating;
            hints.push(step);
        }
        Followed {
            games: 1,
            hints: hints.len() as u64,
            on_the_path: u64::from(hints == self.steps),
            above: u64::from(is_above),
            last_resort: u64::from(is_last_resort),
            stuck: u64::from(is_stuck),
        }
    }

    /// The hint for a board without a wrong hand where it is a step of the
    /// solver, or `None` where the solver, with what `start` says is known,
    /// has no step but those that the notes show already.
    fn step(&self, board: &Board, start: Start) -> Option<Step> {
        let mut marks = Marks::new(self.puzzle.size());
        if start == Start::Notes {
            for action in self.steps.iter().flat_map(|step| &step.actions) {
                if shows(board, action) {
                    marks.insert(action.cell(), action.hand());
                }
            }
        }
        loop {
            let position = Position::with(self.puzzle, board.cells().clone(), marks.clone());
            let step = position.next_step(&self.solver)?;
            // What the player has already is no hint.
            if !step.actions.iter().all(|action| shows(board, action)) {
                return Some(step);
            }
            // The step rules out a hand that is not marked yet, so this ends.
            let before = marks.iter().count();
            marks.record(&step);
            assert!(marks.iter().count() > before, "no new mark: {step:?}");
        }
    }

    /// The hint of last resort for a board without a wrong hand on which the
    /// solver, with what a hint reads off the notes, has no step, if there is
    /// one.
    fn last_resort(&self, board: &Board) -> Option<Step> {
        let hint = self.solver.hint(self.puzzle, board);
        match hint.expect("a board of a puzzle with one solution") {
            Hint::Step(step) => Some(step),
            _ => None,
        }
    }
}

/// The cells of a board that nobody has filled.
fn empty_cells(board: &Board) -> Vec<Cell> {
    let cells = Cell::all(board.size());
    cells.filter(|&cell| board.get(cell).is_none()).collect()
}

/// How far a game has come: three for every filled cell of the board, and for
/// every empty one the number of hands that its note rules out. These are two
/// at most, because a note that rules a hand out holds another one.
///
/// Every turn fills an empty cell or notes at least one more hand that is
/// ruled out in one, and none takes anything back. So a game has at most three
/// turns for each cell that is empty at the start.
fn progress(board: &Board) -> usize {
    let of_cell = |cell| {
        let is_ruled_out = |&hand: &Hand| shows(board, &Action::Eliminate { cell, hand });
        match board.get(cell) {
            Some(_) => 3,
            None => Hand::ALL.into_iter().filter(is_ruled_out).count(),
        }
    };
    Cell::all(board.size()).map(of_cell).sum()
}

/// Whether the notes of a board show an elimination: the note of the cell,
/// which is empty, holds other hands and not this one.
fn shows(board: &Board, action: &Action) -> bool {
    match *action {
        Action::Place { .. } => false,
        Action::Eliminate { cell, hand } => {
            let note = board.note(cell);
            board.get(cell).is_none() && !note.is_empty() && !note.contains(hand)
        }
    }
}

/// Does what a player does with a hint: a hand goes into its cell, and one
/// that is ruled out leaves the note of the cell. A note that is empty, or
/// would become empty, has the two other hands then.
fn accept(board: &mut Board, step: &Step) {
    for action in &step.actions {
        match *action {
            Action::Place { cell, hand } => board.set(cell, Some(hand)),
            Action::Eliminate { cell, hand } => {
                let mut note = board.note(cell);
                note.remove(hand);
                if note.is_empty() {
                    note = Hand::ALL
                        .into_iter()
                        .filter(|&other| other != hand)
                        .collect();
                }
                board.set_note(cell, note);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use guchopa_generator::{GeneratorParams, Style};
    use guchopa_solver::logic::{Difficulty, Technique};

    use super::*;
    use crate::making::{THREE, generated};

    /// A master puzzle of 9x9 with many signs. A player who fills the second
    /// cell of the sixth row after twelve hints comes to two boards on which
    /// the solver, with what a hint reads off the notes, has no step.
    const TWICE_WITHOUT_A_STEP: &str = "
        hands=3
        +-------------------+
        | .>. . . . .>. .<. |
        |       ^   v ^     |
        | . . . . . . . . . |
        |     ^         v   |
        | . . . . . . . . . |
        | ^ ^   =       v   |
        | .<. .>.>. . . . . |
        |   ^     ^         |
        | .=.>. . . . . . . |
        |     ^ ^     v ^   |
        | . . . . . . . . . |
        |       v   ^     ^ |
        | . . S>.>. .<.<.<. |
        |             =     |
        | . . . .=. . . . . |
        | =   ^     v       |
        | . . . .=. .<. . . |
        +-------------------+";

    /// The puzzle of a seed at 6x6 with many signs.
    fn puzzle(seed: u64, difficulty: Difficulty) -> Puzzle {
        let request = GeneratorParams {
            style: Style::SignHeavy,
            difficulty: Some(difficulty),
            ..GeneratorParams::new(THREE, 6)
        };
        let made = generated(seed, &request).expect("the request is offered");
        made.puzzle
    }

    #[test]
    fn a_hint_that_reads_the_notes_is_that_of_the_solver() {
        let solver = LogicSolver::default();
        let mut boards = 0;
        for seed in 0..12 {
            let puzzle = puzzle(seed, Difficulty::Master);
            let way = Way::through(&puzzle);
            let mut rng = GameRng::new(seed);
            for percent in ENTRIES {
                let mut board = Board::new(puzzle.givens().clone());
                while let Some(step) = way.step(&board, Start::Notes) {
                    let hint = solver.hint(&puzzle, &board);
                    assert_eq!(hint, Ok(Hint::Step(step.clone())), "seed {seed}: {board:?}");
                    boards += 1;
                    accept_a_change(&mut board, &step);
                    let last = empty_cells(&board).pop();
                    if let Some(cell) = last.filter(|_| rng.below(100) < percent) {
                        board.set(cell, Some(way.solution.get(cell)));
                    }
                }
                assert!(board.cells().is_full());
            }
        }
        assert!(boards > 500, "{boards}");
    }

    #[test]
    fn a_hint_of_last_resort_is_that_of_the_solver_and_counts_for_its_game() {
        let puzzle = TWICE_WITHOUT_A_STEP.parse();
        let puzzle: Puzzle = puzzle.expect("the text draws a puzzle");
        let way = Way::through(&puzzle);
        let mut boards = Vec::new();
        let game = way.play(Start::Notes, |board| {
            boards.push(board.clone());
            assert!(boards.len() < 100, "the game does not end");
            (boards.len() == 13).then_some(Cell::new(5, 1))
        });
        // The game has two hints of last resort and is one game with such
        // hints. It ends with the solution.
        let expected = Followed {
            games: 1,
            hints: 94,
            on_the_path: 0,
            above: 0,
            last_resort: 1,
            stuck: 0,
        };
        assert_eq!(game, expected);

        // The hints of the solver for the first boards after the entry and for
        // the last board of the game lead to the same boards.
        let solver = LogicSolver::default();
        let mut without_a_step = 0;
        for (board, next) in boards[13..23].iter().zip(&boards[14..]) {
            without_a_step += u32::from(way.step(board, Start::Notes).is_none());
            assert_eq!(&after_the_hint(&solver, &puzzle, board), next);
        }
        assert_eq!(without_a_step, 2);
        let last = boards.last().expect("the game has boards");
        let end = after_the_hint(&solver, &puzzle, last);
        assert_eq!(end.cells(), &way.solution.to_grid());

        // Another game without such a hint is counted next to it.
        let mut games = follow(&puzzle, Start::Notes);
        assert_eq!((games.last_resort, games.stuck), (0, 0));
        games.add(game);
        assert_eq!((games.games, games.last_resort, games.stuck), (2, 1, 0));
    }

    /// The board that a player has who does what the hint of `solver` for
    /// `board` says. The hint has to be a step.
    fn after_the_hint(solver: &LogicSolver, puzzle: &Puzzle, board: &Board) -> Board {
        let step = match solver.hint(puzzle, board) {
            Ok(Hint::Step(step)) => step,
            hint => panic!("{hint:?}: {board:?}"),
        };
        let mut next = board.clone();
        accept_a_change(&mut next, &step);
        next
    }

    /// Does what a hint says, which has to bring the game further, as every
    /// turn does: a test that plays on might never end otherwise.
    fn accept_a_change(board: &mut Board, step: &Step) {
        let before = progress(board);
        accept(board, step);
        assert!(progress(board) > before, "no progress: {step:?}");
    }

    #[test]
    fn a_game_from_the_filled_cells_alone_has_no_hint_of_last_resort() {
        let puzzle = TWICE_WITHOUT_A_STEP.parse();
        let puzzle: Puzzle = puzzle.expect("the text draws a puzzle");
        let game = follow(&puzzle, Start::Cells);
        assert_eq!((game.games, game.last_resort, game.stuck), (1, 0, 1));
    }

    #[test]
    fn a_game_with_the_hints_of_the_solver_takes_the_steps_of_the_rating() {
        let (mut notes, mut cells) = (Followed::default(), Followed::default());
        for seed in 0..12 {
            let puzzle = puzzle(seed, Difficulty::Master);
            notes.add(follow(&puzzle, Start::Notes));
            cells.add(follow(&puzzle, Start::Cells));
        }
        assert_eq!((notes.games, notes.on_the_path), (12, 12));
        assert_eq!((notes.above, notes.last_resort, notes.stuck), (0, 0, 0));
        // Without the notes most games go another way.
        assert_eq!((cells.games, cells.stuck), (12, 0));
        assert!(cells.on_the_path < 6, "{cells:?}");
    }

    #[test]
    fn a_hint_is_above_the_rating_by_its_tier_alone() {
        // The solver gets by with short what-ifs here, and without the notes
        // a hint is a long one, which is no higher tier.
        let master = puzzle(99, Difficulty::Master);
        let mut way = Way::through(&master);
        let is_long = |step: &Step| step.technique == Technique::WhatIfLong;
        assert!(!way.steps.iter().any(is_long));
        let mut board = Board::new(master.givens().clone());
        let mut long = 0;
        while let Some(step) = way.step(&board, Start::Cells) {
            long += u32::from(is_long(&step));
            accept_a_change(&mut board, &step);
        }
        assert!(board.cells().is_full() && long > 0);
        assert_eq!(way.play(Start::Cells, |_| None).above, 0);

        // As if the puzzle were rated hard, the same hints are above.
        way.steps
            .retain(|step| step.technique.difficulty() < Difficulty::Master);
        assert_eq!(way.play(Start::Cells, |_| None).above, 1);
    }

    #[test]
    fn the_games_of_a_seed_are_the_same_every_time() {
        let puzzle = puzzle(3, Difficulty::Master);
        let followed = follow_with_entries(&puzzle, 30, 4, 3);
        assert_eq!(followed, follow_with_entries(&puzzle, 30, 4, 3));
        assert_eq!((followed.games, followed.stuck), (4, 0));
        // A player who enters something needs fewer hints than the solver
        // steps, and one who never does needs them all.
        let alone = follow(&puzzle, Start::Notes);
        assert!(followed.hints < 4 * alone.hints);
        assert_eq!(follow_with_entries(&puzzle, 0, 1, 3), alone);
    }
}
