//! The steps of the solver under every cap on the tier and under other
//! limits on a what-if and on the completions of a line, against the
//! definition of the solver.
//!
//! The other tests of this game use the default configuration, and the unit
//! tests of the definition vary the limits on the lists of a reason on boards
//! of every kind.

use guchopa_core::Puzzle;
use guchopa_solver::logic::verify::{first_step_with_marks, verify_step_with_marks};
use guchopa_solver::logic::{
    Difficulty, LogicConfig, LogicSolver, Reason, Step, Technique, chain_length,
};

use super::Progress;

/// A puzzle with one solution. The solver needs four what-ifs for it, of the
/// lengths 2, 2, 1 and 2.
const PUZZLE: &str = "hands=3
    +-------------+
    | P . . .=. . |
    |             |
    | . S . . . . |
    | = v =       |
    | . . . .<. . |
    |             |
    | .=. . . . . |
    |             |
    | . .>. . .=. |
    |     =       |
    | . .>. . P . |
    +-------------+";

/// Another one. The solver needs a list of four completions for it and three
/// what-ifs, of the lengths 1, 3 and 3.
const LONG_LIST: &str = "hands=3
    +-------------+
    | . P .<. . S |
    |         = ^ |
    | . . . . . . |
    |     =       |
    | . .<. . P . |
    |       v     |
    | . . . . . . |
    |     ^       |
    | . R . .<. . |
    |   ^         |
    | . . . . . . |
    +-------------+";

fn puzzle(text: &str) -> Puzzle {
    text.parse().expect("the text is a puzzle")
}

/// The length of a step that is a what-if.
fn length(step: &Step) -> Option<usize> {
    match &step.reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => Some(chain_length(chain, contradiction)),
        _ => None,
    }
}

/// Follows a solver with the configuration `config` from the givens of the
/// puzzle. On every board of the way, the last one included, it has to find
/// what the definition finds. Returns the steps.
fn compare(config: LogicConfig, puzzle: &Puzzle) -> Vec<Step> {
    let solver = LogicSolver::new(config);
    let mut board = Progress::new(puzzle.givens());
    let mut steps = Vec::new();
    loop {
        let Progress { placed, marks } = &board;
        let found = solver.next_step_with_marks(puzzle, placed, marks).unwrap();
        let expected = first_step_with_marks(puzzle, placed, marks, &config);
        assert_eq!(found, expected, "{config:?}\n{board:?}");
        let Some(step) = found else {
            let result = solver.solve_with_difficulty(puzzle).unwrap();
            assert_eq!(result.steps, steps, "{config:?}");
            assert_eq!(result.solution.is_some(), board.placed.is_full());
            return steps;
        };
        // The reader knows the limits as well.
        let read = verify_step_with_marks(puzzle, placed, marks, &step, &config);
        assert_eq!(read, Ok(()), "{config:?}\n{step:?}");
        board.apply(&step);
        steps.push(step);
    }
}

#[test]
fn a_cap_leaves_the_steps_as_they_are_up_to_the_first_one_above_it() {
    for (text, expected, lists) in [
        (PUZZLE, [2, 2, 1, 2].as_slice(), 0),
        (LONG_LIST, &[1, 3, 3], 1),
    ] {
        let puzzle = puzzle(text);
        let all = compare(LogicConfig::default(), &puzzle);
        let lengths: Vec<usize> = all.iter().filter_map(length).collect();
        assert_eq!(lengths, expected);
        let long = |step: &&Step| step.technique == Technique::LongLineFit;
        assert_eq!(all.iter().filter(long).count(), lists);
        for max_tier in Difficulty::ALL {
            let config = LogicConfig {
                max_tier,
                ..LogicConfig::default()
            };
            let steps = compare(config, &puzzle);
            // The techniques of a board come in the order of their tiers, so
            // a cap only decides where the solver has to stop.
            let above = |step: &Step| step.technique.difficulty() > max_tier;
            let expected = all.iter().position(above).unwrap_or(all.len());
            assert_eq!(steps, all[..expected], "{max_tier}");
        }
    }
}

#[test]
fn the_limits_on_the_completions_decide_which_technique_lists_them() {
    let puzzle = puzzle(LONG_LIST);
    // The numbers of completions that the steps list, with their techniques.
    let lists = |max_completions, max_long_completions| {
        let config = LogicConfig {
            max_completions,
            max_long_completions,
            ..LogicConfig::default()
        };
        let mut found = Vec::new();
        for step in compare(config, &puzzle) {
            if let Reason::LineFit { total, .. } = step.reason {
                found.push((total, step.technique));
            }
        }
        found
    };
    use Technique::{LineFit as Short, LongLineFit as Long};
    assert_eq!(lists(3, 6), [(4, Long)]);
    assert_eq!(lists(3, 4), [(4, Long)]);
    // Without the longer list the solver goes another way, on which a line
    // has three completions in the end.
    assert_eq!(lists(3, 3), [(3, Short)]);
    assert_eq!(lists(0, 3), [(3, Long)]);
    // A line with as many completions as the first limit says is one of a
    // `line-fit`, whatever the second one says.
    assert_eq!(lists(4, 6), [(4, Short)]);
    assert_eq!(lists(4, 0), [(4, Short)]);
    assert_eq!(lists(u8::MAX, u8::MAX), [(4, Short)]);
}

#[test]
fn the_limits_on_the_length_decide_which_what_if_is_a_step() {
    let puzzle = puzzle(PUZZLE);
    let limited = |max_tier, short_chain, long_chain| LogicConfig {
        max_tier,
        short_chain,
        long_chain,
        ..LogicConfig::default()
    };
    // The techniques of the what-ifs that the solver takes.
    let techniques = |config| {
        let steps = compare(config, &puzzle);
        let what_ifs = steps.into_iter().filter(|step| length(step).is_some());
        let techniques: Vec<Technique> = what_ifs.map(|step| step.technique).collect();
        techniques
    };
    use Difficulty::{Expert, Master};
    use Technique::{WhatIfLong as Long, WhatIfShort as Short};
    assert_eq!(techniques(limited(Master, 2, Some(12))), [Short; 4]);
    assert_eq!(
        techniques(limited(Master, 1, Some(2))),
        [Long, Long, Short, Long]
    );
    assert_eq!(techniques(limited(Master, 0, Some(2))), [Long; 4]);
    // The larger limit counts, whichever it is.
    assert_eq!(techniques(limited(Master, 2, Some(0))), [Short; 4]);
    // The first what-if is already too long.
    assert_eq!(techniques(limited(Master, 1, Some(1))), []);
    // Without a limit the long ones are not too long.
    assert_eq!(
        techniques(limited(Master, 1, None)),
        [Long, Long, Short, Long]
    );
    // Below master there is none, whatever the limits are.
    assert_eq!(techniques(limited(Expert, 2, Some(12))), []);
    assert_eq!(techniques(limited(Expert, 2, Some(0))), []);
    assert_eq!(techniques(limited(Expert, 2, None)), []);
}
