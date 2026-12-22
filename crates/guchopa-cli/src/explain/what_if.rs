//! The frame of a what-if: the supposition, the rounds of its chain with
//! their deductions, the contradiction and the conclusion.
//!
//! What a single deduction rests on and what a broken rule looks like is for
//! the module of the game to say, which hands both in as functions. What the
//! frame says itself holds in every game: a deduction is told once, with all
//! the cells that the chain takes from it, the deductions of a round stand
//! side by side, and two hands for one cell are one statement.

use guchopa_core::{Cell, Hand};
use guchopa_solver::logic::{Action, Contradiction, Implication, Reason, deductions};

use super::words::{capitalised, cell_name, listed};
use super::{line_of, placements};

/// The parts of a [`Reason::WhatIf`].
#[derive(Clone, Copy)]
pub(super) struct WhatIf<'a> {
    pub(super) cell: Cell,
    pub(super) assumed: Hand,
    pub(super) chain: &'a [Implication],
    pub(super) contradiction: &'a Contradiction,
}

impl<'a> WhatIf<'a> {
    /// The parts of `reason`, or `None` when it is no what-if.
    pub(super) fn of(reason: &'a Reason) -> Option<WhatIf<'a>> {
        let Reason::WhatIf {
            cell,
            assumed,
            chain,
            contradiction,
        } = reason
        else {
            return None;
        };
        Some(WhatIf {
            cell: *cell,
            assumed: *assumed,
            chain,
            contradiction,
        })
    }

    /// The what-if in words, up to what the cell cannot hold. The caller
    /// ends the last sentence, since what follows depends on the game.
    ///
    /// `premise` tells what a deduction rests on, for one or more of its
    /// moves: one or more sentences that start with a small letter.
    /// `dead_end` tells what goes wrong at the end of the chain, except for
    /// two hands in one cell: one or more lines without a line break at the
    /// end.
    pub(super) fn text(
        &self,
        premise: impl Fn(&[Implication]) -> String,
        dead_end: impl Fn(&Contradiction) -> String,
    ) -> String {
        // A deduction is one instance of a technique in one round, and it
        // is told once, with all the cells that the chain takes from it.
        let mut told: Vec<&[Implication]> = deductions(self.chain).collect();
        let mut text = format!("Suppose {} holds {}.", cell_name(self.cell), self.assumed);
        // The two deductions that give one cell both hands are no facts of
        // their own: they are the two halves of the contradiction and are
        // told with it.
        let last = match self.contradiction {
            Contradiction::Conflict { cell } => {
                let halves = clash(&told, *cell);
                if let Some((first, second)) = halves {
                    told.remove(second);
                    told.remove(first);
                }
                self.conflict(*cell, halves.is_some().then_some(&premise))
            }
            other => dead_end(other),
        };
        // The deductions of a round are found together, on the board as the
        // rounds before left it, so one can speak of a cell as empty that
        // the one above it fills. The heading of a round with several of
        // them says that they stand side by side.
        let rounds: Vec<&[&[Implication]]> =
            told.chunk_by(|a, b| a[0].round == b[0].round).collect();
        for (index, round) in rounds.iter().enumerate() {
            text += match index {
                0 => " That forces",
                _ => "Which in turn forces",
            };
            text += match round.len() {
                1 => ":\n",
                _ => " at the same time:\n",
            };
            for deduction in *round {
                let moves: Vec<Action> = deduction.iter().map(|link| link.action).collect();
                text += &format!(
                    "  - {}: {}\n",
                    capitalised(&placements(line_of(&deduction[0].reason), &moves)),
                    premise(deduction)
                );
            }
        }
        if rounds.is_empty() {
            text += "\n";
        }
        format!(
            "{text}{last}\nSo {} cannot hold {}",
            cell_name(self.cell),
            self.assumed
        )
    }

    /// Two hands for `cell`: a sentence with the two deductions that give
    /// them, each with its `premise`. Neither hand is a fact of the board,
    /// so neither is told as one. Without `premise` the sentence stands
    /// alone.
    fn conflict(&self, cell: Cell, premise: Option<&impl Fn(&[Implication]) -> String>) -> String {
        // The two moves that disagree are in the last round.
        let last = self.chain.last().map_or(0, |link| link.round);
        let moves: Vec<&Implication> = self
            .chain
            .iter()
            .filter(|link| link.round == last && link.action.cell() == cell)
            .collect();
        let hands: Vec<String> = moves
            .iter()
            .map(|link| link.action.hand().to_string())
            .collect();
        let mut text = format!(
            "Now {} would have to be {} at once",
            cell_name(cell),
            listed(&hands)
        );
        let Some(premise) = premise else {
            return text + ".";
        };
        text += ":";
        for link in moves {
            text += &format!(
                "\n  - {}, because {}",
                link.action.hand(),
                premise(std::slice::from_ref(link))
            );
        }
        text
    }
}

/// The positions in `told` of the two deductions that give `cell` both
/// hands at the end of a chain: they are of the last round, and each of
/// them is in the chain for that cell alone.
fn clash(told: &[&[Implication]], cell: Cell) -> Option<(usize, usize)> {
    let last = told.last()?[0].round;
    let mut halves = (0..told.len()).filter(|&index| match told[index] {
        [link] => link.round == last && link.action.cell() == cell,
        _ => false,
    });
    let (first, second) = (halves.next()?, halves.next()?);
    let disagree = told[first][0].action.hand() != told[second][0].action.hand();
    (halves.next().is_none() && disagree).then_some((first, second))
}
