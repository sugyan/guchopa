//! The limit on the number of solutions, puzzles that contradict
//! themselves and puzzles that give everything away.

use guchopa_core::{Cell, Dir, Edge, Hand, Hands, Puzzle, Rules, Sign};
use guchopa_solver::{ExactSolver, Solver, Uniqueness};

use crate::common::{Lcg, empty, random_solution, solution};

const TWO: Rules = Rules { hands: Hands::Two };
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// Checks that the solver finds no solution of `puzzle`, whatever it is
/// asked.
fn assert_unsolvable(puzzle: &Puzzle) {
    let solver = ExactSolver::new();
    assert_eq!(solver.solve(puzzle, usize::MAX), [], "{puzzle}");
    assert_eq!(solver.count(puzzle, usize::MAX), 0, "{puzzle}");
    assert_eq!(
        solver.uniqueness(puzzle),
        Uniqueness::NoSolution,
        "{puzzle}"
    );
    assert_eq!(solver.solve_with(puzzle, 1, |hands| hands - 1), []);
}

#[test]
fn the_limit_bounds_the_number_of_solutions() {
    let solver = ExactSolver::new();
    let puzzle = empty(TWO, 4);
    let all = solver.solve(&puzzle, usize::MAX);
    assert_eq!(all.len(), 90);
    for limit in [0, 1, 2, 3, 89, 90, 91, 1_000] {
        let expected = limit.min(90);
        // A smaller limit cuts the same list short.
        assert_eq!(solver.solve(&puzzle, limit), all[..expected]);
        assert_eq!(solver.count(&puzzle, limit), expected);
        assert_eq!(solver.solve_with(&puzzle, limit, |_| 0), all[..expected]);
    }
    assert_eq!(solver.uniqueness(&puzzle), Uniqueness::Multiple);
}

#[test]
fn the_limit_may_exceed_the_only_solution() {
    let solver = ExactSolver::new();
    let board = solution(TWO, &["RRPP", "PRPR", "RPRP", "PPRR"]);
    let puzzle: Puzzle = "
        +---------+
        | .=. . . |
        |         |
        | .xR . . |
        |         |
        | . . . . |
        |       x |
        | P . . . |
        +---------+"
        .parse()
        .unwrap();
    for limit in [1, 2, 3, usize::MAX] {
        assert_eq!(solver.solve(&puzzle, limit), std::slice::from_ref(&board));
        assert_eq!(solver.count(&puzzle, limit), 1);
    }
    assert_eq!(solver.solve(&puzzle, 0), []);
    assert_eq!(solver.count(&puzzle, 0), 0);
}

#[test]
fn the_answer_to_the_uniqueness_question_can_be_unpacked() {
    let solver = ExactSolver::new();
    let board = solution(TWO, &["RRPP", "PRPR", "RPRP", "PPRR"]);
    let unique = solver.uniqueness(&Puzzle::from_solution(&board));
    assert!(unique.is_unique());
    assert_eq!(unique.into_solution(), Some(board));

    let multiple = solver.uniqueness(&empty(TWO, 4));
    assert!(!multiple.is_unique());
    assert_eq!(multiple.into_solution(), None);

    let mut puzzle = empty(TWO, 4);
    for col in 0..3 {
        puzzle
            .set_given(Cell::new(0, col), Some(Hand::Rock))
            .unwrap();
    }
    let none = solver.uniqueness(&puzzle);
    assert!(!none.is_unique());
    assert_eq!(none.into_solution(), None);
}

#[test]
fn givens_that_break_a_rule_leave_no_solution() {
    // Three equal hands in a row.
    let mut triple = empty(TWO, 6);
    for row in 2..5 {
        triple
            .set_given(Cell::new(row, 5), Some(Hand::Paper))
            .unwrap();
    }
    assert_unsolvable(&triple);

    // More rocks in a column than the quota allows, without three in a row.
    let mut quota = empty(TWO, 6);
    for row in [0, 1, 3, 5] {
        quota
            .set_given(Cell::new(row, 0), Some(Hand::Rock))
            .unwrap();
    }
    assert_unsolvable(&quota);

    // The same with three hands, where a line holds each hand twice.
    let mut quota = empty(THREE, 6);
    for col in [0, 2, 4] {
        quota
            .set_given(Cell::new(3, col), Some(Hand::Scissors))
            .unwrap();
    }
    assert_unsolvable(&quota);
}

#[test]
fn a_sign_that_its_givens_break_leaves_no_solution() {
    let edge = Edge::new(Cell::new(1, 1), Dir::Down);
    let cases = [
        (TWO, Hand::Rock, Hand::Paper, Sign::Same),
        (TWO, Hand::Paper, Hand::Paper, Sign::Differ),
        (THREE, Hand::Scissors, Hand::Scissors, Sign::Differ),
        (THREE, Hand::Rock, Hand::Paper, Sign::FirstWins),
        (THREE, Hand::Rock, Hand::Scissors, Sign::SecondWins),
        (THREE, Hand::Paper, Hand::Scissors, Sign::Same),
    ];
    for (rules, first, second, sign) in cases {
        let mut puzzle = empty(rules, 6);
        puzzle.set_given(edge.first(), Some(first)).unwrap();
        puzzle.set_given(edge.second(), Some(second)).unwrap();
        // The givens alone can be completed.
        assert_eq!(ExactSolver::new().count(&puzzle, 1), 1);
        puzzle.set_sign(edge, Some(sign)).unwrap();
        assert_unsolvable(&puzzle);
    }
}

#[test]
fn signs_that_contradict_each_other_leave_no_solution() {
    // Two `=` in a row ask for three equal hands.
    let mut triple = empty(TWO, 4);
    for col in 0..2 {
        let edge = Edge::new(Cell::new(0, col), Dir::Right);
        triple.set_sign(edge, Some(Sign::Same)).unwrap();
    }
    assert_unsolvable(&triple);

    // Three `x` around a square and one `=`: going around, the hand would
    // have to change an odd number of times.
    let mut odd = empty(TWO, 4);
    let square = [
        (Edge::new(Cell::new(1, 1), Dir::Right), Sign::Differ),
        (Edge::new(Cell::new(1, 1), Dir::Down), Sign::Differ),
        (Edge::new(Cell::new(2, 1), Dir::Right), Sign::Differ),
        (Edge::new(Cell::new(1, 2), Dir::Down), Sign::Same),
    ];
    for (edge, sign) in square {
        odd.set_sign(edge, Some(sign)).unwrap();
    }
    assert_unsolvable(&odd);

    // Three hands around a square: the upper left hand beats the upper
    // right one, which beats the lower right one, but the two left hands
    // and the two lower hands are equal. No line sees this on its own.
    let mut cycle = empty(THREE, 6);
    let square = [
        (Edge::new(Cell::new(0, 0), Dir::Right), Sign::FirstWins),
        (Edge::new(Cell::new(0, 1), Dir::Down), Sign::FirstWins),
        (Edge::new(Cell::new(0, 0), Dir::Down), Sign::Same),
        (Edge::new(Cell::new(1, 0), Dir::Right), Sign::Same),
    ];
    for (edge, sign) in square {
        cycle.set_sign(edge, Some(sign)).unwrap();
    }
    assert_unsolvable(&cycle);
    // Without the last sign the rest can be solved.
    cycle.remove_sign(square[3].0);
    assert_eq!(ExactSolver::new().count(&cycle, 1), 1);
}

#[test]
fn a_full_board_of_givens_has_itself_as_its_only_solution() {
    let solver = ExactSolver::new();
    let mut rng = Lcg::new(7);
    for (rules, n) in [(TWO, 4), (TWO, 6), (THREE, 6)] {
        for _ in 0..5 {
            let board = random_solution(&mut rng, rules, n);
            // With every sign, and with the givens alone.
            let mut puzzle = Puzzle::from_solution(&board);
            for round in 0..2 {
                assert_eq!(
                    solver.solve(&puzzle, usize::MAX),
                    std::slice::from_ref(&board)
                );
                assert_eq!(solver.count(&puzzle, usize::MAX), 1);
                assert_eq!(
                    solver.uniqueness(&puzzle),
                    Uniqueness::Unique(board.clone()),
                    "round {round} of\n{puzzle}"
                );
                for edge in Edge::all(n) {
                    puzzle.remove_sign(edge);
                }
            }
        }
    }
}

#[test]
fn a_full_board_of_givens_that_breaks_a_rule_has_no_solution() {
    let mut rng = Lcg::new(8);
    for (rules, n) in [(TWO, 4), (TWO, 6), (THREE, 6)] {
        let board = random_solution(&mut rng, rules, n);
        for cell in Cell::all(n) {
            // Any other hand in the cell upsets the count of its row.
            let mut puzzle = Puzzle::from_solution(&board);
            for edge in Edge::all(n) {
                puzzle.remove_sign(edge);
            }
            let other = rules
                .hands
                .iter()
                .find(|&hand| hand != board.get(cell))
                .unwrap();
            puzzle.set_given(cell, Some(other)).unwrap();
            assert_unsolvable(&puzzle);
        }
    }
}
