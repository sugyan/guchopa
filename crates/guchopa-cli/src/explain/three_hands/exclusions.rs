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

use std::cmp::Reverse;

use guchopa_core::{Cell, Edge, Hand, Line};
use guchopa_solver::logic::{Excluded, Exclusion};

use super::Scene;
use crate::explain::words::{
    capitalised, cell_name, count_of_cells, grouped, line_name, listed_apart, noun, places, span,
    symbol_on, the_cells,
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

/// Tells the exclusions of several cells of a line one after the other.
pub(super) struct Teller<'a> {
    scene: Scene<'a>,
    line: Line,
    /// Whether the text has said which line the cells are of.
    named: bool,
    /// The cell that the last sentence was about, which the next one can call
    /// `it`.
    cell: Option<Cell>,
    /// The sentences so far, each with a space in front of it.
    text: String,
}

impl<'a> Teller<'a> {
    /// `named` tells whether the text in front has named the line already.
    /// Otherwise the first sentence does, and it starts with a small letter.
    pub(super) fn new(scene: Scene<'a>, line: Line, named: bool) -> Teller<'a> {
        Teller {
            scene,
            line,
            named,
            cell: None,
            text: String::new(),
        }
    }

    /// Adds the sentence for `group`, which is a single exclusion or one of the
    /// groups of [`by_likeness`]: `The cells in columns 2 and 5 cannot be rock:
    /// row 4 already holds rock in 2 cells, as many as a row may hold.`
    ///
    /// # Panics
    ///
    /// Panics if the group is empty.
    pub(super) fn tell(&mut self, group: &[&Excluded]) {
        let first = group[0];
        let hand = first.hand;
        let mut cells: Vec<Cell> = group.iter().map(|excluded| excluded.cell).collect();
        cells.sort_by_key(|&cell| self.line.position(cell));
        let cells = the_cells(self.line, &cells);
        let subject = if !self.named {
            format!("in {}, {cells}", line_name(self.line))
        } else if self.cell == Some(first.cell) && group.len() == 1 {
            String::from("It")
        } else {
            capitalised(&cells)
        };
        self.named = true;
        self.text.push(' ');
        self.text += &if group.len() > 1 && first.why == Exclusion::Noted {
            format!("{subject} cannot be {hand}: their notes leave {hand} out.")
        } else {
            sentence(self.scene, &subject, first)
        };
        self.cell = (group.len() == 1).then_some(first.cell);
    }

    /// Adds a sentence about anything else, after which no cell is `it`.
    pub(super) fn add(&mut self, sentence: &str) {
        self.text.push(' ');
        self.text += sentence;
        self.cell = None;
    }

    /// The sentences, each with a space in front of it.
    pub(super) fn text(self) -> String {
        self.text
    }
}

/// Exclusions of cells of `line`, each with its certificate, as sentences with a
/// space in front of each. The first one names the line unless it was `named`
/// before. Exclusions that say the same of several cells share a sentence, and one
/// that the certificate of another shows on its way is told with that one.
pub(super) fn of_line(scene: Scene<'_>, line: Line, named: bool, excluded: &[Excluded]) -> String {
    let key = |item: &Excluded| (item.cell, item.hand);
    let groups = by_likeness(excluded.iter().collect(), |item| item);
    let shared = groups.iter().filter(|group| group.len() > 1).flatten();
    let mut told: Vec<(Cell, Hand)> = shared.map(|item| key(item)).collect();
    // Of the others, the ones that look furthest show the most.
    let mut single: Vec<&Excluded> = Vec::new();
    single.extend(groups.iter().filter(|group| group.len() == 1).flatten());
    single.sort_by_key(|item| Reverse(item.why.reach()));
    let mut also: Vec<(&Excluded, Vec<(Cell, Hand)>)> = Vec::new();
    for item in single {
        if !told.contains(&key(item)) {
            told.push(key(item));
            let mut shown = on_the_way(item);
            shown.retain(|shown| {
                !told.contains(shown) && excluded.iter().any(|other| key(other) == *shown)
            });
            told.extend(&shown);
            also.push((item, shown));
        }
    }

    let mut out = Teller::new(scene, line, named);
    for group in &groups {
        if group.len() > 1 {
            out.tell(group);
            continue;
        }
        let Some((_, shown)) = also.iter().find(|(item, _)| key(item) == key(group[0])) else {
            continue;
        };
        out.tell(group);
        let told = |(hand, mut cells): (Hand, Vec<Cell>)| {
            cells.sort_by_key(|&cell| line.position(cell));
            format!("{hand} for {}", the_cells(line, &cells))
        };
        // The cells that lose the same hand stand together.
        let hands = grouped(shown.iter().map(|&(cell, hand)| (hand, cell)));
        let parts: Vec<String> = hands.into_iter().map(told).collect();
        if !parts.is_empty() {
            out.add(&format!("That also rules out {}.", listed_apart(&parts)));
        }
    }
    out.text()
}

/// Puts items whose exclusions can share a sentence into groups, in the order
/// of the first item of each. They can where the same hand is out and what the
/// board says about the one cell it says about the other: a full count of a
/// line of both, two cells with room for a third on either side, or a note.
pub(super) fn by_likeness<T>(items: Vec<T>, excluded: impl Fn(&T) -> &Excluded) -> Vec<Vec<T>> {
    let mut groups: Vec<Vec<T>> = Vec::new();
    for item in items {
        let Excluded { hand, why, .. } = excluded(&item);
        let shared = matches!(
            why,
            Exclusion::Noted | Exclusion::Quota { .. } | Exclusion::Triple { .. }
        );
        let alike = groups.iter_mut().find(|group| {
            let first = excluded(&group[0]);
            shared && first.hand == *hand && first.why == *why
        });
        match alike {
            Some(group) => group.push(item),
            None => groups.push(vec![item]),
        }
    }
    groups
}

/// The hands of further cells that the certificate of `excluded` shows to be
/// out as well: every hand that a sign asks for on its way.
fn on_the_way(excluded: &Excluded) -> Vec<(Cell, Hand)> {
    let mut shown = Vec::new();
    let (mut cell, mut hand, mut why) = (excluded.cell, excluded.hand, &excluded.why);
    while let Exclusion::Linked {
        via,
        hand: asked,
        why: rest,
        ..
    } = why
    {
        shown.push((*via, *asked));
        (cell, hand, why) = (*via, *asked, rest);
    }
    if let Exclusion::PairQuota { edge, .. } | Exclusion::PairCapped { edge, .. } = why {
        shown.push((across(*edge, cell), hand));
    }
    shown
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
