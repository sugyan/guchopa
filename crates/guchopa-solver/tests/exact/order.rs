//! The search in an order that the caller chooses.

use guchopa_core::{Cell, Hand, Hands, Rules};
use guchopa_solver::{ExactSolver, Solver};

use crate::common::{Lcg, Recipe, empty, random_puzzle, sorted_solutions};

const TWO: Rules = Rules { hands: Hands::Two };
const THREE: Rules = Rules {
    hands: Hands::Three,
};

#[test]
fn the_lowest_hand_first_is_the_order_of_solve() {
    let solver = ExactSolver::new();
    for (rules, n) in [(TWO, 4), (TWO, 6), (THREE, 6)] {
        let puzzle = empty(rules, n);
        assert_eq!(
            solver.solve_with(&puzzle, 50, |_| 0),
            solver.solve(&puzzle, 50)
        );
    }
}

#[test]
fn the_order_changes_the_first_solution() {
    let solver = ExactSolver::new();
    let corner = Cell::new(0, 0);
    for (rules, n, highest) in [(TWO, 6, Hand::Paper), (THREE, 6, Hand::Scissors)] {
        let puzzle = empty(rules, n);
        let lowest_first = solver.solve_with(&puzzle, 1, |_| 0).pop().unwrap();
        let highest_first = solver
            .solve_with(&puzzle, 1, |hands| hands - 1)
            .pop()
            .unwrap();
        assert_eq!(lowest_first.get(corner), Hand::Rock);
        assert_eq!(highest_first.get(corner), highest);
        // After the highest hand the search starts over at the lowest, so
        // the second of three hands is tried before the first.
        let second_first = solver.solve_with(&puzzle, 1, |_| 1).pop().unwrap();
        assert_eq!(second_first.get(corner), Hand::Paper);
    }
}

#[test]
fn every_order_finds_the_same_set_of_solutions() {
    let solver = ExactSolver::new();
    let mut rng = Lcg::new(11);
    let recipe = Recipe {
        givens: 20,
        signs: 15,
        weakened: 30,
        spoiled: false,
    };
    let mut puzzles = vec![empty(TWO, 4)];
    for _ in 0..10 {
        puzzles.push(random_puzzle(&mut rng, TWO, 6, recipe));
        puzzles.push(random_puzzle(
            &mut rng,
            THREE,
            6,
            Recipe {
                givens: 30,
                ..recipe
            },
        ));
    }
    let mut largest = 0;
    for puzzle in &puzzles {
        let expected = sorted_solutions(&solver.solve(puzzle, usize::MAX));
        largest = largest.max(expected.len());
        let highest_first = solver.solve_with(puzzle, usize::MAX, |hands| hands - 1);
        assert_eq!(sorted_solutions(&highest_first), expected, "{puzzle}");
        let random = solver.solve_with(puzzle, usize::MAX, |hands| rng.below(hands));
        assert_eq!(sorted_solutions(&random), expected, "{puzzle}");
    }
    assert!(largest >= 90);
}

#[test]
fn the_same_choices_give_the_same_solutions() {
    let puzzle = empty(TWO, 8);
    let draw = |seed| {
        let mut rng = Lcg::new(seed);
        ExactSolver::new().solve_with(&puzzle, 3, |hands| rng.below(hands))
    };
    assert_eq!(draw(1), draw(1));
    assert_ne!(draw(1), draw(2));
}

#[test]
fn random_choices_reach_different_boards() {
    let solver = ExactSolver::new();
    let mut rng = Lcg::new(5);
    let puzzle = empty(TWO, 4);
    let mut boards = Vec::new();
    for _ in 0..3_000 {
        let board = solver.solve_with(&puzzle, 1, |hands| rng.below(hands));
        boards.extend(board);
    }
    assert_eq!(boards.len(), 3_000);
    let mut distinct = sorted_solutions(&boards);
    distinct.dedup();
    // Every one of the 90 boards of this size can be drawn.
    assert_eq!(distinct.len(), 90);
}

#[test]
fn a_branch_has_two_or_three_hands_to_choose_from() {
    let solver = ExactSolver::new();
    for (rules, n, expected) in [(TWO, 6, vec![2]), (THREE, 6, vec![2, 3])] {
        let mut asked = Vec::new();
        let found = solver.solve_with(&empty(rules, n), 200, |hands| {
            asked.push(hands);
            0
        });
        assert_eq!(found.len(), 200);
        asked.sort();
        asked.dedup();
        assert_eq!(asked, expected);
    }
}

#[test]
fn a_solved_puzzle_asks_for_no_choice() {
    let solver = ExactSolver::new();
    let board = solver.solve(&empty(THREE, 6), 1).pop().unwrap();
    let puzzle = guchopa_core::Puzzle::from_solution(&board);
    let mut calls = 0;
    let found = solver.solve_with(&puzzle, 2, |_| {
        calls += 1;
        0
    });
    assert_eq!(found, [board]);
    assert_eq!(calls, 0);
}

#[test]
fn a_solver_gives_the_same_answers_after_other_searches() {
    let used = ExactSolver::new();
    let puzzle = empty(TWO, 6);
    let fresh = ExactSolver::new().solve(&puzzle, 300);
    // Searches on other boards, deep ones and failing ones, in between.
    assert_eq!(used.count(&empty(THREE, 9), 500), 500);
    assert_eq!(used.count(&empty(TWO, 4), usize::MAX), 90);
    let mut rng = Lcg::new(3);
    let spoiled = Recipe {
        givens: 30,
        signs: 30,
        weakened: 0,
        spoiled: true,
    };
    for _ in 0..5 {
        used.uniqueness(&random_puzzle(&mut rng, TWO, 6, spoiled));
    }
    assert_eq!(used.solve(&puzzle, 300), fresh);
}

#[test]
fn the_solver_can_be_used_from_within_its_own_callback() {
    let solver = ExactSolver::new();
    let small = empty(TWO, 4);
    let mut inner = Vec::new();
    let outer = solver.solve_with(&empty(TWO, 6), 5, |_| {
        inner.push(solver.count(&small, usize::MAX));
        0
    });
    assert_eq!(outer, ExactSolver::new().solve(&empty(TWO, 6), 5));
    assert!(!inner.is_empty());
    assert!(inner.iter().all(|&count| count == 90));
}

#[test]
fn the_solver_serves_as_a_trait_object() {
    let solver: Box<dyn Solver> = Box::new(ExactSolver::new());
    assert_eq!(solver.solve(&empty(TWO, 4), 2).len(), 2);
}

#[test]
#[should_panic(expected = "the hand to try first is not among the candidates")]
fn a_choice_beyond_the_candidates_is_rejected() {
    ExactSolver::new().solve_with(&empty(TWO, 4), 1, |hands| hands);
}
