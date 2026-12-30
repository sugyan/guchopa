#![doc = include_str!("../README.md")]

mod capability;
mod chain;
mod reduce;
mod rng;
mod sample;
#[cfg(feature = "serde")]
mod serde_impl;
mod squares;
#[cfg(test)]
mod testing;

use std::fmt;

use guchopa_core::{Hands, Puzzle, Rules, Solution};
use guchopa_solver::logic::{Difficulty, LogicSolver};
use rand_core::Rng;

pub use capability::{Capability, capabilities};
pub use chain::{SwitchChain, chain_proposals, diagonal_board};
pub use reduce::{reduce, reduce_within};
pub use rng::{Draw, GameRng};
pub use sample::{NotSampled, exact_sizes, sample_solution, sampled_sizes};
pub use squares::FrequencySquares;

use capability::capability;

/// The version of the generator.
///
/// A seed and its parameters give the same puzzle for as long as this
/// number stays the same. It grows by one with every change that makes a
/// seed give a different puzzle, in either game. It stays when a request
/// that was refused before gets a puzzle.
///
/// What a seed means at a size includes how its full boards are drawn. For
/// the boards of 10x10 and 12x12 that is the chain of [`sample_solution`]:
/// the board it starts from, its moves, the order of the draws of a proposal
/// and the number of its proposals.
pub const GENERATOR_VERSION: u32 = 4;

/// The largest number of attempts that [`generate`] makes at a puzzle of a
/// chosen difficulty before it gives up.
///
/// The [capability table](capabilities) lists a difficulty only where at
/// least one attempt in twenty reaches it, so running out of attempts is
/// next to impossible for a request that the table allows: fewer than one
/// request in a million does.
pub const MAX_ATTEMPTS: u32 = 300;

/// The largest number of steps of the technique
/// [`WhatIfShort`](guchopa_solver::logic::Technique::WhatIfShort) that the
/// logic solver may take on its way through a puzzle that is made under the
/// cap master, in either game.
///
/// To try a hand and follow it is the most tiring step that a puzzle can ask
/// for, and without a limit a master puzzle can need many of them, one after
/// the other. [`reduce_within`] keeps the clues that it takes to get along
/// with this number, and also those that it takes to need no
/// [`WhatIfLong`](guchopa_solver::logic::Technique::WhatIfLong) at all. A
/// puzzle under a lower cap has no what-if in the first place. The limit is no
/// part of the rating: a puzzle from elsewhere that needs more of these
/// steps, or a long one, is a master puzzle as well.
pub const MAX_WHAT_IF_STEPS: u32 = 3;

/// The board sizes that [`generate`] offers for `rules` in at least one
/// style, in ascending order: the sizes of the [capability
/// table](capabilities).
///
/// These are 4, 6, 8, 10 and 12 for the two-hand game and 6 and 9 for the
/// three-hand game. [`sample_solution`], [`reduce`] and [`reduce_within`]
/// also work for larger boards of both games.
pub const fn supported_sizes(rules: Rules) -> &'static [u8] {
    match rules.hands {
        Hands::Two => &[4, 6, 8, 10, 12],
        Hands::Three => &[6, 9],
    }
}

/// Which clues a puzzle keeps: the order in which [`reduce`] and
/// [`reduce_within`] try to take the clues of a full board away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    /// Hands and signs are tried in one random order. A puzzle usually
    /// keeps some of both. On a small board the signs can all go: about
    /// two in a hundred puzzles of size 4 that are made without a
    /// difficulty show hands only, like a classic one, and about nine in a
    /// hundred of the easy ones.
    #[default]
    Mixed,
    /// All hands are tried before the signs. A puzzle keeps one hand,
    /// now and then two when it is an easy one, and many signs.
    SignHeavy,
    /// All signs are removed first. A puzzle has given hands only.
    Classic,
}

impl Style {
    /// Every style.
    pub const ALL: [Style; 3] = [Style::Mixed, Style::SignHeavy, Style::Classic];

    /// The name of the style in data and on a command line: `mixed`,
    /// `sign-heavy` or `classic`.
    pub const fn name(self) -> &'static str {
        match self {
            Style::Mixed => "mixed",
            Style::SignHeavy => "sign-heavy",
            Style::Classic => "classic",
        }
    }

    /// The style with the given [name](Style::name), or `None` when there
    /// is no such style.
    pub fn from_name(name: &str) -> Option<Style> {
        Style::ALL.into_iter().find(|style| style.name() == name)
    }
}

/// Writes the [name](Style::name) of the style.
impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// What kind of puzzle [`generate`] makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GeneratorParams {
    /// The rules of the game.
    pub rules: Rules,
    /// The number of rows and columns of the board.
    pub size: u8,
    /// Which clues the puzzle keeps.
    pub style: Style,
    /// The rating that the puzzle has to have, or `None` for a puzzle of
    /// any difficulty. With three hands that is any difficulty up to the
    /// highest one that the [capability table](capabilities) lists for the
    /// size and the style.
    pub difficulty: Option<Difficulty>,
}

impl GeneratorParams {
    /// The parameters for a puzzle of the given rules and size in the
    /// default style, [`Style::Mixed`], and of any difficulty.
    pub const fn new(rules: Rules, size: u8) -> GeneratorParams {
        GeneratorParams {
            rules,
            size,
            style: Style::Mixed,
            difficulty: None,
        }
    }

    /// Whether [`generate`] offers what the parameters ask for: the
    /// [capability table](capabilities) has an entry for the rules, the
    /// size and the style, and the entry lists the difficulty, if one is
    /// asked for.
    pub fn is_offered(&self) -> bool {
        self.cap().is_some()
    }

    /// The cap under which [`generate`] makes the puzzle: the difficulty
    /// that is asked for or, without one, the highest that the game lets a
    /// puzzle have. `None` when the request is not offered.
    fn cap(&self) -> Option<Difficulty> {
        let entry = capability(self.rules, self.size, self.style)?;
        match (self.difficulty, self.rules.hands) {
            (Some(target), _) => entry.difficulties.contains(&target).then_some(target),
            (None, Hands::Two) => Some(Difficulty::Master),
            // A line of this game can end below master, and a puzzle of any
            // difficulty stays within its line.
            (None, Hands::Three) => entry.difficulties.last().copied(),
        }
    }
}

/// Numbers that describe a generated puzzle and its generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Stats {
    /// The number of given hands of the puzzle.
    pub givens: u32,
    /// The number of signs of the puzzle.
    pub signs: u32,
    /// How many puzzles were made before this one was accepted, this one
    /// included. It is 1 when no difficulty was asked for, because every
    /// puzzle is accepted then.
    pub attempts: u32,
}

/// A generated puzzle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// The puzzle. It has exactly one solution, and the techniques of the
    /// logic solver find it.
    pub puzzle: Puzzle,
    /// The solution of the puzzle.
    pub solution: Solution,
    /// The rating of the puzzle: what
    /// [`LogicSolver::solve_with_difficulty`] with the default limits makes
    /// of it. It is the difficulty that was asked for, if one was.
    pub difficulty: Difficulty,
    /// Numbers that describe the puzzle and its generation.
    pub stats: Stats,
}

/// The reason why the generator did not make a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenerateError {
    /// The generator does not offer what was asked for: the [capability
    /// table](capabilities) has no entry for the rules, the size and the
    /// style, or the entry does not list the difficulty.
    Unsupported {
        /// The rules that were asked for.
        rules: Rules,
        /// The number of rows and columns that was asked for.
        size: u8,
        /// The style that was asked for.
        style: Style,
        /// The difficulty that was asked for, if any.
        difficulty: Option<Difficulty>,
    },
    /// None of the puzzles that the generator made had the rating that was
    /// asked for, and it made as many as it is allowed to.
    TargetNotReached {
        /// The difficulty that was asked for.
        target: Difficulty,
        /// The number of puzzles that were made: [`MAX_ATTEMPTS`].
        attempts: u32,
        /// How many of these puzzles got each rating, in the order of
        /// [`Difficulty::ALL`]. The removal keeps a puzzle from being
        /// harder than the target, so all of them were easier.
        ratings: [u32; 5],
    },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            GenerateError::Unsupported {
                rules,
                size,
                style,
                difficulty,
            } => {
                // The message stops at the first part of the request that
                // the table does not have.
                write!(f, "puzzles of size {size} with {} hands", rules.hands)?;
                if supported_sizes(rules).contains(&size) {
                    write!(f, " in the style {style}")?;
                    if let (Some(_), Some(difficulty)) =
                        (capability(rules, size, style), difficulty)
                    {
                        write!(f, " and of the difficulty {difficulty}")?;
                    }
                }
                f.write_str(" are not offered")
            }
            GenerateError::TargetNotReached {
                target,
                attempts,
                ratings,
            } => {
                write!(f, "none of {attempts} puzzles was rated {target}")?;
                let rated = Difficulty::ALL.into_iter().zip(ratings);
                for (i, (difficulty, count)) in rated.filter(|&(_, count)| count > 0).enumerate() {
                    let separator = if i == 0 { " (" } else { ", " };
                    write!(f, "{separator}{count} {difficulty}")?;
                }
                if ratings.iter().any(|&count| count > 0) {
                    f.write_str(")")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for GenerateError {}

/// Makes a puzzle from the random numbers of `rng`.
///
/// An attempt draws a full board with [`sample_solution`] and removes its
/// clues with [`reduce_within`] in the order of the style, under the
/// difficulty that was asked for as the cap. When none was, the cap is
/// [`Difficulty::Master`] in the two-hand game, and in the three-hand game
/// the highest difficulty that the [capability table](capabilities) lists
/// for the size and the style. The puzzle meets the conditions of that cap.
/// The [`LogicSolver`] with the default limits then rates the puzzle.
/// Without a difficulty the puzzle of the first attempt is returned. With
/// one, a puzzle is returned when its rating is that difficulty; the cap
/// keeps it from being harder, and when it is easier, the next attempt draws
/// a new board and a new order from the same generator, up to
/// [`MAX_ATTEMPTS`] attempts.
///
/// The puzzle depends on the parameters and on the numbers that `rng`
/// returns and on nothing else, and the generator is left where the next
/// puzzle can start.
///
/// # Errors
///
/// Returns [`GenerateError::Unsupported`] when the [capability
/// table](capabilities) does not list what the parameters ask for. No
/// random number is taken then.
///
/// Returns [`GenerateError::TargetNotReached`] when no attempt gave a
/// puzzle of the difficulty.
pub fn generate<R: Rng + ?Sized>(
    rng: &mut R,
    params: &GeneratorParams,
) -> Result<Generated, GenerateError> {
    let GeneratorParams {
        rules,
        size,
        style,
        difficulty,
    } = *params;
    let Some(cap) = params.cap() else {
        return Err(GenerateError::Unsupported {
            rules,
            size,
            style,
            difficulty,
        });
    };

    let rater = LogicSolver::default();
    let mut ratings = [0; 5];
    for attempt in 1..=MAX_ATTEMPTS {
        let solution =
            sample_solution(rng, rules, size).expect("the boards of every offered size are drawn");
        let puzzle = reduce_within(rng, &solution, style, cap)
            .expect("the logic solver knows every offered game");
        let rating = rater
            .solve_with_difficulty(&puzzle)
            .expect("the logic solver knows every offered game")
            .difficulty
            .expect("the removal keeps the puzzle within reach of the techniques");
        if difficulty.is_none_or(|target| rating == target) {
            let stats = Stats {
                givens: count(puzzle.givens().count()),
                signs: count(puzzle.signs().count()),
                attempts: attempt,
            };
            return Ok(Generated {
                puzzle,
                solution,
                difficulty: rating,
                stats,
            });
        }
        ratings[rating as usize] += 1;
    }
    Err(GenerateError::TargetNotReached {
        target: cap,
        attempts: MAX_ATTEMPTS,
        ratings,
    })
}

/// Makes the puzzle of a seed: [`generate`] with a new [`GameRng`].
///
/// The same seed, the same parameters and the same [`GENERATOR_VERSION`]
/// give the same puzzle on every platform.
///
/// # Errors
///
/// Returns the errors of [`generate`].
pub fn generate_seeded(seed: u64, params: &GeneratorParams) -> Result<Generated, GenerateError> {
    generate(&mut GameRng::new(seed), params)
}

/// A number of clues as it is reported.
fn count(clues: usize) -> u32 {
    u32::try_from(clues).expect("a board has fewer than 2^32 cells and edges")
}

#[cfg(test)]
mod tests {
    use guchopa_core::Sign;
    use guchopa_solver::logic::{LogicConfig, Step, Technique};
    use guchopa_solver::{ExactSolver, Uniqueness};

    use super::*;
    use crate::testing::{Counting, Looping};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// The parameters for a puzzle of the two-hand game.
    fn params(size: u8, style: Style, difficulty: Option<Difficulty>) -> GeneratorParams {
        GeneratorParams {
            rules: TWO,
            size,
            style,
            difficulty,
        }
    }

    /// The request for a puzzle of a line of the table.
    fn asked(entry: &Capability, difficulty: Option<Difficulty>) -> GeneratorParams {
        GeneratorParams {
            rules: entry.rules,
            size: entry.size,
            style: entry.style,
            difficulty,
        }
    }

    /// The highest rating that a puzzle of a request can have.
    fn highest(entry: &Capability, difficulty: Option<Difficulty>) -> Difficulty {
        let without = match entry.rules {
            TWO => Difficulty::Master,
            _ => *entry.difficulties.last().expect("a line has a difficulty"),
        };
        difficulty.unwrap_or(without)
    }

    /// Whether the table offers the parameters.
    fn listed(params: &GeneratorParams) -> bool {
        capabilities().iter().any(|entry| {
            (entry.rules, entry.size, entry.style) == (params.rules, params.size, params.style)
                && params
                    .difficulty
                    .is_none_or(|difficulty| entry.difficulties.contains(&difficulty))
        })
    }

    /// Checks everything that a generated puzzle promises, whatever was
    /// asked for.
    fn check(generated: &Generated, params: &GeneratorParams, context: &str) {
        let Generated {
            puzzle,
            solution,
            difficulty,
            stats,
        } = generated;
        assert_eq!((puzzle.rules(), puzzle.size()), (params.rules, params.size));
        assert_eq!(
            ExactSolver::new().uniqueness(puzzle),
            Uniqueness::Unique(solution.clone()),
            "{context}:\n{puzzle}"
        );
        let rated = LogicSolver::default()
            .solve_with_difficulty(puzzle)
            .unwrap();
        assert_eq!(rated.solution.as_ref(), Some(solution), "{context}");
        assert_eq!(rated.difficulty, Some(*difficulty), "{context}:\n{puzzle}");
        assert_eq!(stats.givens as usize, puzzle.givens().count());
        assert_eq!(stats.signs as usize, puzzle.signs().count());
        assert!((1..=MAX_ATTEMPTS).contains(&stats.attempts));
        assert!(stats.givens >= 1);
        if params.style == Style::Classic {
            assert_eq!(stats.signs, 0, "{context}");
        }
        if params.rules == THREE {
            // A sign tells who wins.
            let differ = |(_, sign)| sign == Sign::Differ;
            assert!(!puzzle.signs().placed().any(differ), "{context}:\n{puzzle}");
        }
        // The what-ifs are few and short.
        let [short, long] = what_ifs(&rated.steps);
        let few = short <= MAX_WHAT_IF_STEPS as usize && long == 0;
        assert!(few, "{context}, {short} and {long}:\n{puzzle}");
    }

    /// How many of `steps` are a short what-if and how many a long one.
    fn what_ifs(steps: &[Step]) -> [usize; 2] {
        [Technique::WhatIfShort, Technique::WhatIfLong].map(|technique| {
            let steps = steps.iter().filter(|step| step.technique == technique);
            steps.count()
        })
    }

    #[test]
    fn a_puzzle_of_any_difficulty_is_the_first_attempt_and_is_rated() {
        let mut seen = [false; 5];
        for entry in capabilities() {
            let params = asked(entry, None);
            // The larger the board, the longer an attempt takes, above all
            // without optimisation.
            let seeds = match entry.size {
                0..=6 => 12,
                7..=9 => 2,
                _ => 1,
            };
            for seed in 0..seeds {
                let generated = generate_seeded(seed, &params).unwrap();
                check(&generated, &params, &format!("{entry:?}, seed {seed}"));
                assert_eq!(generated.stats.attempts, 1);
                assert!(generated.difficulty <= highest(entry, None), "{entry:?}");
                seen[generated.difficulty as usize] = true;
            }
        }
        // Without a target the puzzles come in every difficulty.
        assert_eq!(seen, [true; 5]);
    }

    #[test]
    fn a_puzzle_of_any_difficulty_can_be_rated_outside_the_table() {
        // The table lists what at least one attempt in twenty reaches. A
        // request without a difficulty returns its first attempt, also
        // when that is one of the rare ones.
        let outside = |size, style, seeds| {
            let entry = capability(TWO, size, style).expect("the table has the line");
            let params = params(size, style, None);
            let mut ratings = Vec::new();
            for seed in 0..seeds {
                let generated = generate_seeded(seed, &params).unwrap();
                if !entry.difficulties.contains(&generated.difficulty) {
                    let asked = GeneratorParams {
                        difficulty: Some(generated.difficulty),
                        ..params
                    };
                    assert!(!asked.is_offered(), "{asked:?}");
                    ratings.push(generated.difficulty);
                }
            }
            ratings
        };
        // Fewer than five in a hundred, but not none.
        let classic = outside(6, Style::Classic, 400);
        assert!((1..20).contains(&classic.len()), "{classic:?}");
        // Where the table lists every difficulty, there is no other.
        assert_eq!(outside(6, Style::Mixed, 20), []);
    }

    #[test]
    fn a_small_mixed_puzzle_can_end_without_a_sign() {
        let signs = |size, style, seeds| {
            let params = params(size, style, Some(Difficulty::Easy));
            let puzzles = (0..seeds).map(move |seed| generate_seeded(seed, &params).unwrap());
            puzzles.map(|generated| generated.stats.signs)
        };
        // A few mixed puzzles of size 4 keep hands only, most keep signs.
        let without = signs(4, Style::Mixed, 300).filter(|&signs| signs == 0);
        assert!((1..30).contains(&without.count()));
        // A sign-heavy puzzle keeps signs, and a classic one never does.
        assert!(signs(4, Style::SignHeavy, 300).all(|signs| signs > 0));
        assert!(signs(4, Style::Classic, 300).all(|signs| signs == 0));
    }

    #[test]
    fn every_offered_difficulty_is_reached_with_a_fixed_seed() {
        for entry in capabilities() {
            for &target in entry.difficulties {
                let params = asked(entry, Some(target));
                let generated = generate_seeded(3, &params).unwrap();
                check(&generated, &params, &format!("{entry:?}, {target}"));
                assert_eq!(generated.difficulty, target, "{entry:?}");
            }
        }
    }

    /// The puzzles of the first seeds for every request of `difficulty` up to
    /// the size 9 that the table offers: more of them on a small board, which
    /// takes less time.
    fn of_difficulty(difficulty: Difficulty) -> Vec<(GeneratorParams, Puzzle)> {
        let entries = capabilities().iter().filter(|entry| entry.size <= 9);
        let requests = entries
            .map(|entry| asked(entry, Some(difficulty)))
            .filter(GeneratorParams::is_offered);
        let puzzles = requests.flat_map(|params| {
            (0..if params.size <= 6 { 8 } else { 2 }).map(move |seed| {
                let generated = generate_seeded(seed, &params).unwrap();
                (params, generated.puzzle)
            })
        });
        puzzles.collect()
    }

    #[test]
    fn a_master_puzzle_needs_one_to_three_short_what_ifs_and_no_long_one() {
        let mut most = [0; 2];
        for (params, puzzle) in of_difficulty(Difficulty::Master) {
            // This solver follows long chains as well, so what it does with
            // the puzzle is what the puzzle needs.
            let rated = LogicSolver::default()
                .solve_with_difficulty(&puzzle)
                .unwrap();
            assert_eq!(rated.difficulty, Some(Difficulty::Master), "{params:?}");
            let [short, long] = what_ifs(&rated.steps);
            assert!((1..=3).contains(&short), "{params:?}, {short}:\n{puzzle}");
            assert_eq!(long, 0, "{params:?}:\n{puzzle}");
            let game = usize::from(params.rules == THREE);
            most[game] = most[game].max(short);
        }
        // Both games have puzzles that use the limit up.
        assert_eq!(most, [3, 3]);
    }

    #[test]
    fn an_expert_puzzle_needs_no_what_if_and_more_than_the_hard_techniques() {
        let hard = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Hard,
            ..LogicConfig::default()
        });
        let mut puzzles = [0; 2];
        for (params, puzzle) in of_difficulty(Difficulty::Expert) {
            let rated = LogicSolver::default()
                .solve_with_difficulty(&puzzle)
                .unwrap();
            assert_eq!(rated.difficulty, Some(Difficulty::Expert), "{params:?}");
            assert_eq!(what_ifs(&rated.steps), [0, 0], "{params:?}:\n{puzzle}");
            let technique = match params.rules.hands {
                Hands::Two => Technique::Rectangle,
                Hands::Three => Technique::LongLineFit,
            };
            let mut steps = rated.steps.iter();
            assert!(steps.any(|step| step.technique == technique), "{params:?}");
            assert_eq!(hard.solvable(&puzzle), Ok(false), "{params:?}:\n{puzzle}");
            puzzles[usize::from(params.rules == THREE)] += 1;
        }
        assert!(puzzles.iter().all(|&count| count >= 4), "{puzzles:?}");
    }

    #[test]
    fn a_puzzle_fails_a_test_of_the_removal_without_any_of_its_clues() {
        let exact = ExactSolver::new();
        for entry in capabilities().iter().filter(|entry| entry.size <= 6) {
            let targets = entry.difficulties.iter().copied().map(Some);
            for difficulty in targets.chain([None]) {
                let params = asked(entry, difficulty);
                let puzzle = generate_seeded(5, &params).unwrap().puzzle;
                let cap = highest(entry, difficulty);
                let capped = LogicSolver::new(LogicConfig {
                    max_tier: cap,
                    ..LogicConfig::default()
                });
                // One solution within the tier, a comfortable puzzle under
                // the caps easy and medium, and few and short what-ifs, which
                // only the cap master has.
                let comfort = matches!(cap, Difficulty::Easy | Difficulty::Medium);
                let within = |puzzle: &Puzzle| {
                    let counts = capped.count_steps(puzzle).unwrap();
                    exact.count(puzzle, 2) == 1
                        && counts.solved
                        && (!comfort || capped.comfortable(puzzle) == Ok(true))
                        && counts.of(Technique::WhatIfShort) <= MAX_WHAT_IF_STEPS
                        && counts.of(Technique::WhatIfLong) == 0
                };
                assert!(within(&puzzle), "{params:?}");
                for (cell, _) in puzzle.givens().filled() {
                    let mut fewer = puzzle.clone();
                    fewer.remove_given(cell);
                    assert!(!within(&fewer), "{params:?}, {cell:?}:\n{puzzle}");
                }
                for (edge, _) in puzzle.signs().placed() {
                    let mut fewer = puzzle.clone();
                    fewer.remove_sign(edge);
                    assert!(!within(&fewer), "{params:?}, {edge:?}:\n{puzzle}");
                }
            }
        }
    }

    #[test]
    fn a_later_attempt_goes_on_in_the_same_stream_of_numbers() {
        // A target that the first attempts of this seed miss.
        let params = params(6, Style::Mixed, Some(Difficulty::Hard));
        let generated = generate_seeded(3, &params).unwrap();
        let attempts = generated.stats.attempts;
        assert_eq!(attempts, 7);

        // The same attempts by hand: each draws a board and removes its
        // clues, one after the other from one generator.
        let mut rng = GameRng::new(3);
        let rater = LogicSolver::default();
        for attempt in 1..=attempts {
            let solution = sample_solution(&mut rng, TWO, 6).unwrap();
            let puzzle = reduce_within(&mut rng, &solution, Style::Mixed, Difficulty::Hard);
            let puzzle = puzzle.unwrap();
            let rating = rater.solve_with_difficulty(&puzzle).unwrap().difficulty;
            if attempt < attempts {
                assert!(rating < Some(Difficulty::Hard), "attempt {attempt}");
            } else {
                assert_eq!(rating, Some(Difficulty::Hard));
                assert_eq!(
                    (&puzzle, &solution),
                    (&generated.puzzle, &generated.solution)
                );
            }
        }
    }

    #[test]
    fn a_seed_gives_the_same_puzzle_every_time() {
        for (rules, size) in [(TWO, 6), (THREE, 6), (THREE, 9)] {
            for difficulty in [None, Some(Difficulty::Master)] {
                let params = GeneratorParams {
                    difficulty,
                    ..GeneratorParams::new(rules, size)
                };
                let first = generate_seeded(42, &params).unwrap();
                assert_eq!(generate_seeded(42, &params).unwrap(), first);
                assert_eq!(generate(&mut GameRng::new(42), &params).unwrap(), first);
                assert_ne!(generate_seeded(43, &params).unwrap().puzzle, first.puzzle);
            }
        }
    }

    #[test]
    fn three_hands_without_a_difficulty_keep_to_the_highest_one_of_the_table() {
        let mut lower = 0;
        for entry in capabilities().iter().filter(|entry| entry.rules == THREE) {
            let cap = *entry.difficulties.last().unwrap();
            for seed in 0..if entry.size == 6 { 8 } else { 1 } {
                // The puzzle is the first attempt under that cap.
                let mut rng = GameRng::new(seed);
                let solution = sample_solution(&mut rng, THREE, entry.size).unwrap();
                let puzzle = reduce_within(&mut rng, &solution, entry.style, cap).unwrap();
                let any = generate_seeded(seed, &asked(entry, None)).unwrap();
                assert_eq!((&any.puzzle, &any.solution), (&puzzle, &solution));

                // It is also the puzzle of a request for the highest
                // difficulty, unless it is an easier one.
                let hardest = generate_seeded(seed, &asked(entry, Some(cap))).unwrap();
                assert_eq!(any == hardest, any.difficulty == cap, "{entry:?}, {seed}");
                lower += u32::from(any.difficulty < cap);
            }
        }
        assert!(lower > 0);
    }

    #[test]
    fn a_line_that_ends_at_easy_asks_for_comfort_without_a_difficulty() {
        // Classic puzzles of size 6 are offered as easy only, so a request
        // without a difficulty is made under that cap as well. A cap above
        // it, which asks for no comfort, nearly always gives the same
        // puzzle of this kind; these are seeds where it does not.
        let entry = capability(THREE, 6, Style::Classic).expect("the table has the line");
        assert_eq!(entry.difficulties, [Difficulty::Easy]);
        let easy = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Easy,
            ..LogicConfig::default()
        });
        for seed in [834, 1051] {
            let under = |cap| {
                let mut rng = GameRng::new(seed);
                let solution = sample_solution(&mut rng, THREE, entry.size).unwrap();
                reduce_within(&mut rng, &solution, entry.style, cap).unwrap()
            };
            let puzzle = generate_seeded(seed, &asked(entry, None)).unwrap().puzzle;
            assert_eq!(puzzle, under(Difficulty::Easy), "seed {seed}");
            assert_eq!(easy.comfortable(&puzzle), Ok(true), "seed {seed}");
            for cap in [Difficulty::Hard, Difficulty::Expert, Difficulty::Master] {
                let other = under(cap);
                assert_ne!(puzzle, other, "{cap}, seed {seed}");
                assert_eq!(easy.comfortable(&other), Ok(false), "{cap}, seed {seed}");
            }
        }
    }

    #[test]
    fn the_style_changes_the_clues_and_not_the_board() {
        let generated =
            Style::ALL.map(|style| generate_seeded(7, &params(6, style, None)).unwrap());
        assert_eq!(generated[0].solution, generated[1].solution);
        assert_eq!(generated[0].solution, generated[2].solution);
        assert_ne!(generated[0].puzzle, generated[1].puzzle);
        assert_ne!(generated[0].puzzle, generated[2].puzzle);
    }

    #[test]
    fn one_generator_makes_one_puzzle_after_the_other() {
        let params = GeneratorParams::new(TWO, 6);
        let mut rng = GameRng::new(1);
        let first = generate(&mut rng, &params).unwrap();
        let second = generate(&mut rng, &params).unwrap();
        assert_eq!(first, generate_seeded(1, &params).unwrap());
        assert_ne!(first.solution, second.solution);
    }

    #[test]
    fn any_generator_of_random_numbers_can_be_passed_in() {
        // A generator behind a reference to the trait, wrapped in a
        // counter: the puzzle is the one of the seed, and it took 32-bit
        // numbers only.
        let params = GeneratorParams::new(TWO, 4);
        let mut counting = Counting::new(GameRng::new(3));
        let rng: &mut dyn Rng = &mut counting;
        let generated = generate(rng, &params).unwrap();
        assert_eq!(generated, generate_seeded(3, &params).unwrap());
        assert!(counting.taken() > 4 + 39);
    }

    #[test]
    fn the_default_parameters_ask_for_the_mixed_style_and_no_difficulty() {
        assert_eq!(
            GeneratorParams::new(TWO, 8),
            GeneratorParams {
                rules: TWO,
                size: 8,
                style: Style::Mixed,
                difficulty: None,
            }
        );
        assert_eq!(Style::default(), Style::Mixed);
    }

    #[test]
    fn what_the_table_does_not_list_is_refused_before_a_number_is_drawn() {
        assert_eq!(supported_sizes(TWO), [4, 6, 8, 10, 12]);
        assert_eq!(supported_sizes(THREE), [6, 9]);
        let difficulties = Difficulty::ALL.map(Some).into_iter().chain([None]);
        let mut refused = 0;
        for rules in [TWO, THREE] {
            for size in 0..=u8::MAX {
                for style in Style::ALL {
                    for difficulty in difficulties.clone() {
                        let params = GeneratorParams {
                            rules,
                            size,
                            style,
                            difficulty,
                        };
                        assert_eq!(params.is_offered(), listed(&params));
                        if listed(&params) {
                            continue;
                        }
                        let error = GenerateError::Unsupported {
                            rules,
                            size,
                            style,
                            difficulty,
                        };
                        let mut rng = Counting::new(GameRng::new(0));
                        assert_eq!(generate(&mut rng, &params), Err(error));
                        assert_eq!(rng.taken(), 0);
                        assert_eq!(generate_seeded(0, &params), Err(error));
                        refused += 1;
                    }
                }
            }
        }
        // Everything but the entries of the table: each stands for a
        // request without a difficulty and one for each that it lists.
        let offered: usize = capabilities()
            .iter()
            .map(|entry| 1 + entry.difficulties.len())
            .sum();
        assert_eq!(refused + offered, 2 * 256 * 3 * 6);
    }

    #[test]
    fn what_the_three_hand_game_leaves_out_is_refused() {
        let refused = |size, style, difficulty| {
            let params = GeneratorParams {
                rules: THREE,
                size,
                style,
                difficulty,
            };
            let mut rng = Counting::new(GameRng::new(1));
            let error = GenerateError::Unsupported {
                rules: THREE,
                size,
                style,
                difficulty,
            };
            assert_eq!(generate(&mut rng, &params), Err(error));
            assert_eq!(rng.taken(), 0);
        };
        for &size in THREE.sizes() {
            // A technique of the medium tier looks through a sign, so no
            // puzzle without one is medium.
            refused(size, Style::Classic, Some(Difficulty::Medium));
        }
        // Too few attempts at 6x6 give an expert puzzle, although harder ones
        // are offered.
        for style in [Style::Mixed, Style::SignHeavy] {
            refused(6, style, Some(Difficulty::Expert));
            let entry = capability(THREE, 6, style).expect("the table has the line");
            assert_eq!(entry.difficulties.last(), Some(&Difficulty::Master));
        }
        // The boards of 12x12 are sampled and not offered.
        assert_eq!(sampled_sizes(THREE), [6, 9, 12]);
        for style in Style::ALL {
            for difficulty in Difficulty::ALL.map(Some).into_iter().chain([None]) {
                refused(12, style, difficulty);
            }
        }
    }

    #[test]
    fn a_target_that_no_attempt_reaches_is_reported_with_the_ratings() {
        // A seed whose first attempt at a hard puzzle gives an easier one,
        // and the random numbers that the attempt takes.
        let params = params(6, Style::Mixed, Some(Difficulty::Hard));
        let mut counting = Counting::new(GameRng::new(3));
        let solution = sample_solution(&mut counting, TWO, 6).unwrap();
        let puzzle =
            reduce_within(&mut counting, &solution, Style::Mixed, Difficulty::Hard).unwrap();
        let rating = LogicSolver::default()
            .solve_with_difficulty(&puzzle)
            .unwrap()
            .difficulty
            .unwrap();
        assert!(rating < Difficulty::Hard);

        // A generator that returns these numbers again and again makes
        // the same attempt every time.
        let mut rng = Looping::new(GameRng::new(3), counting.taken());
        let mut ratings = [0; 5];
        ratings[rating as usize] = MAX_ATTEMPTS;
        assert_eq!(
            generate(&mut rng, &params),
            Err(GenerateError::TargetNotReached {
                target: Difficulty::Hard,
                attempts: MAX_ATTEMPTS,
                ratings,
            })
        );
    }

    #[test]
    fn large_boards_are_refused_although_they_are_sampled() {
        for &size in sampled_sizes(TWO) {
            let generated = generate_seeded(1, &GeneratorParams::new(TWO, size));
            assert_eq!(generated.is_ok(), size <= 12, "{size}");
            assert_eq!(supported_sizes(TWO).contains(&size), size <= 12);
        }
        assert_eq!(
            generate_seeded(1, &GeneratorParams::new(TWO, 14)),
            Err(GenerateError::Unsupported {
                rules: TWO,
                size: 14,
                style: Style::Mixed,
                difficulty: None,
            })
        );
    }

    #[test]
    fn styles_have_names() {
        let names = Style::ALL.map(Style::name);
        assert_eq!(names, ["mixed", "sign-heavy", "classic"]);
        for style in Style::ALL {
            assert_eq!(Style::from_name(style.name()), Some(style));
            assert_eq!(style.to_string(), style.name());
        }
        for unknown in ["", "Mixed", "sign_heavy", "signheavy", "classic "] {
            assert_eq!(Style::from_name(unknown), None, "{unknown:?}");
        }
    }

    #[test]
    fn error_messages() {
        let unsupported = |rules, size, style, difficulty| {
            let error = GenerateError::Unsupported {
                rules,
                size,
                style,
                difficulty,
            };
            error.to_string()
        };
        // The message names the request as far as the first part that is
        // not offered.
        assert_eq!(
            unsupported(TWO, 14, Style::Classic, Some(Difficulty::Easy)),
            "puzzles of size 14 with 2 hands are not offered"
        );
        assert_eq!(
            unsupported(THREE, 12, Style::Mixed, None),
            "puzzles of size 12 with 3 hands are not offered"
        );
        assert_eq!(
            unsupported(THREE, 9, Style::Classic, Some(Difficulty::Medium)),
            "puzzles of size 9 with 3 hands in the style classic and of the difficulty medium \
             are not offered"
        );
        assert_eq!(
            unsupported(TWO, 6, Style::Classic, Some(Difficulty::Master)),
            "puzzles of size 6 with 2 hands in the style classic and of the difficulty master \
             are not offered"
        );

        let error: Box<dyn std::error::Error> = Box::new(GenerateError::TargetNotReached {
            target: Difficulty::Master,
            attempts: 300,
            ratings: [12, 250, 0, 38, 0],
        });
        assert_eq!(
            error.to_string(),
            "none of 300 puzzles was rated master (12 easy, 250 medium, 38 expert)"
        );
    }
}
