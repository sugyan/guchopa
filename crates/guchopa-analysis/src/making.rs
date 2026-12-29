//! The puzzles that the tables are about: attempts of the generator, and
//! puzzles of its removal with another limit, without the comfort condition
//! or with that condition where the generator does not ask for it.

#[cfg(test)]
use guchopa_core::Hands;
use guchopa_core::{Cell, Edge, Puzzle, Rules, Solution};
use guchopa_generator::{
    Draw, GameRng, GeneratorParams, MAX_ATTEMPTS, Style, generate_seeded, reduce, reduce_within,
    sample_solution,
};
use guchopa_solver::ExactSolver;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, StepCounts, Technique};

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

/// The number of the what-if steps in `counts`, short and long ones together.
pub fn what_ifs(counts: &StepCounts) -> u32 {
    counts.of(Technique::WhatIfShort) + counts.of(Technique::WhatIfLong)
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
/// logic solver solves it within some limits, and comfort if it is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Demands {
    /// The limits of the solver. Its highest tier is the cap of the removal.
    pub config: LogicConfig,
    /// How many what-ifs the solver may take, or `None` for any number.
    pub what_ifs: Option<u32>,
    /// Whether the puzzle has to be comfortable for the techniques up to the
    /// cap.
    pub comfort: bool,
}

impl Demands {
    /// What `reduce_within` asks for under the cap `cap`, in either game.
    pub fn of_the_generator(cap: Difficulty) -> Demands {
        Demands {
            config: LogicConfig {
                max_tier: cap,
                ..LogicConfig::default()
            },
            what_ifs: None,
            comfort: cap <= Difficulty::Medium,
        }
    }

    /// The solver that rates the puzzles: the one with these limits and with
    /// the techniques of every tier.
    pub fn rater(&self) -> LogicSolver {
        LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Master,
            ..self.config
        })
    }

    /// Whether `solver`, which has the limits of `config`, solves the puzzle
    /// with few enough what-ifs, and whether it is comfortable if it has to
    /// be.
    fn are_met(&self, solver: &LogicSolver, puzzle: &Puzzle) -> bool {
        let counts = match self.what_ifs {
            None => solver.count_steps(puzzle),
            // Where the short ones alone are too many, the solver stops early.
            Some(most) => solver.count_steps_up_to(puzzle, Technique::WhatIfShort, most),
        };
        let counts = counts.expect("the solver knows both games");
        counts.solved
            && self.what_ifs.is_none_or(|most| what_ifs(&counts) <= most)
            && (!self.comfort || solver.comfortable(puzzle) == Ok(true))
    }
}

/// The first attempt for `seed` of a generator that asks its puzzles for
/// `demands` and for nothing else.
pub fn attempt_with(seed: u64, rules: Rules, size: u8, style: Style, demands: &Demands) -> Puzzle {
    let mut rng = GameRng::new(seed);
    let solution = full_board(&mut rng, rules, size);
    reduce_with(&mut rng, &solution, style, demands)
}

/// The puzzle that the generator would make of `seed` for the difficulty that
/// is the cap of `demands` if it asked its puzzles for these: attempts like
/// those of `generate`, with [`reduce_with`] as the removal, until one has
/// that rating.
pub fn generated_with(
    seed: u64,
    rules: Rules,
    size: u8,
    style: Style,
    demands: &Demands,
) -> Option<Made> {
    let rater = demands.rater();
    let mut rng = GameRng::new(seed);
    (1..=MAX_ATTEMPTS).find_map(|attempts| {
        let solution = full_board(&mut rng, rules, size);
        let puzzle = reduce_with(&mut rng, &solution, style, demands);
        let is_reached = rating(&rater, &puzzle) == Some(demands.config.max_tier);
        is_reached.then_some(Made { puzzle, attempts })
    })
}

/// The removal of `reduce_within` with demands that need not be those of the
/// generator.
///
/// What the comfort and the limits do to the puzzles can only be measured
/// against a removal without the one and with other values of the others.
/// Such a removal has no use outside of these measurements, so it is written
/// here, out of the public parts of the generator, rather than as a choice
/// that the generator would have to offer. The order of the clues and the
/// random numbers are those of `reduce_within`: the tests hold the two to
/// each other under every cap.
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
    use crate::limits::Limit;
    use crate::profile::chain_lengths;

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
    fn the_removal_is_that_of_the_generator_under_every_cap() {
        let mut puzzles = 0;
        for (rules, size, seeds) in SEEDS {
            for style in Style::ALL {
                for cap in Difficulty::ALL {
                    let demands = Demands::of_the_generator(cap);
                    for seed in 0..seeds {
                        let mut rng = GameRng::new(seed);
                        let solution = full_board(&mut rng, rules, size);
                        let mut same = rng.clone();
                        let made = reduce_with(&mut rng, &solution, style, &demands);
                        let puzzle = reduce_within(&mut same, &solution, style, cap).unwrap();
                        assert_eq!(made, puzzle, "size {size}, {style}, {cap}, seed {seed}");
                        // Both leave the generator at the same place, so
                        // the next attempt is the same as well.
                        assert_eq!(rng.below(u32::MAX), same.below(u32::MAX));
                        puzzles += 1;
                    }
                }
            }
        }
        // 24 seeds, each in three styles and under five caps.
        assert_eq!(puzzles, 360);
    }

    #[test]
    fn the_comfort_is_what_a_removal_with_it_has_and_one_without_it_can_lack() {
        let exact = ExactSolver::new();
        let caps = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];
        // The puzzles that lack it, for each game and each cap.
        let mut lacking = [[0; 3]; 2];
        for (rules, size, seeds) in SEEDS {
            for style in Style::ALL {
                for cap in caps {
                    let logic = capped(cap);
                    let [without, with] = [false, true].map(|comfort| Demands {
                        comfort,
                        ..Demands::of_the_generator(cap)
                    });
                    for seed in 0..seeds {
                        let context = format!("size {size}, {style}, {cap}, seed {seed}");
                        let made = [without, with]
                            .map(|demands| attempt_with(seed, rules, size, style, &demands));
                        for puzzle in &made {
                            assert_eq!(exact.count(puzzle, 2), 1, "{context}");
                            assert_eq!(logic.solvable(puzzle), Ok(true), "{context}");
                        }
                        let [plain, comfortable] = made;
                        assert_eq!(logic.comfortable(&comfortable), Ok(true), "{context}");
                        let game = usize::from(rules == THREE);
                        let lacks = logic.comfortable(&plain) == Ok(false);
                        lacking[game][cap as usize] += u32::from(lacks);
                    }
                }
            }
        }
        let [two, three] = lacking;
        assert!(two[0] + two[1] > 20 && two[2] > 10, "{lacking:?}");
        assert!(three[0] + three[1] > 5 && three[2] > 2, "{lacking:?}");
    }

    #[test]
    fn the_limits_of_a_removal_are_kept_to() {
        // A limit on the number counts the what-ifs of both kinds, whatever
        // their length, and one on the length allows any number of them. The
        // puzzles of the generator go beyond each of these limits.
        const ANY: u32 = u32::MAX;
        let short = u32::from(LogicConfig::default().short_chain);
        let default = LogicSolver::default();
        let limits = [
            (None, ANY, ANY),
            (Some(Limit::WhatIfs(6)), 6, ANY),
            (Some(Limit::WhatIfs(3)), 3, ANY),
            (Some(Limit::WhatIfs(1)), 1, ANY),
            (Some(Limit::ShortWhatIfs(3)), 3, short),
            (Some(Limit::LongChain(4)), ANY, 4),
            (Some(Limit::LongChain(8)), ANY, 8),
        ];
        // The most what-ifs in a puzzle and the longest one, for each of the
        // limits.
        let mut seen = [(0, 0); 7];
        for rules in [TWO, THREE] {
            for seed in 0..24 {
                for ((limit, number, length), seen) in limits.into_iter().zip(&mut seen) {
                    let mut demands = Demands::of_the_generator(Difficulty::Master);
                    if let Some(limit) = limit {
                        limit.set(&mut demands);
                    }
                    let puzzle = attempt_with(seed, rules, 6, Style::SignHeavy, &demands);
                    assert_eq!(ExactSolver::new().count(&puzzle, 2), 1);
                    let result = default.solve_with_difficulty(&puzzle).unwrap();
                    assert!(result.solution.is_some());
                    let lengths = chain_lengths(&result.steps);
                    let most = lengths.len() as u32;
                    assert_eq!(
                        default.count_steps(&puzzle).map(|counts| what_ifs(&counts)),
                        Ok(most)
                    );
                    let longest = lengths.into_iter().max().unwrap_or(0) as u32;
                    let context = format!("{rules:?}, seed {seed}, {limit:?}: {most}, {longest}");
                    assert!(most <= number && longest <= length, "{context}");
                    *seen = (seen.0.max(most), seen.1.max(longest));
                }
            }
        }
        // Every limit is reached, and nothing else is limited with it.
        let [any, six, three, one, short_ones, up_to_4, up_to_8] = seen;
        assert!(any.0 > 6 && any.1 > 12, "{seen:?}");
        assert_eq!((six.0, three.0, one.0, short_ones.0), (6, 3, 1, 3));
        assert!(six.1 > 12 && three.1 > 12 && one.1 > 12, "{seen:?}");
        assert_eq!((up_to_8.1, up_to_4.1, short_ones.1), (8, 4, 4));
        assert!(up_to_8.0 > 6 && up_to_4.0 > 6, "{seen:?}");

        // A solver that lists no way to put a hand into a line has no
        // `hand-fit`.
        let mut demands = Demands::of_the_generator(Difficulty::Hard);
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
    fn a_request_with_other_demands_repeats_its_attempts_until_the_rating_fits() {
        let (mut most, mut compared) = (0, 0);
        for seed in 0..12 {
            let without = Demands {
                comfort: false,
                ..Demands::of_the_generator(Difficulty::Medium)
            };
            let made = generated_with(seed, TWO, 6, Style::Classic, &without)
                .expect("medium is within reach");
            assert_eq!(rated(&made.puzzle), Some(Difficulty::Medium));
            most = most.max(made.attempts);

            // With the demands of the generator, the attempts are its own.
            for (rules, style, cap) in [
                (TWO, Style::Classic, Difficulty::Medium),
                (TWO, Style::SignHeavy, Difficulty::Hard),
                (TWO, Style::Mixed, Difficulty::Master),
                (THREE, Style::SignHeavy, Difficulty::Master),
            ] {
                let request = GeneratorParams {
                    style,
                    difficulty: Some(cap),
                    ..GeneratorParams::new(rules, 6)
                };
                let demands = Demands::of_the_generator(cap);
                let made = generated_with(seed, rules, 6, style, &demands);
                assert!(made.is_some(), "{style}, seed {seed}");
                assert_eq!(made, generated(seed, &request), "{style}, seed {seed}");
                compared += 1;
            }
        }
        assert!(most > 1);
        assert_eq!(compared, 48);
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
