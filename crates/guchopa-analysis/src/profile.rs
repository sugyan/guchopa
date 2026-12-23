//! What the solver does with one puzzle and what it meets on the way.

use std::collections::BTreeSet;

use guchopa_core::{Cell, Grid, Puzzle};
use guchopa_solver::logic::{
    Difficulty, LogicConfig, LogicSolver, Reason, Step, Technique, chain_length, deductions,
};

use crate::making::{TWO, capped};

/// The number of techniques.
pub const TECHNIQUES: usize = Technique::LADDER.len();

/// The place of a technique on the ladder of the two-hand game, from 0 on.
/// The type has the techniques of the three-hand game as well, so its own
/// numbers are not these places.
///
/// # Panics
///
/// Panics if the technique belongs to the three-hand game alone.
pub fn rung(technique: Technique) -> usize {
    Technique::LADDER
        .into_iter()
        .position(|listed| listed == technique)
        .expect("a technique of the two-hand game")
}

/// The measurements of one puzzle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// The rating, or `None` when the techniques do not solve the puzzle.
    pub rating: Option<Difficulty>,
    /// The given hands.
    pub givens: u64,
    /// The signs.
    pub signs: u64,
    /// The steps of each technique, in the order of the ladder. For a
    /// puzzle that the solver gives up, these are the steps up to there.
    pub steps: [u64; TECHNIQUES],
    /// The chain of every what-if step, in the order of the steps.
    pub chains: Vec<Chain>,
    /// How many places to look the boards on the way have.
    pub path: Path,
    /// Whether the puzzle is comfortable for the techniques up to its
    /// rating. The generator sees to that when it is asked for an easy or
    /// a medium puzzle, and not otherwise.
    pub comfortable: bool,
}

/// The chain of a what-if step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    /// The technique of every deduction, in the order of the chain.
    pub deductions: Vec<Technique>,
    /// The number of cells that the deductions fill.
    pub cells: u64,
    /// Whether a single line of the board forces a cell all the same. The
    /// line then has more completions than a `line-enumeration` lists, or
    /// the solver would not have come to a what-if.
    pub line_decides: bool,
}

impl Chain {
    /// The length of the chain, which is the number of its deductions.
    pub fn length(&self) -> u64 {
        self.deductions.len() as u64
    }
}

/// The boards on the path of the solver, from the givens on, as far as two
/// or more cells are empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Path {
    /// The number of these boards.
    pub boards: u64,
    /// The sum of their widths. The *width* of a board is the number of
    /// cells that at least one instance of a technique of a line fills,
    /// for the techniques up to the rating of the puzzle. It is zero where
    /// only a what-if goes on.
    pub widths: u64,
    /// The width of the givens.
    pub first: u64,
    /// The smallest width.
    pub least: u64,
    /// The boards with a single place to look: every instance fills the
    /// same cells, and there is one.
    pub single: u64,
}

impl Profile {
    /// Measures a puzzle of the two-hand game.
    ///
    /// # Panics
    ///
    /// Panics if the puzzle is one of the three-hand game.
    pub fn of(puzzle: &Puzzle) -> Profile {
        // The solver serves both games, and they share the technique `sign`.
        assert_eq!(puzzle.rules(), TWO, "a puzzle of the two-hand game");
        let result = LogicSolver::default()
            .solve_with_difficulty(puzzle)
            .expect("a puzzle of the two-hand game");
        let mut profile = Profile {
            rating: result.difficulty,
            givens: puzzle.givens().count() as u64,
            signs: puzzle.signs().count() as u64,
            steps: [0; TECHNIQUES],
            chains: Vec::new(),
            path: Path::along(puzzle, result.difficulty, &result.steps),
            comfortable: capped(result.difficulty.unwrap_or(Difficulty::Master))
                .comfortable(puzzle)
                .expect("a puzzle of the two-hand game"),
        };
        // The techniques of a line with the largest limit there is.
        let any_number = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Hard,
            max_completions: u8::MAX,
            ..LogicConfig::default()
        });
        let mut placed = puzzle.givens().clone();
        for step in &result.steps {
            profile.steps[rung(step.technique)] += 1;
            if let Reason::WhatIf { chain, .. } = &step.reason {
                profile.chains.push(Chain {
                    deductions: deductions(chain)
                        .map(|deduction| technique_of(&deduction[0].reason))
                        .collect(),
                    cells: chain.len() as u64,
                    line_decides: !instances(&any_number, puzzle, &placed).is_empty(),
                });
            }
            apply(&mut placed, step);
        }
        profile
    }

    /// The number of steps.
    pub fn all_steps(&self) -> u64 {
        self.steps.iter().sum()
    }

    /// The number of steps by the techniques of the tier that the puzzle
    /// is rated with.
    pub fn steps_of_the_tier(&self) -> u64 {
        let tiers = Technique::LADDER.map(|technique| Some(technique.difficulty()));
        let steps = tiers.iter().zip(&self.steps);
        steps
            .filter(|&(&tier, _)| tier == self.rating)
            .map(|(_, &steps)| steps)
            .sum()
    }
}

impl Path {
    /// Follows `steps` from the givens of `puzzle`.
    fn along(puzzle: &Puzzle, rating: Option<Difficulty>, steps: &[Step]) -> Path {
        let solver = capped(rating.unwrap_or(Difficulty::Master));
        let mut placed = puzzle.givens().clone();
        let mut path = Path::default();
        for step in steps {
            if empty_cells(&placed) >= 2 {
                let places = places(&instances(&solver, puzzle, &placed));
                let width = width(&places);
                if path.boards == 0 {
                    (path.first, path.least) = (width, width);
                }
                path.boards += 1;
                path.widths += width;
                path.least = path.least.min(width);
                path.single += u64::from(places.len() == 1);
            }
            apply(&mut placed, step);
        }
        path
    }
}

/// The lengths of the chains of the what-ifs among some steps, in either
/// game.
pub fn chain_lengths(steps: &[Step]) -> Vec<usize> {
    let lengths = steps.iter().filter_map(|step| match &step.reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => Some(chain_length(chain, contradiction)),
        _ => None,
    });
    lengths.collect()
}

/// The technique whose reason `reason` is. The two what-if techniques
/// share one; a deduction of a chain is never of that kind.
///
/// # Panics
///
/// Panics if the reason belongs to the three-hand game alone.
pub fn technique_of(reason: &Reason) -> Technique {
    match reason {
        Reason::Pair { .. } => Technique::Pair,
        Reason::Sandwich { .. } => Technique::Sandwich,
        Reason::Sign { .. } => Technique::Sign,
        Reason::QuotaFull { .. } => Technique::QuotaFull,
        Reason::EqualPairCapped { .. } => Technique::EqualPairCapped,
        Reason::EqualPairQuota { .. } => Technique::EqualPairQuota,
        Reason::CrossPairCount { .. } => Technique::CrossPairCount,
        Reason::LastOne { .. } => Technique::LastOne,
        Reason::LastPair { .. } => Technique::LastPair,
        Reason::GroupCount { .. } => Technique::GroupCount,
        Reason::BalancedBlock { .. } => Technique::BalancedBlock,
        Reason::LineEnumeration { .. } => Technique::LineEnumeration,
        Reason::WhatIf { .. } => Technique::WhatIfShort,
        Reason::LastHand { .. }
        | Reason::LastPlace { .. }
        | Reason::LineCount { .. }
        | Reason::HandFit { .. }
        | Reason::LineFit { .. } => panic!("a reason of the three-hand game"),
    }
}

/// The number of cells of a board that nobody has filled.
pub fn empty_cells(placed: &Grid) -> usize {
    usize::from(placed.size()) * usize::from(placed.size()) - placed.count()
}

/// Fills the cells of a step.
pub fn apply(placed: &mut Grid, step: &Step) {
    for action in &step.actions {
        placed.set(action.cell(), Some(action.hand()));
    }
}

/// The instances of the techniques of a line on a board, in the order of
/// the solver.
pub fn instances(solver: &LogicSolver, puzzle: &Puzzle, placed: &Grid) -> Vec<Step> {
    solver
        .instances(puzzle, placed)
        .expect("a puzzle of the two-hand game")
}

/// The places to look on a board: the sets of cells that its instances
/// fill, each set once.
pub fn places(instances: &[Step]) -> BTreeSet<BTreeSet<Cell>> {
    let cells = |step: &Step| step.actions.iter().map(|action| action.cell()).collect();
    instances.iter().map(cells).collect()
}

/// The number of cells in the union of the places.
pub fn width(places: &BTreeSet<BTreeSet<Cell>>) -> u64 {
    places.iter().flatten().collect::<BTreeSet<_>>().len() as u64
}

#[cfg(test)]
mod tests {
    use guchopa_generator::{GeneratorParams, Style};
    use guchopa_solver::logic::Contradiction;

    use super::*;
    use crate::making::{THREE, attempt, generated};

    fn puzzle(text: &str) -> Puzzle {
        text.parse().expect("the text draws a puzzle")
    }

    /// The first board of the README of the solver.
    const SMALL: &str = "
        +---------+
        | .=. . . |
        |         |
        | .xR . . |
        |         |
        | . . . . |
        |       x |
        | P . . . |
        +---------+";

    #[test]
    fn the_profile_of_a_small_puzzle_is_the_one_counted_by_hand() {
        let profile = Profile::of(&puzzle(SMALL));
        assert_eq!(profile.rating, Some(Difficulty::Easy));
        assert_eq!((profile.givens, profile.signs), (2, 3));
        assert_eq!(profile.all_steps(), profile.steps_of_the_tier());
        assert!(profile.chains.is_empty());
        // The givens open one cell: the `x` beside the rock makes the first
        // cell of the second row a paper. Every technique of a line needs
        // two placed cells or a sign with one, and there is no other.
        assert_eq!(profile.path.first, 1);
        assert_eq!(profile.path.least, 1);
        assert!(profile.path.single >= 1);
    }

    #[test]
    fn the_numbers_of_a_puzzle_fit_together() {
        let mut chains = 0;
        for size in [4, 6] {
            for style in Style::ALL {
                for seed in 0..15 {
                    let puzzle = attempt(seed, TWO, size, style, Difficulty::Master);
                    let profile = Profile::of(&puzzle);
                    let context = format!("size {size}, {style}, seed {seed}:\n{puzzle}");
                    let whatifs = profile.steps[12] + profile.steps[13];
                    assert_eq!(whatifs, profile.chains.len() as u64, "{context}");
                    let short = profile.chains.iter().filter(|chain| chain.length() <= 4);
                    assert_eq!(profile.steps[12], short.count() as u64, "{context}");
                    for chain in &profile.chains {
                        // A deduction of a chain fills a cell or more.
                        assert!(chain.cells >= chain.length(), "{context}");
                        let mut techniques = chain.deductions.iter();
                        assert!(techniques.all(|technique| technique.is_followed()));
                        // The limit on the completions leaves nothing to a
                        // what-if on the boards of these two sizes.
                        assert!(!chain.line_decides, "{context}");
                    }
                    assert!(profile.steps_of_the_tier() >= 1, "{context}");

                    let path = &profile.path;
                    assert!(path.boards <= profile.all_steps(), "{context}");
                    assert!(path.least <= path.first, "{context}");
                    assert!(path.least * path.boards <= path.widths, "{context}");
                    // Only a board where a what-if goes on has no place.
                    assert_eq!(path.least == 0, whatifs > 0, "{context}");
                    chains += profile.chains.len();
                }
            }
        }
        assert!(chains > 10, "{chains} what-if steps");
    }

    #[test]
    fn a_chain_of_three_hands_is_one_longer_where_nothing_is_left() {
        // A puzzle whose longest chain has four deductions and is a long one
        // all the same.
        let puzzle = attempt(4, THREE, 6, Style::SignHeavy, Difficulty::Master);
        let result = LogicSolver::default()
            .solve_with_difficulty(&puzzle)
            .expect("the solver knows both games");
        assert_eq!(result.difficulty, Some(Difficulty::Master));
        let chains = result.steps.iter().filter_map(|step| match &step.reason {
            Reason::WhatIf {
                chain,
                contradiction,
                ..
            } => {
                let nothing_left = matches!(
                    contradiction,
                    Contradiction::NoHand { .. } | Contradiction::NoPlace { .. }
                );
                Some((deductions(chain).count(), usize::from(nothing_left)))
            }
            _ => None,
        });
        let chains: Vec<(usize, usize)> = chains.collect();
        let lengths: Vec<usize> = chains.iter().map(|(count, more)| count + more).collect();
        assert_eq!(chain_lengths(&result.steps), lengths);
        let short = usize::from(LogicConfig::default().short_chain);
        assert_eq!(chains.iter().max(), Some(&(short, 1)));
    }

    #[test]
    fn a_line_with_many_completions_is_left_to_a_what_if() {
        // An expert puzzle of 8x8 whose only what-if stands on a board
        // where a row forces a cell in each of its more than three
        // completions.
        let params = GeneratorParams {
            difficulty: Some(Difficulty::Expert),
            ..GeneratorParams::new(TWO, 8)
        };
        let made = generated(9, &params).expect("the request is offered");
        let chains = Profile::of(&made.puzzle).chains;
        assert_eq!(chains.len(), 1);
        assert!(chains[0].line_decides);
    }

    #[test]
    fn only_a_request_for_an_easy_or_a_medium_puzzle_gives_comfort() {
        let rated = |cap: Difficulty, rating: Difficulty| -> Vec<Profile> {
            let puzzles = (0..40).map(|seed| attempt(seed, TWO, 6, Style::Mixed, cap));
            let profiles = puzzles.map(|puzzle| Profile::of(&puzzle));
            profiles
                .filter(|profile| profile.rating == Some(rating))
                .collect()
        };
        for asked in [Difficulty::Easy, Difficulty::Medium] {
            for profile in rated(asked, asked) {
                assert!(profile.comfortable && profile.path.first >= 3, "{asked}");
            }
        }
        // The attempts of a request without a difficulty.
        let medium = rated(Difficulty::Master, Difficulty::Medium);
        let without = medium.iter().filter(|profile| !profile.comfortable).count();
        assert!(2 * without > medium.len(), "{without} of {}", medium.len());
        assert!(medium.iter().any(|profile| profile.path.first < 3));
    }

    #[test]
    fn two_instances_that_fill_the_same_cells_are_one_place() {
        // Two rocks around the empty cell in its row and two in its
        // column: two instances of `sandwich`, one cell. The rocks of each
        // line give nothing else away.
        let puzzle = puzzle(
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . R . . . |
            |             |
            | . R . R . . |
            |             |
            | . . R . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let found = instances(&capped(Difficulty::Easy), &puzzle, puzzle.givens());
        assert_eq!(found.len(), 2, "{found:?}");
        let places = places(&found);
        assert_eq!(places.len(), 1);
        assert_eq!(width(&places), 1);
    }

    #[test]
    fn an_unrated_puzzle_has_the_steps_up_to_where_the_solver_gives_up() {
        let empty = puzzle(
            "
            +---------+
            | R . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+",
        );
        let profile = Profile::of(&empty);
        assert_eq!(profile.rating, None);
        assert_eq!(profile.all_steps(), 0);
        assert_eq!(profile.steps_of_the_tier(), 0);
        assert_eq!(profile.path, Path::default());
    }
}
