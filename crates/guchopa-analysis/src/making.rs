//! The puzzles that the tables are about: attempts of the generator, and
//! puzzles of its removal without the comfort condition or with another
//! limit.

use guchopa_core::{Cell, Edge, Hands, Puzzle, Rules, Solution};
use guchopa_generator::{
    Draw, GameRng, GeneratorParams, MAX_ATTEMPTS, MAX_WHAT_IF_STEPS, Style, generate_seeded,
    reduce, reduce_within, sample_solution,
};
use guchopa_solver::ExactSolver;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Technique};

/// The rules of the two-hand game.
#[cfg(test)]
pub const TWO: Rules = Rules { hands: Hands::Two };

/// The rules of the three-hand game.
#[cfg(test)]
pub const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// A puzzle together with the number of attempts that it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    /// The puzzle.
    pub puzzle: Puzzle,
    /// The attempts up to the one that gave the puzzle, that one included.
    pub attempts: u32,
}

/// The logic solver with the techniques up to `max_tier` and the default
/// limits.
pub fn capped(max_tier: Difficulty) -> LogicSolver {
    LogicSolver::new(LogicConfig {
        max_tier,
        ..LogicConfig::default()
    })
}

/// The rating of a puzzle by `solver`, or `None` when its techniques do
/// not solve it.
pub fn rating(solver: &LogicSolver, puzzle: &Puzzle) -> Option<Difficulty> {
    solver
        .solve_with_difficulty(puzzle)
        .expect("the solver knows both games")
        .difficulty
}

/// The full board that an attempt starts from.
fn full_board(rng: &mut GameRng, rules: Rules, size: u8) -> Solution {
    sample_solution(rng, rules, size).expect("the sizes are checked before anything is measured")
}

/// The puzzle of `seed` that is minimal for the uniqueness alone: the
/// removal without the logic solver, so the techniques may not solve it.
pub fn minimal(seed: u64, rules: Rules, size: u8, style: Style) -> Puzzle {
    let mut rng = GameRng::new(seed);
    let solution = full_board(&mut rng, rules, size);
    reduce(&mut rng, &solution, style)
}

/// The first attempt of the generator for `seed` under the cap `cap`,
/// whatever its rating. Unlike a request, it can be made for every
/// combination that the full boards allow, also for one that is not
/// offered.
pub fn attempt(seed: u64, rules: Rules, size: u8, style: Style, cap: Difficulty) -> Puzzle {
    let mut rng = GameRng::new(seed);
    let solution = full_board(&mut rng, rules, size);
    reduce_within(&mut rng, &solution, style, cap).expect("the solver knows both games")
}

/// The puzzle that the generator makes of `seed`, or `None` when none of
/// its attempts has the difficulty.
///
/// # Panics
///
/// Panics if the generator does not offer the request.
pub fn generated(seed: u64, params: &GeneratorParams) -> Option<Made> {
    assert!(params.is_offered(), "{params:?}");
    let generated = generate_seeded(seed, params).ok()?;
    Some(Made {
        puzzle: generated.puzzle,
        attempts: generated.stats.attempts,
    })
}

/// What a removal asks of a puzzle besides its single solution: that the
/// logic solver solves it within some limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Demands {
    /// The limits of the solver. Its highest tier is the cap of the removal.
    pub config: LogicConfig,
    /// How many steps of `what-if-short` the solver may take, or `None` for
    /// any number.
    pub what_ifs: Option<u32>,
}

impl Demands {
    /// What `reduce_within` asks for in a game under the cap `cap`, but for
    /// the comfort.
    pub fn of_the_generator(rules: Rules, cap: Difficulty) -> Demands {
        let few_what_ifs = rules.hands == Hands::Three && cap == Difficulty::Expert;
        Demands {
            config: capped(cap).config(),
            what_ifs: few_what_ifs.then_some(MAX_WHAT_IF_STEPS),
        }
    }

    /// Whether `solver`, which has the limits of `config`, solves the puzzle
    /// with few enough what-ifs.
    fn are_met(&self, solver: &LogicSolver, puzzle: &Puzzle) -> bool {
        let counts = match self.what_ifs {
            None => solver.count_steps(puzzle),
            Some(most) => solver.count_steps_up_to(puzzle, Technique::WhatIfShort, most),
        };
        counts.expect("the solver knows both games").solved
    }
}

/// The first attempt for `seed` of a generator that asks its puzzles for
/// `demands` and for nothing else, not even for comfort.
pub fn attempt_with(seed: u64, rules: Rules, size: u8, style: Style, demands: &Demands) -> Puzzle {
    let mut rng = GameRng::new(seed);
    let solution = full_board(&mut rng, rules, size);
    reduce_with(&mut rng, &solution, style, demands)
}

/// The puzzle that the generator would make of `seed` for a request if it did
/// not ask its easy and its medium puzzles to be comfortable: attempts like
/// those of `generate`, with [`reduce_with`] as the removal.
pub fn generated_without_comfort(
    seed: u64,
    rules: Rules,
    size: u8,
    style: Style,
    difficulty: Difficulty,
) -> Option<Made> {
    let rater = LogicSolver::default();
    let demands = Demands::of_the_generator(rules, difficulty);
    let mut rng = GameRng::new(seed);
    (1..=MAX_ATTEMPTS).find_map(|attempts| {
        let solution = full_board(&mut rng, rules, size);
        let puzzle = reduce_with(&mut rng, &solution, style, &demands);
        (rating(&rater, &puzzle) == Some(difficulty)).then_some(Made { puzzle, attempts })
    })
}

/// The removal of `reduce_within` without its test of the comfort, and with
/// limits that need not be those of the generator.
///
/// What the comfort and the limits do to the puzzles can only be measured
/// against a removal without the one and with other values of the others.
/// Such a removal has no use outside of these measurements, so it is written
/// here, out of the public parts of the generator, rather than as a choice
/// that the generator would have to offer. The order of the clues and the
/// random numbers are those of `reduce_within`: the tests hold the two to
/// each other, under the caps without comfort as they are and under the
/// others with the condition added here.
fn reduce_with(rng: &mut GameRng, solution: &Solution, style: Style, demands: &Demands) -> Puzzle {
    let exact = ExactSolver::new();
    let logic = LogicSolver::new(demands.config);
    reduce_while(rng, solution, style, |puzzle| {
        exact.count(puzzle, 2) == 1 && demands.are_met(&logic, puzzle)
    })
}

/// A clue of a puzzle: the given hand of a cell or the sign on an edge.
#[derive(Debug, Clone, Copy)]
enum Clue {
    Given(Cell),
    Sign(Edge),
}

/// Gives everything of `solution` away and tries to take each clue away in
/// the order of the `style`, pass after pass until one takes none. A clue
/// stays away when the puzzle without it is `acceptable`.
fn reduce_while(
    rng: &mut GameRng,
    solution: &Solution,
    style: Style,
    acceptable: impl Fn(&Puzzle) -> bool,
) -> Puzzle {
    let size = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    let mut givens: Vec<Clue> = Cell::all(size).map(Clue::Given).collect();
    let mut signs: Vec<Clue> = Edge::all(size).map(Clue::Sign).collect();
    let mut clues = match style {
        Style::Mixed => {
            givens.append(&mut signs);
            rng.shuffle(&mut givens);
            givens
        }
        Style::SignHeavy => {
            rng.shuffle(&mut givens);
            rng.shuffle(&mut signs);
            givens.append(&mut signs);
            givens
        }
        Style::Classic => {
            for edge in Edge::all(size) {
                puzzle.remove_sign(edge);
            }
            rng.shuffle(&mut givens);
            givens
        }
    };
    loop {
        let before = clues.len();
        clues.retain(|&clue| {
            let mut fewer = puzzle.clone();
            match clue {
                Clue::Given(cell) => drop(fewer.remove_given(cell)),
                Clue::Sign(edge) => drop(fewer.remove_sign(edge)),
            }
            let goes = acceptable(&fewer);
            if goes {
                puzzle = fewer;
            }
            !goes
        });
        if clues.len() == before {
            return puzzle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rating by the solver with its default limits.
    fn rated(puzzle: &Puzzle) -> Option<Difficulty> {
        rating(&LogicSolver::default(), puzzle)
    }

    /// The boards of the comparisons, with the number of seeds of each.
    const SEEDS: [(Rules, u8, u64); 5] = [
        (TWO, 4, 12),
        (TWO, 6, 6),
        (TWO, 8, 1),
        (THREE, 6, 4),
        (THREE, 9, 1),
    ];

    #[test]
    fn the_removal_without_comfort_is_that_of_the_generator_where_it_asks_for_none() {
        for (rules, size, seeds) in SEEDS {
            for style in Style::ALL {
                for cap in [Difficulty::Hard, Difficulty::Expert, Difficulty::Master] {
                    let demands = Demands::of_the_generator(rules, cap);
                    for seed in 0..seeds {
                        let mut rng = GameRng::new(seed);
                        let solution = full_board(&mut rng, rules, size);
                        let mut same = rng.clone();
                        let plain = reduce_with(&mut rng, &solution, style, &demands);
                        let puzzle = reduce_within(&mut same, &solution, style, cap).unwrap();
                        assert_eq!(plain, puzzle, "size {size}, {style}, {cap}, seed {seed}");
                        // Both leave the generator at the same place, so
                        // the next attempt is the same as well.
                        assert_eq!(rng.below(u32::MAX), same.below(u32::MAX));
                    }
                }
            }
        }
    }

    #[test]
    fn the_removal_without_comfort_lacks_the_comfort_and_nothing_else() {
        let exact = ExactSolver::new();
        let mut without = [0; 2];
        for (rules, size, seeds) in SEEDS {
            for style in Style::ALL {
                for cap in [Difficulty::Easy, Difficulty::Medium] {
                    let demands = Demands::of_the_generator(rules, cap);
                    let logic = capped(cap);
                    for seed in 0..seeds {
                        let context = format!("size {size}, {style}, {cap}, seed {seed}");
                        let mut rng = GameRng::new(seed);
                        let solution = full_board(&mut rng, rules, size);
                        let start = rng.clone();

                        // With the condition added, it is the removal of
                        // the generator.
                        let added = reduce_while(&mut rng, &solution, style, |puzzle| {
                            exact.count(puzzle, 2) == 1
                                && demands.are_met(&logic, puzzle)
                                && logic.comfortable(puzzle) == Ok(true)
                        });
                        let puzzle = reduce_within(&mut start.clone(), &solution, style, cap);
                        assert_eq!(Ok(added), puzzle, "{context}");

                        let plain = reduce_with(&mut start.clone(), &solution, style, &demands);
                        assert_eq!(exact.count(&plain, 2), 1, "{context}");
                        assert_eq!(logic.solvable(&plain), Ok(true), "{context}");
                        let game = usize::from(rules == THREE);
                        without[game] += u32::from(logic.comfortable(&plain) == Ok(false));
                    }
                }
            }
        }
        assert!(without[0] > 20 && without[1] > 5, "{without:?}");
    }

    #[test]
    fn the_limits_of_a_removal_are_kept_to() {
        // The puzzles of a removal that allows any number of what-ifs need
        // more of them now and then, and those of one that allows a single
        // one never do.
        let mut most = 0;
        for seed in 0..8 {
            let mut demands = Demands::of_the_generator(THREE, Difficulty::Expert);
            assert_eq!(demands.what_ifs, Some(MAX_WHAT_IF_STEPS));
            let puzzle = attempt_with(seed, THREE, 6, Style::Mixed, &demands);
            let same = attempt(seed, THREE, 6, Style::Mixed, Difficulty::Expert);
            assert_eq!(puzzle, same, "seed {seed}");
            for (allowed, bound) in [(Some(1), 1), (None, u32::MAX)] {
                demands.what_ifs = allowed;
                let puzzle = attempt_with(seed, THREE, 6, Style::Mixed, &demands);
                assert_eq!(ExactSolver::new().count(&puzzle, 2), 1);
                let counts = LogicSolver::default().count_steps(&puzzle).unwrap();
                assert!(counts.solved && counts.of(Technique::WhatIfLong) == 0);
                let what_ifs = counts.of(Technique::WhatIfShort);
                assert!(what_ifs <= bound, "seed {seed}: {what_ifs}");
                most = most.max(what_ifs);
            }
        }
        assert!(most > MAX_WHAT_IF_STEPS, "{most}");

        // A solver that lists no way to put a hand into a line has no
        // `hand-fit`.
        let mut demands = Demands::of_the_generator(THREE, Difficulty::Hard);
        demands.config.max_fits = 0;
        for seed in 0..3 {
            let puzzle = attempt_with(seed, THREE, 9, Style::Classic, &demands);
            let counts = LogicSolver::new(demands.config).count_steps(&puzzle);
            let counts = counts.unwrap();
            assert!(counts.solved && counts.of(Technique::HandFit) == 0);
        }
    }

    #[test]
    fn an_attempt_is_what_a_request_starts_with() {
        for seed in 0..8 {
            for style in Style::ALL {
                let any = GeneratorParams {
                    style,
                    ..GeneratorParams::new(TWO, 6)
                };
                let made = generated(seed, &any).expect("any rating will do");
                assert_eq!(made.attempts, 1);
                assert_eq!(
                    made.puzzle,
                    attempt(seed, TWO, 6, style, Difficulty::Master)
                );

                let medium = GeneratorParams {
                    difficulty: Some(Difficulty::Medium),
                    ..any
                };
                let made = generated(seed, &medium).expect("medium is within reach");
                let first = attempt(seed, TWO, 6, style, Difficulty::Medium);
                let reached = rated(&first) == Some(Difficulty::Medium);
                assert_eq!(made.attempts == 1, reached, "{style}, seed {seed}");
                assert_eq!(made.puzzle == first, reached, "{style}, seed {seed}");
            }
        }
    }

    #[test]
    fn a_request_without_comfort_repeats_its_attempts_until_the_rating_fits() {
        let mut most = 0;
        for seed in 0..12 {
            let made = generated_without_comfort(seed, TWO, 6, Style::Classic, Difficulty::Medium)
                .expect("medium is within reach");
            assert_eq!(rated(&made.puzzle), Some(Difficulty::Medium));
            most = most.max(made.attempts);

            // The removal asks for no comfort here, so the attempts are
            // those of the generator.
            let hard = GeneratorParams {
                style: Style::SignHeavy,
                difficulty: Some(Difficulty::Hard),
                ..GeneratorParams::new(TWO, 6)
            };
            let made = generated_without_comfort(seed, TWO, 6, Style::SignHeavy, Difficulty::Hard);
            assert_eq!(made, generated(seed, &hard), "seed {seed}");
        }
        assert!(most > 1);
    }

    #[test]
    fn a_minimal_puzzle_can_be_beyond_the_techniques() {
        let ratings: Vec<_> = (0..40)
            .map(|seed| rated(&minimal(seed, TWO, 6, Style::SignHeavy)))
            .collect();
        assert!(ratings.contains(&None));
        assert!(ratings.contains(&Some(Difficulty::Medium)));
    }
}
