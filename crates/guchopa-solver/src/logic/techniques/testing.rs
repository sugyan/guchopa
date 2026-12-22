//! Helpers shared by the tests of the techniques: boards drawn as text,
//! lines written out cell by cell, and every line of a small board.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Dir, Edge, Hand, HandSet, Hands, Line, Puzzle, Rules, Sign};

use super::{IN_LINE, Instance, bits, scan_line};
use crate::logic::state::{LineView, State};
use crate::logic::step::{Action, Step, Technique};
use crate::patterns::{LineTable, PatternSet};
use crate::testing::Lcg;

/// The rules of the two-hand game.
const TWO: Rules = Rules { hands: Hands::Two };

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

/// Every instance of `technique` in the line of `view`, in the order of its
/// scan, whatever the number of completions of the line.
///
/// The scan runs twice, the second time with a visitor that stops at once,
/// which has to see the first instance and no other.
pub(crate) fn instances(technique: Technique, view: &LineView) -> Vec<Instance> {
    assert!(IN_LINE.contains(&technique), "{technique}");
    let mut all = Vec::new();
    let flow = scan_line(technique, view, usize::MAX, &mut |instance| {
        all.push(*instance);
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()));

    let mut seen = Vec::new();
    let flow = scan_line(technique, view, usize::MAX, &mut |instance| {
        seen.push(*instance);
        ControlFlow::Break(())
    });
    assert_eq!(seen.first(), all.first());
    assert_eq!(seen.len(), all.len().min(1));
    assert_eq!(flow.is_break(), !all.is_empty());
    all
}

/// The steps of all instances of `technique` on the board that `text` draws
/// in the format of a puzzle, in the order of the solver: line by line, the
/// rows first. The givens are the placed cells.
pub(crate) fn steps(technique: Technique, text: &str) -> Vec<Step> {
    let puzzle: Puzzle = text.parse().expect("the text draws a board");
    let state = State::new(&puzzle, puzzle.givens());
    let mut steps = Vec::new();
    for view in state.lines() {
        steps.extend(instances(technique, &view).iter().map(Instance::step));
    }
    steps
}

/// A line that is written out cell by cell and slot by slot. The tests
/// state the definition of a technique in these terms, without the bit sets
/// of a [`LineView`].
#[derive(Debug, Clone)]
pub(crate) struct Sketch {
    /// The line on its board.
    pub(crate) line: Line,
    /// The hands of the cells, in the order of their positions.
    pub(crate) cells: Vec<Option<Hand>>,
    /// The signs of the slots: the one at `pos` joins the cells at `pos`
    /// and `pos + 1`.
    pub(crate) signs: Vec<Option<Sign>>,
}

impl Sketch {
    /// The number of cells.
    pub(crate) fn len(&self) -> usize {
        self.cells.len()
    }

    /// How often a complete line holds each hand.
    pub(crate) fn quota(&self) -> usize {
        self.len() / 2
    }

    /// The cell at position `pos`.
    pub(crate) fn cell(&self, pos: usize) -> Cell {
        self.line.cell(u8::try_from(pos).unwrap())
    }

    /// The edge of the slot `pos`.
    pub(crate) fn edge(&self, pos: usize) -> Edge {
        self.line.edge(u8::try_from(pos).unwrap())
    }

    /// The positions of the empty cells, in ascending order.
    pub(crate) fn empty(&self) -> Vec<usize> {
        (0..self.len())
            .filter(|&pos| self.cells[pos].is_none())
            .collect()
    }

    /// The positions of the cells that hold `hand`, in ascending order.
    pub(crate) fn holding(&self, hand: Hand) -> Vec<usize> {
        (0..self.len())
            .filter(|&pos| self.cells[pos] == Some(hand))
            .collect()
    }

    /// The cells at `positions`.
    pub(crate) fn cells_at(&self, positions: &[usize]) -> Vec<Cell> {
        positions.iter().map(|&pos| self.cell(pos)).collect()
    }

    /// Whether the slot `pos` carries `sign` between two empty cells.
    pub(crate) fn is_empty_pair(&self, pos: usize, sign: Sign) -> bool {
        self.signs[pos] == Some(sign) && self.cells[pos].is_none() && self.cells[pos + 1].is_none()
    }

    /// The action that puts `hand` into the cell at `pos`.
    pub(crate) fn place(&self, pos: usize, hand: Hand) -> Action {
        let cell = self.cell(pos);
        Action::Place { cell, hand }
    }

    /// The line as the techniques see it.
    pub(crate) fn view(&self) -> LineView {
        LineView::from_parts(self.line, &self.cells, &self.signs)
    }

    /// The valid lines that agree with the placed cells and keep the signs.
    pub(crate) fn completions(&self) -> PatternSet {
        let n = u8::try_from(self.len()).unwrap();
        let table = LineTable::get(TWO, n).expect("a size of the two-hand game");
        let any = HandSet::full(Hands::Two);
        let cells = self
            .cells
            .iter()
            .map(|hand| hand.map_or(any, HandSet::only));
        table.matching(cells, self.signs.iter().copied())
    }
}

/// The three things that a cell can be, and the three things that a slot
/// can be.
const CELLS: [Option<Hand>; 3] = [None, Some(Hand::Rock), Some(Hand::Paper)];
const SIGNS: [Option<Sign>; 3] = [None, Some(Sign::Same), Some(Sign::Differ)];

/// The two lines that the sketches of size `n` lie on, by turns: a row and
/// a column that share no number.
fn lines(n: u8) -> [Line; 2] {
    [Line::Row(1), Line::Col(n - 2)]
}

/// Calls `visit` with every line of size `n`: every way to fill some of the
/// cells with every way to sign some of the slots.
pub(crate) fn every_line(n: u8, visit: &mut dyn FnMut(&Sketch)) {
    let size = usize::from(n);
    let mut sketch = Sketch {
        line: Line::Row(0),
        cells: vec![None; size],
        signs: vec![None; size - 1],
    };
    for cells in 0..3_usize.pow(u32::from(n)) {
        let mut code = cells;
        for cell in &mut sketch.cells {
            *cell = CELLS[code % 3];
            code /= 3;
        }
        for signs in 0..3_usize.pow(u32::from(n) - 1) {
            let mut code = signs;
            for sign in &mut sketch.signs {
                *sign = SIGNS[code % 3];
                code /= 3;
            }
            sketch.line = lines(n)[(cells + signs) % 2];
            visit(&sketch);
        }
    }
}

/// Calls `visit` with `count` random lines of size `n`. Every other line is
/// cut out of a valid line, of which it shows some cells and some signs, so
/// it has a completion; the lines in between are filled and signed at
/// random and mostly have none.
pub(crate) fn sampled_lines(n: u8, count: usize, rng: &mut Lcg, visit: &mut dyn FnMut(&Sketch)) {
    let size = usize::from(n);
    let table = LineTable::get(TWO, n).expect("a size of the two-hand game");
    for round in 0..count {
        let line = lines(n)[rng.below(2)];
        let sketch = if round % 2 == 0 {
            let model: Vec<Hand> = table.hands(rng.below(table.len())).collect();
            // How many of the cells and of the slots show, in tenths.
            let (shown, signed) = (1 + rng.below(8), rng.below(6));
            Sketch {
                line,
                cells: (0..size)
                    .map(|pos| (rng.below(10) < shown).then_some(model[pos]))
                    .collect(),
                signs: (0..size - 1)
                    .map(|pos| {
                        let sign = Sign::exact(model[pos], model[pos + 1], Hands::Two);
                        (rng.below(10) < signed).then_some(sign)
                    })
                    .collect(),
            }
        } else {
            let (filled, signed) = (1 + rng.below(8), rng.below(6));
            Sketch {
                line,
                cells: (0..size)
                    .map(|_| CELLS[(1 + rng.below(2)) * usize::from(rng.below(10) < filled)])
                    .collect(),
                signs: (0..size - 1)
                    .map(|_| SIGNS[(1 + rng.below(2)) * usize::from(rng.below(10) < signed)])
                    .collect(),
            }
        };
        visit(&sketch);
    }
}

/// What the definition of a technique expects of one instance: its step,
/// and the placed cells that the step relies on.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Expected {
    pub(crate) step: Step,
    pub(crate) premises: Vec<Cell>,
}

/// Checks the scan of `technique` against `definition`, which states the
/// technique in plain terms and lists the instances of a line one cell and
/// one slot at a time: the scan has to find the same instances in the same
/// order, each with the same step and the same premises.
///
/// The check covers every line of the sizes 4 and 6 and random lines of
/// larger sizes, up to the largest, where a line fills its bit sets.
pub(crate) fn assert_scan_follows(technique: Technique, definition: fn(&Sketch) -> Vec<Expected>) {
    let mut instances_seen = 0;
    let mut check = |sketch: &Sketch| {
        let found: Vec<Expected> = instances(technique, &sketch.view())
            .iter()
            .map(|instance| Expected {
                step: instance.step(),
                premises: bits(instance.premises)
                    .map(|pos| sketch.line.cell(pos))
                    .collect(),
            })
            .collect();
        assert_eq!(found, definition(sketch), "{sketch:?}");
        instances_seen += found.len();
    };
    every_line(4, &mut check);
    every_line(6, &mut check);
    let mut rng = Lcg(technique as u64);
    for n in [8, 10, 16] {
        sampled_lines(n, 6_000, &mut rng, &mut check);
    }
    assert!(instances_seen > 1_000, "{instances_seen}");
}
