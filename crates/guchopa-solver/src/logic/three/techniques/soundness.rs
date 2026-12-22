//! The soundness of the table and of the techniques inside one line:
//! whatever they say holds in every valid completion of the line.
//!
//! The test takes a line with some of its cells placed and some of its
//! slots signed on a board that is empty otherwise, with and without marks,
//! and keeps it when a valid line completes it. No completion may have a
//! hand that the table excludes, and every completion has to agree with
//! every action of every instance of every technique of [`ON_BOARD`]. A new
//! technique joins the test by joining that list.
//!
//! The rules live inside the lines, so this covers what one line can teach.
//! What the table carries from one line to another through a sign is held to
//! the solutions of whole boards in the tests of `logic::three`.

use std::ops::ControlFlow;

use guchopa_core::{Grid, Hand, HandSet, Hands, Line, Puzzle, Sign, Signs};

use super::{ON_BOARD, scan};
use crate::logic::Marks;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};
use crate::patterns::{LineTable, PatternSet};
use crate::testing::{Lcg, THREE};

/// A line that is written out cell by cell and slot by slot.
#[derive(Debug, Clone)]
struct Sketch {
    cells: Vec<Option<Hand>>,
    /// The hands that a mark rules out, for every cell.
    marks: Vec<HandSet>,
    signs: Vec<Option<Sign>>,
}

impl Sketch {
    /// The line of size `n` without anything in it.
    fn empty(n: u8) -> Sketch {
        let n = usize::from(n);
        Sketch {
            cells: vec![None; n],
            marks: vec![HandSet::EMPTY; n],
            signs: vec![None; n - 1],
        }
    }

    /// The valid lines that agree with the cells, the marks and the signs.
    fn completions(&self, table: &'static LineTable) -> PatternSet {
        let any = HandSet::full(Hands::Three);
        let cells = self.cells.iter().zip(&self.marks);
        let candidates = cells.map(|(hand, &marks)| match hand {
            Some(hand) => HandSet::only(*hand),
            None => any.difference(marks),
        });
        table.matching(candidates, self.signs.iter().copied())
    }

    /// The state of a board that holds the sketch in `line` and nothing
    /// else.
    fn state(&self, line: Line) -> State {
        let n = u8::try_from(self.cells.len()).unwrap();
        let (mut givens, mut signs) = (Grid::new(n), Signs::new(n));
        let mut marks = Marks::new(n);
        for (cell, (&hand, marked)) in line.cells(n).zip(self.cells.iter().zip(&self.marks)) {
            givens.set(cell, hand);
            for hand in marked.iter() {
                marks.insert(cell, hand);
            }
        }
        for (edge, &sign) in line.edges(n).zip(&self.signs) {
            signs.set(edge, sign);
        }
        let puzzle = Puzzle::new(THREE, givens.clone(), signs).unwrap();
        State::new(&puzzle, &givens, &marks)
    }
}

/// What a test has seen.
#[derive(Debug, Default, PartialEq, Eq)]
struct Tally {
    /// The lines with a completion and at least one empty cell.
    lines: usize,
    /// The hands that the table excludes in their empty cells.
    exclusions: usize,
    /// The instances by the technique, in the order of [`ON_BOARD`].
    instances: [usize; ON_BOARD.len()],
}

impl Tally {
    /// Checks everything that the solver says about the line `sketch`, put
    /// into `line` of a board.
    fn check(&mut self, table: &'static LineTable, sketch: &Sketch, line: Line) {
        if sketch.cells.iter().all(Option::is_some) {
            return;
        }
        let completions = sketch.completions(table);
        if completions.is_empty() {
            return;
        }
        self.lines += 1;
        let state = sketch.state(line);
        let mut exclusions = Table::default();
        exclusions.raise(&state, Level::Full);
        for hand in Hand::ALL {
            for cell in exclusions.excluded(Level::Full)[hand.index()].iter() {
                let pos = line.position(cell).expect("the rest of the board is bare");
                let there = completions.candidates(pos);
                assert!(!there.contains(hand), "{hand} at {pos} of {sketch:?}");
                self.exclusions += 1;
            }
        }
        for (technique, count) in ON_BOARD.into_iter().zip(&mut self.instances) {
            let _ = scan(technique, &state, &mut exclusions, &mut |instance| {
                for (cell, hand) in instance.placements() {
                    let pos = line.position(cell).expect("the rest of the board is bare");
                    let there = completions.candidates(pos);
                    assert_eq!(there, HandSet::only(hand), "{instance:?} of {sketch:?}");
                    assert_eq!(sketch.cells[usize::from(pos)], None);
                }
                *count += 1;
                ControlFlow::Continue(())
            });
        }
    }
}

/// Checks every line of six cells: each cell empty or placed, and each slot
/// without a sign or with one of `signs`. Of the lines, counted through all
/// cells and signs, it takes every `stride`-th.
fn every_line(signs: &[Sign], stride: usize) -> Tally {
    let table = LineTable::get(THREE, 6).expect("a size of the three-hand game");
    let mut tally = Tally::default();
    let mut sketch = Sketch::empty(6);
    let digits = signs.len() + 1;
    let all_signs = digits.pow(5);
    for cells in 0..4_usize.pow(6) {
        let mut code = cells;
        for cell in &mut sketch.cells {
            *cell = Hand::from_index(code % 4);
            code /= 4;
        }
        // Cells that no valid line has are not worth any sign.
        sketch.signs.fill(None);
        if sketch.completions(table).is_empty() {
            continue;
        }
        for code in (cells % stride..all_signs).step_by(stride) {
            let mut rest = code;
            for sign in &mut sketch.signs {
                *sign = (rest % digits).checked_sub(1).map(|index| signs[index]);
                rest /= digits;
            }
            // A row and a column that share no number, by turns.
            let line = [Line::Row(1), Line::Col(4)][(cells + code) % 2];
            tally.check(table, &sketch, line);
        }
    }
    tally
}

/// The signs that fix the other hand.
const LINKS: [Sign; 3] = [Sign::Same, Sign::FirstWins, Sign::SecondWins];

#[test]
fn what_is_said_about_a_line_of_six_holds_in_every_completion() {
    let tally = every_line(&Sign::ALL, 101);
    assert!(tally.lines > 5_000, "{tally:?}");
    assert!(tally.instances.iter().all(|&count| count > 50), "{tally:?}");
}

#[test]
#[ignore = "slow without optimization: every line of six cells with every sign"]
fn what_is_said_about_every_line_of_six_holds_in_every_completion() {
    // The numbers are those of an exhaustive count, so a change to what
    // the table or a technique finds in a line shows here.
    let expected = Tally {
        lines: 145_702,
        exclusions: 347_160,
        instances: [209_100, 34_560, 25_920, 65_016, 30_906, 4_344, 4_176],
    };
    assert_eq!(every_line(&LINKS, 1), expected);
    let expected = Tally {
        lines: 725_292,
        exclusions: 1_895_820,
        instances: [776_196, 273_780, 188_082, 241_572, 126_678, 12_324, 10_260],
    };
    assert_eq!(every_line(&Sign::ALL, 1), expected);
}

/// Checks `count` random lines of size `n`: parts of a valid line with some
/// of its signs, some of them blurred to a `differ`, and with marks against
/// some of the hands that the line does not have.
fn sampled_lines(rng: &mut Lcg, n: u8, count: usize) -> Tally {
    let table = LineTable::get(THREE, n).expect("a size of the three-hand game");
    let mut tally = Tally::default();
    for _ in 0..count {
        let model: Vec<Hand> = table.hands(rng.below(table.len())).collect();
        let (shown, signed) = (rng.below(70), rng.below(101));
        let blurred = [0, 0, 40][rng.below(3)];
        let marked = [0, 15, 40][rng.below(3)];
        let mut sketch = Sketch::empty(n);
        for (pos, &hand) in model.iter().enumerate() {
            if rng.chance(shown) {
                sketch.cells[pos] = Some(hand);
            }
            for other in Hand::ALL {
                if other != hand && rng.chance(marked) {
                    sketch.marks[pos].insert(other);
                }
            }
        }
        for (pair, slot) in model.windows(2).zip(&mut sketch.signs) {
            if rng.chance(signed) {
                let exact = Sign::exact(pair[0], pair[1], Hands::Three);
                let blur = exact != Sign::Same && rng.chance(blurred);
                *slot = Some(if blur { Sign::Differ } else { exact });
            }
        }
        let line = [Line::Row(1), Line::Col(n - 2)][rng.below(2)];
        tally.check(table, &sketch, line);
    }
    tally
}

#[test]
fn what_is_said_about_a_longer_or_a_marked_line_holds_in_every_completion() {
    let mut rng = Lcg(71);
    for (n, count) in [(6, 4_000), (9, 3_000), (12, 600)] {
        let tally = sampled_lines(&mut rng, n, count);
        assert!(
            tally.instances.iter().all(|&count| count > 20),
            "{n}: {tally:?}"
        );
    }
}

#[test]
#[ignore = "slow without optimization: many lines of nine and twelve cells"]
fn what_is_said_about_many_longer_lines_holds_in_every_completion() {
    let mut rng = Lcg(72);
    for (n, count) in [(6, 400_000), (9, 400_000), (12, 60_000)] {
        let tally = sampled_lines(&mut rng, n, count);
        assert!(
            tally.instances.iter().all(|&count| count > 2_000),
            "{n}: {tally:?}"
        );
    }
}
