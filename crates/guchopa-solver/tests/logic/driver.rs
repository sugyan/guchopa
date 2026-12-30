//! The driver of the logic solver against its definition.
//!
//! `guchopa_solver::logic::verify::first_step` follows the definition of
//! the solver to the letter, without any of its code: the first instance of
//! the cheapest technique in the order of the lines, or else the first
//! rectangle, or else the what-if with the shortest chain. The step of the
//! solver on a board has to be that step, whatever the tier that the solver
//! stops at, and a solution is one such step after the other. The tests here
//! also hold the driver to what follows from that: a capped solver takes the
//! steps of the full one up to the first step above its tier, the rating is
//! the highest tier of the steps, `solvable` gives the answer of the
//! solution, and nothing depends on what the solver did before.

use guchopa_core::Hand::{Paper as P, Rock as R};
use guchopa_core::{Cell, Dir, Edge, Grid, Hand, Line, Puzzle, Sign, Solution};
use guchopa_generator::Style;
use guchopa_solver::logic::verify::{first_step, verify_step};
use guchopa_solver::logic::{
    Action, Difficulty, LogicConfig, LogicSolver, Reason, Step, Technique, deductions,
};

use crate::common::{Lcg, styled_puzzle};

/// Puzzles of the generator with their solutions: for every size of
/// `sizes`, that many of each style.
fn generated(sizes: &[(u8, u64)]) -> Vec<(Puzzle, Solution)> {
    let mut puzzles = Vec::new();
    for &(size, count) in sizes {
        for (number, style) in (0..).zip(Style::ALL) {
            for seed in 0..count {
                // Another style gets other boards, not only other clues.
                let seed = 1_000_000 * number + 500_000 + seed;
                puzzles.push(styled_puzzle(seed, size, style));
            }
        }
    }
    puzzles
}

/// Of the puzzles of [`generated`], those on which the full solver takes a
/// rectangle or a what-if or gets stuck.
fn demanding(sizes: &[(u8, u64)]) -> Vec<(Puzzle, Solution)> {
    let solver = LogicSolver::default();
    let mut puzzles = generated(sizes);
    puzzles.retain(|(puzzle, _)| {
        let result = solver.solve_with_difficulty(puzzle).unwrap();
        result
            .difficulty
            .is_none_or(|tier| tier >= Difficulty::Expert)
    });
    puzzles
}

/// The default configuration with a cap on the tier.
fn capped(max_tier: Difficulty) -> LogicConfig {
    LogicConfig {
        max_tier,
        ..LogicConfig::default()
    }
}

fn puzzle(text: &str) -> Puzzle {
    text.parse().expect("the text draws a puzzle")
}

fn place(row: u8, col: u8, hand: Hand) -> Action {
    let cell = Cell::new(row, col);
    Action::Place { cell, hand }
}

/// Puts the hands of `step` into `placed`.
fn apply(placed: &mut Grid, step: &Step) {
    for action in &step.actions {
        assert_eq!(placed.get(action.cell()), None, "{step:?}");
        placed.set(action.cell(), Some(action.hand()));
    }
}

/// What the comparisons of a test have seen.
#[derive(Debug, Default)]
struct Seen {
    /// The boards on which the solver and the definition were asked.
    boards: usize,
    /// The boards on which both find a rectangle or a what-if, and those on
    /// which both find nothing although a cell is empty.
    rectangles: usize,
    what_ifs: usize,
    stuck: usize,
}

impl Seen {
    fn count(&mut self, step: &Step) {
        match step.reason {
            Reason::Rectangle { .. } => self.rectangles += 1,
            Reason::WhatIf { .. } => self.what_ifs += 1,
            _ => {}
        }
    }
}

/// Follows a solver with the configuration `config` from the board `start`
/// of `puzzle`. On every board of the way, the last one included, the
/// solver has to find what the definition finds. Returns the steps.
fn compare(config: LogicConfig, puzzle: &Puzzle, start: &Grid, seen: &mut Seen) -> Vec<Step> {
    let solver = LogicSolver::new(config);
    let mut placed = start.clone();
    let mut steps = Vec::new();
    loop {
        let expected = first_step(puzzle, &placed, &config);
        let found = solver.next_step(puzzle, &placed).unwrap();
        assert_eq!(found, expected, "{config:?}\n{puzzle}\n{placed:?}");
        seen.boards += 1;
        let Some(step) = found else {
            seen.stuck += usize::from(!placed.is_full());
            return steps;
        };
        assert!(step.technique.difficulty() <= config.max_tier, "{step:?}");
        // The reader of the certificates knows the limits of the solver.
        if let Err(error) = verify_step(puzzle, &placed, &step, &config) {
            panic!("{error}\n{step:?}\n{config:?}\n{puzzle}\n{placed:?}");
        }
        seen.count(&step);
        apply(&mut placed, &step);
        steps.push(step);
    }
}

/// Compares the solver with the definition on the puzzles of `sizes`, from
/// the givens for every cap on the tier.
fn compare_for_every_cap(sizes: &[(u8, u64)]) -> Seen {
    let mut seen = Seen::default();
    for (puzzle, _) in generated(sizes) {
        for max_tier in Difficulty::ALL {
            let config = capped(max_tier);
            let steps = compare(config, &puzzle, puzzle.givens(), &mut seen);
            // A solution is these steps: after every step the solver
            // starts over.
            let result = LogicSolver::new(config).solve_with_difficulty(&puzzle);
            assert_eq!(result.unwrap().steps, steps, "{max_tier}\n{puzzle}");
        }
    }
    seen
}

#[test]
fn the_solver_takes_the_first_step_of_the_definition_for_every_cap() {
    let seen = compare_for_every_cap(&[(4, 6), (6, 8)]);
    assert!(seen.boards > 1_500, "{seen:?}");
    assert!(seen.what_ifs > 5 && seen.stuck > 20, "{seen:?}");
    assert!(seen.rectangles > 5, "{seen:?}");
}

#[test]
#[ignore = "follows the definition on 720 puzzles; run it in release mode"]
fn the_solver_takes_the_first_step_of_the_definition_on_a_large_sample() {
    let seen = compare_for_every_cap(&[(4, 80), (6, 140), (8, 20)]);
    println!("{seen:#?}");
    assert!(seen.what_ifs > 200 && seen.stuck > 500, "{seen:?}");
    assert!(seen.rectangles > 200, "{seen:?}");
}

/// Compares the solver with the definition on `boards` boards of each of
/// the `puzzles`: with a part of the solution and, with `mistakes`, with a
/// few cells that hold the wrong hand. From a board without a mistake the
/// solver is followed to its end.
fn compare_on_boards(puzzles: &[(Puzzle, Solution)], boards: usize, mistakes: bool) -> Seen {
    let config = LogicConfig::default();
    let mut rng = Lcg::new(61);
    let mut seen = Seen::default();
    for (puzzle, solution) in puzzles {
        let n = puzzle.size();
        for _ in 0..boards {
            let percent = rng.below(90);
            let mut placed = puzzle.givens().clone();
            for (cell, hand) in solution.iter() {
                if rng.chance(percent) {
                    placed.set(cell, Some(hand));
                }
            }
            if !mistakes {
                compare(config, puzzle, &placed, &mut seen);
                continue;
            }
            for _ in 0..1 + rng.below(3) {
                let cell = Cell::from_index(rng.below(Cell::count(n)), n);
                let wrong = if solution.get(cell) == R { P } else { R };
                placed.set(cell, Some(wrong));
            }
            // What follows from a mistake is anything, so the board after
            // the step means nothing: one step is all there is to compare.
            let expected = first_step(puzzle, &placed, &config);
            let found = LogicSolver::new(config).next_step(puzzle, &placed);
            assert_eq!(found.unwrap(), expected, "{puzzle}\n{placed:?}");
            seen.boards += 1;
            match expected {
                Some(step) => {
                    // The step is wrong, but its reason is still a
                    // certificate for it on this board.
                    if let Err(error) = verify_step(puzzle, &placed, &step, &config) {
                        panic!("{error}\n{step:?}\n{puzzle}\n{placed:?}");
                    }
                    seen.count(&step);
                }
                None => seen.stuck += usize::from(!placed.is_full()),
            }
        }
    }
    seen
}

#[test]
fn the_solver_takes_the_first_step_of_the_definition_on_the_boards_of_a_player() {
    let puzzles = demanding(&[(4, 10), (6, 25), (8, 2)]);
    let seen = compare_on_boards(&puzzles, 2, false);
    assert!(seen.boards > 300 && seen.what_ifs > 0, "{seen:?}");
    assert!(seen.rectangles > 5, "{seen:?}");
}

#[test]
fn the_solver_takes_the_first_step_of_the_definition_on_boards_with_mistakes() {
    let seen = compare_on_boards(&generated(&[(4, 10), (6, 12), (8, 1)]), 4, true);
    assert_eq!(seen.boards, 276);
}

#[test]
#[ignore = "follows the definition from 13,630 boards; run it in release mode"]
fn the_solver_takes_the_first_step_of_the_definition_on_many_boards() {
    // Boards of a player, of all puzzles and of those that need a rectangle
    // or a what-if.
    let sizes = [(4, 100), (6, 250), (8, 25)];
    let seen = compare_on_boards(&generated(&sizes), 2, false);
    println!("boards of a player: {seen:?}");
    let puzzles = demanding(&sizes);
    let seen = compare_on_boards(&puzzles, 8, false);
    println!(
        "boards of a player, {} demanding puzzles: {seen:?}",
        puzzles.len()
    );
    assert!(seen.what_ifs > 200, "{seen:?}");
    // Boards with mistakes: one step each.
    let seen = compare_on_boards(&generated(&sizes), 4, true);
    println!("boards with mistakes: {seen:?}");
    assert_eq!(seen.boards, 4_500);
    // A rectangle and a what-if are rare there: next to a mistake, a cheaper
    // technique nearly always has something to say.
    let seen = compare_on_boards(&puzzles, 12, true);
    println!("boards with mistakes, demanding puzzles: {seen:?}");
    assert!(seen.rectangles > 0 && seen.what_ifs > 0, "{seen:?}");
    assert_eq!(2 * 1_125 + 20 * puzzles.len() + 4_500, 13_630);
}

#[test]
fn the_limits_of_the_configuration_are_the_ones_of_the_definition() {
    // Other limits for the chains and for the completions of a line, a cap
    // on the tier among them that leaves no what-if, and limits that leave
    // nothing to a short what-if or to an enumeration and to a rectangle.
    // Where the short chain is the longer one, every what-if is short, and
    // where there is no limit on the long one, a chain has any length.
    let limits = [
        (Difficulty::Master, 4, Some(6), 3),
        (Difficulty::Master, 0, Some(4), 0),
        (Difficulty::Master, 9, Some(6), 8),
        (Difficulty::Master, 1, None, 30),
        (Difficulty::Expert, 7, None, 1),
    ];
    let mut seen = Seen::default();
    // The what-if steps: the short chain of the solver, the technique and
    // the length of the chain.
    let mut what_ifs = Vec::new();
    // The limits on the completions under which a rectangle was found.
    let mut listed = Vec::new();
    for (puzzle, _) in demanding(&[(6, 12)]) {
        for (max_tier, short_chain, long_chain, max_completions) in limits {
            let config = LogicConfig {
                max_tier,
                short_chain,
                long_chain,
                max_completions,
                ..LogicConfig::default()
            };
            for step in compare(config, &puzzle, puzzle.givens(), &mut seen) {
                let length = match &step.reason {
                    Reason::WhatIf { chain, .. } => deductions(chain).count(),
                    Reason::LineEnumeration { total, .. } => {
                        assert!(*total <= u16::from(max_completions), "{step:?}");
                        continue;
                    }
                    Reason::Rectangle { total, .. } => {
                        assert!(*total <= u16::from(max_completions), "{step:?}");
                        listed.push(max_completions);
                        continue;
                    }
                    _ => continue,
                };
                let short = length <= usize::from(short_chain);
                let within = |limit: u8| length <= usize::from(limit);
                assert!(short || long_chain.is_none_or(within), "{step:?}");
                let technique = if short {
                    Technique::WhatIfShort
                } else {
                    Technique::WhatIfLong
                };
                assert_eq!(step.technique, technique);
                assert!(technique.difficulty() <= max_tier, "{step:?}");
                what_ifs.push((short_chain, technique, length));
            }
        }
    }
    assert!(seen.what_ifs > 20 && seen.stuck > 5, "{seen:?}");
    let met = |short_chain: u8, technique: Technique| {
        let mut steps = what_ifs.iter();
        steps.any(|&(short, found, _)| (short, found) == (short_chain, technique))
    };
    for (short_chain, technique) in [
        (4, Technique::WhatIfShort),
        (4, Technique::WhatIfLong),
        (0, Technique::WhatIfLong),
        (9, Technique::WhatIfShort),
        (1, Technique::WhatIfLong),
    ] {
        assert!(met(short_chain, technique), "{short_chain} {technique}");
    }
    for (short_chain, technique) in [
        (0, Technique::WhatIfShort),
        (9, Technique::WhatIfLong),
        (7, Technique::WhatIfShort),
        (7, Technique::WhatIfLong),
    ] {
        assert!(!met(short_chain, technique), "{short_chain} {technique}");
    }
    for max_completions in [3, 8, 30, 1] {
        assert!(listed.contains(&max_completions), "{max_completions}");
    }
    // A chain between the long limit and the longer short one is short.
    assert!(
        what_ifs
            .iter()
            .any(|&(short, _, length)| short == 9 && length > 6)
    );
}

/// The highest tier among the techniques of `steps`.
fn highest(steps: &[Step]) -> Difficulty {
    let tiers = steps.iter().map(|step| step.technique.difficulty());
    tiers.max().unwrap_or(Difficulty::Easy)
}

/// Checks on the puzzles of `sizes` what a cap on the tier does to the
/// solution, to the rating and to the answer of `solvable`. Returns how
/// many puzzles the full solver rates with each tier, and how many it
/// leaves unrated.
fn check_caps(sizes: &[(u8, u64)]) -> ([usize; 5], usize) {
    let mut rated = [0; 5];
    let mut unrated = 0;
    for (puzzle, solution) in generated(sizes) {
        let full = LogicSolver::default();
        let all = full.solve_with_difficulty(&puzzle).unwrap();
        // The rating is the highest tier of the steps, and there is one if
        // and only if the steps arrive at the solution.
        match &all.solution {
            Some(found) => {
                assert_eq!(found, &solution, "{puzzle}");
                assert_eq!(all.difficulty, Some(highest(&all.steps)), "{puzzle}");
            }
            None => assert_eq!(all.difficulty, None, "{puzzle}"),
        }
        match all.difficulty {
            Some(tier) => rated[Difficulty::ALL.iter().position(|&t| t == tier).unwrap()] += 1,
            None => unrated += 1,
        }

        for max_tier in Difficulty::ALL {
            let solver = LogicSolver::new(capped(max_tier));
            let result = solver.solve_with_difficulty(&puzzle).unwrap();
            // The capped solver takes the steps of the full one up to the
            // first step above its tier and stops there.
            let within = |step: &&Step| step.technique.difficulty() <= max_tier;
            let reach = all.steps.iter().take_while(within).count();
            assert_eq!(result.steps, all.steps[..reach], "{max_tier}\n{puzzle}");
            let solved = reach == all.steps.len() && all.solution.is_some();
            assert_eq!(result.solution.is_some(), solved, "{max_tier}\n{puzzle}");
            if solved {
                assert_eq!(result.solution, all.solution, "{max_tier}\n{puzzle}");
                assert_eq!(result.difficulty, all.difficulty, "{max_tier}\n{puzzle}");
            } else {
                assert_eq!(result.difficulty, None, "{max_tier}\n{puzzle}");
            }
            // The cheap question has the same answer: the cap is high
            // enough if and only if the rating is within it.
            assert_eq!(solver.solvable(&puzzle), Ok(solved), "{max_tier}\n{puzzle}");
            let within_cap = all.difficulty.is_some_and(|tier| tier <= max_tier);
            assert_eq!(solved, within_cap, "{max_tier}\n{puzzle}");
        }
    }
    (rated, unrated)
}

#[test]
fn a_cap_cuts_the_steps_and_solvable_agrees_with_the_solution() {
    let (rated, unrated) = check_caps(&[(4, 10), (6, 16), (8, 4)]);
    assert_eq!(rated.iter().sum::<usize>() + unrated, 90);
    // Every answer occurs: each tier as a rating, and no rating at all.
    assert!(rated.iter().all(|&count| count > 0), "{rated:?}");
    assert!(unrated > 0);
}

#[test]
#[ignore = "solves 1,350 puzzles under every cap; run it in release mode"]
fn a_cap_cuts_the_steps_of_a_large_sample() {
    let (rated, unrated) = check_caps(&[(4, 100), (6, 300), (8, 50)]);
    println!("rated {rated:?}, unrated {unrated}");
    assert_eq!(rated.iter().sum::<usize>() + unrated, 1_350);
}

#[test]
fn the_same_board_always_gives_the_same_steps() {
    let puzzles = generated(&[(4, 3), (6, 5), (8, 1)]);
    let solver = LogicSolver::default();
    let first: Vec<_> = puzzles
        .iter()
        .map(|(puzzle, _)| solver.solve_with_difficulty(puzzle).unwrap())
        .collect();
    // The same solver again in another order, and a new solver for every
    // puzzle: what a solver did before changes nothing.
    for ((puzzle, _), result) in puzzles.iter().zip(&first).rev() {
        assert_eq!(&solver.solve_with_difficulty(puzzle).unwrap(), result);
        let fresh = LogicSolver::new(LogicConfig::default());
        assert_eq!(&fresh.solve_with_difficulty(puzzle).unwrap(), result);
        assert_eq!(fresh.solvable(puzzle), Ok(result.solution.is_some()));

        // The steps of a solution are the steps of its boards, each asked
        // on its own and twice.
        let mut placed = puzzle.givens().clone();
        for step in &result.steps {
            let asked = solver.next_step(puzzle, &placed).unwrap();
            assert_eq!(asked.as_ref(), Some(step));
            assert_eq!(solver.next_step(puzzle, &placed).unwrap(), asked);
            apply(&mut placed, step);
        }
        assert_eq!(solver.next_step(puzzle, &placed), Ok(None));
        assert_eq!(placed.is_full(), result.solution.is_some());
    }
}

/// Checks that the solver and the definition both take `expected` first
/// on the givens of the puzzle that `text` draws.
fn expect_first(text: &str, expected: &Step) {
    let puzzle = puzzle(text);
    let config = LogicConfig::default();
    let found = LogicSolver::new(config).next_step(&puzzle, puzzle.givens());
    assert_eq!(found.unwrap().as_ref(), Some(expected));
    let defined = first_step(&puzzle, puzzle.givens(), &config);
    assert_eq!(defined.as_ref(), Some(expected));
}

fn pair(line: Line, first: Cell, second: Cell, hand: Hand, actions: Vec<Action>) -> Step {
    Step {
        technique: Technique::Pair,
        actions,
        reason: Reason::Pair {
            line,
            cells: [first, second],
            hand,
        },
    }
}

#[test]
fn an_upper_row_comes_before_a_lower_one() {
    let step = pair(
        Line::Row(1),
        Cell::new(1, 2),
        Cell::new(1, 3),
        P,
        vec![place(1, 1, R)],
    );
    expect_first(
        "
        +---------+
        | . . . . |
        |         |
        | . . P P |
        |         |
        | R R . . |
        |         |
        | . . . . |
        +---------+",
        &step,
    );
}

#[test]
fn every_row_comes_before_the_first_column() {
    // The pair of the first column lies above the pair of the last row.
    let step = pair(
        Line::Row(3),
        Cell::new(3, 2),
        Cell::new(3, 3),
        P,
        vec![place(3, 1, R)],
    );
    expect_first(
        "
        +---------+
        | R . . . |
        |         |
        | R . . . |
        |         |
        | . . . . |
        |         |
        | . . P P |
        +---------+",
        &step,
    );
}

#[test]
fn a_left_column_comes_before_a_right_one() {
    let step = pair(
        Line::Col(1),
        Cell::new(2, 1),
        Cell::new(3, 1),
        P,
        vec![place(1, 1, R)],
    );
    expect_first(
        "
        +---------+
        | . . . R |
        |         |
        | . . . R |
        |         |
        | . P . . |
        |         |
        | . P . . |
        +---------+",
        &step,
    );
}

#[test]
fn a_line_is_scanned_from_its_first_cell() {
    // Two pairs in one row: the left one is the first instance, whatever
    // the hands, and the right one is the next step.
    let text = "
        +-------------+
        | P P . . R R |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    let left = pair(
        Line::Row(0),
        Cell::new(0, 0),
        Cell::new(0, 1),
        P,
        vec![place(0, 2, R)],
    );
    expect_first(text, &left);

    let puzzle = puzzle(text);
    let mut placed = puzzle.givens().clone();
    apply(&mut placed, &left);
    let right = pair(
        Line::Row(0),
        Cell::new(0, 4),
        Cell::new(0, 5),
        R,
        vec![place(0, 3, P)],
    );
    let solver = LogicSolver::default();
    assert_eq!(solver.next_step(&puzzle, &placed), Ok(Some(right)));
}

#[test]
fn a_sign_is_scanned_with_the_line_of_its_edge() {
    // The sign under the first cell belongs to the first column. The signs
    // of the third row come before it, the left one first.
    let step = Step {
        technique: Technique::Sign,
        actions: vec![place(2, 0, R)],
        reason: Reason::Sign {
            edge: Edge::new(Cell::new(2, 0), Dir::Right),
            sign: Sign::Differ,
            from: Cell::new(2, 1),
            hand: P,
        },
    };
    expect_first(
        "
        +---------+
        | R . . . |
        | =       |
        | . . . . |
        |         |
        | .xP=. . |
        |         |
        | . . . . |
        +---------+",
        &step,
    );
    // Without a sign in a row, the columns are asked from the left.
    let step = Step {
        technique: Technique::Sign,
        actions: vec![place(3, 0, R)],
        reason: Reason::Sign {
            edge: Edge::new(Cell::new(2, 0), Dir::Down),
            sign: Sign::Differ,
            from: Cell::new(2, 0),
            hand: P,
        },
    };
    expect_first(
        "
        +---------+
        | . . R . |
        |     =   |
        | . . . . |
        |         |
        | P . . . |
        | x       |
        | . . . . |
        +---------+",
        &step,
    );
}

#[test]
fn the_line_counts_before_the_hand() {
    // Rock is the first hand that a line is asked about, but the first row
    // is asked before the second one: its papers are the first instance.
    let step = Step {
        technique: Technique::QuotaFull,
        actions: vec![place(0, 1, R), place(0, 2, R)],
        reason: Reason::QuotaFull {
            line: Line::Row(0),
            hand: P,
            cells: vec![Cell::new(0, 0), Cell::new(0, 3)],
        },
    };
    expect_first(
        "
        +---------+
        | P . . P |
        |         |
        | R . . R |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
        &step,
    );
}

#[test]
fn the_technique_counts_before_the_line() {
    // The full first row is a matter of the fourth technique. The sandwich
    // of the last column is one of the second and comes first.
    let step = Step {
        technique: Technique::Sandwich,
        actions: vec![place(1, 3, R)],
        reason: Reason::Sandwich {
            line: Line::Col(3),
            cells: [Cell::new(0, 3), Cell::new(2, 3)],
            hand: P,
        },
    };
    expect_first(
        "
        +---------+
        | P . . P |
        |         |
        | . . . . |
        |         |
        | . . . P |
        |         |
        | . . . . |
        +---------+",
        &step,
    );
}

#[test]
fn the_cell_before_an_equal_pair_is_its_cap_when_both_neighbours_hold_the_hand() {
    let step = Step {
        technique: Technique::EqualPairCapped,
        actions: vec![place(0, 2, R), place(0, 3, R)],
        reason: Reason::EqualPairCapped {
            line: Line::Row(0),
            edge: Edge::new(Cell::new(0, 2), Dir::Right),
            cap: Cell::new(0, 1),
            hand: P,
        },
    };
    expect_first(
        "
        +-------------+
        | . P .=. P . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+",
        &step,
    );
}
