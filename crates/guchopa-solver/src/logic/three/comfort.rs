//! Comfort with three hands: whether a puzzle leaves more than one place to
//! look.
//!
//! The condition is that of the two-hand game, word for word, and the
//! documentation of `logic::comfort` has it. The *instances* are those of the
//! techniques that conclude from the board as it is, as far as the
//! configuration allows them. An instance of this game can rule a hand out
//! instead of filling a cell; the place to look is the set of all cells that
//! it does something to. That only happens from the hard tier on: up to the
//! medium tier, where a generator asks for comfort, every instance fills
//! cells and nothing else.
//!
//! Like there, the search does not list every instance of every board. The
//! first walk scans from the first technique on and stops at the first
//! instance with another set of cells than the first one has. The last walk
//! goes through the techniques from the last one back. Of the first of them
//! that has an instance it needs the last one, so it takes a look at all of
//! them, and in the others it stops as soon as it knows.

use std::ops::ControlFlow;

use guchopa_core::Puzzle;

use super::cells::Cells;
use super::techniques::{Instance, Limits, ON_BOARD, scan};
use super::{Found, Sheet};
use crate::logic::comfort::Pick;
use crate::logic::{LogicConfig, Marks};

/// Whether `puzzle` is comfortable for the techniques that `config` allows.
pub(crate) fn is_comfortable(puzzle: &Puzzle, config: &LogicConfig) -> bool {
    let mut givens = Sheet::new(puzzle, puzzle.givens(), &Marks::new(puzzle.size()));
    let empty = givens.state.empty().len();
    width(&mut givens, config) >= empty.min(3)
        && walk(givens.clone(), config, Pick::First)
        && walk(givens, config, Pick::Last)
}

/// The number of cells to which at least one instance of the board does
/// something.
fn width(sheet: &mut Sheet, config: &LogicConfig) -> u32 {
    let mut cells = Cells::EMPTY;
    let _ = sheet.scan(config, &mut |instance| {
        cells |= instance.cells();
        ControlFlow::Continue(())
    });
    cells.len()
}

/// Whether the walk that applies the instance of `pick` on every board, from
/// that of `sheet` on, fills the board without coming to one that has no
/// instance or is a bottleneck.
fn walk(mut sheet: Sheet, config: &LogicConfig, pick: Pick) -> bool {
    loop {
        let empty = sheet.state.empty().len();
        if empty == 0 {
            return true;
        }
        // A board with one empty cell is never a bottleneck.
        let asked = empty >= 2;
        let Some((instance, elsewhere)) = look(&mut sheet, config, pick, asked) else {
            return false;
        };
        if asked && !elsewhere {
            return false;
        }
        // An instance fills an empty cell or takes a candidate away, so this
        // ends.
        sheet.apply(&Found::OnBoard(instance));
    }
}

/// The instance of `pick` on the board, or `None` when the board has no
/// instance, and, if `asked`, whether some instance does something to
/// another set of cells than that one, which is the same as whether two
/// instances do so to different sets.
fn look(
    sheet: &mut Sheet,
    config: &LogicConfig,
    pick: Pick,
    asked: bool,
) -> Option<(Instance, bool)> {
    let mut picked: Option<Instance> = None;
    match pick {
        Pick::First => {
            let flow = sheet.scan(config, &mut |instance| {
                let first = *picked.get_or_insert(*instance);
                if asked && first.cells() == instance.cells() {
                    ControlFlow::Continue(())
                } else {
                    ControlFlow::Break(())
                }
            });
            picked.map(|first| (first, asked && flow.is_break()))
        }
        Pick::Last => {
            let limits = Limits::of(config);
            let Sheet { state, table } = sheet;
            let backwards = ON_BOARD.into_iter().rev();
            for technique in backwards.filter(|&technique| config.allows(technique)) {
                let mut elsewhere = false;
                if let Some(last) = picked {
                    let flow = scan(technique, state, table, limits, &mut |instance| {
                        if last.cells() == instance.cells() {
                            ControlFlow::Continue(())
                        } else {
                            ControlFlow::Break(())
                        }
                    });
                    elsewhere = flow.is_break();
                } else {
                    // If the instances of the technique do not all have the
                    // same cells, one of them differs from the last one.
                    let mut before: Option<Cells> = None;
                    let _ = scan(technique, state, table, limits, &mut |instance| {
                        let cells = instance.cells();
                        elsewhere |= before.is_some_and(|before| before != cells);
                        before = Some(cells);
                        picked = Some(*instance);
                        ControlFlow::Continue(())
                    });
                }
                if picked.is_some() && (elsewhere || !asked) {
                    return picked.map(|last| (last, elsewhere));
                }
            }
            picked.map(|last| (last, false))
        }
    }
}

#[cfg(test)]
mod tests;
