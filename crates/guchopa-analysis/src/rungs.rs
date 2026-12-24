//! What would move if a technique of the three-hand game stood on another
//! rung of the ladder.
//!
//! The solver has one ladder, and a generator with another one would make
//! other puzzles. What can be asked is which of the puzzles that are made
//! would have another rating. Here that is done with the instances of the
//! solver: a way through the puzzle takes the first instance that the other
//! ladder has in the tiers in question, for as long as there is one.

use guchopa_core::Puzzle;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Step, Technique};

use crate::profile::{Position, Taken};

/// Another place for a technique of the three-hand game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rung {
    /// A `last-place` that fills several cells is no easy step.
    SinglePlaces,
    /// The forms of `last-hand` and `last-place` are medium as long as they
    /// look through this many signs at most.
    Reach(usize),
    /// A `line-count` that fills cells and rules no hand out is medium.
    FillingCount,
}

impl Rung {
    /// The places that say something about the puzzles that are made for a
    /// difficulty: which easy puzzles would stay easy, and which hard ones
    /// would be medium.
    pub fn about(difficulty: Option<Difficulty>) -> &'static [Rung] {
        match difficulty {
            Some(Difficulty::Easy) => &[Rung::SinglePlaces],
            Some(Difficulty::Hard) => &[
                Rung::Reach(2),
                Rung::Reach(3),
                Rung::Reach(usize::MAX),
                Rung::FillingCount,
            ],
            _ => &[],
        }
    }

    /// Whether the steps that this place leaves or brings into the easy tier
    /// or up to the medium one solve a puzzle.
    pub fn solves(self, puzzle: &Puzzle) -> bool {
        // No step that lists the ways to fill a line is asked for.
        let solver = LogicSolver::new(LogicConfig {
            max_tier: match self {
                Rung::SinglePlaces => Difficulty::Easy,
                Rung::Reach(_) | Rung::FillingCount => Difficulty::Hard,
            },
            max_completions: 0,
            max_fits: 0,
            ..LogicConfig::default()
        });
        let mut position = Position::new(puzzle);
        while position.empty_cells() > 0 {
            let instances = position.instances(&solver);
            let Some(step) = instances.iter().find(|step| self.has(step)) else {
                return false;
            };
            position.apply(step);
        }
        true
    }

    /// Whether the tiers in question have the step.
    fn has(self, step: &Step) -> bool {
        let taken = Taken::of(step);
        let is_medium = taken.technique.difficulty() <= Difficulty::Medium;
        match self {
            Rung::SinglePlaces => taken.technique != Technique::LastPlace || taken.fills == 1,
            Rung::Reach(most) => {
                let chained = [Technique::ChainedLastHand, Technique::ChainedLastPlace];
                is_medium || chained.contains(&taken.technique) && taken.reach <= most
            }
            Rung::FillingCount => {
                is_medium || taken.technique == Technique::LineCount && taken.rules_out == 0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use guchopa_generator::{GeneratorParams, Style};

    use super::*;
    use crate::making::{THREE, generated};
    use crate::profile::Profile;

    /// The first puzzles of a request at 6x6 with their measurements.
    fn puzzles(style: Style, difficulty: Difficulty) -> Vec<(Puzzle, Profile)> {
        let request = GeneratorParams {
            style,
            difficulty: Some(difficulty),
            ..GeneratorParams::new(THREE, 6)
        };
        let made = (0..60).map(|seed| generated(seed, &request).expect("the request is offered"));
        made.map(|made| {
            let profile = Profile::of(&made.puzzle);
            (made.puzzle, profile)
        })
        .collect()
    }

    #[test]
    fn a_puzzle_whose_steps_stay_where_they_are_does_not_move() {
        let mut several = 0;
        for (puzzle, profile) in puzzles(Style::Mixed, Difficulty::Easy) {
            // Without a step for several cells the way of the solver is the
            // way that is left. With one there can be another way.
            let is_several =
                |step: &Taken| step.technique == Technique::LastPlace && step.fills > 1;
            let has_several = profile.steps_with(is_several) > 0;
            assert!(
                has_several || Rung::SinglePlaces.solves(&puzzle),
                "{puzzle}"
            );
            several += u32::from(has_several);
        }
        assert!(several > 0);
    }

    #[test]
    fn a_hard_puzzle_moves_when_all_of_its_hard_steps_do() {
        let mut moved = [0; 2];
        for style in [Style::Mixed, Style::SignHeavy] {
            for (puzzle, profile) in puzzles(style, Difficulty::Hard) {
                let hard = profile.steps_of_the_tier();
                assert!(hard > 0);
                let counts = profile.steps_with(|step| {
                    step.technique == Technique::LineCount && step.rules_out == 0
                });
                let chained =
                    |most: usize| profile.steps_with(|step| (2..=most).contains(&step.reach));
                for (rung, steps) in [
                    (Rung::FillingCount, counts),
                    (Rung::Reach(2), chained(2)),
                    (Rung::Reach(3), chained(3)),
                    (Rung::Reach(usize::MAX), chained(usize::MAX)),
                ] {
                    let solved = rung.solves(&puzzle);
                    assert!(solved || steps < hard, "{rung:?}: {puzzle}");
                    moved[usize::from(rung == Rung::FillingCount)] += u32::from(solved);
                }
                // What is medium at all, which is what the solver says of it.
                assert!(!Rung::Reach(1).solves(&puzzle), "{puzzle}");
            }
        }
        assert!(moved[0] > 0 && moved[1] > 0, "{moved:?}");
    }
}
