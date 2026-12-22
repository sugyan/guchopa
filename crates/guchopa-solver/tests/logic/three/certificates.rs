//! Every step that the solver can take, on every board that it comes to,
//! before judges that know nothing of its table and its scans: the solution
//! of the puzzle, which every action has to agree with, the reader of
//! `guchopa_solver::logic::verify`, who checks the reason as a certificate,
//! and the definition of the solver, which has to list the same steps.
//!
//! The reader is shown copies of the steps as well that are wrong in one
//! detail, and has to refuse each of them.

use guchopa_core::{Cell, Grid, Hand, Puzzle, Solution};
use guchopa_generator::Style;
use guchopa_solver::logic::verify::{instances_with_marks, verify_step_with_marks};
use guchopa_solver::logic::{
    Action, Excluded, Exclusion, LogicSolver, Reason, SolveResult, Step, Technique,
};

use super::{KNOWN, Progress, full_board, minimal_puzzle};
use crate::common::Lcg;

/// What a sweep over puzzles has seen.
#[derive(Debug, Default)]
struct Seen {
    puzzles: usize,
    /// The puzzles that the solver solved from the givens.
    solved: usize,
    /// The boards that the solver came to.
    boards: usize,
    /// The steps that the reader saw, by their technique in the order of the
    /// ladder.
    steps: [usize; KNOWN],
    /// The wrong copies of steps that the reader refused.
    refused: usize,
}

/// The two hands other than `hand`.
fn others(hand: Hand) -> impl Iterator<Item = Hand> {
    Hand::ALL.into_iter().filter(move |&other| other != hand)
}

/// The action with another cell or another hand.
fn with(action: Action, cell: Cell, hand: Hand) -> Action {
    match action {
        Action::Place { .. } => Action::Place { cell, hand },
        Action::Eliminate { .. } => Action::Eliminate { cell, hand },
    }
}

/// Copies of `step` that are wrong in a single detail each, with the name of
/// the detail. The step was found on a board of size `n`, without a mark for
/// any hand that it rules out by another certificate: a mark would come
/// first in the table.
fn spoiled(step: &Step, n: u8) -> Vec<(String, Step)> {
    let mut copies: Vec<(String, Step)> = Vec::new();
    let mut add = |detail: String, copy: Step| {
        assert_ne!(&copy, step, "{detail}");
        copies.push((detail, copy));
    };

    for (index, &action) in step.actions.iter().enumerate() {
        let mut copy = step.clone();
        copy.actions.remove(index);
        add(format!("action {index} left out"), copy);
        for hand in others(action.hand()) {
            let mut copy = step.clone();
            copy.actions[index] = with(action, action.cell(), hand);
            add(format!("{hand} in action {index}"), copy);
        }
        for cell in Cell::all(n) {
            if cell != action.cell() {
                let mut copy = step.clone();
                copy.actions[index] = with(action, cell, action.hand());
                add(format!("{cell:?} in action {index}"), copy);
            }
        }
    }
    for technique in Technique::ALL {
        if technique != step.technique {
            let mut copy = step.clone();
            copy.technique = technique;
            add(format!("the technique {technique}"), copy);
        }
    }

    // Every certificate that is no mark, as if it were one.
    let entries = |reason: &mut Reason| -> usize {
        match reason {
            Reason::LastHand { excluded, .. } => excluded.len(),
            Reason::LastPlace { blocked, .. } => blocked.len(),
            _ => 0,
        }
    };
    for index in 0..entries(&mut step.reason.clone()) {
        let mut copy = step.clone();
        let entry: &mut Excluded = match &mut copy.reason {
            Reason::LastHand { excluded, .. } => &mut excluded[index],
            Reason::LastPlace { blocked, .. } => &mut blocked[index],
            reason => panic!("{reason:?} has no entries"),
        };
        if entry.why != Exclusion::Noted {
            entry.why = Exclusion::Noted;
            add(format!("a mark for entry {index}"), copy);
        }
    }
    match &step.reason {
        Reason::Sign { hand: held, .. } => {
            for other in others(*held) {
                let mut copy = step.clone();
                if let Reason::Sign { hand, .. } = &mut copy.reason {
                    *hand = other;
                }
                add(format!("{other} in the placed end"), copy);
            }
        }
        Reason::LastHand { excluded, .. } => {
            // Two marks exchanged are the step itself.
            if excluded[0].why != excluded[1].why {
                let mut copy = step.clone();
                if let Reason::LastHand { excluded, .. } = &mut copy.reason {
                    let [first, second] = excluded;
                    std::mem::swap(&mut first.why, &mut second.why);
                }
                add("the two certificates exchanged".to_owned(), copy);
            }
        }
        Reason::LastPlace { cells, blocked, .. } => {
            for index in 0..blocked.len() {
                let mut copy = step.clone();
                if let Reason::LastPlace { blocked, .. } = &mut copy.reason {
                    blocked.remove(index);
                }
                add(format!("blocked cell {index} left out"), copy);
            }
            for index in 0..cells.len() {
                let mut copy = step.clone();
                if let Reason::LastPlace { cells, .. } = &mut copy.reason {
                    cells.remove(index);
                }
                add(format!("counted cell {index} left out"), copy);
            }
        }
        reason => panic!("the solver has no such reason yet: {reason:?}"),
    }
    copies
}

/// Brings `step`, which the solver can take on `board`, before the solution
/// and the reader. With `spoil`, the reader sees the wrong copies too.
fn judge(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    board: &Progress,
    step: &Step,
    spoil: bool,
    seen: &mut Seen,
) {
    let config = solver.config();
    let context = || format!("{step:#?}\non {board:?}\nof\n{puzzle}");
    let read =
        |step: &Step| verify_step_with_marks(puzzle, &board.placed, &board.marks, step, &config);
    if let Err(error) = read(step) {
        panic!("the reader refuses a step: {error}\n{}", context());
    }
    if spoil {
        for (detail, copy) in spoiled(step, puzzle.size()) {
            assert!(
                read(&copy).is_err(),
                "the reader accepts a step with {detail}:\n{copy:#?}\nmade from {}",
                context()
            );
            seen.refused += 1;
        }
    }
    assert!(!step.actions.is_empty(), "{}", context());
    for action in &step.actions {
        let held = solution.get(action.cell());
        match action {
            Action::Place { hand, .. } => assert_eq!(*hand, held, "{}", context()),
            Action::Eliminate { hand, .. } => assert_ne!(*hand, held, "{}", context()),
        }
    }
    let mut ladder = Technique::THREE_HAND_LADDER.into_iter();
    let rung = ladder.position(|technique| technique == step.technique);
    seen.steps[rung.expect("a technique of the ladder")] += 1;
}

/// Follows the solver from the board `start` of `puzzle` for as long as it
/// finds a step. On every board on the way, every instance comes before the
/// judges. Returns the steps and the last board.
fn follow(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    start: &Grid,
    spoil: bool,
    seen: &mut Seen,
) -> (Vec<Step>, Progress) {
    let config = solver.config();
    let mut board = Progress::new(start);
    let mut steps = Vec::new();
    loop {
        seen.boards += 1;
        let Progress { placed, marks } = &board;
        let listed = solver.instances_with_marks(puzzle, placed, marks).unwrap();
        let defined = instances_with_marks(puzzle, placed, marks, &config);
        assert_eq!(listed, defined, "{board:?}\nof\n{puzzle}");
        for step in &listed {
            judge(solver, puzzle, solution, &board, step, spoil, seen);
        }
        let next = solver.next_step_with_marks(puzzle, placed, marks).unwrap();
        assert_eq!(next.as_ref(), listed.first(), "{board:?}\nof\n{puzzle}");
        let Some(step) = next else {
            return (steps, board);
        };
        board.apply(&step);
        steps.push(step);
    }
}

/// Checks what the solver makes of `puzzle` from its givens against the
/// steps that `follow` saw.
fn check_result(solver: &LogicSolver, puzzle: &Puzzle, solution: &Solution, seen: &mut Seen) {
    let (steps, last) = follow(solver, puzzle, solution, puzzle.givens(), true, seen);
    let result = solver.solve_with_difficulty(puzzle).unwrap();
    // The same puzzle gives the same text, run after run.
    let text = |result: &SolveResult| serde_json::to_string(&result.steps).unwrap();
    let again = LogicSolver::default()
        .solve_with_difficulty(puzzle)
        .unwrap();
    assert_eq!(text(&result), text(&again));

    assert_eq!(result.steps, steps, "{puzzle}");
    let solved = last.placed.is_full();
    assert_eq!(result.solution.as_ref(), solved.then_some(solution));
    let tiers = steps.iter().map(|step| step.technique.difficulty());
    assert_eq!(result.difficulty, solved.then(|| tiers.max()).flatten());
    assert_eq!(solver.solvable(puzzle), Ok(solved));
    seen.puzzles += 1;
    seen.solved += usize::from(solved);
}

/// Follows the solver on minimal puzzles of every style, as many of each
/// size as `sizes` says for a style, half of them with `differ` signs: from
/// the givens and from `boards` boards with a part of the solution.
fn sweep(seed: u64, sizes: &[(u8, usize)], boards: usize) -> Seen {
    let solver = LogicSolver::default();
    let mut rng = Lcg::new(seed);
    let mut seen = Seen::default();
    for &(n, puzzles) in sizes {
        for style in Style::ALL {
            for number in 0..puzzles {
                let solution = full_board(&mut rng, n);
                let blurred = [0, 40][number % 2];
                let puzzle = minimal_puzzle(&mut rng, &solution, style, blurred);
                check_result(&solver, &puzzle, &solution, &mut seen);
                for _ in 0..boards {
                    let entered = rng.below(30);
                    let mut start = puzzle.givens().clone();
                    for (cell, hand) in solution.iter() {
                        if rng.chance(entered) {
                            start.set(cell, Some(hand));
                        }
                    }
                    follow(&solver, &puzzle, &solution, &start, false, &mut seen);
                }
            }
        }
    }
    seen
}

#[test]
fn every_step_passes_the_judges_and_no_wrong_copy_does() {
    let seen = sweep(91, &[(6, 8), (9, 1)], 2);
    assert_eq!(seen.puzzles, 27);
    assert!(seen.solved > 5, "{seen:?}");
    assert!(seen.steps.iter().all(|&count| count > 10), "{seen:?}");
    assert!(seen.refused > 10_000, "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: hundreds of puzzles, also of size 12"]
fn every_step_on_many_puzzles_passes_the_judges() {
    let seen = sweep(92, &[(6, 400), (9, 40), (12, 2)], 4);
    assert_eq!(seen.puzzles, 3 * 442);
    assert!(seen.steps.iter().all(|&count| count > 1_000), "{seen:?}");
    assert!(seen.refused > 1_000_000, "{seen:?}");
}
