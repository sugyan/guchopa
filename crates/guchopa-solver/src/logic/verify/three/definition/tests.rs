//! The solver of the three-hand game against its definition: the exclusion
//! table with every certificate, and every instance of every technique in
//! its order.
//!
//! The boards are of every kind that a solver can meet and of some that it
//! should not: parts of a solution with some of its signs, with and without
//! marks that agree with it, boards whose hands, signs and marks are drawn at
//! random and contradict each other, and boards with a single line.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Grid, Hand, Puzzle, Sign};

use super::super::Known;
use super::{DIRECT, FULL, Level as Reach, NEAR};
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};
use crate::logic::three::techniques::{Limits, ON_BOARD, scan};
use crate::logic::three::testing::{Sketch, every_line, sampled_lines};
use crate::logic::verify::{first_step_with_marks, instances_with_marks, verify_step_with_marks};
use crate::logic::{Action, Difficulty, LogicConfig, LogicSolver, Marks, Step, Technique};
use crate::testing::{Lcg, THREE, blur, cut, full_board_of, minimal_puzzle, scattered};

/// The levels of the solver with those of the definition.
const LEVELS: [(Level, Reach); 3] = [
    (Level::Direct, DIRECT),
    (Level::Near, NEAR),
    (Level::Full, FULL),
];

/// What a comparison has seen.
#[derive(Debug, Default)]
struct Seen {
    boards: usize,
    /// The exclusions by their reach; the last entry has the longer ones.
    exclusions: [usize; 5],
    /// The instances by the technique, in the order of the ladder.
    instances: [usize; ON_BOARD.len()],
}

/// Compares the table and the scans of the solver with the definition on
/// the board of `puzzle` with the cells of `placed` and with `marks`, for a
/// solver with the configuration `config` that uses every technique.
fn compare(puzzle: &Puzzle, placed: &Grid, marks: &Marks, config: LogicConfig, seen: &mut Seen) {
    let context = || format!("{placed:?}\n{marks:?}\nof\n{puzzle}");
    let known = Known::new(puzzle, placed, marks).unwrap();
    let expected = known.table();
    let state = State::new(puzzle, placed, marks);
    seen.boards += 1;

    // The table, made at once and made level by level.
    let mut at_once = Table::default();
    at_once.raise(&state, Level::Full);
    let mut in_steps = Table::default();
    for (level, reach) in LEVELS {
        in_steps.raise(&state, level);
        for table in [&at_once, &in_steps] {
            for cell in Cell::all(puzzle.size()) {
                for hand in Hand::ALL {
                    let excluded = table.excluded(level)[hand.index()].contains(cell);
                    let wanted = expected.excludes(cell, hand, reach.reach);
                    assert_eq!(excluded, wanted, "{level:?} {cell:?} {hand}\n{}", context());
                    if excluded {
                        let entry = table.entry(&state, cell, hand);
                        assert_eq!(entry, expected.entry(cell, hand), "{}", context());
                    }
                }
            }
        }
    }
    for (reach, why) in expected.0.values() {
        assert_eq!(why.reach(), *reach);
        seen.exclusions[(*reach).min(4)] += 1;
    }

    // The instances, technique by technique.
    let listed = instances_with_marks(puzzle, placed, marks, &config);
    let limits = Limits::of(&config);
    let mut table = Table::default();
    let mut found: Vec<Step> = Vec::new();
    for (rung, technique) in ON_BOARD.into_iter().enumerate() {
        let mut instances = Vec::new();
        let flow = scan(technique, &state, &mut table, limits, &mut |instance| {
            assert_eq!(instance.technique(), technique);
            instances.push(*instance);
            ControlFlow::Continue(())
        });
        assert!(flow.is_continue());
        seen.instances[rung] += instances.len();
        // A visitor that stops at once sees the first one and no other.
        let mut first = Vec::new();
        let flow = scan(technique, &state, &mut table, limits, &mut |instance| {
            first.push(*instance);
            ControlFlow::Break(())
        });
        assert_eq!(first.as_slice(), &instances[..instances.len().min(1)]);
        assert_eq!(flow.is_break(), !instances.is_empty());
        found.extend(
            instances
                .iter()
                .map(|instance| instance.step(&state, &table)),
        );
    }
    assert_eq!(found, listed, "{}", context());

    // Where the list is empty, a what-if may be the first step. These have
    // tests of their own.
    let config = LogicConfig {
        max_tier: Difficulty::Expert,
        ..config
    };
    let solver = LogicSolver::new(config);
    let own = solver.instances_with_marks(puzzle, placed, marks);
    assert_eq!(own.as_ref(), Ok(&listed));
    let first = solver.next_step_with_marks(puzzle, placed, marks).unwrap();
    assert_eq!(first.as_ref(), listed.first());
    assert_eq!(first, first_step_with_marks(puzzle, placed, marks, &config));
    for step in &listed {
        let read = verify_step_with_marks(puzzle, placed, marks, step, &config);
        assert_eq!(read, Ok(()), "{step:?}\n{}", context());
    }
}

/// Marks in about `percent` in a hundred of the cells and hands that
/// `allowed` lets through.
fn marked(rng: &mut Lcg, n: u8, percent: usize, allowed: impl Fn(Cell, Hand) -> bool) -> Marks {
    let mut marks = Marks::new(n);
    for cell in Cell::all(n) {
        for hand in Hand::ALL {
            if allowed(cell, hand) && rng.chance(percent) {
                marks.insert(cell, hand);
            }
        }
    }
    marks
}

/// Compares boards of the sizes 6, 9 and 12, as many as `boards` says for
/// each, that show a part of a solution, and as many that make no sense, for
/// solvers with the configurations `configs` by turns.
fn sweep(seed: u64, boards: [usize; 3], configs: &[LogicConfig]) -> Seen {
    let mut rng = Lcg(seed);
    let mut seen = Seen::default();
    for (n, boards) in [6, 9, 12].into_iter().zip(boards) {
        for board in 0..boards {
            let config = configs[board % configs.len()];
            let solution = full_board_of(&mut rng, THREE, n);
            let (givens, signs) = (rng.below(70), rng.below(101));
            let mut puzzle = cut(&mut rng, &solution, givens, signs);
            let blurred = [0, 0, 30, 100][rng.below(4)];
            blur(&mut rng, &mut puzzle, blurred);
            // Every other board has marks, on empty and on placed cells.
            let percent = (board % 2) * rng.below(40);
            let marks = marked(&mut rng, n, percent, |cell, hand| {
                solution.get(cell) != hand
            });
            compare(&puzzle, puzzle.givens(), &marks, config, &mut seen);

            let (filled, signed) = (rng.below(70), rng.below(101));
            let puzzle = scattered(&mut rng, n, filled, signed);
            let percent = (board % 2) * rng.below(40);
            let marks = marked(&mut rng, n, percent, |_, _| true);
            compare(&puzzle, puzzle.givens(), &marks, config, &mut seen);
        }
    }
    seen
}

#[test]
fn the_table_and_the_scans_follow_the_definition() {
    let seen = sweep(61, [150, 50, 20], &[LogicConfig::default()]);
    assert_eq!(seen.boards, 440);
    // Every technique and every reach were compared often.
    assert!(seen.exclusions.iter().all(|&count| count > 100), "{seen:?}");
    assert!(seen.instances.iter().all(|&count| count > 50), "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: thousands of boards of every size"]
fn the_table_and_the_scans_follow_the_definition_on_many_boards() {
    let seen = sweep(62, [8_000, 2_000, 500], &[LogicConfig::default()]);
    assert_eq!(seen.boards, 21_000);
    assert!(
        seen.exclusions.iter().all(|&count| count > 10_000),
        "{seen:?}"
    );
    assert!(
        seen.instances.iter().all(|&count| count > 5_000),
        "{seen:?}"
    );
}

#[test]
fn the_limits_on_the_lists_of_a_reason_are_those_of_the_definition() {
    // The completions of a `line-fit` and of a `long-line-fit`, and the fits.
    let limits = [
        (0, 0, 0),
        (0, 9, 3),
        (1, 4, 2),
        (2, 40, 1),
        (5, 9, 6),
        (40, 6, 40),
        (255, 255, 255),
    ];
    let configs = limits.map(
        |(max_completions, max_long_completions, max_fits)| LogicConfig {
            max_completions,
            max_long_completions,
            max_fits,
            ..LogicConfig::default()
        },
    );
    let seen = sweep(65, [120, 24, 6], &configs);
    assert_eq!(seen.boards, 300);
    assert!(
        seen.instances[7..].iter().all(|&count| count > 300),
        "{seen:?}"
    );
}

/// Compares the boards with every `stride`-th line of six cells and nothing
/// else, and those with `sampled` random lines of nine and of twelve cells.
fn compare_lines(seed: u64, stride: usize, sampled: [usize; 2]) -> Seen {
    let config = LogicConfig::default();
    let mut seen = Seen::default();
    let mut look = |sketch: &Sketch| {
        let (puzzle, marks) = sketch.board();
        compare(&puzzle, puzzle.givens(), &marks, config, &mut seen);
    };
    every_line(&Sign::ALL, stride, &mut look);
    let mut rng = Lcg(seed);
    for (n, count) in [9, 12].into_iter().zip(sampled) {
        sampled_lines(&mut rng, n, count, &mut look);
    }
    seen
}

#[test]
fn the_scans_follow_the_definition_on_a_line_alone() {
    let seen = compare_lines(66, 20_011, [20, 5]);
    assert!(seen.boards > 100, "{seen:?}");
    // A line that has a `long-line-fit` is rare. The next test sees some.
    let [.., line_count, hand_fit, line_fit, _] = seen.instances;
    assert!(line_count.min(hand_fit).min(line_fit) > 30, "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: thousands of lines"]
fn the_scans_follow_the_definition_on_many_lines_alone() {
    let seen = compare_lines(67, 211, [3_000, 500]);
    assert!(seen.boards > 10_000, "{seen:?}");
    assert!(
        seen.instances[7..].iter().all(|&count| count > 100),
        "{seen:?}"
    );
}

/// Compares every state on the way of the solver through `puzzle`, whose
/// eliminations become marks.
fn compare_path(puzzle: &Puzzle, seen: &mut Seen) {
    let config = LogicConfig::default();
    let solver = LogicSolver::new(config);
    let result = solver.solve_with_difficulty(puzzle).unwrap();
    let mut placed = puzzle.givens().clone();
    let mut marks = Marks::new(puzzle.size());
    for step in &result.steps {
        compare(puzzle, &placed, &marks, config, seen);
        let next = solver.next_step_with_marks(puzzle, &placed, &marks);
        assert_eq!(next, Ok(Some(step.clone())));
        for action in &step.actions {
            if let Action::Place { cell, hand } = *action {
                placed.set(cell, Some(hand));
            }
        }
        marks.record(step);
    }
    compare(puzzle, &placed, &marks, config, seen);
}

#[test]
fn the_states_of_a_solution_follow_the_definition() {
    let mut rng = Lcg(63);
    let mut seen = Seen::default();
    for n in [6, 6, 6, 6, 6, 6, 9] {
        let solution = full_board_of(&mut rng, THREE, n);
        let puzzle = minimal_puzzle(&mut rng, &solution);
        compare_path(&puzzle, &mut seen);
    }
    assert!(seen.boards > 60, "{seen:?}");
    // The easy and the medium techniques make most of the steps.
    assert!(
        seen.instances[..5].iter().all(|&count| count > 10),
        "{seen:?}"
    );
}

#[test]
fn a_cap_leaves_the_techniques_above_it_out() {
    let mut rng = Lcg(64);
    let mut fewer = [0; 4];
    for _ in 0..40 {
        let solution = full_board_of(&mut rng, THREE, 6);
        let puzzle = cut(&mut rng, &solution, 25, 60);
        let marks = Marks::new(6);
        let all = LogicSolver::default()
            .instances(&puzzle, puzzle.givens())
            .unwrap();
        for (max_tier, fewer) in Difficulty::ALL.into_iter().zip(&mut fewer) {
            let config = LogicConfig {
                max_tier,
                ..LogicConfig::default()
            };
            let solver = LogicSolver::new(config);
            let capped = solver.instances(&puzzle, puzzle.givens()).unwrap();
            let within = |step: &&Step| step.technique.difficulty() <= max_tier;
            let expected: Vec<Step> = all.iter().filter(within).cloned().collect();
            assert_eq!(capped, expected, "{max_tier}\n{puzzle}");
            let listed = instances_with_marks(&puzzle, puzzle.givens(), &marks, &config);
            assert_eq!(listed, expected);
            let first = solver.next_step(&puzzle, puzzle.givens()).unwrap();
            assert_eq!(first.as_ref(), expected.first());
            *fewer += usize::from(expected.len() < all.len());
        }
    }
    // The caps up to hard leave something out, the cap expert nothing.
    assert!(fewer.is_sorted_by(|a, b| a >= b), "{fewer:?}");
    assert!(fewer[2] > 0, "{fewer:?}");
    assert_eq!(fewer[3], 0);
    assert_eq!(
        ON_BOARD.as_slice(),
        &Technique::THREE_HAND_LADDER[..ON_BOARD.len()]
    );
}
