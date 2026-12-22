//! The what-if of the three-hand game: its deductions, each on the board that
//! it was found on, and what goes wrong at the end.
//!
//! A deduction is a `sign`, a `last-hand` or a `last-place`, and it is told
//! like a step of that technique. What it says is true of the board with the
//! assumed hand and with what the chain took from the rounds before, which is
//! the [`Scene`] of its sentences. The chain holds every filled cell that a
//! sentence speaks of, so nothing is missing there.
//!
//! Two of the contradictions are not on the board for everyone to see: a cell
//! that can hold no hand, and a line that cannot take a hand as often as it
//! has to. They are told with the certificate for everything that is out.

use guchopa_core::{Cell, Grid, Sign, Violation};
use guchopa_solver::logic::{Action, Contradiction, Implication, Reason};

use super::exclusions::{self, Teller};
use super::{Scene, conclusion, free_cells, last_place, needs, premise};
use crate::explain::line_of;
use crate::explain::what_if::{Telling, WhatIf, broken_rule};
use crate::explain::words::{
    capitalised, cell_name, ends, line_name, noun, places, symbol_on, the_cells,
};

#[cfg(test)]
mod tests;

/// The what-if in words, on the board of `scene`, up to what the cell cannot
/// hold.
pub(super) fn text(scene: Scene<'_>, what_if: WhatIf<'_>) -> String {
    what_if.text(&Chain { scene, what_if })
}

/// The chain of a what-if on a board, in the words of this game.
struct Chain<'a> {
    /// The board without the assumed hand.
    scene: Scene<'a>,
    what_if: WhatIf<'a>,
}

impl Chain<'_> {
    /// The board with the assumed hand and with the moves of the chain for
    /// which `made` holds.
    fn board(&self, made: impl Fn(&Implication) -> bool) -> Grid {
        let mut board = self.scene.placed.clone();
        board.set(self.what_if.cell, Some(self.what_if.assumed));
        for link in self.what_if.chain.iter().filter(|link| made(link)) {
            board.set(link.action.cell(), Some(link.action.hand()));
        }
        board
    }
}

impl Telling for Chain<'_> {
    fn moves(&self, deduction: &[Implication]) -> String {
        conclusion(line_of(&deduction[0].reason), &actions_of(deduction))
    }

    /// Where a line has room for a hand in more cells than the chain fills,
    /// the text says what becomes of the others.
    fn premise(&self, deduction: &[Implication]) -> String {
        let Implication { round, reason, .. } = &deduction[0];
        let placed = self.board(|link| link.round < *round);
        let scene = Scene {
            placed: &placed,
            ..self.scene
        };
        match reason {
            // The sentence in front of it names the cell.
            Reason::LastHand { excluded, .. } => {
                let [first, second] = excluded;
                format!(
                    "{} {}",
                    exclusions::sentence(scene, "it", first),
                    exclusions::sentence(scene, "It", second)
                )
            }
            Reason::LastPlace {
                line,
                hand,
                cells,
                blocked,
            } => {
                let chain = self.what_if.chain;
                let mut spare = free_cells(scene, *line, blocked);
                spare.retain(|&cell| chain.iter().all(|link| link.action.cell() != cell));
                let mut text = last_place(scene, *line, *hand, cells, blocked);
                if !spare.is_empty() {
                    let (take, them) = match spare.len() {
                        1 => ("takes", "it"),
                        _ => ("take", "them"),
                    };
                    text += &format!(
                        " {} {take} {hand} as well, but the chain does not need {them}.",
                        capitalised(&the_cells(*line, &spare))
                    );
                }
                text
            }
            other => premise(scene, other, &actions_of(deduction)),
        }
    }

    /// # Panics
    ///
    /// Panics if the contradiction is one of two hands for a cell, which the
    /// frame tells itself.
    fn dead_end(&self, contradiction: &Contradiction) -> String {
        let placed = self.board(|_| true);
        let scene = Scene {
            placed: &placed,
            ..self.scene
        };
        match contradiction {
            Contradiction::Conflict { .. } => {
                panic!("the frame tells of two hands for a cell: {contradiction:?}")
            }
            Contradiction::Rule { violation } => broken(scene, *violation),
            Contradiction::NoHand { cell, excluded } => {
                let mut text = format!("Now no hand is left for {}.", cell_name(*cell));
                for excluded in excluded {
                    text += &format!(" {}", exclusions::sentence(scene, "It", excluded));
                }
                text
            }
            Contradiction::NoPlace {
                line,
                hand,
                cells,
                blocked,
            } => {
                let mut out = Teller::new(scene, *line, true);
                for excluded in blocked {
                    out.tell(&[excluded]);
                }
                let free = free_cells(scene, *line, blocked);
                let need = scene.quota().saturating_sub(cells.len());
                let left = match free.len() {
                    0 => format!(
                        "That leaves no cell for {hand}, so the {} cannot be completed.",
                        noun(*line)
                    ),
                    _ => format!(
                        "That leaves only {} for {hand}, but the {} needs it in {need}.",
                        the_cells(*line, &free),
                        noun(*line)
                    ),
                };
                format!(
                    "Now {}{} {left}",
                    needs(scene, *line, *hand, cells.len()),
                    out.text()
                )
            }
        }
    }
}

fn actions_of(deduction: &[Implication]) -> Vec<Action> {
    deduction.iter().map(|link| link.action).collect()
}

/// A rule that the filled cells of `scene` break, as a sentence. For a sign
/// that names the winner it says who should have won.
fn broken(scene: Scene<'_>, violation: Violation) -> String {
    let Scene { puzzle, placed } = scene;
    let Violation::Sign { edge } = violation else {
        return broken_rule(puzzle, violation);
    };
    let sign = puzzle.signs().get(edge);
    let [winner, loser] = match sign {
        Some(Sign::FirstWins) => [edge.first(), edge.second()],
        Some(Sign::SecondWins) => [edge.second(), edge.first()],
        _ => return broken_rule(puzzle, violation),
    };
    let line = edge.line();
    let hand = |cell: Cell| {
        let hand = placed.get(cell);
        hand.expect("both cells of a broken sign are filled")
    };
    format!(
        "Now the {} sign in {} is broken, in {}: the cell in {} should win, but its {} does not \
         beat the {} in {}.",
        symbol_on(puzzle, edge),
        line_name(line),
        places(line, &ends(edge)),
        places(line, &[winner]),
        hand(winner),
        hand(loser),
        places(line, &[loser]),
    )
}
