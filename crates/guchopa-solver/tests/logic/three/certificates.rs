//! Every step that the solver can take, on every board that it comes to,
//! before judges that know nothing of its table and its scans: the solution
//! of the puzzle, which every action has to agree with, the reader of
//! `guchopa_solver::logic::verify`, who checks the reason as a certificate,
//! and the definition of the solver, which has to list the same steps.
//!
//! The reader is shown copies of the steps as well that are wrong in one
//! detail, and has to refuse each of them. A copy that leaves out one of the
//! exclusions of a `line-fit`, or one of the blocked cells of a hand without
//! a place, can still be right, and the test works out for itself when it
//! is. A what-if without one of its moves can be right as well, where the
//! line is short of the hand without it too; these copies are only counted.

use guchopa_core::{Cell, Grid, Hand, HandSet, Hands, Puzzle, Solution, Violation};
use guchopa_generator::Style;
use guchopa_solver::LineTable;
use guchopa_solver::logic::verify::{
    first_step_with_marks, instances_with_marks, verify_step_with_marks,
};
use guchopa_solver::logic::{
    Action, Contradiction, Excluded, Exclusion, LogicSolver, Reason, SolveResult, Step, Technique,
    Unit, UnitStatus,
};

use super::{Progress, TECHNIQUES, THREE, full_board, minimal_puzzle};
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
    steps: [usize; TECHNIQUES],
    /// The wrong copies of steps that the reader refused.
    refused: usize,
    /// The copies of a `line-fit` without one of its exclusions: those that
    /// are wrong and those that are right.
    shortened: [usize; 2],
    /// The copies of a what-if that ends in a hand without a place, without
    /// one of the blocked cells: those that are wrong and those that are
    /// right.
    unblocked: [usize; 2],
    /// The copies of a what-if without one of its moves: those that the
    /// reader refuses and those that it accepts.
    without_a_move: [usize; 2],
    /// The boards without an instance, where the step is a what-if or there
    /// is none.
    asked: usize,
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

/// The certificates of `reason`: every hand that it rules out in a cell with
/// what rules it out, without the ones that another one rests on.
fn entries(reason: &mut Reason) -> Vec<&mut Excluded> {
    fn dead(units: &mut [Unit]) -> Vec<&mut Excluded> {
        let states = units.iter_mut().flat_map(|unit| &mut unit.states);
        states
            .filter_map(|state| match &mut state.status {
                UnitStatus::Dead(entry) => Some(entry),
                UnitStatus::Kept | UnitStatus::Refuted => None,
            })
            .collect()
    }
    match reason {
        Reason::Sign { .. } => Vec::new(),
        Reason::LastHand { excluded, .. } => excluded.iter_mut().collect(),
        Reason::LastPlace { blocked, .. } => blocked.iter_mut().collect(),
        Reason::LineCount { units, .. } | Reason::HandFit { units, .. } => dead(units),
        Reason::LineFit { excluded, .. } => excluded.iter_mut().collect(),
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => {
            let moves = chain.iter_mut().flat_map(|link| entries(&mut link.reason));
            let mut found: Vec<&mut Excluded> = moves.collect();
            match contradiction {
                Contradiction::Conflict { .. } | Contradiction::Rule { .. } => {}
                Contradiction::NoHand { excluded, .. } => found.extend(excluded),
                Contradiction::NoPlace { blocked, .. } => found.extend(blocked),
            }
            found
        }
        reason => panic!("a reason of the other game: {reason:?}"),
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
        // The first action goes to every other cell of the board, and the
        // others to the one behind theirs.
        let next = (action.cell().index(n) + 1) % Cell::count(n);
        for cell in Cell::all(n) {
            if cell != action.cell() && (index == 0 || cell.index(n) == next) {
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
    for index in 0..entries(&mut step.reason.clone()).len() {
        let mut copy = step.clone();
        let mut certificates = entries(&mut copy.reason);
        if certificates[index].why != Exclusion::Noted {
            certificates[index].why = Exclusion::Noted;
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
        Reason::LineCount { .. } | Reason::HandFit { .. } => {
            copies.extend(miscounted(step));
        }
        Reason::LineFit {
            total, completions, ..
        } => {
            for total in [total - 1, total + 1] {
                let mut copy = step.clone();
                if let Reason::LineFit { total: told, .. } = &mut copy.reason {
                    *told = total;
                }
                add(format!("the total {total}"), copy);
            }
            for index in 0..completions.len() {
                let mut copy = step.clone();
                if let Reason::LineFit {
                    total, completions, ..
                } = &mut copy.reason
                {
                    completions.remove(index);
                    *total -= 1;
                }
                add(format!("completion {index} left out"), copy);
            }
        }
        Reason::WhatIf { .. } => copies.extend(misled(step)),
        reason => panic!("a reason of the other game: {reason:?}"),
    }
    copies
}

/// The copies of `step`, a what-if, that are wrong in the assumption, in the
/// round of a move or in the contradiction, each with the name of the
/// detail.
fn misled(step: &Step) -> Vec<(String, Step)> {
    let Reason::WhatIf {
        assumed,
        chain,
        contradiction,
        ..
    } = &step.reason
    else {
        panic!("{step:?} is no what-if");
    };
    // The copy with a change to the parts of its reason.
    let with = |change: &dyn Fn(&mut Reason)| {
        let mut copy = step.clone();
        change(&mut copy.reason);
        copy
    };
    let mut copies = Vec::new();
    for other in others(*assumed) {
        let copy = with(&|reason| {
            if let Reason::WhatIf { assumed, .. } = reason {
                *assumed = other;
            }
        });
        copies.push((format!("{other} assumed"), copy));
    }
    // A reason that holds one round earlier gives its move there already.
    // The rounds start at 1.
    for index in 0..chain.len() {
        let copy = with(&|reason| {
            if let Reason::WhatIf { chain, .. } = reason {
                chain[index].round -= 1;
            }
        });
        copies.push((format!("move {index} one round earlier"), copy));
    }
    match contradiction {
        Contradiction::Rule {
            violation: Violation::Quota { count, .. },
        } => {
            for told in [count - 1, count + 1] {
                let copy = with(&|reason| {
                    if let Reason::WhatIf {
                        contradiction:
                            Contradiction::Rule {
                                violation: Violation::Quota { count, .. },
                            },
                        ..
                    } = reason
                    {
                        *count = told;
                    }
                });
                copies.push((format!("the count {told} of a hand too many"), copy));
            }
        }
        Contradiction::NoPlace { cells, .. } => {
            for index in 0..cells.len() {
                let copy = with(&|reason| {
                    if let Reason::WhatIf {
                        contradiction: Contradiction::NoPlace { cells, .. },
                        ..
                    } = reason
                    {
                        cells.remove(index);
                    }
                });
                copies.push((format!("holder {index} left out"), copy));
            }
        }
        Contradiction::Conflict { .. }
        | Contradiction::Rule { .. }
        | Contradiction::NoHand { .. } => {}
    }
    copies
}

/// The copies of `step`, if it is a what-if, that leave out one of its moves
/// each.
fn without_a_move(step: &Step) -> Vec<Step> {
    let moves = match &step.reason {
        Reason::WhatIf { chain, .. } => chain.len(),
        _ => 0,
    };
    let without = |index: usize| {
        let mut copy = step.clone();
        if let Reason::WhatIf { chain, .. } = &mut copy.reason {
            chain.remove(index);
        }
        copy
    };
    (0..moves).map(without).collect()
}

/// The copies of `step`, if it is a what-if that ends in a hand without a
/// place, that leave out one of the blocked cells each, with whether the
/// copy is right: whether the line is still short of the hand when the cell
/// counts as a place for it.
fn unblocked(puzzle: &Puzzle, placed: &Grid, step: &Step) -> Vec<(Step, bool)> {
    let Reason::WhatIf {
        cell: assumed,
        chain,
        contradiction:
            Contradiction::NoPlace {
                line,
                cells,
                blocked,
                ..
            },
        ..
    } = &step.reason
    else {
        return Vec::new();
    };
    // The cells of the line that are still empty when the chain ends.
    let filled = |cell: Cell| {
        cell == *assumed
            || placed.get(cell).is_some()
            || chain.iter().any(|link| link.action.cell() == cell)
    };
    let empty = line.cells(puzzle.size()).filter(|&cell| !filled(cell));
    let quota = usize::from(puzzle.rules().quota(puzzle.size()));
    let places = cells.len() + empty.count() - blocked.len();
    let without = |index: usize| {
        let mut copy = step.clone();
        if let Reason::WhatIf {
            contradiction: Contradiction::NoPlace { blocked, .. },
            ..
        } = &mut copy.reason
        {
            blocked.remove(index);
        }
        (copy, places + 1 < quota)
    };
    (0..blocked.len()).map(without).collect()
}

/// The copies of `step`, a `line-count` or a `hand-fit`, that are wrong in
/// one of its numbers, in the status of a state or in a list, each with the
/// name of the detail.
fn miscounted(step: &Step) -> Vec<(String, Step)> {
    /// The number, the placed cells, the units and the fits of the reason.
    fn parts(reason: &mut Reason) -> (&mut u8, &mut Vec<Cell>, &mut [Unit], Vec<Vec<Cell>>) {
        match reason {
            Reason::LineCount {
                need, cells, units, ..
            } => (need, cells, units, Vec::new()),
            Reason::HandFit {
                need,
                cells,
                units,
                fits,
                ..
            } => (need, cells, units, fits.clone()),
            reason => panic!("{reason:?} counts nothing"),
        }
    }
    let mut original = step.clone();
    let (&mut need, cells, units, fits) = parts(&mut original.reason);

    let mut copies = Vec::new();
    for need in [need - 1, need + 1] {
        let mut copy = step.clone();
        *parts(&mut copy.reason).0 = need;
        copies.push((format!("the need {need}"), copy));
    }
    for index in 0..cells.len() {
        let mut copy = step.clone();
        parts(&mut copy.reason).1.remove(index);
        copies.push((format!("counted cell {index} left out"), copy));
    }
    for (index, unit) in units.iter().enumerate() {
        for (number, state) in unit.states.iter().enumerate() {
            let name = format!("in state {number} of unit {index}");
            let counts = [state.count.checked_sub(1), Some(state.count + 1)];
            for count in counts.into_iter().flatten() {
                let mut copy = step.clone();
                parts(&mut copy.reason).2[index].states[number].count = count;
                copies.push((format!("the count {count} {name}"), copy));
            }
            let status = match state.status {
                UnitStatus::Kept => UnitStatus::Refuted,
                UnitStatus::Refuted => UnitStatus::Kept,
                UnitStatus::Dead(_) => continue,
            };
            let mut copy = step.clone();
            parts(&mut copy.reason).2[index].states[number].status = status;
            copies.push((format!("the other status {name}"), copy));
        }
    }
    for index in 0..fits.len() {
        let mut copy = step.clone();
        if let Reason::HandFit { fits, .. } = &mut copy.reason {
            fits.remove(index);
        }
        copies.push((format!("fit {index} left out"), copy));
    }
    copies
}

/// The copies of `step`, if it is a `line-fit`, that leave out one of its
/// exclusions each, with whether the copy is right.
///
/// It is when the line still has the listed completions and no others and
/// when the step puts a hand into the cell. Otherwise either a completion
/// is missing, or the hand is one that the cell loses, by an action that
/// the step does not have.
fn shortened(puzzle: &Puzzle, placed: &Grid, step: &Step) -> Vec<(Step, bool)> {
    let Reason::LineFit {
        line,
        completions,
        excluded,
        ..
    } = &step.reason
    else {
        return Vec::new();
    };
    let table = LineTable::get(THREE, puzzle.size()).unwrap();
    let mut copies = Vec::new();
    for index in 0..excluded.len() {
        let mut copy = step.clone();
        let Reason::LineFit { excluded, .. } = &mut copy.reason else {
            panic!("the copy has the reason of the step");
        };
        let left_out = excluded.remove(index);
        let candidates = line.cells(puzzle.size()).map(|cell| {
            if let Some(hand) = placed.get(cell) {
                return HandSet::only(hand);
            }
            let mut hands = HandSet::full(Hands::Three);
            for entry in excluded.iter().filter(|entry| entry.cell == cell) {
                hands.remove(entry.hand);
            }
            hands
        });
        let fitting = table.matching(candidates, puzzle.signs().line(*line));
        let fills = |action: &Action| match action {
            Action::Place { cell, .. } => *cell == left_out.cell,
            Action::Eliminate { .. } => false,
        };
        let right = fitting.len() == completions.len() && step.actions.iter().any(fills);
        copies.push((copy, right));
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
        for (copy, right) in shortened(puzzle, &board.placed, step) {
            let accepted = read(&copy).is_ok();
            assert_eq!(accepted, right, "{copy:#?}\nmade from {}", context());
            seen.shortened[usize::from(right)] += 1;
        }
        for (copy, right) in unblocked(puzzle, &board.placed, step) {
            let accepted = read(&copy).is_ok();
            assert_eq!(accepted, right, "{copy:#?}\nmade from {}", context());
            seen.unblocked[usize::from(right)] += 1;
        }
        for copy in without_a_move(step) {
            seen.without_a_move[usize::from(read(&copy).is_ok())] += 1;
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
/// judges, and so does the what-if where there is none. One in `stride` of
/// the what-ifs is compared with the definition, which is slow. Returns the
/// steps and the last board.
fn follow(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    start: &Grid,
    (spoil, stride): (bool, usize),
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
        if listed.is_empty() {
            if let Some(step) = &next {
                assert!(matches!(step.reason, Reason::WhatIf { .. }), "{step:?}");
                judge(solver, puzzle, solution, &board, step, spoil, seen);
            }
            seen.asked += 1;
            if seen.asked % stride == 0 {
                let defined = first_step_with_marks(puzzle, placed, marks, &config);
                assert_eq!(next, defined, "{board:?}\nof\n{puzzle}");
            }
        } else {
            assert_eq!(next.as_ref(), listed.first(), "{board:?}\nof\n{puzzle}");
        }
        let Some(step) = next else {
            return (steps, board);
        };
        board.apply(&step);
        steps.push(step);
    }
}

/// Checks what the solver makes of `puzzle` from its givens against the
/// steps that `follow` saw.
fn check_result(
    solver: &LogicSolver,
    puzzle: &Puzzle,
    solution: &Solution,
    stride: usize,
    seen: &mut Seen,
) {
    let start = puzzle.givens();
    let (steps, last) = follow(solver, puzzle, solution, start, (true, stride), seen);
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
/// the givens and from `boards` boards with a part of the solution. One in
/// `stride` of the what-ifs is compared with the definition.
fn sweep(seed: u64, sizes: &[(u8, usize)], boards: usize, stride: usize) -> Seen {
    let solver = LogicSolver::default();
    let mut rng = Lcg::new(seed);
    let mut seen = Seen::default();
    for &(n, puzzles) in sizes {
        for style in Style::ALL {
            for number in 0..puzzles {
                let solution = full_board(&mut rng, n);
                let blurred = [0, 40][number % 2];
                let puzzle = minimal_puzzle(&mut rng, &solution, style, blurred);
                check_result(&solver, &puzzle, &solution, stride, &mut seen);
                for _ in 0..boards {
                    let entered = rng.below(30);
                    let mut start = puzzle.givens().clone();
                    for (cell, hand) in solution.iter() {
                        if rng.chance(entered) {
                            start.set(cell, Some(hand));
                        }
                    }
                    let how = (false, stride);
                    follow(&solver, &puzzle, &solution, &start, how, &mut seen);
                }
            }
        }
    }
    seen
}

#[test]
fn every_step_passes_the_judges_and_no_wrong_copy_does() {
    let seen = sweep(91, &[(6, 8)], 1, 12);
    assert_eq!(seen.puzzles, 24);
    assert!(seen.solved > 12, "{seen:?}");
    assert!(seen.steps.iter().all(|&count| count > 10), "{seen:?}");
    assert!(seen.refused > 10_000, "{seen:?}");
    assert!(seen.shortened.iter().all(|&count| count > 10), "{seen:?}");
    assert!(seen.unblocked[0] > 10, "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: hundreds of puzzles, also of size 12"]
fn every_step_on_many_puzzles_passes_the_judges() {
    let seen = sweep(92, &[(6, 160), (9, 16), (12, 1)], 4, 50);
    assert_eq!(seen.puzzles, 3 * 177);
    assert!(seen.steps.iter().all(|&count| count > 1_000), "{seen:?}");
    println!("{seen:?}");
    assert!(seen.refused > 1_000_000, "{seen:?}");
    assert!(seen.shortened.iter().all(|&count| count > 100), "{seen:?}");
    // A line is rarely short of a hand by more than one.
    assert!(seen.unblocked[0] > 100, "{seen:?}");
}
