//! From a full board to a puzzle: giving every clue and taking clues away.

use guchopa_core::{Cell, Edge, Puzzle, Solution};
use guchopa_solver::ExactSolver;
use rand_core::Rng;

use crate::Style;
use crate::rng::Draw;

/// A clue of a puzzle: the given hand of a cell or the sign on an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clue {
    Given(Cell),
    Sign(Edge),
}

/// Turns a full board into a puzzle with as few clues as the order of the
/// removal allows, and with `solution` as its only solution.
///
/// The function starts from the puzzle that gives everything away, with a
/// hand in every cell and the most informative sign on every edge, and
/// tries to take each clue away once, in a random order that depends on the
/// `style`:
///
/// - [`Style::Mixed`]: the cells and the edges in one random order;
/// - [`Style::SignHeavy`]: the cells in random order and then the edges in
///   random order, which leaves few hands and many signs;
/// - [`Style::Classic`]: the signs all go first, whatever comes of it, and
///   then the cells are tried in random order.
///
/// A clue stays away when the puzzle without it still has exactly one
/// solution, which the [`ExactSolver`] decides, and is put back otherwise.
///
/// The result is *minimal*: it loses its single solution when any one of
/// its clues is removed. One pass is enough for that, because a clue that
/// could not be removed at some point cannot be removed from a puzzle with
/// even fewer clues. At least one given hand always remains, since renaming
/// the hands turns a solution of a puzzle without givens into another one.
///
/// The function works for both games and every board size.
///
/// ```
/// use guchopa_core::{Hands, Rules};
/// use guchopa_generator::{GameRng, Style, reduce, sample_solution};
/// use guchopa_solver::{ExactSolver, Uniqueness};
///
/// let rules = Rules { hands: Hands::Two };
/// let mut rng = GameRng::new(1);
/// let solution = sample_solution(&mut rng, rules, 6).expect("the size is sampled");
/// let puzzle = reduce(&mut rng, &solution, Style::Classic);
/// assert_eq!(puzzle.signs().count(), 0);
/// assert!(puzzle.givens().count() < 36);
/// assert_eq!(ExactSolver::new().uniqueness(&puzzle), Uniqueness::Unique(solution));
/// ```
pub fn reduce<R: Rng + ?Sized>(rng: &mut R, solution: &Solution, style: Style) -> Puzzle {
    let n = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    let mut clues: Vec<Clue> = Cell::all(n).map(Clue::Given).collect();
    let cells = clues.len();
    match style {
        Style::Mixed => {
            clues.extend(Edge::all(n).map(Clue::Sign));
            rng.shuffle(&mut clues);
        }
        Style::SignHeavy => {
            clues.extend(Edge::all(n).map(Clue::Sign));
            let (givens, signs) = clues.split_at_mut(cells);
            rng.shuffle(givens);
            rng.shuffle(signs);
        }
        Style::Classic => {
            for edge in Edge::all(n) {
                puzzle.remove_sign(edge);
            }
            rng.shuffle(&mut clues);
        }
    }

    let solver = ExactSolver::new();
    for clue in clues {
        match clue {
            Clue::Given(cell) => {
                let hand = puzzle.remove_given(cell);
                if !keeps_its_solution(&solver, &puzzle) {
                    puzzle
                        .set_given(cell, hand)
                        .expect("the hand was a given of the puzzle");
                }
            }
            Clue::Sign(edge) => {
                let sign = puzzle.remove_sign(edge);
                if !keeps_its_solution(&solver, &puzzle) {
                    puzzle
                        .set_sign(edge, sign)
                        .expect("the sign was a sign of the puzzle");
                }
            }
        }
    }
    puzzle
}

/// Whether a puzzle that lost a clue is still acceptable: it has exactly
/// one solution. Every clue of the puzzle comes from one full board, so
/// that board is the solution.
fn keeps_its_solution(solver: &ExactSolver, puzzle: &Puzzle) -> bool {
    solver.count(puzzle, 2) == 1
}

#[cfg(test)]
mod tests {
    use guchopa_core::{Hands, Rules, Sign};
    use guchopa_solver::Uniqueness;

    use super::*;
    use crate::rng::GameRng;
    use crate::sample::sample_solution;

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// Whether `puzzle` has one solution and loses it with any of its
    /// clues.
    fn is_minimal(solver: &ExactSolver, puzzle: &Puzzle) -> bool {
        if solver.count(puzzle, 2) != 1 {
            return false;
        }
        let givens = puzzle.givens().filled().all(|(cell, _)| {
            let mut fewer = puzzle.clone();
            fewer.remove_given(cell);
            solver.count(&fewer, 2) == 2
        });
        let signs = puzzle.signs().placed().all(|(edge, _)| {
            let mut fewer = puzzle.clone();
            fewer.remove_sign(edge);
            solver.count(&fewer, 2) == 2
        });
        givens && signs
    }

    #[test]
    fn a_reduced_puzzle_has_the_board_as_its_only_solution_and_is_minimal() {
        let solver = ExactSolver::new();
        let cases = [(TWO, 4, 20), (TWO, 6, 20), (TWO, 8, 4), (THREE, 6, 6)];
        for (rules, size, puzzles) in cases {
            for style in Style::ALL {
                let mut rng = GameRng::new(u64::from(size) + style as u64);
                for _ in 0..puzzles {
                    let solution = sample_solution(&mut rng, rules, size).unwrap();
                    let puzzle = reduce(&mut rng, &solution, style);
                    assert_eq!(puzzle.rules(), rules);
                    assert_eq!(puzzle.size(), size);
                    assert!(solution.satisfies(&puzzle));
                    assert_eq!(
                        solver.uniqueness(&puzzle),
                        Uniqueness::Unique(solution),
                        "{style:?}:\n{puzzle}"
                    );
                    assert!(is_minimal(&solver, &puzzle), "{style:?}:\n{puzzle}");
                    // Without a given, renaming the hands gives a second
                    // solution, so the removal never takes the last one.
                    assert!(puzzle.givens().count() >= 1, "{style:?}:\n{puzzle}");
                }
            }
        }
    }

    #[test]
    fn the_styles_differ_in_what_they_keep() {
        let puzzles = 30;
        // The numbers of givens and of signs, summed over the puzzles.
        let mut totals = [(0, 0); 3];
        for (style, total) in Style::ALL.into_iter().zip(&mut totals) {
            let mut rng = GameRng::new(6);
            for _ in 0..puzzles {
                let solution = sample_solution(&mut rng, TWO, 6).unwrap();
                let puzzle = reduce(&mut rng, &solution, style);
                total.0 += puzzle.givens().count();
                total.1 += puzzle.signs().count();
            }
        }
        let [mixed, sign_heavy, classic] = totals;
        // The classic style has no signs and the most givens.
        assert_eq!(classic.1, 0);
        assert!(classic.0 > mixed.0);
        // Trying the cells first leaves the fewest givens and the most
        // signs.
        assert!(sign_heavy.0 < mixed.0);
        assert!(sign_heavy.1 > mixed.1);
        // On average a mixed puzzle of size 6 keeps about 4 givens and 6
        // signs.
        assert!((3 * puzzles..=5 * puzzles).contains(&mixed.0), "{mixed:?}");
        assert!((5 * puzzles..=7 * puzzles).contains(&mixed.1), "{mixed:?}");
    }

    #[test]
    fn three_hands_get_signs_that_name_the_winner() {
        let mut rng = GameRng::new(9);
        let mut kinds = [0; 4];
        for _ in 0..6 {
            let solution = sample_solution(&mut rng, THREE, 6).unwrap();
            let puzzle = reduce(&mut rng, &solution, Style::SignHeavy);
            for (edge, sign) in puzzle.signs().placed() {
                assert_eq!(sign, solution.sign(edge));
                kinds[Sign::ALL.iter().position(|&kind| kind == sign).unwrap()] += 1;
            }
        }
        let [same, differ, first_wins, second_wins] = kinds;
        // "Different" says less than a sign that names the winner, so it
        // never appears.
        assert_eq!(differ, 0);
        assert!(same > 0 && first_wins > 0 && second_wins > 0, "{kinds:?}");
    }

    #[test]
    fn the_order_of_the_removal_follows_the_style() {
        // The board is the same for the three styles, and so is the start
        // of the random numbers, but the clues that are left differ.
        let solution = sample_solution(&mut GameRng::new(2), TWO, 6).unwrap();
        let reduced = Style::ALL.map(|style| reduce(&mut GameRng::new(5), &solution, style));
        assert_ne!(reduced[0], reduced[1]);
        assert_ne!(reduced[0], reduced[2]);
        assert_ne!(reduced[1], reduced[2]);
        // The same numbers give the same puzzle.
        for (style, puzzle) in Style::ALL.into_iter().zip(&reduced) {
            assert_eq!(&reduce(&mut GameRng::new(5), &solution, style), puzzle);
        }
    }

    #[test]
    fn a_style_takes_one_random_number_per_swap_of_its_shuffles() {
        use crate::testing::Counting;

        // 36 cells and 60 edges. A shuffle of k items takes k - 1 numbers
        // unless one is rejected, which the bounds below 96 do to fewer
        // than one number in forty million.
        let solution = sample_solution(&mut GameRng::new(2), TWO, 6).unwrap();
        for (style, expected) in [
            (Style::Mixed, 95),
            (Style::SignHeavy, 35 + 59),
            (Style::Classic, 35),
        ] {
            let mut rng = Counting::new(GameRng::new(5));
            reduce(&mut rng, &solution, style);
            assert_eq!(rng.taken(), expected, "{style:?}");
        }
    }

    #[test]
    fn boards_beyond_the_sampled_sizes_can_be_reduced() {
        // The solver finds a board of size 10, which the sampler does not
        // offer.
        let solver = ExactSolver::new();
        let blank = Puzzle::new(
            TWO,
            guchopa_core::Grid::new(10),
            guchopa_core::Signs::new(10),
        )
        .unwrap();
        let mut rng = GameRng::new(10);
        let solution = solver
            .solve_with(&blank, 1, |hands| rng.below(hands as u32) as usize)
            .pop()
            .unwrap();
        let puzzle = reduce(&mut rng, &solution, Style::Mixed);
        assert_eq!(solver.uniqueness(&puzzle), Uniqueness::Unique(solution));
        assert!(puzzle.givens().count() + puzzle.signs().count() < 60);
    }
}
