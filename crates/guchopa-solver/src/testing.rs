//! Helpers shared by the unit tests of this crate.

use guchopa_core::{Cell, Edge, Grid, Hand, Hands, Puzzle, Rules, Sign, Signs, Solution};

use crate::ExactSolver;

/// The rules of the two-hand game.
const TWO: Rules = Rules { hands: Hands::Two };

/// The rules of the three-hand game.
pub(crate) const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// A linear congruential generator. It is good enough to scatter clues and
/// gives the same numbers on every platform.
pub(crate) struct Lcg(pub(crate) u64);

impl Lcg {
    /// A number below `bound`, which must not be zero.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }

    /// `true` in `percent` of a hundred calls.
    pub(crate) fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

/// A full board of the two-hand game that keeps the rules, found by the
/// exact solver with random choices.
pub(crate) fn full_board(rng: &mut Lcg, n: u8) -> Solution {
    full_board_of(rng, TWO, n)
}

/// A full board of either game that keeps the rules, found by the exact
/// solver with random choices.
pub(crate) fn full_board_of(rng: &mut Lcg, rules: Rules, n: u8) -> Solution {
    let blank = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
    let mut boards = ExactSolver::new().solve_with(&blank, 1, |hands| rng.below(hands));
    boards.pop().expect("a board without clues has a solution")
}

/// A clue of a puzzle: the given of a cell or the sign on an edge.
#[derive(Clone, Copy)]
enum Clue {
    Given(Cell),
    Sign(Edge),
}

/// A puzzle with the one solution `solution` from which no clue can be
/// removed: every hand and every sign of the board, taken back one by one
/// in random order for as long as the exact solver still counts one
/// solution.
pub(crate) fn minimal_puzzle(rng: &mut Lcg, solution: &Solution) -> Puzzle {
    let n = solution.size();
    let solver = ExactSolver::new();
    let mut puzzle = Puzzle::from_solution(solution);
    let mut clues: Vec<Clue> = Cell::all(n)
        .map(Clue::Given)
        .chain(Edge::all(n).map(Clue::Sign))
        .collect();
    for last in (1..clues.len()).rev() {
        clues.swap(last, rng.below(last + 1));
    }
    for clue in clues {
        match clue {
            Clue::Given(cell) => {
                let hand = puzzle.remove_given(cell);
                if solver.count(&puzzle, 2) != 1 {
                    puzzle.set_given(cell, hand).unwrap();
                }
            }
            Clue::Sign(edge) => {
                let sign = puzzle.remove_sign(edge);
                if solver.count(&puzzle, 2) != 1 {
                    puzzle.set_sign(edge, sign).unwrap();
                }
            }
        }
    }
    puzzle
}

/// A puzzle that keeps the given shares of the hands and of the signs of
/// `solution`, in percent. It has the solution, and usually others.
pub(crate) fn cut(rng: &mut Lcg, solution: &Solution, givens: usize, signs: usize) -> Puzzle {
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

/// Makes a `differ` of about `percent` in a hundred of the win signs of
/// `puzzle`, a puzzle of the three-hand game. The sign says less, so every
/// solution stays one.
pub(crate) fn blur(rng: &mut Lcg, puzzle: &mut Puzzle, percent: usize) {
    for edge in Edge::all(puzzle.size()) {
        let wins = matches!(
            puzzle.signs().get(edge),
            Some(Sign::FirstWins | Sign::SecondWins)
        );
        if wins && rng.chance(percent) {
            puzzle.set_sign(edge, Some(Sign::Differ)).unwrap();
        }
    }
}

/// A puzzle of the three-hand game of size `n` with a random hand in about
/// `filled` in a hundred of its cells and a random sign, `differ` among
/// them, on about `signed` in a hundred of its edges. The clues usually
/// contradict each other.
pub(crate) fn scattered(rng: &mut Lcg, n: u8, filled: usize, signed: usize) -> Puzzle {
    let mut puzzle = Puzzle::new(THREE, Grid::new(n), Signs::new(n)).unwrap();
    for cell in Cell::all(n) {
        if rng.chance(filled) {
            puzzle
                .set_given(cell, Some(Hand::ALL[rng.below(3)]))
                .unwrap();
        }
    }
    for edge in Edge::all(n) {
        if rng.chance(signed) {
            puzzle
                .set_sign(edge, Some(Sign::ALL[rng.below(4)]))
                .unwrap();
        }
    }
    puzzle
}
