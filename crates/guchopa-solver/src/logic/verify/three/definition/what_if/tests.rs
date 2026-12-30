//! The search for a what-if against its definition, for every assumption on
//! many kinds of boards.
//!
//! The search leaves out what cannot change its result, and it has to agree
//! with the definition all the same: on the boards of a solver, on boards
//! where cheaper techniques still apply, so that an assumption can break a
//! rule by itself, on boards with wrong marks and hands, and for every limit
//! on the length.
//!
//! It answers for a single hand in a cell as well, and there the hands that
//! the board excludes count too.

use guchopa_core::{Cell, Grid, Hand, Puzzle, violations};

use super::super::super::Known;
use super::Refuted;
use crate::logic::step::{Contradiction, Reason, chain_length};
use crate::logic::three::Sheet;
use crate::logic::three::what_if::{Refutation, Search};
use crate::logic::verify::first_step_with_marks;
use crate::logic::{Action, Difficulty, LogicSolver, Marks, deductions};
use crate::testing::{Lcg, THREE, blur, cut, full_board_of, minimal_puzzle, scattered};

/// What a comparison has seen.
#[derive(Debug, Default)]
struct Seen {
    boards: usize,
    /// The assumptions that lead to no contradiction.
    open: usize,
    /// The others by the length of their what-if; the last entry has the
    /// longer ones.
    lengths: [usize; 14],
    /// The same by the kind of the contradiction: `conflict`, `rule`,
    /// `no-hand` and `no-place`.
    kinds: [usize; 4],
    /// Those of them whose chain takes several cells from a deduction.
    reused: usize,
    /// The hands that the table excludes through a sign alone and that lead
    /// to a contradiction all the same.
    hidden: usize,
}

/// Compares the search with the definition on the board of `puzzle` with the
/// cells of `placed` and with `marks`: for every assumption, for the
/// shortest what-if under several limits, and for the hands that are no
/// assumption, because the table excludes them.
fn compare(
    puzzle: &Puzzle,
    placed: &Grid,
    marks: &Marks,
    search: &mut Search<'_>,
    seen: &mut Seen,
) {
    let context = || format!("{placed:?}\n{marks:?}\nof\n{puzzle}");
    let known = Known::new(puzzle, placed, marks).unwrap();
    let table = known.table();
    let expected = known.refuted();
    let mut sheet = Sheet::new(puzzle, placed, marks);
    seen.boards += 1;

    let mut rest = expected.iter().peekable();
    for cell in known.empty_cells() {
        for assumed in Hand::ALL {
            if table.excludes(cell, assumed, usize::MAX) {
                let is_hidden = !table.excludes(cell, assumed, 0);
                let what_if = known.refute(cell, assumed);
                seen.hidden += usize::from(is_hidden && what_if.is_some());
                compare_alone(search, &sheet, (cell, assumed), what_if.as_ref());
                continue;
            }
            let found = search.explain(&sheet, cell, assumed);
            let is_next = |what_if: &&Refuted| (what_if.cell, what_if.assumed) == (cell, assumed);
            let Some(what_if) = rest.next_if(is_next) else {
                assert_eq!(found, None, "{cell:?} {assumed}\n{}", context());
                seen.open += 1;
                continue;
            };
            assert_eq!(found.as_ref(), Some(&what_if.reason), "{}", context());
            seen.count(what_if);
            // What lets the search give an assumption up: a what-if is at
            // least as long as it has rounds, and only a broken rule can
            // come without one deduction more.
            let round = usize::from(what_if.round);
            let Reason::WhatIf { contradiction, .. } = &what_if.reason else {
                panic!("the reason of a what-if");
            };
            let more = !matches!(contradiction, Contradiction::Rule { .. });
            assert!(what_if.length >= round + usize::from(more), "{what_if:?}");
        }
    }
    assert!(rest.next().is_none());

    for limit in [0, 1, 2, 3, 4, 12, usize::MAX] {
        let mut shortest: Option<&Refuted> = None;
        for what_if in expected.iter().filter(|what_if| what_if.length <= limit) {
            if shortest.is_none_or(|shortest| what_if.length < shortest.length) {
                shortest = Some(what_if);
            }
        }
        let expected = shortest.map(|what_if| Refutation {
            cell: what_if.cell,
            assumed: what_if.assumed,
            length: what_if.length,
        });
        let found = search.shortest(&mut sheet, limit);
        assert_eq!(found, expected, "{limit}\n{}", context());
        if let (Some(found), Some(what_if)) = (found, shortest) {
            assert_eq!(search.reason(&sheet, &found), what_if.reason);
        }
    }
}

/// Compares what the search says of one hand in one cell of the board of
/// `sheet` with the what-if of the definition: as it is, and under limits
/// just below its length, at it and without one.
fn compare_alone(
    search: &mut Search<'_>,
    sheet: &Sheet,
    (cell, assumed): (Cell, Hand),
    what_if: Option<&Refuted>,
) {
    let context = || format!("{cell:?} {assumed} on\n{sheet:?}");
    let length = what_if.map_or(4, |what_if| what_if.length);
    for limit in [length.saturating_sub(1), length, usize::MAX] {
        let expected = what_if.filter(|what_if| what_if.length <= limit);
        let found = search.refutation(sheet, cell, assumed, limit);
        let of_definition = expected.map(|what_if| Refutation {
            cell,
            assumed,
            length: what_if.length,
        });
        assert_eq!(found, of_definition, "{limit}: {}", context());
        if let (Some(found), Some(what_if)) = (found, expected) {
            assert_eq!(
                search.reason(sheet, &found),
                what_if.reason,
                "{}",
                context()
            );
        }
    }
}

impl Seen {
    fn count(&mut self, what_if: &Refuted) {
        let Reason::WhatIf {
            chain,
            contradiction,
            ..
        } = &what_if.reason
        else {
            panic!("the reason of a what-if");
        };
        assert_eq!(chain_length(chain, contradiction), what_if.length);
        self.lengths[what_if.length.min(self.lengths.len() - 1)] += 1;
        let kind = match contradiction {
            Contradiction::Conflict { .. } => 0,
            Contradiction::Rule { .. } => 1,
            Contradiction::NoHand { .. } => 2,
            Contradiction::NoPlace { .. } => 3,
        };
        self.kinds[kind] += 1;
        self.reused += usize::from(deductions(chain).count() < chain.len());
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

/// Compares the search with the definition on boards of the sizes 6, 9 and
/// 12, as many as `boards` says for each, that show a part of a solution,
/// and on as many whose clues are drawn at random. Every other board has
/// marks. A board that breaks a rule before anything is assumed is left out:
/// the definition does not speak of it.
fn sweep(seed: u64, boards: [usize; 3]) -> Seen {
    let mut rng = Lcg(seed);
    let mut seen = Seen::default();
    for (n, boards) in [6, 9, 12].into_iter().zip(boards) {
        for board in 0..boards {
            let solution = full_board_of(&mut rng, THREE, n);
            let (givens, signs) = (rng.below(50), rng.below(60));
            let mut puzzle = cut(&mut rng, &solution, givens, signs);
            let blurred = [0, 0, 30, 100][rng.below(4)];
            blur(&mut rng, &mut puzzle, blurred);
            let percent = (board % 2) * rng.below(30);
            // Now and then a mark is against the solution.
            let wrong = board % 8 == 3;
            let marks = marked(&mut rng, n, percent, |cell, hand| {
                wrong || solution.get(cell) != hand
            });
            let mut search = Search::new(&puzzle);
            compare(&puzzle, puzzle.givens(), &marks, &mut search, &mut seen);

            let (filled, signed) = (rng.below(20), rng.below(40));
            let puzzle = scattered(&mut rng, n, filled, signed);
            if violations(&puzzle, puzzle.givens()).is_empty() {
                let percent = (board % 2) * rng.below(15);
                let marks = marked(&mut rng, n, percent, |_, _| true);
                let mut search = Search::new(&puzzle);
                compare(&puzzle, puzzle.givens(), &marks, &mut search, &mut seen);
            }
        }
    }
    seen
}

#[test]
fn the_search_agrees_with_the_definition_for_every_assumption() {
    let seen = sweep(71, [12, 0, 0]);
    // What-ifs of every length and with every kind of contradiction.
    assert!(seen.open > 500, "{seen:?}");
    assert!(seen.lengths.iter().all(|&count| count > 0), "{seen:?}");
    assert!(seen.kinds.iter().all(|&count| count > 20), "{seen:?}");
    assert!(seen.reused > 20, "{seen:?}");
    assert!(seen.hidden > 100, "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: thousands of boards of every size"]
fn the_search_agrees_with_the_definition_on_many_boards() {
    let seen = sweep(72, [400, 40, 4]);
    println!("{seen:?}");
    assert!(seen.open > 20_000, "{seen:?}");
    assert!(seen.lengths.iter().all(|&count| count > 100), "{seen:?}");
    assert!(seen.kinds.iter().all(|&count| count > 1_000), "{seen:?}");
}

/// Follows the solver through `puzzle` and compares the search with the
/// definition on every board of the way, with the marks of the steps so far.
/// One search serves all of them, as it does for the solver. Returns how
/// many of the steps are what-ifs.
fn compare_path(puzzle: &Puzzle, seen: &mut Seen) -> usize {
    let solver = LogicSolver::default();
    let steps = solver.solve_with_difficulty(puzzle).unwrap().steps;
    let mut search = Search::new(puzzle);
    let mut placed = puzzle.givens().clone();
    let mut marks = Marks::new(puzzle.size());
    let mut what_ifs = 0;
    for step in &steps {
        compare(puzzle, &placed, &marks, &mut search, seen);
        if step.technique.difficulty() == Difficulty::Master {
            what_ifs += 1;
            let defined = first_step_with_marks(puzzle, &placed, &marks, &solver.config());
            assert_eq!(defined.as_ref(), Some(step), "{placed:?}\nof\n{puzzle}");
        }
        for action in &step.actions {
            if let Action::Place { cell, hand } = *action {
                placed.set(cell, Some(hand));
            }
        }
        marks.record(step);
    }
    compare(puzzle, &placed, &marks, &mut search, seen);
    what_ifs
}

#[test]
fn the_search_agrees_with_the_definition_on_the_way_through_a_puzzle() {
    let mut rng = Lcg(76);
    let mut seen = Seen::default();
    let solution = full_board_of(&mut rng, THREE, 6);
    let puzzle = minimal_puzzle(&mut rng, &solution);
    let what_ifs = compare_path(&puzzle, &mut seen);
    assert_eq!((what_ifs, seen.boards), (5, 36), "{seen:?}");
}

#[test]
#[ignore = "slow without optimization: hundreds of puzzles, step by step"]
fn the_search_agrees_with_the_definition_on_the_way_through_many_puzzles() {
    let mut rng = Lcg(74);
    let mut seen = Seen::default();
    let mut what_ifs = 0;
    for (n, puzzles) in [(6, 40), (9, 4)] {
        for number in 0..puzzles {
            let solution = full_board_of(&mut rng, THREE, n);
            let mut puzzle = minimal_puzzle(&mut rng, &solution);
            blur(&mut rng, &mut puzzle, [0, 0, 20][number % 3]);
            what_ifs += compare_path(&puzzle, &mut seen);
        }
    }
    println!("{what_ifs} {seen:?}");
    assert!(what_ifs > 100, "{seen:?}");
    assert!(seen.lengths.iter().all(|&count| count > 100), "{seen:?}");
    assert!(seen.kinds.iter().all(|&count| count > 1_000), "{seen:?}");
}

#[test]
fn one_search_serves_boards_that_have_nothing_in_common() {
    let mut rng = Lcg(75);
    let mut seen = Seen::default();
    let solution = full_board_of(&mut rng, THREE, 6);
    let puzzle = minimal_puzzle(&mut rng, &solution);
    let open = Cell::all(6).find(|&cell| puzzle.givens().get(cell).is_none());
    let open = open.expect("a minimal puzzle has an empty cell");
    let right = solution.get(open);
    let wrong = Hand::ALL.into_iter().find(|&hand| hand != right);
    let with = |hand| {
        let mut placed = puzzle.givens().clone();
        placed.set(open, hand);
        placed
    };
    let marks = Marks::new(6);
    let mut against = Marks::new(6);
    against.insert(open, right);
    // The givens, the givens with a wrong hand, with the right one, with a
    // mark against the right one, and the givens again: no solution of one
    // board may be taken for one of the next.
    let mut search = Search::new(&puzzle);
    for (placed, marks) in [
        (with(None), &marks),
        (with(wrong), &marks),
        (with(Some(right)), &marks),
        (with(None), &against),
        (with(None), &marks),
    ] {
        compare(&puzzle, &placed, marks, &mut search, &mut seen);
    }
    assert_eq!(seen.boards, 5);
}
