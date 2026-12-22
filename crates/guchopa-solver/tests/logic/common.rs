//! Helpers shared by the tests: a small random number generator and
//! puzzles that are built with the exact solver or with the parts of the
//! generator.

use guchopa_core::{Cell, Edge, Grid, Hands, Puzzle, Rules, Signs, Solution};
use guchopa_generator::{GameRng, Style, reduce, sample_solution};
use guchopa_solver::ExactSolver;

/// The rules of the two-hand game.
pub const TWO: Rules = Rules { hands: Hands::Two };

/// A linear congruential generator. It is good enough to scatter clues and
/// gives the same numbers on every platform.
pub struct Lcg(u64);

impl Lcg {
    pub fn new(seed: u64) -> Lcg {
        Lcg(seed)
    }

    /// A number below `bound`, which must not be zero.
    pub fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }

    /// `true` in `percent` of a hundred calls.
    pub fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

/// A full board of the two-hand game that keeps the rules, found by the
/// exact solver with random choices.
pub fn full_board(rng: &mut Lcg, n: u8) -> Solution {
    let blank = Puzzle::new(TWO, Grid::new(n), Signs::new(n)).unwrap();
    let mut boards = ExactSolver::new().solve_with(&blank, 1, |hands| rng.below(hands));
    boards.pop().expect("a board without clues has a solution")
}

/// A clue of a puzzle: the given of a cell or the sign on an edge.
#[derive(Clone, Copy)]
pub enum Clue {
    Given(Cell),
    Sign(Edge),
}

/// Puts `clues` into a random order.
pub fn shuffle(rng: &mut Lcg, clues: &mut [Clue]) {
    for last in (1..clues.len()).rev() {
        clues.swap(last, rng.below(last + 1));
    }
}

/// Takes the clues of `puzzle` that `clues` names back one by one, in this
/// order, for as long as the exact solver still counts one solution.
pub fn take_back(puzzle: &mut Puzzle, clues: &[Clue]) {
    let solver = ExactSolver::new();
    for &clue in clues {
        match clue {
            Clue::Given(cell) => {
                let hand = puzzle.remove_given(cell);
                if solver.count(puzzle, 2) != 1 {
                    puzzle.set_given(cell, hand).unwrap();
                }
            }
            Clue::Sign(edge) => {
                let sign = puzzle.remove_sign(edge);
                if solver.count(puzzle, 2) != 1 {
                    puzzle.set_sign(edge, sign).unwrap();
                }
            }
        }
    }
}

/// A puzzle with the one solution `solution` from which no clue can be
/// removed: every hand and every sign of the board, taken back one by one
/// in random order for as long as the exact solver still counts one
/// solution.
pub fn minimal_puzzle(rng: &mut Lcg, solution: &Solution) -> Puzzle {
    let n = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    let mut clues: Vec<Clue> = Cell::all(n)
        .map(Clue::Given)
        .chain(Edge::all(n).map(Clue::Sign))
        .collect();
    shuffle(rng, &mut clues);
    take_back(&mut puzzle, &clues);
    puzzle
}

/// The puzzle of a seed in a style of the generator, with its solution: a
/// uniformly random full board of size `n` and the clues that the removal
/// of the generator leaves of it when it asks for one solution and for
/// nothing else. No clue of such a puzzle can be removed, and some of
/// these puzzles are beyond the techniques, which the generator itself no
/// longer lets through.
pub fn styled_puzzle(seed: u64, n: u8, style: Style) -> (Puzzle, Solution) {
    let mut rng = GameRng::new(seed);
    let solution = sample_solution(&mut rng, TWO, n).expect("a size that the generator samples");
    let puzzle = reduce(&mut rng, &solution, style);
    (puzzle, solution)
}

/// A puzzle that keeps the given shares of the hands and of the signs of
/// `solution`, in percent. It has the solution, and usually others.
pub fn cut(rng: &mut Lcg, solution: &Solution, givens: usize, signs: usize) -> Puzzle {
    let n = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    for cell in Cell::all(n) {
        if !rng.chance(givens) {
            puzzle.remove_given(cell);
        }
    }
    for edge in Edge::all(n) {
        if !rng.chance(signs) {
            puzzle.remove_sign(edge);
        }
    }
    puzzle
}
