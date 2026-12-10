//! The exact solver and the brute force find the same solutions.

use guchopa_core::{Hands, Puzzle, Rules, Sign};
use guchopa_solver::{ExactSolver, Solver, Uniqueness};

use crate::common::{
    Lcg, Recipe, brute_force, empty, random_puzzle, sorted_grids, sorted_solutions,
};

const TWO: Rules = Rules { hands: Hands::Two };
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// How many of the compared puzzles had no solution, one solution, a few
/// and many, and which signs they carried.
#[derive(Debug, Default)]
struct Seen {
    none: usize,
    one: usize,
    few: usize,
    many: usize,
    largest: usize,
    signs: [usize; 4],
}

/// Checks that the exact solver finds exactly the solutions of `puzzle`
/// that the brute force finds, and that its other answers agree with them.
fn compare(solver: &ExactSolver, puzzle: &Puzzle, seen: &mut Seen) {
    let expected = sorted_grids(&brute_force(puzzle, usize::MAX));
    let found = solver.solve(puzzle, usize::MAX);
    assert!(
        found.iter().all(|solution| solution.satisfies(puzzle)),
        "{puzzle}"
    );
    // The brute force never finds a board twice, so equal sorted lists also
    // mean that the solver does not repeat itself.
    assert_eq!(sorted_solutions(&found), expected, "{puzzle}");
    assert_eq!(solver.count(puzzle, usize::MAX), expected.len(), "{puzzle}");
    match (solver.uniqueness(puzzle), expected.len()) {
        (Uniqueness::NoSolution, 0) => seen.none += 1,
        (Uniqueness::Unique(solution), 1) => {
            assert_eq!(found, [solution]);
            seen.one += 1;
        }
        (Uniqueness::Multiple, 2..=99) => seen.few += 1,
        (Uniqueness::Multiple, 100..) => seen.many += 1,
        (verdict, count) => panic!("{verdict:?} for {count} solutions of\n{puzzle}"),
    }
    seen.largest = seen.largest.max(expected.len());
    for (_, sign) in puzzle.signs().placed() {
        seen.signs[Sign::ALL.iter().position(|&other| other == sign).unwrap()] += 1;
    }
}

/// Compares the solvers on `rounds` random puzzles for each of the recipes
/// and returns what the puzzles were like.
fn compare_random(seed: u64, rules: Rules, n: u8, recipes: &[Recipe], rounds: usize) -> Seen {
    let solver = ExactSolver::new();
    let mut rng = Lcg::new(seed);
    let mut seen = Seen::default();
    for _ in 0..rounds {
        for &recipe in recipes {
            let puzzle = random_puzzle(&mut rng, rules, n, recipe);
            compare(&solver, &puzzle, &mut seen);
        }
    }
    seen
}

/// A recipe that keeps the given shares of hands and signs.
const fn keep(givens: usize, signs: usize) -> Recipe {
    Recipe {
        givens,
        signs,
        weakened: 30,
        spoiled: false,
    }
}

/// The same recipe with one false clue.
const fn spoil(recipe: Recipe) -> Recipe {
    Recipe {
        spoiled: true,
        ..recipe
    }
}

/// Recipes for two hands on a board of size 4, where no puzzle has more
/// than 90 solutions.
const SMALL: [Recipe; 9] = [
    keep(0, 0),
    keep(0, 30),
    keep(15, 0),
    keep(15, 15),
    keep(30, 30),
    keep(60, 60),
    keep(100, 100),
    spoil(keep(15, 15)),
    spoil(keep(40, 40)),
];

/// Recipes for two hands on a board of size 6. The sparse ones leave
/// hundreds of solutions.
const TWO_HANDS: [Recipe; 8] = [
    keep(0, 15),
    keep(10, 10),
    keep(20, 0),
    keep(20, 20),
    keep(40, 40),
    keep(100, 100),
    spoil(keep(10, 10)),
    spoil(keep(25, 25)),
];

/// Recipes for three hands on a board of size 6. They keep more clues,
/// because the board without clues has millions of solutions.
const THREE_HANDS: [Recipe; 8] = [
    keep(20, 20),
    keep(30, 15),
    keep(25, 25),
    keep(10, 50),
    keep(40, 40),
    keep(100, 100),
    spoil(keep(20, 20)),
    spoil(keep(40, 40)),
];

/// Checks that the puzzles of a test covered every case worth comparing:
/// no solution, one, a few and many, and every sign of the game.
fn assert_varied(seen: &Seen, rules: Rules) {
    assert!(seen.none > 0, "{seen:?}");
    assert!(seen.one > 0, "{seen:?}");
    assert!(seen.few > 0, "{seen:?}");
    assert!(seen.many > 0, "{seen:?}");
    for (sign, &count) in Sign::ALL.iter().zip(&seen.signs) {
        assert_eq!(count > 0, sign.valid_for(rules.hands), "{sign}: {seen:?}");
    }
}

#[test]
fn two_hands_on_a_board_of_size_4() {
    let seen = compare_random(4, TWO, 4, &SMALL, 30);
    assert!(seen.none > 0 && seen.one > 0 && seen.few > 0, "{seen:?}");
    // The largest set of solutions is that of a puzzle without clues.
    assert_eq!(seen.largest, 90);
}

#[test]
fn two_hands_on_a_board_of_size_6() {
    let seen = compare_random(6, TWO, 6, &TWO_HANDS, 8);
    assert_varied(&seen, TWO);
}

#[test]
fn three_hands_on_a_board_of_size_6() {
    // A sparse puzzle with three hands can have more solutions than the
    // brute force lists in reasonable time. This seed meets none of those.
    let seen = compare_random(2, THREE, 6, &THREE_HANDS, 3);
    assert_varied(&seen, THREE);
}

#[test]
fn two_hands_on_a_board_of_size_6_without_clues() {
    let mut seen = Seen::default();
    compare(&ExactSolver::new(), &empty(TWO, 6), &mut seen);
    assert_eq!(seen.largest, 11_222);
}

#[test]
#[ignore = "compares hundreds of puzzles with a slow brute force; run in release mode"]
fn two_hands_on_many_boards_of_size_6() {
    let seen = compare_random(66, TWO, 6, &TWO_HANDS, 100);
    assert_varied(&seen, TWO);
}

#[test]
#[ignore = "compares hundreds of puzzles with a slow brute force; run in release mode"]
fn three_hands_on_many_boards_of_size_6() {
    let seen = compare_random(366, THREE, 6, &THREE_HANDS, 60);
    assert_varied(&seen, THREE);
}
