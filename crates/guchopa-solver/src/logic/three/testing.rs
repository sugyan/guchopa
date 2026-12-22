//! Helpers shared by the tests of the table and of the techniques: boards
//! drawn as text and the parts of a reason in short.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Dir, Edge, Hand, Line, Puzzle};

use super::state::State;
use super::table::Table;
use super::techniques::scan;
use crate::logic::Marks;
use crate::logic::step::{
    Action, Excluded, Exclusion, Step, Technique, Unit, UnitState, UnitStatus,
};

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
    let state = state(text, marked);
    let mut table = Table::default();
    let mut found = Vec::new();
    let flow = scan(technique, &state, &mut table, &mut |instance| {
        found.push(*instance);
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()));
    let step = |instance: &super::Instance| instance.step(&state, &table);
    found.iter().map(step).collect()
}
