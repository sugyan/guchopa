//! The number of full boards that keep the rules, which is the number of
//! solutions of a puzzle without clues.

use guchopa_core::{Hands, Rules};
use guchopa_solver::{ExactSolver, Solver};

use crate::common::empty;

const TWO: Rules = Rules { hands: Hands::Two };
const THREE: Rules = Rules {
    hands: Hands::Three,
};

fn boards(rules: Rules, n: u8) -> usize {
    ExactSolver::new().count(&empty(rules, n), usize::MAX)
}

#[test]
fn two_hands_fill_a_board_of_size_4_in_90_ways() {
    assert_eq!(boards(TWO, 4), 90);
    let solutions = ExactSolver::new().solve(&empty(TWO, 4), usize::MAX);
    assert_eq!(solutions.len(), 90);
}

#[test]
fn two_hands_fill_a_board_of_size_6_in_11_222_ways() {
    assert_eq!(boards(TWO, 6), 11_222);
}

#[test]
#[ignore = "counts millions of boards; run in release mode"]
fn two_hands_fill_a_board_of_size_8_in_12_413_918_ways() {
    assert_eq!(boards(TWO, 8), 12_413_918);
}

#[test]
#[ignore = "counts millions of boards; run in release mode"]
fn three_hands_fill_a_board_of_size_6_in_35_599_500_ways() {
    assert_eq!(boards(THREE, 6), 35_599_500);
}
