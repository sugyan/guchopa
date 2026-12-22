//! Helpers shared by the tests of the table and of the techniques: boards
//! drawn as text, the parts of a reason in short, and lines written out cell
//! by cell.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Dir, Edge, Grid, Hand, HandSet, Hands, Line, Puzzle, Sign, Signs};

use super::state::State;
use super::table::Table;
use super::techniques::{Limits, scan};
use crate::logic::step::{
    Action, Excluded, Exclusion, Step, Technique, Unit, UnitState, UnitStatus,
};
use crate::logic::{LogicConfig, Marks};
use crate::patterns::{LineTable, PatternSet};
use crate::testing::{Lcg, THREE};

/// The cell in the given row and column.
pub(crate) fn cell(row: u8, col: u8) -> Cell {
    Cell::new(row, col)
}

/// The edge from the cell in the given row and column to the right.
pub(crate) fn right(row: u8, col: u8) -> Edge {
    Edge::new(cell(row, col), Dir::Right)
}

/// The edge from the cell in the given row and column downwards.
pub(crate) fn down(row: u8, col: u8) -> Edge {
    Edge::new(cell(row, col), Dir::Down)
}

/// The action that puts `hand` into the cell in the given row and column.
pub(crate) fn place(row: u8, col: u8, hand: Hand) -> Action {
    let cell = cell(row, col);
    Action::Place { cell, hand }
}

/// The action that rules `hand` out in the cell in the given row and column.
pub(crate) fn eliminate(row: u8, col: u8, hand: Hand) -> Action {
    let cell = cell(row, col);
    Action::Eliminate { cell, hand }
}

/// The hand `hand` of the cell in the given row and column, ruled out by
/// `why`.
pub(crate) fn excluded(row: u8, col: u8, hand: Hand, why: Exclusion) -> Excluded {
    let cell = cell(row, col);
    Excluded { cell, hand, why }
}

/// The certificate that `line` is full of a hand, which it holds at
/// `positions`.
pub(crate) fn quota(line: Line, positions: &[u8]) -> Exclusion {
    let cells = positions.iter().map(|&pos| line.cell(pos)).collect();
    Exclusion::Quota { line, cells }
}

/// The certificate that `via` at the other end of `edge` would have to hold
/// `hand`, which `why` rules out there.
pub(crate) fn linked(edge: Edge, via: Cell, hand: Hand, why: Exclusion) -> Exclusion {
    let why = Box::new(why);
    Exclusion::Linked {
        edge,
        via,
        hand,
        why,
    }
}

/// The unit of `cells` with the hands, the count and the status of each of
/// its states.
pub(crate) fn unit<const N: usize>(
    cells: [Cell; N],
    states: [([Hand; N], u8, UnitStatus); 3],
) -> Unit {
    Unit {
        cells: cells.to_vec(),
        states: states.map(|(hands, count, status)| UnitState {
            hands: hands.to_vec(),
            count,
            status,
        }),
    }
}

/// The state of the board of the three-hand game that `text` draws, without
/// the line that names the hands, with the hands of `marked` ruled out by
/// earlier steps. The givens are the placed cells.
pub(crate) fn state(text: &str, marked: &[(Cell, Hand)]) -> State {
    let puzzle: Puzzle = format!("hands=3\n{text}")
        .parse()
        .expect("the text draws a board");
    let mut marks = Marks::new(puzzle.size());
    for &(cell, hand) in marked {
        marks.insert(cell, hand);
    }
    State::new(&puzzle, puzzle.givens(), &marks)
}

/// The steps of all instances of `technique` on the board that `text`
/// draws, in the order of the scan.
pub(crate) fn steps(technique: Technique, text: &str, marked: &[(Cell, Hand)]) -> Vec<Step> {
    let limits = Limits::of(&LogicConfig::default());
    steps_within(limits, technique, text, marked)
}

/// The steps of [`steps`] when the lists of a reason may be as long as
/// `limits` says.
pub(crate) fn steps_within(
    limits: Limits,
    technique: Technique,
    text: &str,
    marked: &[(Cell, Hand)],
) -> Vec<Step> {
    let state = state(text, marked);
    let mut table = Table::default();
    let mut found = Vec::new();
    let flow = scan(technique, &state, &mut table, limits, &mut |instance| {
        found.push(*instance);
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()));
    let step = |instance: &super::Instance| instance.step(&state, &table);
    found.iter().map(step).collect()
}

/// A line of a board that is empty otherwise, written out cell by cell and
/// slot by slot.
#[derive(Debug, Clone)]
pub(crate) struct Sketch {
    /// The line on its board.
    pub(crate) line: Line,
    /// The hands of the cells, in the order of their positions.
    pub(crate) cells: Vec<Option<Hand>>,
    /// The hands that a mark rules out in every cell.
    pub(crate) marks: Vec<HandSet>,
    /// The signs of the slots.
    pub(crate) signs: Vec<Option<Sign>>,
}

impl Sketch {
    /// The line `line` of a board of size `n` without anything in it.
    fn empty(line: Line, n: u8) -> Sketch {
        let n = usize::from(n);
        Sketch {
            line,
            cells: vec![None; n],
            marks: vec![HandSet::EMPTY; n],
            signs: vec![None; n - 1],
        }
    }

    /// The size of the board.
    fn size(&self) -> u8 {
        u8::try_from(self.cells.len()).unwrap()
    }

    /// The valid lines that agree with the cells, the marks and the signs.
    pub(crate) fn completions(&self) -> PatternSet {
        let table = LineTable::get(THREE, self.size()).expect("a size of the three-hand game");
        let any = HandSet::full(Hands::Three);
        let cells = self.cells.iter().zip(&self.marks);
        let candidates = cells.map(|(hand, &marks)| match hand {
            Some(hand) => HandSet::only(*hand),
            None => any.difference(marks),
        });
        table.matching(candidates, self.signs.iter().copied())
    }

    /// The board that holds the line and nothing else, as a puzzle whose
    /// givens are the placed cells, and its marks.
    pub(crate) fn board(&self) -> (Puzzle, Marks) {
        let n = self.size();
        let (mut givens, mut signs) = (Grid::new(n), Signs::new(n));
        let mut marks = Marks::new(n);
        let cells = self.cells.iter().zip(&self.marks);
        for (cell, (&hand, marked)) in self.line.cells(n).zip(cells) {
            givens.set(cell, hand);
            for hand in marked.iter() {
                marks.insert(cell, hand);
            }
        }
        for (edge, &sign) in self.line.edges(n).zip(&self.signs) {
            signs.set(edge, sign);
        }
        (Puzzle::new(THREE, givens, signs).unwrap(), marks)
    }

    /// The state of that board.
    pub(crate) fn state(&self) -> State {
        let (puzzle, marks) = self.board();
        State::new(&puzzle, puzzle.givens(), &marks)
    }
}

/// The signs that fix the other hand.
pub(crate) const LINKS: [Sign; 3] = [Sign::Same, Sign::FirstWins, Sign::SecondWins];

/// Calls `visit` with every line of six cells whose placed cells are those
/// of a valid line: each cell empty or placed, and each slot without a sign
/// or with one of `signs`. The lines are numbered through all cells and
/// signs, and only every `stride`-th number is looked at.
pub(crate) fn every_line(signs: &[Sign], stride: usize, visit: &mut dyn FnMut(&Sketch)) {
    // A row and a column that share no number, by turns.
    let lines = [Line::Row(1), Line::Col(4)];
    let mut sketch = Sketch::empty(lines[0], 6);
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
        if sketch.completions().is_empty() {
            continue;
        }
        // The first of the lines with these cells whose number is a multiple
        // of the stride.
        let first = (cells * all_signs).next_multiple_of(stride) - cells * all_signs;
        for code in (first..all_signs).step_by(stride) {
            let mut rest = code;
            for sign in &mut sketch.signs {
                *sign = (rest % digits).checked_sub(1).map(|index| signs[index]);
                rest /= digits;
            }
            sketch.line = lines[(cells + code) % 2];
            visit(&sketch);
        }
    }
}

/// Calls `visit` with `count` random lines of size `n`: parts of a valid
/// line with some of its signs, some of them blurred to a `differ`, and with
/// marks against some of the hands that the line does not have.
pub(crate) fn sampled_lines(rng: &mut Lcg, n: u8, count: usize, visit: &mut dyn FnMut(&Sketch)) {
    let table = LineTable::get(THREE, n).expect("a size of the three-hand game");
    for _ in 0..count {
        let model: Vec<Hand> = table.hands(rng.below(table.len())).collect();
        let (shown, signed) = (rng.below(70), rng.below(101));
        let blurred = [0, 0, 40][rng.below(3)];
        let marked = [0, 15, 40][rng.below(3)];
        let mut sketch = Sketch::empty(Line::Row(1), n);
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
        sketch.line = [Line::Row(1), Line::Col(n - 2)][rng.below(2)];
        visit(&sketch);
    }
}
