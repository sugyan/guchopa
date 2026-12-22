//! The logic solver of the three-hand game on whole puzzles: on boards that
//! show one technique each, before the solution of a puzzle, before the
//! reader of the certificates and before the definition of the solver.

use guchopa_core::{Cell, Edge, Grid, Hands, Puzzle, Rules, Sign, Signs, Solution};
use guchopa_generator::{GameRng, Style, sample_solution};
use guchopa_solver::ExactSolver;
use guchopa_solver::logic::{Action, Difficulty, LogicConfig, LogicSolver, Marks, Step, Technique};

use crate::common::{Clue, Lcg, shuffle, take_back};

mod certificates;
mod comfort;
mod driver;
mod examples;
mod hints;
mod ratings;

/// The rules of the three-hand game.
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// The number of techniques of the ladder.
const TECHNIQUES: usize = Technique::THREE_HAND_LADDER.len();

/// A board of a solution in progress: the placed cells and what the steps so
/// far have ruled out.
#[derive(Debug, Clone)]
struct Progress {
    placed: Grid,
    marks: Marks,
}

impl Progress {
    /// The board with the cells of `placed` and no mark.
    fn new(placed: &Grid) -> Progress {
        Progress {
            placed: placed.clone(),
            marks: Marks::new(placed.size()),
        }
    }

    /// Does what `step` says. Every placement has to fill an empty cell.
    fn apply(&mut self, step: &Step) {
        for action in &step.actions {
            if let Action::Place { cell, hand } = *action {
                assert_eq!(self.placed.get(cell), None, "{step:?}");
                self.placed.set(cell, Some(hand));
            }
        }
        self.marks.record(step);
    }
}

/// A full board of size `n`. Those of size 6 come from the generator; the
/// exact solver finds the others with random choices.
fn full_board(rng: &mut Lcg, n: u8) -> Solution {
    if n == 6 {
        let mut rng = GameRng::new(rng.below(1 << 30) as u64);
        return sample_solution(&mut rng, THREE, n).expect("the size is drawn");
    }
    let blank = Puzzle::new(THREE, Grid::new(n), Signs::new(n)).unwrap();
    let mut boards = ExactSolver::new().solve_with(&blank, 1, |hands| rng.below(hands));
    boards.pop().expect("a board without clues has a solution")
}

/// The clues of a board of size `n` in the order in which the removal of a
/// generator tries them for `style`.
fn clues(rng: &mut Lcg, n: u8, style: Style) -> Vec<Clue> {
    let mut hands: Vec<Clue> = Cell::all(n).map(Clue::Given).collect();
    let mut signs: Vec<Clue> = Edge::all(n).map(Clue::Sign).collect();
    match style {
        // The hands go first, then the signs.
        Style::SignHeavy => {
            shuffle(rng, &mut hands);
            shuffle(rng, &mut signs);
            hands.append(&mut signs);
        }
        Style::Mixed => {
            hands.append(&mut signs);
            shuffle(rng, &mut hands);
        }
        Style::Classic => shuffle(rng, &mut hands),
    }
    hands
}

/// A puzzle with the one solution `solution` from which no clue can be
/// removed, made in the way of the generator: every hand and every sign of
/// the board, of which about `blurred` in a hundred of the win signs become
/// a `differ`, and then one clue after the other taken back in the order of
/// `style`.
fn minimal_puzzle(rng: &mut Lcg, solution: &Solution, style: Style, blurred: usize) -> Puzzle {
    let n = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    for edge in Edge::all(n) {
        if style == Style::Classic {
            puzzle.remove_sign(edge);
        } else if puzzle.signs().get(edge) != Some(Sign::Same) && rng.chance(blurred) {
            puzzle.set_sign(edge, Some(Sign::Differ)).unwrap();
        }
    }
    let clues = clues(rng, n, style);
    take_back(&mut puzzle, &clues);
    puzzle
}

/// A puzzle with the one solution `solution` that the solver solves with the
/// techniques up to the tier `cap`, made in the way of the generator: every
/// clue is taken back in the order of `style` as long as one solution is left
/// that the solver still finds within the cap, until none goes any more.
fn puzzle_within(rng: &mut Lcg, solution: &Solution, style: Style, cap: Difficulty) -> Puzzle {
    let exact = ExactSolver::new();
    let within = LogicSolver::new(LogicConfig {
        max_tier: cap,
        ..LogicConfig::default()
    });
    let mut puzzle = Puzzle::from_solution(solution);
    if style == Style::Classic {
        for edge in Edge::all(solution.size()) {
            puzzle.remove_sign(edge);
        }
    }
    let clues = clues(rng, solution.size(), style);
    loop {
        let before = puzzle.clone();
        for &clue in &clues {
            let kept = puzzle.clone();
            match clue {
                Clue::Given(cell) => drop(puzzle.remove_given(cell)),
                Clue::Sign(edge) => drop(puzzle.remove_sign(edge)),
            }
            let fine = puzzle == kept
                || exact.count(&puzzle, 2) == 1 && within.solvable(&puzzle) == Ok(true);
            if !fine {
                puzzle = kept;
            }
        }
        if puzzle == before {
            return puzzle;
        }
    }
}
