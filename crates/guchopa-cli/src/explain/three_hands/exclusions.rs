//! Why a cell cannot hold a hand, as a sentence.
//!
//! Every technique of the three-hand game rests on hands that empty cells
//! cannot hold, and each of these exclusions comes with a certificate. It
//! is told whole, so that a reader can check it on the board. What the
//! placed cells say about the cell itself is one clause:
//!
//! > The cell in row 4 cannot be paper: row 4 already holds paper in 2
//! > cells, as many as a row may hold.
//!
//! A certificate that looks through signs is followed from cell to cell.
//! The hand is tried in the first one, every sign asks for a hand behind it,
//! and the last clause tells what stops the hand that the last sign asks
//! for. An `=` pair is told in the same way: its sign asks for the hand in
//! both cells, and the last clause tells why there is no room for the two.
//!
//! > Row 4, column 4 cannot be scissors: if it were, the v sign to row 5,
//! > column 4 would ask for paper there, which loses to scissors; then the v
//! > sign to row 6, column 4 would ask for rock there, which loses to paper;
//! > but row 6 already holds rock in 2 cells, as many as a row may hold.
//!
//! A cell is named by its row and its column wherever a sign leads to it,
//! since the signs leave the line that the text is about.

use guchopa_core::{Cell, Edge, Hand, Line};
use guchopa_solver::logic::{Excluded, Exclusion};

use super::Scene;
use crate::explain::words::{
    cell_name, count_of_cells, line_name, noun, places, span, symbol_on, the_cells,
};

/// The sentence for `excluded`. `subject` names its cell and starts the
/// sentence: `The cell in row 4`, `It`.
pub(super) fn sentence(scene: Scene<'_>, subject: &str, excluded: &Excluded) -> String {
    let Excluded { cell, hand, why } = excluded;
    format!(
        "{subject} cannot be {hand}: {}.",
        certificate(scene, *cell, *hand, why)
    )
}

/// What rules `hand` out in `cell`: the clause of the certificate, after
/// the signs that lead to it.
fn certificate(scene: Scene<'_>, cell: Cell, hand: Hand, why: &Exclusion) -> String {
    let mut signs: Vec<String> = Vec::new();
    // The cell that the signs have led to, the hand that it would have to
    // hold and what stops the hand there.
    let (mut cell, mut hand, mut why) = (cell, hand, why);
    while let Exclusion::Linked {
        edge,
        via,
        hand: asked,
        why: rest,
    } = why
    {
        signs.push(asks(scene, *edge, *via, *asked, hand));
        (cell, hand, why) = (*via, *asked, rest);
    }
    if let Exclusion::PairQuota { edge, .. } | Exclusion::PairCapped { edge, .. } = why {
        signs.push(asks(scene, *edge, across(*edge, cell), hand, hand));
    }
    let barrier = barrier(scene, cell, hand, why, !signs.is_empty());
    if signs.is_empty() {
        return barrier;
    }
    format!("if it were, {}; but {barrier}", signs.join("; then "))
}

/// What the sign on `edge` asks for in `cell`, the end that it leads to,
/// while the other end holds `hand`.
fn asks(scene: Scene<'_>, edge: Edge, cell: Cell, asked: Hand, hand: Hand) -> String {
    let relation = if asked == hand {
        String::from(" as well")
    } else if asked.beats(hand) {
        format!(", which beats {hand}")
    } else {
        format!(", which loses to {hand}")
    };
    format!(
        "the {} sign to {} would ask for {asked} there{relation}",
        symbol_on(scene.puzzle, edge),
        cell_name(cell)
    )
}

/// What stops `hand` in `cell`. `behind` tells whether signs have led to
/// the cell, so that `it` would mean another one.
///
/// # Panics
///
/// Panics if a further sign stops the hand: the caller follows it first.
fn barrier(scene: Scene<'_>, cell: Cell, hand: Hand, why: &Exclusion, behind: bool) -> String {
    match why {
        Exclusion::Noted if behind => format!("the note of that cell leaves {hand} out"),
        Exclusion::Noted => format!("its note leaves {hand} out"),
        Exclusion::Quota { line, cells } => {
            // On a board that breaks a rule, as at the end of a what-if, a
            // line can hold more than it may.
            let many = if cells.len() > scene.quota() {
                "more than"
            } else {
                "as many as"
            };
            format!(
                "{} already holds {hand} in {}, {many} a {} may hold",
                line_name(*line),
                count_of_cells(cells.len()),
                noun(*line)
            )
        }
        Exclusion::Triple { cells } => {
            let line = line_through(cells[0], cells[1]);
            let before = |other: &Cell| line.position(*other) < line.position(cell);
            let between = before(&cells[0]) != before(&cells[1]);
            format!(
                "in {}, {} both hold {hand}, and a third {hand} {} them would make three in a row",
                line_name(line),
                the_cells(line, cells),
                if between { "between" } else { "next to" }
            )
        }
        Exclusion::Differ { edge } => format!(
            "the {} sign {}to {} asks for different hands, and that cell already holds {hand}",
            symbol_on(scene.puzzle, *edge),
            if behind { "from there " } else { "" },
            cell_name(across(*edge, cell))
        ),
        Exclusion::PairQuota { line, cells, .. } => format!(
            "{} has no room for two more: it holds {hand} in {} and may hold it in {}",
            line_name(*line),
            count_of_cells(cells.len()),
            scene.quota()
        ),
        Exclusion::PairCapped { edge, cap } => {
            let line = edge.line();
            let (first, last) = if line.position(*cap) < line.position(edge.first()) {
                (*cap, edge.second())
            } else {
                (edge.first(), *cap)
            };
            format!(
                "in {}, {} would then hold {hand} three times in a row, \
                 because the cell in {} holds it already",
                line_name(line),
                span(line, first, last),
                places(line, &[*cap])
            )
        }
        Exclusion::Linked { .. } => panic!("the sign has to be followed first: {why:?}"),
    }
}

/// The end of `edge` that is not `cell`.
fn across(edge: Edge, cell: Cell) -> Cell {
    if edge.first() == cell {
        edge.second()
    } else {
        edge.first()
    }
}

/// The line through two cells of one row or one column.
fn line_through(one: Cell, other: Cell) -> Line {
    if one.row == other.row {
        Line::Row(one.row)
    } else {
        Line::Col(one.col)
    }
}
