//! The words for the three-hand game.
//!
//! A cell that does not hold one hand still has two left, so a step of this
//! game can rule a hand out in a cell without filling it.

use guchopa_solver::logic::{Action, Reason, Step};

use super::words::{capitalised, cell_name, letters, line_name, places};
use super::{line_of, placements};

#[cfg(test)]
mod tests;

/// What `step` rests on and what follows.
pub(super) fn step_text(step: &Step) -> String {
    let reason = &step.reason;
    format!(
        "{}\nSo {}.",
        capitalised(&premise(reason, &step.actions)),
        placements(line_of(reason), &step.actions)
    )
}

/// What a reason rests on, in short.
///
/// # Panics
///
/// Panics if the reason belongs to the two-hand game.
fn premise(reason: &Reason, actions: &[Action]) -> String {
    match reason {
        Reason::LastHand { cell, excluded, .. } => format!(
            "{} can hold neither {} nor {}.",
            cell_name(*cell),
            excluded[0].hand,
            excluded[1].hand
        ),
        Reason::LastPlace { line, hand, .. } => {
            let count = actions.len();
            format!(
                "in {}, {hand} has to go into {}, and only {count} of the empty cells can \
                 hold it.",
                line_name(*line),
                more_cells(count)
            )
        }
        Reason::LineCount {
            line, hand, need, ..
        } => format!(
            "in {}, {hand} has to go into exactly {}. Some of the ways to fill the empty \
             cells, with those that signs tie together filled as one, would put it into more \
             cells than that or into fewer.",
            line_name(*line),
            more_cells(usize::from(*need))
        ),
        Reason::HandFit {
            line,
            hand,
            need,
            fits,
            ..
        } => {
            let fits: Vec<String> = fits.iter().map(|cells| places(*line, cells)).collect();
            format!(
                "in {}, {hand} has to go into exactly {}, and only this choice is left for \
                 it: {}.",
                line_name(*line),
                more_cells(usize::from(*need)),
                fits.join(", or ")
            )
        }
        Reason::LineFit {
            line, completions, ..
        } => {
            let completions: Vec<String> = completions.iter().map(|hands| letters(hands)).collect();
            format!(
                "{} can only be completed like this: {}.",
                line_name(*line),
                completions.join(", or ")
            )
        }
        Reason::WhatIf { cell, assumed, .. } => format!(
            "{} cannot hold {assumed}, as trying it out shows.",
            cell_name(*cell)
        ),
        Reason::Sign { edge, from, .. } => {
            let line = edge.line();
            format!(
                "in {}, a sign joins the cells in {}, and the one in {} is known.",
                line_name(line),
                places(line, &[edge.first(), edge.second()]),
                places(line, &[*from])
            )
        }
        Reason::Pair { .. }
        | Reason::Sandwich { .. }
        | Reason::QuotaFull { .. }
        | Reason::EqualPairCapped { .. }
        | Reason::EqualPairQuota { .. }
        | Reason::CrossPairCount { .. }
        | Reason::LastOne { .. }
        | Reason::LastPair { .. }
        | Reason::GroupCount { .. }
        | Reason::BalancedBlock { .. }
        | Reason::LineEnumeration { .. } => {
            panic!("no board of the three-hand game gives this reason: {reason:?}")
        }
    }
}

/// `1 more cell` or `2 more cells`.
fn more_cells(count: usize) -> String {
    let cells = if count == 1 { "cell" } else { "cells" };
    format!("{count} more {cells}")
}
