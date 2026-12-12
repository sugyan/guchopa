#![doc = include_str!("../README.md")]

mod chain;
mod reduce;
mod rng;
mod sample;
#[cfg(feature = "serde")]
mod serde_impl;
#[cfg(test)]
mod testing;

use std::fmt;

use guchopa_core::{Hands, Puzzle, Rules, Solution};
use rand_core::Rng;

pub use chain::{SwitchChain, diagonal_board, switch_proposals};
pub use reduce::reduce;
pub use rng::{Draw, GameRng};
pub use sample::{exact_sizes, sample_solution, sampled_sizes};

/// The version of the generator.
///
/// A seed and its parameters give the same puzzle for as long as this
/// number stays the same. It grows by one with every change that makes a
/// seed give a different puzzle.
pub const GENERATOR_VERSION: u32 = 1;

/// The board sizes that [`generate`] offers for `rules`, in ascending
/// order.
///
/// These are 4, 6 and 8 for the two-hand game. The list is empty for the
/// three-hand game, which [`generate`] does not offer yet;
/// [`sample_solution`] and [`reduce`] already work for it, and
/// [`sample_solution`] also draws larger boards of the two-hand game.
pub const fn supported_sizes(rules: Rules) -> &'static [u8] {
    match rules.hands {
        Hands::Two => &[4, 6, 8],
        Hands::Three => &[],
    }
}

/// Which clues a puzzle keeps: the order in which [`reduce`] tries to take
/// the clues of a full board away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    /// Hands and signs are tried in one random order. A puzzle keeps some
    /// of both.
    #[default]
    Mixed,
    /// All hands are tried before the signs. A puzzle keeps few hands and
    /// many signs.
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
}

impl GeneratorParams {
    /// The parameters for a puzzle of the given rules and size in the
    /// default style, [`Style::Mixed`].
    pub const fn new(rules: Rules, size: u8) -> GeneratorParams {
        GeneratorParams {
            rules,
            size,
            style: Style::Mixed,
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
    /// included. The generator accepts every puzzle, so this is 1.
    pub attempts: u32,
}

/// A generated puzzle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// The puzzle. It has exactly one solution and loses it when any one
    /// of its clues is removed.
    pub puzzle: Puzzle,
    /// The solution of the puzzle.
    pub solution: Solution,
    /// Numbers that describe the puzzle and its generation.
    pub stats: Stats,
}

/// The reason why the generator did not make a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenerateError {
    /// The generator does not offer boards of this size for these rules.
    Unsupported {
        /// The rules that were asked for.
        rules: Rules,
        /// The number of rows and columns that was asked for.
        size: u8,
    },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            GenerateError::Unsupported { rules, size } => write!(
                f,
                "puzzles of size {size} with {} hands are not offered",
                rules.hands
            ),
        }
    }
}

impl std::error::Error for GenerateError {}

/// Makes a puzzle from the random numbers of `rng`.
///
/// The function draws a full board with [`sample_solution`] and removes
/// its clues with [`reduce`] in the order of the style. The puzzle depends
/// on the parameters and on the numbers that `rng` returns and on nothing
/// else, and the generator is left where the next puzzle can start.
///
/// # Errors
///
/// Returns [`GenerateError::Unsupported`] when the size is not one of
/// [`supported_sizes`] for the rules. No random number is taken then.
pub fn generate<R: Rng + ?Sized>(
    rng: &mut R,
    params: &GeneratorParams,
) -> Result<Generated, GenerateError> {
    let GeneratorParams { rules, size, style } = *params;
    if !supported_sizes(rules).contains(&size) {
        return Err(GenerateError::Unsupported { rules, size });
    }
    let solution = sample_solution(rng, rules, size)?;
    let puzzle = reduce(rng, &solution, style);
    let stats = Stats {
        givens: count(puzzle.givens().count()),
        signs: count(puzzle.signs().count()),
        attempts: 1,
    };
    Ok(Generated {
        puzzle,
        solution,
        stats,
    })
}

/// Makes the puzzle of a seed: [`generate`] with a new [`GameRng`].
///
/// The same seed, the same parameters and the same [`GENERATOR_VERSION`]
/// give the same puzzle on every platform.
///
/// # Errors
///
/// Returns [`GenerateError::Unsupported`] when the size is not one of
/// [`supported_sizes`] for the rules.
pub fn generate_seeded(seed: u64, params: &GeneratorParams) -> Result<Generated, GenerateError> {
    generate(&mut GameRng::new(seed), params)
}

/// A number of clues as it is reported.
fn count(clues: usize) -> u32 {
    u32::try_from(clues).expect("a board has fewer than 2^32 cells and edges")
}

#[cfg(test)]
mod tests {
    use guchopa_solver::{ExactSolver, Uniqueness};

    use super::*;
    use crate::testing::Counting;

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    #[test]
    fn a_generated_puzzle_has_its_solution_and_no_other() {
        let solver = ExactSolver::new();
        for &size in supported_sizes(TWO) {
            for style in Style::ALL {
                let params = GeneratorParams {
                    rules: TWO,
                    size,
                    style,
                };
                for seed in 0..3 {
                    let generated = generate_seeded(seed, &params).unwrap();
                    let Generated {
                        puzzle,
                        solution,
                        stats,
                    } = generated;
                    assert_eq!((puzzle.rules(), puzzle.size()), (TWO, size));
                    assert_eq!(
                        solver.uniqueness(&puzzle),
                        Uniqueness::Unique(solution),
                        "{style}, seed {seed}:\n{puzzle}"
                    );
                    assert_eq!(stats.givens as usize, puzzle.givens().count());
                    assert_eq!(stats.signs as usize, puzzle.signs().count());
                    assert_eq!(stats.attempts, 1);
                    assert!(stats.givens >= 1);
                    assert_eq!(stats.signs == 0, style == Style::Classic);
                }
            }
        }
    }

    #[test]
    fn a_seed_gives_the_same_puzzle_every_time() {
        let params = GeneratorParams::new(TWO, 6);
        let first = generate_seeded(42, &params).unwrap();
        assert_eq!(generate_seeded(42, &params).unwrap(), first);
        assert_eq!(generate(&mut GameRng::new(42), &params).unwrap(), first);
        assert_ne!(generate_seeded(43, &params).unwrap().puzzle, first.puzzle);
    }

    #[test]
    fn the_style_changes_the_clues_and_not_the_board() {
        let generated = Style::ALL.map(|style| {
            let params = GeneratorParams {
                style,
                ..GeneratorParams::new(TWO, 6)
            };
            generate_seeded(7, &params).unwrap()
        });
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
    fn the_default_parameters_ask_for_the_mixed_style() {
        let params = GeneratorParams::new(TWO, 8);
        assert_eq!(
            params,
            GeneratorParams {
                rules: TWO,
                size: 8,
                style: Style::Mixed
            }
        );
        assert_eq!(Style::default(), Style::Mixed);
    }

    #[test]
    fn sizes_that_are_not_offered_are_refused_before_a_number_is_drawn() {
        assert_eq!(supported_sizes(TWO), [4, 6, 8]);
        assert_eq!(supported_sizes(THREE), [0_u8; 0]);
        for rules in [TWO, THREE] {
            for size in 0..=u8::MAX {
                if supported_sizes(rules).contains(&size) {
                    continue;
                }
                let params = GeneratorParams::new(rules, size);
                let mut rng = Counting::new(GameRng::new(0));
                assert_eq!(
                    generate(&mut rng, &params),
                    Err(GenerateError::Unsupported { rules, size })
                );
                assert_eq!(rng.taken(), 0);
                assert_eq!(
                    generate_seeded(0, &params),
                    Err(GenerateError::Unsupported { rules, size })
                );
            }
        }
    }

    #[test]
    fn the_three_hand_game_is_refused_although_its_boards_are_sampled() {
        assert_eq!(sampled_sizes(THREE), [6]);
        assert_eq!(
            generate_seeded(1, &GeneratorParams::new(THREE, 6)),
            Err(GenerateError::Unsupported {
                rules: THREE,
                size: 6
            })
        );
    }

    #[test]
    fn large_boards_are_refused_although_they_are_sampled() {
        for &size in sampled_sizes(TWO) {
            let generated = generate_seeded(1, &GeneratorParams::new(TWO, size));
            assert_eq!(generated.is_ok(), size <= 8, "{size}");
            assert_eq!(supported_sizes(TWO).contains(&size), size <= 8);
        }
        assert_eq!(
            generate_seeded(1, &GeneratorParams::new(TWO, 10)),
            Err(GenerateError::Unsupported {
                rules: TWO,
                size: 10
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
        let error = GenerateError::Unsupported {
            rules: TWO,
            size: 10,
        };
        assert_eq!(
            error.to_string(),
            "puzzles of size 10 with 2 hands are not offered"
        );
        let error: Box<dyn std::error::Error> = Box::new(GenerateError::Unsupported {
            rules: THREE,
            size: 6,
        });
        assert_eq!(
            error.to_string(),
            "puzzles of size 6 with 3 hands are not offered"
        );
    }
}
