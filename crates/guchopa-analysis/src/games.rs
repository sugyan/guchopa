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

use guchopa_core::{Board, Cell, Hand, Puzzle, Solution};
use guchopa_generator::{Draw, GameRng};
use guchopa_solver::logic::{Action, LogicSolver, Marks, Step};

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

    /// Plays the puzzle to the end. Before every hint, `entry` may name an
    /// empty cell that the player fills instead.
    fn play(&self, start: Start, mut entry: impl FnMut(&Board) -> Option<Cell>) -> Followed {
        let tier = |step: &Step| step.technique.difficulty();
        let rating = self.steps.iter().map(tier).max();
        let mut board = Board::new(self.puzzle.givens().clone());
        let mut hints = Vec::new();
        let mut is_above = false;
        let mut is_stuck = false;
        while !board.cells().is_full() {
            if let Some(cell) = entry(&board) {
                board.set(cell, Some(self.solution.get(cell)));
                continue;
            }
            let Some(step) = self.hint(&board, start) else {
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
            stuck: u64::from(is_stuck),
        }
    }

    /// The hint for a board without a wrong hand.
    fn hint(&self, board: &Board, start: Start) -> Option<Step> {
        let mut marks = Marks::new(self.puzzle.size());
        if start == Start::Notes {
            for action in self.steps.iter().flat_map(|step| &step.actions) {
                if shows(board, action) {
                    marks.insert(action.cell(), action.hand());
                }
            }
        }
        let mut position = Position::with(self.puzzle, board.cells().clone(), marks);
        loop {
            let step = position.next_step(&self.solver)?;
            // What the player has already is no hint.
            if !step.actions.iter().all(|action| shows(board, action)) {
                return Some(step);
            }
            position.apply(&step);
        }
    }
}

/// The cells of a board that nobody has filled.
fn empty_cells(board: &Board) -> Vec<Cell> {
    let cells = Cell::all(board.size());
    cells.filter(|&cell| board.get(cell).is_none()).collect()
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
    use guchopa_solver::logic::{Difficulty, Hint, Technique};

    use super::*;
    use crate::making::{THREE, generated};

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
                while let Some(step) = way.hint(&board, Start::Notes) {
                    let hint = solver.hint(&puzzle, &board);
                    assert_eq!(hint, Ok(Hint::Step(step.clone())), "seed {seed}: {board:?}");
                    boards += 1;
                    accept(&mut board, &step);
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
    fn a_game_with_the_hints_of_the_solver_takes_the_steps_of_the_rating() {
        let (mut notes, mut cells) = (Followed::default(), Followed::default());
        for seed in 0..12 {
            let puzzle = puzzle(seed, Difficulty::Master);
            notes.add(follow(&puzzle, Start::Notes));
            cells.add(follow(&puzzle, Start::Cells));
        }
        assert_eq!((notes.games, notes.on_the_path), (12, 12));
        assert_eq!((notes.above, notes.stuck), (0, 0));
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
        while let Some(step) = way.hint(&board, Start::Cells) {
            long += u32::from(is_long(&step));
            accept(&mut board, &step);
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
