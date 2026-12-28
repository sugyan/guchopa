//! What the solver does with one puzzle and what it meets on the way.

use std::collections::BTreeSet;

use guchopa_core::{Cell, Grid, Hands, Puzzle, Rules};
use guchopa_solver::logic::{
    Action, Contradiction, Difficulty, Excluded, LogicConfig, LogicSolver, Marks, Reason, Step,
    Technique, chain_length, deductions,
};

use crate::making::capped;

/// The techniques of a game in the order in which the solver tries them.
/// The type has the techniques of the other game as well, so a table goes
/// over this list and not over all of them.
pub fn ladder(rules: Rules) -> &'static [Technique] {
    match rules.hands {
        Hands::Two => &Technique::LADDER,
        Hands::Three => &Technique::THREE_HAND_LADDER,
    }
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
    /// The steps of the solver, in their order. For a puzzle that the solver
    /// gives up, these are the steps up to there.
    pub steps: Vec<Taken>,
    /// The chain of every what-if step, in the order of the steps.
    pub chains: Vec<Chain>,
    /// How many places to look the boards on the way have.
    pub path: Path,
    /// Whether the puzzle is comfortable for the techniques up to its
    /// rating. The generator sees to that when it is asked for an easy or
    /// a medium puzzle, and not otherwise.
    pub comfortable: bool,
}

/// What the tables need to know of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Taken {
    /// The technique.
    pub technique: Technique,
    /// The number of cells that the step fills.
    pub fills: usize,
    /// The number of hands that the step rules out in cells that it leaves
    /// empty. Only the three-hand game has such steps.
    pub rules_out: usize,
    /// The largest number of signs that an exclusion of a `last-hand` or a
    /// `last-place` in any of its forms looks through, and 0 for any other
    /// technique.
    pub reach: usize,
}

impl Taken {
    /// Looks at a step.
    pub fn of(step: &Step) -> Taken {
        let fills = |action: &&Action| matches!(action, Action::Place { .. });
        let fills = step.actions.iter().filter(fills).count();
        Taken {
            technique: step.technique,
            fills,
            rules_out: step.actions.len() - fills,
            reach: reach_of(&step.reason),
        }
    }
}

/// The chain of a what-if step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    /// The length by which the limits of the solver go. It is the number of
    /// the deductions, and with three hands one more for some ends.
    pub length: u64,
    /// The technique of every deduction, in the order of the chain.
    pub deductions: Vec<Technique>,
    /// The number of cells that the deductions fill.
    pub cells: u64,
    /// What the chain ends in.
    pub end: End,
    /// Whether a single line of the board has something to say all the same:
    /// with two hands that it forces a cell. The line then has more
    /// completions, or with three hands more ways to put a hand into it,
    /// than a step lists, or the solver would not have come to a what-if.
    pub line_decides: bool,
}

/// The kind of a contradiction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Different hands for one cell.
    Conflict,
    /// A broken rule.
    Rule,
    /// A cell that cannot hold any hand, with three hands.
    NoHand,
    /// A line without enough places for a hand, with three hands.
    NoPlace,
}

impl End {
    /// Every kind, in the order in which the solver looks for them.
    pub const ALL: [End; 4] = [End::Conflict, End::Rule, End::NoHand, End::NoPlace];

    /// The kind of a contradiction.
    fn of(contradiction: &Contradiction) -> End {
        match contradiction {
            Contradiction::Conflict { .. } => End::Conflict,
            Contradiction::Rule { .. } => End::Rule,
            Contradiction::NoHand { .. } => End::NoHand,
            Contradiction::NoPlace { .. } => End::NoPlace,
        }
    }
}

/// The boards on the path of the solver, from the givens on, as far as two
/// or more cells are empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Path {
    /// The number of these boards.
    pub boards: u64,
    /// The sum of their widths. The *width* of a board is the number of
    /// cells to which at least one instance does something, for the
    /// techniques up to the rating of the puzzle and without those that look
    /// at more than one line: the what-if and, with two hands, the rectangle.
    /// It is zero where only one of these goes on.
    pub widths: u64,
    /// The width of the givens.
    pub first: u64,
    /// The smallest width.
    pub least: u64,
    /// The boards with a single place to look: every instance does something
    /// to the same cells, and there is one.
    pub single: u64,
}

impl Profile {
    /// Measures a puzzle of either game.
    pub fn of(puzzle: &Puzzle) -> Profile {
        let result = LogicSolver::default()
            .solve_with_difficulty(puzzle)
            .expect("the solver knows both games");
        // The techniques of a board as it is with the largest limits there
        // are on what a step lists.
        let any_number = LogicSolver::new(LogicConfig {
            max_tier: Difficulty::Hard,
            max_completions: u8::MAX,
            max_fits: u8::MAX,
            ..LogicConfig::default()
        });
        let mut chains = Vec::new();
        let mut position = Position::new(puzzle);
        for step in &result.steps {
            if let Reason::WhatIf {
                chain,
                contradiction,
                ..
            } = &step.reason
            {
                chains.push(Chain {
                    length: chain_length(chain, contradiction) as u64,
                    deductions: deductions(chain)
                        .map(|deduction| technique_of(&deduction[0].reason))
                        .collect(),
                    cells: chain.len() as u64,
                    end: End::of(contradiction),
                    line_decides: !position.instances(&any_number).is_empty(),
                });
            }
            position.apply(step);
        }
        Profile {
            rating: result.difficulty,
            givens: puzzle.givens().count() as u64,
            signs: puzzle.signs().count() as u64,
            steps: result.steps.iter().map(Taken::of).collect(),
            chains,
            path: Path::along(puzzle, result.difficulty, &result.steps),
            comfortable: capped(result.difficulty.unwrap_or(Difficulty::Master))
                .comfortable(puzzle)
                .expect("the solver knows both games"),
        }
    }

    /// The number of steps.
    pub fn all_steps(&self) -> u64 {
        self.steps.len() as u64
    }

    /// The number of steps of a technique.
    pub fn steps_by(&self, technique: Technique) -> u64 {
        self.steps_with(|step| step.technique == technique)
    }

    /// The number of steps by the techniques of the tier that the puzzle
    /// is rated with.
    pub fn steps_of_the_tier(&self) -> u64 {
        self.steps_with(|step| Some(step.technique.difficulty()) == self.rating)
    }

    /// The number of steps that have a property.
    pub fn steps_with(&self, property: impl Fn(&Taken) -> bool) -> u64 {
        self.steps.iter().filter(|&step| property(step)).count() as u64
    }
}

impl Path {
    /// Follows `steps` from the givens of `puzzle`.
    fn along(puzzle: &Puzzle, rating: Option<Difficulty>, steps: &[Step]) -> Path {
        let solver = capped(rating.unwrap_or(Difficulty::Master));
        let mut position = Position::new(puzzle);
        let mut path = Path::default();
        for step in steps {
            if position.empty_cells() >= 2 {
                let places = places(&position.instances(&solver));
                let width = width(&places);
                if path.boards == 0 {
                    (path.first, path.least) = (width, width);
                }
                path.boards += 1;
                path.widths += width;
                path.least = path.least.min(width);
                path.single += u64::from(places.len() == 1);
            }
            position.apply(step);
        }
        path
    }
}

/// A board on the way through a puzzle: its filled cells and, with three
/// hands, what earlier steps have ruled out in the empty ones.
#[derive(Debug, Clone)]
pub struct Position<'a> {
    puzzle: &'a Puzzle,
    /// The filled cells.
    placed: Grid,
    /// The hands that are ruled out. There are none with two hands.
    marks: Marks,
}

impl<'a> Position<'a> {
    /// The board that a puzzle starts with.
    pub fn new(puzzle: &'a Puzzle) -> Position<'a> {
        Position::with(puzzle, puzzle.givens().clone(), Marks::new(puzzle.size()))
    }

    /// The board with these cells and marks.
    pub fn with(puzzle: &'a Puzzle, placed: Grid, marks: Marks) -> Position<'a> {
        Position {
            puzzle,
            placed,
            marks,
        }
    }

    /// The number of cells that nobody has filled.
    pub fn empty_cells(&self) -> usize {
        Cell::count(self.placed.size()) - self.placed.count()
    }

    /// Does what a step says.
    pub fn apply(&mut self, step: &Step) {
        for action in &step.actions {
            if let Action::Place { cell, hand } = *action {
                self.placed.set(cell, Some(hand));
            }
        }
        self.marks.record(step);
    }

    /// The step that `solver` takes on the board, if it has one.
    pub fn next_step(&self, solver: &LogicSolver) -> Option<Step> {
        solver
            .next_step_with_marks(self.puzzle, &self.placed, &self.marks)
            .expect("the solver knows both games")
    }

    /// The instances of the techniques that look at one line of the board as
    /// it is, in the order of the solver: all but the what-if and the
    /// rectangle.
    pub fn instances(&self, solver: &LogicSolver) -> Vec<Step> {
        solver
            .instances_with_marks(self.puzzle, &self.placed, &self.marks)
            .expect("the solver knows both games")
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

/// The largest number of signs that an exclusion of a `last-hand` or a
/// `last-place` looks through, and 0 for any other reason.
fn reach_of(reason: &Reason) -> usize {
    let excluded: &[Excluded] = match reason {
        Reason::LastHand { excluded, .. } => excluded,
        Reason::LastPlace { blocked, .. } => blocked,
        _ => &[],
    };
    let reaches = excluded.iter().map(|excluded| excluded.why.reach());
    reaches.max().unwrap_or(0)
}

/// The technique whose reason `reason` is. The two what-if techniques
/// share one; a deduction of a chain is never of that kind.
pub fn technique_of(reason: &Reason) -> Technique {
    // The three forms of a technique of the three-hand game differ in how far
    // the exclusions of the reason reach.
    let form = |forms: [Technique; 3]| forms[reach_of(reason).min(2)];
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
        Reason::Rectangle { .. } => Technique::Rectangle,
        Reason::LastHand { .. } => form([
            Technique::LastHand,
            Technique::LinkedLastHand,
            Technique::ChainedLastHand,
        ]),
        Reason::LastPlace { .. } => form([
            Technique::LastPlace,
            Technique::LinkedLastPlace,
            Technique::ChainedLastPlace,
        ]),
        Reason::LineCount { .. } => Technique::LineCount,
        Reason::HandFit { .. } => Technique::HandFit,
        // The number of the completions tells the two apart.
        Reason::LineFit { total, .. } => {
            if *total > u16::from(LogicConfig::default().max_completions) {
                Technique::LongLineFit
            } else {
                Technique::LineFit
            }
        }
        Reason::WhatIf { .. } => Technique::WhatIfShort,
    }
}

/// The places to look on a board: the sets of cells to which its instances do
/// something, each set once.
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

    use super::*;
    use crate::making::{THREE, TWO, attempt, generated};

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
        for (rules, size, seeds) in [(TWO, 4, 15), (TWO, 6, 60), (THREE, 6, 8)] {
            let mut chains = 0;
            for style in Style::ALL {
                for seed in 0..seeds {
                    let puzzle = attempt(seed, rules, size, style, Difficulty::Master);
                    let profile = Profile::of(&puzzle);
                    let context = format!("size {size}, {style}, seed {seed}:\n{puzzle}");
                    let [short, long] = [Technique::WhatIfShort, Technique::WhatIfLong]
                        .map(|technique| profile.steps_by(technique));
                    let what_ifs = short + long;
                    assert_eq!(what_ifs, profile.chains.len() as u64, "{context}");
                    let limit = u64::from(LogicConfig::default().short_chain);
                    let within = profile.chains.iter().filter(|chain| chain.length <= limit);
                    assert_eq!(short, within.count() as u64, "{context}");
                    for chain in &profile.chains {
                        let deductions = chain.deductions.len() as u64;
                        let nothing_left = matches!(chain.end, End::NoHand | End::NoPlace);
                        let length = deductions + u64::from(nothing_left);
                        assert_eq!(chain.length, length, "{context}");
                        // A deduction of a chain fills a cell or more.
                        assert!(chain.cells >= deductions, "{context}");
                        let mut techniques = chain.deductions.iter();
                        assert!(techniques.all(|technique| technique.is_followed()));
                        if rules == TWO {
                            assert!(!nothing_left, "{context}");
                            // The limit on the completions leaves nothing to
                            // a what-if on the boards of these two sizes.
                            assert!(!chain.line_decides, "{context}");
                        }
                    }
                    assert!(profile.steps_of_the_tier() >= 1, "{context}");
                    let steps = ladder(rules).iter();
                    let steps = steps.map(|&technique| profile.steps_by(technique));
                    assert_eq!(steps.sum::<u64>(), profile.all_steps(), "{context}");
                    // The steps fill the board.
                    let filled: usize = profile.steps.iter().map(|step| step.fills).sum();
                    let empty = Cell::count(size) - puzzle.givens().count();
                    assert_eq!(filled, empty, "{context}");

                    let path = &profile.path;
                    assert!(path.boards <= profile.all_steps(), "{context}");
                    assert!(path.least <= path.first, "{context}");
                    assert!(path.least * path.boards <= path.widths, "{context}");
                    // Only a board where a what-if or a rectangle goes on has
                    // no place.
                    let beyond = what_ifs + profile.steps_by(Technique::Rectangle);
                    assert_eq!(path.least == 0, beyond > 0, "{context}");
                    chains += profile.chains.len();
                }
            }
            assert!(size == 4 || chains > 10, "{chains} what-if steps");
        }
    }

    #[test]
    fn a_step_of_three_hands_fills_cells_or_rules_hands_out() {
        let mut only_out = 0;
        for seed in 0..8 {
            let puzzle = attempt(seed, THREE, 6, Style::SignHeavy, Difficulty::Master);
            for step in &Profile::of(&puzzle).steps {
                let Taken {
                    technique,
                    fills,
                    rules_out,
                    reach,
                } = *step;
                let context = format!("seed {seed}: {step:?}");
                match technique {
                    Technique::WhatIfShort => assert_eq!((fills, rules_out), (0, 1), "{context}"),
                    Technique::LineCount
                    | Technique::HandFit
                    | Technique::LineFit
                    | Technique::LongLineFit => {
                        assert!(fills + rules_out > 0, "{context}");
                        only_out += u32::from(fills == 0);
                    }
                    _ => assert!(fills > 0 && rules_out == 0, "{context}"),
                }
                // The names of the forms say how far the exclusions reach.
                let expected = match technique {
                    Technique::LinkedLastHand | Technique::LinkedLastPlace => 1..=1,
                    Technique::ChainedLastHand | Technique::ChainedLastPlace => 2..=usize::MAX,
                    _ => 0..=0,
                };
                assert!(expected.contains(&reach), "{context}");
            }
        }
        assert!(only_out > 0);
    }

    #[test]
    fn a_what_if_of_three_hands_is_one_longer_where_nothing_is_left() {
        // A puzzle whose longest chain has three deductions and the length
        // four.
        let puzzle = attempt(9, THREE, 6, Style::SignHeavy, Difficulty::Master);
        let profile = Profile::of(&puzzle);
        assert_eq!(profile.rating, Some(Difficulty::Master));
        let longest = profile.chains.iter().max_by_key(|chain| chain.length);
        let longest = longest.expect("a master puzzle has a what-if");
        assert_eq!(longest.deductions.len(), 3);
        assert_eq!(longest.length, 4);
        assert!(matches!(longest.end, End::NoHand | End::NoPlace));
        // The other one ends on the board and is as long as it has
        // deductions.
        assert_eq!(profile.chains.len(), 2);
        assert_eq!(profile.chains[0].end, End::Rule);
        assert_eq!(profile.chains[0].deductions.len(), 2);
        assert_eq!(profile.chains[0].length, 2);

        // The lengths alone are the same ones.
        let result = LogicSolver::default().solve_with_difficulty(&puzzle);
        let lengths = chain_lengths(&result.expect("the solver knows both games").steps);
        let all = profile.chains.iter().map(|chain| chain.length as usize);
        assert_eq!(lengths, all.collect::<Vec<usize>>());
    }

    #[test]
    fn a_line_with_many_completions_is_left_to_a_what_if() {
        // A master puzzle of 8x8 whose only what-if stands on a board
        // where a row forces a cell in each of its more than three
        // completions.
        let params = GeneratorParams {
            difficulty: Some(Difficulty::Master),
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
        let found = Position::new(&puzzle).instances(&capped(Difficulty::Easy));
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
