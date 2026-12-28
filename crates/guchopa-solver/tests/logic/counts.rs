//! The count of the steps, with and without a limit, against the list of the
//! steps.
//!
//! `count_steps` answers without a step or a reason, for a generator that
//! asks about hundreds of puzzles on its way to one. What it says has to be
//! what the steps of `solve_with_difficulty` say. The puzzles are minimal for
//! the uniqueness alone, so the techniques do not solve all of them, and a
//! cap on the tier makes the solver stop earlier on many more.

use guchopa_core::{Hands, Puzzle, Rules};
use guchopa_generator::{GameRng, Style, reduce, sample_solution};
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Step, Technique};

/// How often `technique` makes one of `steps`.
fn count(steps: &[Step], technique: Technique) -> u32 {
    let made = steps.iter().filter(|step| step.technique == technique);
    u32::try_from(made.count()).unwrap()
}

/// What the comparisons have seen.
#[derive(Debug, Default)]
struct Seen {
    /// The pairs of a puzzle and a cap that the solver solves, and those
    /// that it does not.
    solved: usize,
    unsolved: usize,
    /// The limits that end the way of the solver, and those that do not.
    ended: usize,
    kept: usize,
    /// For every technique, in the order of [`Technique::ALL`], whether a
    /// limit on it has ended a way.
    limited: [bool; Technique::ALL.len()],
}

/// Compares the counts of a solver with its steps on `puzzle`, under every
/// cap on the tier, and with a limit on every technique: the least that
/// leaves the count alone, and, where that is not 0, one less and 0.
fn compare(puzzle: &Puzzle, seen: &mut Seen) {
    for max_tier in Difficulty::ALL {
        let solver = LogicSolver::new(LogicConfig {
            max_tier,
            ..LogicConfig::default()
        });
        let result = solver.solve_with_difficulty(puzzle).unwrap();
        let (steps, solved) = (&result.steps, result.solution.is_some());
        let counts = solver.count_steps(puzzle).unwrap();
        assert_eq!(counts.solved, solved, "{max_tier}\n{puzzle}");
        assert_eq!(solver.solvable(puzzle), Ok(solved), "{max_tier}\n{puzzle}");
        *(if solved {
            &mut seen.solved
        } else {
            &mut seen.unsolved
        }) += 1;

        for technique in Technique::ALL {
            let made = count(steps, technique);
            assert_eq!(counts.of(technique), made, "{max_tier}, {technique}");
            let mut limits = vec![0, made.saturating_sub(1), made];
            limits.dedup();
            for most in limits {
                let limited = solver.count_steps_up_to(puzzle, technique, most).unwrap();
                if made <= most {
                    assert_eq!(limited, counts, "{max_tier}, {most} {technique}");
                    seen.kept += 1;
                    continue;
                }
                // The solver takes its steps up to the first one that is too
                // many, and that one counts.
                let mut left = most + 1;
                let end = steps.iter().position(|step| {
                    left -= u32::from(step.technique == technique);
                    left == 0
                });
                let taken = &steps[..=end.expect("the technique makes more steps")];
                assert!(!limited.solved, "{max_tier}, {most} {technique}");
                for other in Technique::ALL {
                    let context = format!("{max_tier}, {most} {technique}: {other}\n{puzzle}");
                    assert_eq!(limited.of(other), count(taken, other), "{context}");
                }
                assert_eq!(limited.of(technique), most + 1);
                seen.ended += 1;
                seen.limited[technique as usize] = true;
            }
        }
    }
}

/// Compares the counts with the steps on puzzles of the game with `hands`:
/// for every size of `sizes`, that many of each style.
fn compare_many(hands: Hands, sizes: &[(u8, u64)]) -> Seen {
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        for style in Style::ALL {
            for seed in 0..puzzles {
                let mut rng = GameRng::new(700 + seed);
                let solution = sample_solution(&mut rng, Rules { hands }, size)
                    .expect("a size that the generator samples");
                compare(&reduce(&mut rng, &solution, style), &mut seen);
            }
        }
    }
    seen
}

/// Whether every technique of `ladder` has been met with too many steps.
fn has_limited(seen: &Seen, ladder: &[Technique]) -> bool {
    ladder
        .iter()
        .all(|&technique| seen.limited[technique as usize])
}

#[test]
fn the_count_of_the_steps_is_that_of_a_solution() {
    let seen = compare_many(Hands::Two, &[(4, 20), (6, 20), (8, 3)]);
    assert!(seen.solved > 100 && seen.unsolved > 100, "{seen:?}");
    assert!(seen.ended > 1_000 && seen.kept > 5_000, "{seen:?}");
    let last = &Technique::LADDER[12..];
    assert!(has_limited(&seen, last), "{seen:?}");
}

#[test]
fn the_count_of_the_steps_is_that_of_a_solution_with_three_hands() {
    let seen = compare_many(Hands::Three, &[(6, 8)]);
    assert!(seen.solved > 40 && seen.unsolved > 40, "{seen:?}");
    assert!(seen.ended > 300 && seen.kept > 1_000, "{seen:?}");
    let what_ifs = [Technique::WhatIfShort, Technique::WhatIfLong];
    assert!(has_limited(&seen, &what_ifs), "{seen:?}");
}

#[test]
#[ignore = "counts the steps of 1,680 puzzles under every cap and limit; run it in release mode"]
fn the_count_of_the_steps_is_that_of_a_solution_on_many_puzzles() {
    let two = compare_many(Hands::Two, &[(4, 100), (6, 200), (8, 30)]);
    println!("two hands: {two:?}");
    assert!(has_limited(&two, &Technique::LADDER), "{two:?}");
    let three = compare_many(Hands::Three, &[(6, 200), (9, 30)]);
    println!("three hands: {three:?}");
    assert!(
        has_limited(&three, &Technique::THREE_HAND_LADDER),
        "{three:?}"
    );
}
