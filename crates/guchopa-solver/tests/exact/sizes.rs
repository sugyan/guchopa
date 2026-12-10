//! Every game on every board size, up to the largest.

use guchopa_core::{Cell, Hand, Puzzle};
use guchopa_solver::{ExactSolver, Solver, Uniqueness};

use crate::common::{Lcg, Recipe, all_sizes, cut, empty, sorted_solutions};

#[test]
fn every_size_has_a_board_that_its_clues_pin_down() {
    let solver = ExactSolver::new();
    for (rules, n) in all_sizes() {
        let blank = empty(rules, n);
        let board = solver.solve(&blank, 1).pop().expect("a board exists");
        assert_eq!((board.rules(), board.size()), (rules, n));
        assert!(board.satisfies(&blank));
        // The hands are tried in ascending order.
        assert_eq!(board.get(Cell::new(0, 0)), Hand::Rock);
        assert_eq!(solver.uniqueness(&blank), Uniqueness::Multiple);
        assert_eq!(solver.count(&blank, 3), 3);

        let full = Puzzle::from_solution(&board);
        assert_eq!(solver.uniqueness(&full), Uniqueness::Unique(board.clone()));
    }
}

#[test]
fn the_signs_of_a_board_leave_one_solution_per_hand() {
    let solver = ExactSolver::new();
    for (rules, n) in all_sizes() {
        let hands = rules.hands.count();
        let board = solver.solve(&empty(rules, n), 1).pop().unwrap();
        let mut puzzle = Puzzle::from_solution(&board);
        for cell in Cell::all(n) {
            puzzle.remove_given(cell);
        }
        // The signs fix every hand relative to its neighbours, so the
        // solutions are the board with every hand moved on by the same
        // number of steps.
        let solutions = solver.solve(&puzzle, usize::MAX);
        assert_eq!(solutions.len(), hands, "{rules:?} {n}");
        for (steps, solution) in solutions.iter().enumerate() {
            for cell in Cell::all(n) {
                let moved = (board.get(cell).index() + steps) % hands;
                assert_eq!(solution.get(cell).index(), moved, "{rules:?} {n}");
            }
        }
        // One given chooses among them.
        let cell = Cell::new(n - 1, n - 1);
        let last = solutions.last().unwrap();
        puzzle.set_given(cell, Some(last.get(cell))).unwrap();
        assert_eq!(solver.uniqueness(&puzzle), Uniqueness::Unique(last.clone()));
    }
}

#[test]
fn the_answers_agree_on_puzzles_of_every_size() {
    let solver = ExactSolver::new();
    let mut rng = Lcg::new(16);
    let recipe = Recipe {
        givens: 30,
        signs: 30,
        weakened: 30,
        spoiled: false,
    };
    for (rules, n) in all_sizes() {
        let board = solver
            .solve_with(&empty(rules, n), 1, |hands| rng.below(hands))
            .pop()
            .unwrap();
        let puzzle = cut(&mut rng, &board, recipe);
        let solutions = solver.solve(&puzzle, 20);
        assert!(!solutions.is_empty(), "{puzzle}");
        assert!(
            solutions.iter().all(|solution| solution.satisfies(&puzzle)),
            "{puzzle}"
        );
        assert_eq!(solver.count(&puzzle, 20), solutions.len());
        match solver.uniqueness(&puzzle) {
            Uniqueness::Unique(solution) => assert_eq!(solutions, [solution]),
            Uniqueness::Multiple => assert!(solutions.len() > 1),
            Uniqueness::NoSolution => panic!("the board solves\n{puzzle}"),
        }
        if solutions.len() < 20 {
            // All solutions were found: the board is one of them, and a
            // search in another order finds the same set.
            assert!(solutions.contains(&board), "{puzzle}");
            let reversed = solver.solve_with(&puzzle, usize::MAX, |hands| hands - 1);
            assert_eq!(sorted_solutions(&reversed), sorted_solutions(&solutions));
        }
    }
}
