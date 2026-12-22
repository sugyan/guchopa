//! The table, the techniques and the what-if before the exact solver: on
//! boards with one solution or with many, whatever they say holds in all of
//! them.
//!
//! The tests of [`techniques`](super::techniques) do this for a line with
//! nothing around it. Here the signs lead across the lines, as on the board
//! of a puzzle.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Hand, HandSet, Puzzle, Solution};

use super::Sheet;
use super::state::State;
use super::table::{Level, Table};
use super::techniques::{Limits, ON_BOARD, scan};
use super::what_if::Search;
use crate::logic::step::Action;
use crate::logic::{LogicConfig, Marks};
use crate::testing::{Lcg, THREE, blur, cut, full_board_of};
use crate::{ExactSolver, Solver};

/// The most solutions of a board that are listed. A board with more is left
/// out.
const MOST: usize = 3_000;

/// What a test has seen.
#[derive(Debug, Default)]
struct Tally {
    /// The boards with one solution and those with more.
    single: usize,
    several: usize,
    exclusions: usize,
    /// The instances by the technique, in the order of [`ON_BOARD`].
    instances: [usize; ON_BOARD.len()],
    /// The assumptions that a what-if refutes.
    refuted: usize,
}

impl Tally {
    /// Checks what the solver says about the board of `puzzle` with `marks`
    /// against `solutions`, which are all solutions that agree with the
    /// marks. There is at least one.
    fn check(&mut self, puzzle: &Puzzle, marks: &Marks, solutions: &[Solution]) {
        let context = || format!("{marks:?}\non\n{puzzle}");
        let there = |cell: Cell| {
            let mut hands = HandSet::EMPTY;
            for solution in solutions {
                hands.insert(solution.get(cell));
            }
            hands
        };
        match solutions.len() {
            1 => self.single += 1,
            _ => self.several += 1,
        }
        let state = State::new(puzzle, puzzle.givens(), marks);
        let mut table = Table::default();
        table.raise(&state, Level::Full);
        for hand in Hand::ALL {
            for cell in table.excluded(Level::Full)[hand.index()].iter() {
                let context = || format!("{:?}\n{}", table.entry(&state, cell, hand), context());
                assert!(!there(cell).contains(hand), "{}", context());
                self.exclusions += 1;
            }
        }
        let limits = Limits::of(&LogicConfig::default());
        for (technique, count) in ON_BOARD.into_iter().zip(&mut self.instances) {
            let _ = scan(technique, &state, &mut table, limits, &mut |instance| {
                for action in instance.actions() {
                    let left = there(action.cell());
                    let holds = match action {
                        Action::Place { hand, .. } => left == HandSet::only(hand),
                        Action::Eliminate { hand, .. } => !left.contains(hand),
                    };
                    assert!(holds, "{action:?} of {instance:?}\n{}", context());
                }
                *count += 1;
                ControlFlow::Continue(())
            });
        }

        let sheet = Sheet::new(puzzle, puzzle.givens(), marks);
        let mut search = Search::new(puzzle);
        for cell in state.empty().iter() {
            for hand in Hand::ALL {
                if search.explain(&sheet, cell, hand).is_some() {
                    assert!(
                        !there(cell).contains(hand),
                        "{hand} in {cell:?}\n{}",
                        context()
                    );
                    self.refuted += 1;
                }
            }
        }
    }
}

/// Checks boards of size `n` that show a part of the hands and of the signs
/// of a full board, as many as `boards`, each without marks and with some
/// that agree with the full board.
fn sweep(rng: &mut Lcg, n: u8, boards: usize) -> Tally {
    let exact = ExactSolver::new();
    let mut tally = Tally::default();
    for _ in 0..boards {
        let model = full_board_of(rng, THREE, n);
        let (givens, signs) = (5 + rng.below(20), 15 + rng.below(30));
        let mut puzzle = cut(rng, &model, givens, signs);
        let blurred = [0, 0, 40][rng.below(3)];
        blur(rng, &mut puzzle, blurred);
        let mut solutions = exact.solve(&puzzle, MOST);
        if solutions.len() == MOST {
            continue;
        }
        tally.check(&puzzle, &Marks::new(n), &solutions);

        let mut marks = Marks::new(n);
        for (cell, held) in model.iter() {
            for hand in Hand::ALL {
                if hand != held && rng.chance(20) {
                    marks.insert(cell, hand);
                }
            }
        }
        solutions.retain(|solution| {
            let kept = |(cell, hand): (Cell, Hand)| solution.get(cell) != hand;
            marks.iter().all(kept)
        });
        tally.check(&puzzle, &marks, &solutions);
    }
    tally
}

#[test]
fn what_is_said_about_a_board_holds_in_all_its_solutions() {
    let mut rng = Lcg(81);
    let small = sweep(&mut rng, 6, 200);
    assert!(small.single > 20 && small.several > 100, "{small:?}");
    assert!(small.exclusions > 5_000, "{small:?}");
    assert!(small.refuted > 5_000, "{small:?}");
    assert!(small.instances.iter().all(|&count| count > 10), "{small:?}");
    let large = sweep(&mut rng, 9, 20);
    assert!(large.single + large.several > 10, "{large:?}");
}

#[test]
#[ignore = "slow without optimization: thousands of boards with all their solutions"]
fn what_is_said_about_many_boards_holds_in_all_their_solutions() {
    let mut rng = Lcg(82);
    for (n, boards) in [(6, 20_000), (9, 2_000), (12, 400)] {
        let tally = sweep(&mut rng, n, boards);
        assert!(tally.several > boards / 10, "{n}: {tally:?}");
        assert!(tally.refuted > 10 * boards, "{n}: {tally:?}");
        assert!(
            tally.instances.iter().all(|&count| count > 0),
            "{n}: {tally:?}"
        );
    }
}
