//! From a full board to a puzzle: giving every clue and taking clues away.

use guchopa_core::{Cell, Edge, Puzzle, Solution};
use guchopa_solver::ExactSolver;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Technique, Unsupported};
use rand_core::Rng;

use crate::rng::Draw;
use crate::{MAX_WHAT_IF_STEPS, Style};

/// A clue of a puzzle: the given hand of a cell or the sign on an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clue {
    Given(Cell),
    Sign(Edge),
}

/// A removal in progress: a puzzle and the clues that it still holds and
/// that can be tried, in the order of the style.
struct Removal {
    puzzle: Puzzle,
    clues: Vec<Clue>,
}

impl Removal {
    /// The puzzle that gives everything of `solution` away, with a hand in
    /// every cell and the most informative sign on every edge, and its
    /// clues in a random order that depends on the `style`:
    ///
    /// - [`Style::Mixed`]: the cells and the edges in one random order;
    /// - [`Style::SignHeavy`]: the cells in random order and then the edges
    ///   in random order;
    /// - [`Style::Classic`]: the cells in random order. The signs are all
    ///   gone already, whatever comes of it.
    fn start<R: Rng + ?Sized>(rng: &mut R, solution: &Solution, style: Style) -> Removal {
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
        Removal { puzzle, clues }
    }

    /// Tries to take each remaining clue away once, in their order: a clue
    /// stays away when the puzzle without it is `acceptable` and is put
    /// back otherwise. Returns whether a clue went.
    fn pass(&mut self, mut acceptable: impl FnMut(&Puzzle) -> bool) -> bool {
        let puzzle = &mut self.puzzle;
        let before = self.clues.len();
        self.clues.retain(|&clue| match clue {
            Clue::Given(cell) => {
                let hand = puzzle.remove_given(cell);
                let stays = !acceptable(puzzle);
                if stays {
                    puzzle
                        .set_given(cell, hand)
                        .expect("the hand was a given of the puzzle");
                }
                stays
            }
            Clue::Sign(edge) => {
                let sign = puzzle.remove_sign(edge);
                let stays = !acceptable(puzzle);
                if stays {
                    puzzle
                        .set_sign(edge, sign)
                        .expect("the sign was a sign of the puzzle");
                }
                stays
            }
        });
        self.clues.len() < before
    }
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
/// Nothing here asks whether a person can solve the puzzle: some of these
/// puzzles are beyond every technique of the logic solver. [`reduce_within`]
/// keeps a puzzle within reach, and [`generate`](crate::generate) uses that
/// one.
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
    let mut removal = Removal::start(rng, solution, style);
    let exact = ExactSolver::new();
    removal.pass(|puzzle| has_one_solution(&exact, puzzle));
    removal.puzzle
}

/// Turns a full board into a puzzle with `solution` as its only solution
/// that the logic solver solves with the techniques up to the tier
/// `max_tier`, and with as few clues as the order of the removal allows.
///
/// The removal starts like [`reduce`], from every clue of the board in the
/// order of the `style`, and takes the same random numbers. A clue stays
/// away when the puzzle without it passes these tests, and is put back
/// otherwise:
///
/// 1. the puzzle still has exactly one solution, which the [`ExactSolver`]
///    decides. This test is the cheapest one and comes first;
/// 2. the [`LogicSolver`] with the default limits and the techniques up to
///    `max_tier` solves the puzzle ([`LogicSolver::solvable`]);
/// 3. under the caps [`Difficulty::Easy`] and [`Difficulty::Medium`] only:
///    the puzzle is *comfortable* for that solver
///    ([`LogicSolver::comfortable`]). The givens then open with at least
///    three cells that can be deduced, and on two ways through the puzzle
///    there is always more than one place to look. A puzzle that is only
///    asked to be solved with easy techniques often leaves a single place
///    at a time, which is no pleasure to play. A comfortable puzzle with
///    one solution is solved by the solver, so under these two caps the
///    third test answers the second one as well;
/// 4. under the cap [`Difficulty::Master`] only: the solver takes at most
///    [`MAX_WHAT_IF_STEPS`] steps of the technique
///    [`Technique::WhatIfShort`] on its way and none of the technique
///    [`Technique::WhatIfLong`], although both are of that tier.
///
/// The caps [`Difficulty::Hard`] and [`Difficulty::Expert`] have no
/// condition of their own. The techniques up to these tiers all conclude from
/// the board as it is, so a puzzle that is made under one of these caps needs
/// no what-if at all.
///
/// After the first pass over all clues, the clues that are left are tried
/// again in the same order, pass after pass, until a pass takes none. The
/// result is therefore *minimal under the cap*: without any one of its
/// clues it fails one of the tests. Its rating is at most `max_tier` and
/// can be lower.
///
/// The tests after the first are why one pass is not always enough. A clue
/// more makes a puzzle easier nearly always, but not always. A what-if
/// counts the deductions up to the first contradiction, and one more sign
/// can bring an earlier contradiction that rests on more deductions than
/// the solver follows. With one more clue the solver can also take another
/// way, on which it needs a what-if more. One more sign can change the pairs
/// that a rectangle counts with, and so take away what one of its sides rests
/// on. And a clue more can take a place to look away, by giving a cell that
/// was one. So a clue that could not go at first can sometimes go once
/// others are gone. Under the caps above the tier medium this is rare, and a
/// later pass usually only confirms the result of the first.
///
/// The function works for both games and every board size.
///
/// # Errors
///
/// Does not fail: the logic solver knows both games. The error is for a
/// game that it would not know.
///
/// ```
/// use guchopa_core::{Hands, Rules};
/// use guchopa_generator::{GameRng, Style, reduce_within, sample_solution};
/// use guchopa_solver::logic::{Difficulty, LogicSolver};
///
/// let rules = Rules { hands: Hands::Two };
/// let mut rng = GameRng::new(1);
/// let solution = sample_solution(&mut rng, rules, 6).expect("the size is sampled");
/// let puzzle = reduce_within(&mut rng, &solution, Style::Mixed, Difficulty::Medium)
///     .expect("a board of the two-hand game");
/// let rated = LogicSolver::default().solve_with_difficulty(&puzzle).unwrap();
/// assert_eq!(rated.solution, Some(solution));
/// assert!(rated.difficulty <= Some(Difficulty::Medium));
/// ```
pub fn reduce_within<R: Rng + ?Sized>(
    rng: &mut R,
    solution: &Solution,
    style: Style,
    max_tier: Difficulty,
) -> Result<Puzzle, Unsupported> {
    let exact = ExactSolver::new();
    let logic = solver_of(max_tier);
    let mut removal = Removal::start(rng, solution, style);
    while removal.pass(|puzzle| acceptable(&exact, &logic, puzzle)) {}
    Ok(removal.puzzle)
}

/// The solver that a removal under the cap `cap` asks: it has the techniques
/// up to that tier and the default limits, except that it follows no chain
/// beyond a short one. Only the tier master has what-ifs, so this says
/// nothing about the other caps.
fn solver_of(cap: Difficulty) -> LogicSolver {
    let limits = LogicConfig::default();
    LogicSolver::new(LogicConfig {
        max_tier: cap,
        long_chain: Some(limits.short_chain),
        ..limits
    })
}

/// Whether a puzzle that lost a clue passes the tests of [`reduce_within`]
/// under the cap of `logic`, which is the solver of that cap ([`solver_of`]).
///
/// The test of one solution is the cheapest and comes first. One more test
/// is enough: each of the others is only passed by a puzzle that `logic`
/// solves, so none has to ask for that on its own.
fn acceptable(exact: &ExactSolver, logic: &LogicSolver, puzzle: &Puzzle) -> bool {
    has_one_solution(exact, puzzle)
        && match logic.config().max_tier {
            Difficulty::Easy | Difficulty::Medium => is_comfortable(logic, puzzle),
            Difficulty::Hard | Difficulty::Expert => is_solved_by(logic, puzzle),
            Difficulty::Master => is_solved_with_few_what_ifs(logic, puzzle),
        }
}

/// Whether a puzzle that lost a clue still has exactly one solution. Every
/// clue of the puzzle comes from one full board, so that board is the
/// solution.
fn has_one_solution(exact: &ExactSolver, puzzle: &Puzzle) -> bool {
    exact.count(puzzle, 2) == 1
}

/// Whether the techniques of `logic` solve a puzzle.
fn is_solved_by(logic: &LogicSolver, puzzle: &Puzzle) -> bool {
    logic
        .solvable(puzzle)
        .expect("the solver knows the game of the board")
}

/// Whether the techniques of `logic` solve a puzzle and make at most
/// [`MAX_WHAT_IF_STEPS`] steps of the technique what-if-short on the way.
fn is_solved_with_few_what_ifs(logic: &LogicSolver, puzzle: &Puzzle) -> bool {
    logic
        .count_steps_up_to(puzzle, Technique::WhatIfShort, MAX_WHAT_IF_STEPS)
        .expect("the solver knows the game of the board")
        .solved
}

/// Whether a puzzle with one solution is comfortable for the techniques of
/// `logic`, which conclude from the board as it is: no what-if is among them.
///
/// Such a puzzle is also solved by `logic`: one of the two ways through
/// the puzzle that the condition follows takes the first instance on every
/// board, and without a what-if that is the path of the solver. The way ends
/// on a full board, and since every step holds in every solution of the
/// puzzle, that board is the one solution. This is so in both games: a step
/// of the three-hand game can also rule a hand out, and a hand is only ruled
/// out where no solution has it.
fn is_comfortable(logic: &LogicSolver, puzzle: &Puzzle) -> bool {
    logic
        .comfortable(puzzle)
        .expect("the solver knows the game of the board")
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

    /// The tests of the removal under the cap `cap`, each of them asked for
    /// and none of them left out because another one answers it: one
    /// solution, which the techniques up to the cap find, under the caps easy
    /// and medium a comfortable puzzle, and at most three what-ifs, none of
    /// them a long one. The solver here follows a chain of any length that it
    /// has a name for, so its steps tell what the puzzle needs.
    fn passes(exact: &ExactSolver, cap: Difficulty, puzzle: &Puzzle) -> bool {
        let logic = LogicSolver::new(LogicConfig {
            max_tier: cap,
            ..LogicConfig::default()
        });
        let result = logic.solve_with_difficulty(puzzle).unwrap();
        let steps = |technique| {
            let steps = result.steps.iter();
            steps.filter(|step| step.technique == technique).count()
        };
        let comfort = matches!(cap, Difficulty::Easy | Difficulty::Medium);
        exact.count(puzzle, 2) == 1
            && result.solution.is_some()
            && (!comfort || logic.comfortable(puzzle) == Ok(true))
            && steps(Technique::WhatIfShort) <= 3
            && steps(Technique::WhatIfLong) == 0
    }

    /// The first clue of `puzzle` without which it still passes the tests
    /// of the removal under the cap `cap`, if there is one.
    fn spare_clue(exact: &ExactSolver, cap: Difficulty, puzzle: &Puzzle) -> Option<Clue> {
        let givens = puzzle.givens().filled().map(|(cell, _)| Clue::Given(cell));
        let signs = puzzle.signs().placed().map(|(edge, _)| Clue::Sign(edge));
        givens.chain(signs).find(|&clue| {
            let mut fewer = puzzle.clone();
            match clue {
                Clue::Given(cell) => drop(fewer.remove_given(cell)),
                Clue::Sign(edge) => drop(fewer.remove_sign(edge)),
            }
            passes(exact, cap, &fewer)
        })
    }

    /// Checks the puzzles of the removal under every cap: for every size of
    /// `sizes`, that many of each style. Returns how many have each rating.
    fn check_reduced(rules: Rules, sizes: &[(u8, u64)]) -> [u32; 5] {
        let exact = ExactSolver::new();
        let rater = LogicSolver::default();
        let mut ratings = [0; 5];
        for &(size, puzzles) in sizes {
            for style in Style::ALL {
                for max_tier in Difficulty::ALL {
                    let mut rng = GameRng::new(u64::from(size) + style as u64);
                    for _ in 0..puzzles {
                        let solution = sample_solution(&mut rng, rules, size).unwrap();
                        let puzzle = reduce_within(&mut rng, &solution, style, max_tier).unwrap();
                        let context = format!("{style:?}, {max_tier}:\n{puzzle}");
                        assert_eq!((puzzle.rules(), puzzle.size()), (rules, size));
                        assert_eq!(
                            exact.uniqueness(&puzzle),
                            Uniqueness::Unique(solution.clone()),
                            "{context}"
                        );
                        assert!(passes(&exact, max_tier, &puzzle), "{context}");
                        let rated = rater.solve_with_difficulty(&puzzle).unwrap();
                        assert_eq!(rated.solution, Some(solution), "{context}");
                        let rating = rated.difficulty.expect("a solved puzzle is rated");
                        assert!(rating <= max_tier, "{context}");
                        ratings[rating as usize] += 1;

                        // No clue can go: without it the puzzle has more
                        // solutions, is beyond the tier, is no longer
                        // comfortable where that is asked, or asks for too
                        // many or too long what-ifs.
                        assert_eq!(spare_clue(&exact, max_tier, &puzzle), None, "{context}");
                        assert!(puzzle.givens().count() >= 1, "{context}");
                        if style == Style::Classic {
                            assert_eq!(puzzle.signs().count(), 0, "{context}");
                        }
                        // With three hands a sign tells who wins.
                        let differ = puzzle.signs().placed();
                        let differ = differ.filter(|&(_, sign)| sign == Sign::Differ);
                        assert!(rules == TWO || differ.count() == 0, "{context}");
                    }
                }
            }
        }
        ratings
    }

    #[test]
    fn a_puzzle_reduced_within_a_tier_is_solved_within_it_and_minimal_under_it() {
        let ratings = check_reduced(TWO, &[(4, 8), (6, 8), (8, 1)]);
        // The puzzles come in every rating.
        assert!(ratings.iter().all(|&count| count > 0), "{ratings:?}");
    }

    #[test]
    fn a_puzzle_of_three_hands_reduced_within_a_tier_is_minimal_under_it() {
        // An expert puzzle is rare at 6x6.
        let ratings = check_reduced(THREE, &[(6, 3), (9, 1)]);
        assert!(ratings.iter().all(|&count| count > 0), "{ratings:?}");
    }

    #[test]
    #[ignore = "asks about every clue of 630 puzzles; run it in release mode"]
    fn many_puzzles_of_three_hands_reduced_within_a_tier_are_minimal_under_it() {
        let ratings = check_reduced(THREE, &[(6, 26), (9, 16)]);
        println!("{ratings:?}");
        assert!(ratings.iter().all(|&count| count > 10), "{ratings:?}");
    }

    /// Compares the test of the removal with its definition under every cap,
    /// on the puzzles that a removal comes through: for every size of
    /// `sizes`, that many boards of each style, from which every `stride`th
    /// clue in the order of the style is taken for as long as one solution is
    /// left, and then the puzzle that is minimal for that alone. Returns for
    /// every cap how many puzzles the test accepts and how many it refuses.
    fn compare_with_definition(
        rules: Rules,
        sizes: &[(u8, u64)],
        stride: usize,
    ) -> [[usize; 2]; 5] {
        let exact = ExactSolver::new();
        let mut seen = [[0; 2]; 5];
        let mut compare = |puzzle: &Puzzle| {
            for (max_tier, seen) in Difficulty::ALL.into_iter().zip(&mut seen) {
                let accepted = acceptable(&exact, &solver_of(max_tier), puzzle);
                let expected = passes(&exact, max_tier, puzzle);
                assert_eq!(accepted, expected, "{max_tier}:\n{puzzle}");
                seen[usize::from(!accepted)] += 1;
            }
        };
        for &(size, boards) in sizes {
            for style in Style::ALL {
                for seed in 0..boards {
                    let mut rng = GameRng::new(seed);
                    let solution = sample_solution(&mut rng, rules, size).unwrap();
                    let mut removal = Removal::start(&mut rng, &solution, style);
                    let mut asked = 0;
                    removal.pass(|puzzle| {
                        // One puzzle in `stride` is looked at whether or
                        // not the removal goes on from it.
                        asked += 1;
                        if asked % stride == 0 {
                            compare(puzzle);
                        }
                        has_one_solution(&exact, puzzle)
                    });
                    compare(&removal.puzzle);
                }
            }
        }
        seen
    }

    #[test]
    fn the_test_of_the_removal_is_its_definition() {
        for (rules, sizes, stride) in [(TWO, [(6, 3)], 4), (THREE, [(6, 3)], 4)] {
            let seen = compare_with_definition(rules, &sizes, stride);
            let both = seen
                .iter()
                .all(|&[accepted, refused]| accepted > 20 && refused > 20);
            assert!(both, "{rules:?}: {seen:?}");
        }
    }

    #[test]
    #[ignore = "asks about 54,000 puzzles under every cap; run it in release mode"]
    fn the_test_of_the_removal_is_its_definition_on_many_puzzles() {
        for (rules, sizes) in [
            (TWO, [(4, 60), (6, 60), (8, 10)]),
            (THREE, [(6, 100), (9, 12), (12, 1)]),
        ] {
            let seen = compare_with_definition(rules, &sizes, 1);
            println!("{rules:?}: {seen:?}");
            let both = seen.iter().flatten().all(|&puzzles| puzzles > 1_000);
            assert!(both, "{rules:?}: {seen:?}");
        }
    }

    /// Puzzles that the solver solves with exactly three what-ifs, none of
    /// them long, one of each game.
    const THREE_WHAT_IFS: [&str; 2] = [
        "
        +-------------+
        | . . . . . . |
        |   x x   =   |
        | P . . . . . |
        | =           |
        | . . . . . . |
        |             |
        | . . .x. . . |
        |             |
        | . .x. . R . |
        |             |
        | . P P . R . |
        +-------------+",
        "hands=3
        +-------------+
        | . . . .<. . |
        |             |
        | . . . . S . |
        | v   =       |
        | . . .<. . . |
        |     v       |
        | .=. . R . R |
        |   =       v |
        | . . .=. . . |
        |             |
        | . .>. . . . |
        +-------------+",
    ];

    /// Puzzles that take four of them.
    const FOUR_WHAT_IFS: [&str; 2] = [
        "
        +-------------+
        | . . . P . . |
        |         =   |
        | . R . . . . |
        | =           |
        | . . . P . . |
        |             |
        | . . . . . R |
        |             |
        | P . . .=. . |
        |     x       |
        | . . . . . P |
        +-------------+",
        "hands=3
        +-------------+
        | R . P . . . |
        |         v   |
        | . . . .=. . |
        |   v         |
        | . . . . . . |
        |             |
        | .=. . R . . |
        |             |
        | . . . . P . |
        |   = = ^     |
        | S . . . . . |
        +-------------+",
    ];

    /// Puzzles that take a single one, which is long.
    const ONE_LONG_WHAT_IF: [&str; 2] = [
        "
        +-------------+
        | . . . . . . |
        |       =   x |
        | . . . . . . |
        |           x |
        | . .=. . . . |
        |   =         |
        | P . . . . . |
        |           x |
        | . . . .x. . |
        |   = x       |
        | .x. . .x. . |
        +-------------+",
        "hands=3
        +-------------+
        | .<. . . .<. |
        |             |
        | . . R .>. . |
        |         =   |
        | .>. .=.>. . |
        | v         ^ |
        | . . . . P . |
        |             |
        | . .>. . . . |
        | v       v   |
        | . . . . . . |
        +-------------+",
    ];

    #[test]
    fn a_master_puzzle_of_either_game_may_need_three_short_what_ifs_and_no_long_one() {
        assert_eq!(MAX_WHAT_IF_STEPS, 3);
        let exact = ExactSolver::new();
        for (texts, short, long) in [
            (THREE_WHAT_IFS, 3, 0),
            (FOUR_WHAT_IFS, 4, 0),
            (ONE_LONG_WHAT_IF, 0, 1),
        ] {
            for (text, rules) in texts.into_iter().zip([TWO, THREE]) {
                let puzzle: Puzzle = text.parse().unwrap();
                assert_eq!(puzzle.rules(), rules);
                assert_eq!(exact.count(&puzzle, 2), 1);
                // All of them are master puzzles, and the number and the
                // length of the what-ifs are all that keeps some of them
                // from being made as one.
                let rater = LogicSolver::default();
                let rated = rater.solve_with_difficulty(&puzzle).unwrap();
                assert_eq!(rated.difficulty, Some(Difficulty::Master));
                let counts = rater.count_steps(&puzzle).unwrap();
                assert_eq!(counts.of(Technique::WhatIfShort), short);
                assert_eq!(counts.of(Technique::WhatIfLong), long);
                for cap in Difficulty::ALL {
                    let expected = cap == Difficulty::Master && (short, long) == (3, 0);
                    let accepted = acceptable(&exact, &solver_of(cap), &puzzle);
                    assert_eq!(accepted, expected, "{cap}:\n{puzzle}");
                }
            }
        }
    }

    #[test]
    fn the_puzzles_of_the_cap_master_keep_the_clues_that_the_limits_take() {
        // From the same boards and in the same order of the clues, a removal
        // that lets the solver follow every chain that it has a name for, as
        // often as it likes, leaves puzzles with more what-ifs and with
        // longer ones.
        let exact = ExactSolver::new();
        let rater = LogicSolver::default();
        for rules in [TWO, THREE] {
            let (mut many, mut long) = (0, 0);
            for seed in 70..82 {
                let mut rng = GameRng::new(seed);
                let solution = sample_solution(&mut rng, rules, 6).unwrap();
                let mut same = rng.clone();
                let mut removal = Removal::start(&mut rng, &solution, Style::SignHeavy);
                while removal
                    .pass(|puzzle| has_one_solution(&exact, puzzle) && is_solved_by(&rater, puzzle))
                {
                }
                let counts = rater.count_steps(&removal.puzzle).unwrap();
                many += u32::from(counts.of(Technique::WhatIfShort) > MAX_WHAT_IF_STEPS);
                long += u32::from(counts.of(Technique::WhatIfLong) > 0);

                let puzzle =
                    reduce_within(&mut same, &solution, Style::SignHeavy, Difficulty::Master);
                let counts = rater.count_steps(&puzzle.unwrap()).unwrap();
                assert!(counts.solved);
                assert!(counts.of(Technique::WhatIfShort) <= MAX_WHAT_IF_STEPS);
                assert_eq!(counts.of(Technique::WhatIfLong), 0);
            }
            assert!(many > 0 && long > 0, "{rules:?}: {many}, {long}");
        }
    }

    #[test]
    fn the_cap_of_the_highest_tier_keeps_what_the_techniques_cannot_solve_away() {
        // Some puzzles that are only asked to have one solution are beyond
        // the techniques. From the same boards and in the same order of
        // the clues, the removal under the highest tier leaves none that
        // is.
        let rater = LogicSolver::default();
        let rating = |puzzle: &Puzzle| rater.solve_with_difficulty(puzzle).unwrap().difficulty;
        let mut unrated = 0;
        for seed in 0..12 {
            let mut rng = GameRng::new(seed);
            let solution = sample_solution(&mut rng, TWO, 6).unwrap();
            let after_the_board = rng.clone();
            let free = reduce(&mut rng, &solution, Style::SignHeavy);
            let mut rng = after_the_board;
            let within =
                reduce_within(&mut rng, &solution, Style::SignHeavy, Difficulty::Master).unwrap();
            if rating(&free).is_none() {
                unrated += 1;
                assert_ne!(free, within);
            }
            assert!(rating(&within).is_some(), "seed {seed}:\n{within}");
        }
        assert!(unrated > 0);
    }

    #[test]
    fn one_pass_under_a_cap_is_not_always_enough() {
        // On each of these boards the first pass keeps a clue that can go
        // once others are gone. On the first one, a sign stays because the
        // chain of a what-if has five deductions without it, one more than
        // the solver follows; once some other signs are gone it has four. On
        // the second one, the solver takes four what-ifs without a sign, and
        // only three of them once others are gone.
        let exact = ExactSolver::new();
        let cap = Difficulty::Master;
        let logic = solver_of(cap);
        for (rules, seed) in [(TWO, 109), (THREE, 105)] {
            let board = |rng: &mut GameRng| sample_solution(rng, rules, 6).unwrap();
            let mut rng = GameRng::new(seed);
            let solution = board(&mut rng);
            let mut removal = Removal::start(&mut rng, &solution, Style::SignHeavy);
            assert!(removal.pass(|puzzle| acceptable(&exact, &logic, puzzle)));
            let spare = spare_clue(&exact, cap, &removal.puzzle);
            assert!(matches!(spare, Some(Clue::Sign(_))), "{spare:?}");

            // The passes after the first take it, and the last one takes
            // nothing.
            let mut rng = GameRng::new(seed);
            let solution = board(&mut rng);
            let puzzle = reduce_within(&mut rng, &solution, Style::SignHeavy, cap).unwrap();
            assert_eq!(spare_clue(&exact, cap, &puzzle), None);
            let clues = |puzzle: &Puzzle| puzzle.givens().count() + puzzle.signs().count();
            assert!(clues(&puzzle) < clues(&removal.puzzle));
            while removal.pass(|puzzle| acceptable(&exact, &logic, puzzle)) {}
            assert_eq!(removal.puzzle, puzzle);
        }
    }

    #[test]
    fn the_caps_easy_and_medium_ask_for_comfort() {
        // The removal that only asks for one solution within the tier,
        // on the same boards and in the same order of the clues, leaves
        // more puzzles that are not comfortable than ones that are. The
        // removal under the two lowest caps leaves only comfortable ones,
        // and keeps more clues for it in every style.
        let exact = ExactSolver::new();
        let clues = |puzzle: &Puzzle| puzzle.givens().count() + puzzle.signs().count();
        for max_tier in [Difficulty::Easy, Difficulty::Medium] {
            let logic = solver_of(max_tier);
            let plain =
                |puzzle: &Puzzle| has_one_solution(&exact, puzzle) && is_solved_by(&logic, puzzle);
            let mut uncomfortable = 0;
            for style in Style::ALL {
                let (mut fewer, mut more) = (0, 0);
                for seed in 0..12 {
                    let mut rng = GameRng::new(seed);
                    let solution = sample_solution(&mut rng, TWO, 6).unwrap();
                    let after_the_board = rng.clone();
                    let mut removal = Removal::start(&mut rng, &solution, style);
                    while removal.pass(plain) {}
                    if logic.comfortable(&removal.puzzle) == Ok(false) {
                        uncomfortable += 1;
                    }
                    fewer += clues(&removal.puzzle);

                    let mut rng = after_the_board;
                    let puzzle = reduce_within(&mut rng, &solution, style, max_tier).unwrap();
                    let context = format!("{style:?}, {max_tier}, seed {seed}:\n{puzzle}");
                    assert_eq!(logic.comfortable(&puzzle), Ok(true), "{context}");
                    assert_eq!(logic.solvable(&puzzle), Ok(true), "{context}");
                    more += clues(&puzzle);
                }
                assert!(more > fewer, "{style:?}, {max_tier}: {more}, {fewer}");
            }
            assert!(uncomfortable > 3 * 12 / 2, "{max_tier}: {uncomfortable}");
        }
    }

    #[test]
    fn the_caps_above_medium_do_not_ask_for_comfort() {
        // Under these caps a clue goes whenever the puzzle keeps its one
        // solution within the tier, with few what-ifs where the tier has
        // them, and a good part of the puzzles is not comfortable for the
        // techniques of a line up to the cap.
        let exact = ExactSolver::new();
        for max_tier in [Difficulty::Hard, Difficulty::Expert, Difficulty::Master] {
            let logic = solver_of(max_tier);
            let plain = |puzzle: &Puzzle| {
                has_one_solution(&exact, puzzle) && is_solved_with_few_what_ifs(&logic, puzzle)
            };
            let mut uncomfortable = 0;
            for style in Style::ALL {
                for seed in 0..6 {
                    let mut rng = GameRng::new(seed);
                    let solution = sample_solution(&mut rng, TWO, 6).unwrap();
                    let after_the_board = rng.clone();
                    let mut removal = Removal::start(&mut rng, &solution, style);
                    while removal.pass(plain) {}

                    let mut rng = after_the_board;
                    let puzzle = reduce_within(&mut rng, &solution, style, max_tier).unwrap();
                    assert_eq!(puzzle, removal.puzzle, "{style:?}, {max_tier}, seed {seed}");
                    if logic.comfortable(&puzzle) == Ok(false) {
                        uncomfortable += 1;
                    }
                }
            }
            assert!(uncomfortable >= 3 * 6 / 3, "{max_tier}: {uncomfortable}");
        }
    }

    #[test]
    fn a_later_pass_under_a_cap_with_comfort_often_takes_a_clue() {
        // A clue more can take a place to look away, so a clue that had
        // to stay in the first pass can go once others are gone. Under
        // the cap easy this happens on a good part of the boards.
        let exact = ExactSolver::new();
        let logic = solver_of(Difficulty::Easy);
        let acceptable =
            |puzzle: &Puzzle| has_one_solution(&exact, puzzle) && is_comfortable(&logic, puzzle);
        let boards = 40;
        let mut later = 0;
        for seed in 0..boards {
            let mut rng = GameRng::new(seed);
            let solution = sample_solution(&mut rng, TWO, 6).unwrap();
            let after_the_board = rng.clone();
            let mut removal = Removal::start(&mut rng, &solution, Style::Mixed);
            assert!(removal.pass(acceptable));
            let after_one_pass = removal.puzzle.clone();
            if removal.pass(acceptable) {
                later += 1;
                while removal.pass(acceptable) {}
                assert_ne!(removal.puzzle, after_one_pass);
            }
            let mut rng = after_the_board;
            let puzzle =
                reduce_within(&mut rng, &solution, Style::Mixed, Difficulty::Easy).unwrap();
            assert_eq!(puzzle, removal.puzzle, "seed {seed}");
        }
        assert!((boards / 8..boards / 2).contains(&later), "{later}");
    }

    #[test]
    fn the_removal_within_a_tier_takes_the_numbers_of_the_plain_one() {
        use crate::testing::Counting;

        for rules in [TWO, THREE] {
            let solution = sample_solution(&mut GameRng::new(2), rules, 6).unwrap();
            for (style, expected) in [
                (Style::Mixed, 95),
                (Style::SignHeavy, 35 + 59),
                (Style::Classic, 35),
            ] {
                for max_tier in Difficulty::ALL {
                    let mut rng = Counting::new(GameRng::new(5));
                    reduce_within(&mut rng, &solution, style, max_tier).unwrap();
                    assert_eq!(rng.taken(), expected, "{rules:?}, {style:?}, {max_tier}");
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
    fn a_board_of_the_chain_can_be_reduced() {
        // Above 8x8 the sampler draws the full board in another way, and
        // both removals take such a board like any other.
        let exact = ExactSolver::new();
        let rater = LogicSolver::default();
        let mut rng = GameRng::new(10);
        let solution = sample_solution(&mut rng, TWO, 10).unwrap();

        let puzzle = reduce(&mut rng, &solution, Style::Mixed);
        assert_eq!(
            exact.uniqueness(&puzzle),
            Uniqueness::Unique(solution.clone())
        );
        assert!(is_minimal(&exact, &puzzle), "{puzzle}");
        assert!(puzzle.givens().count() + puzzle.signs().count() < 60);

        for max_tier in [Difficulty::Medium, Difficulty::Master] {
            let puzzle = reduce_within(&mut rng, &solution, Style::Mixed, max_tier).unwrap();
            assert_eq!(
                exact.uniqueness(&puzzle),
                Uniqueness::Unique(solution.clone())
            );
            assert_eq!(spare_clue(&exact, max_tier, &puzzle), None, "{puzzle}");
            let rated = rater.solve_with_difficulty(&puzzle).unwrap();
            assert_eq!(rated.solution.as_ref(), Some(&solution));
            assert!(rated.difficulty <= Some(max_tier), "{puzzle}");
        }
    }
}
