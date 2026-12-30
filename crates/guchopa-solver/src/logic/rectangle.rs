//! The technique `rectangle`: what three lines say of two cells of a fourth
//! one leaves that line few enough ways to list.
//!
//! Four empty cells are the corners of a rectangle. Three of its sides each
//! tell whether their two cells hold the same hand or different hands, and
//! that settles the fourth side, which lies in the line that the step is
//! about. With this one more fact the line has few ways left, and the cells
//! that are equal in all of them are filled. No hand is assumed at any point:
//! every statement is true of the board and stays true.
//!
//! # The definition
//!
//! A *way* of a line is a completion of the line as `line-enumeration` lists
//! it: a filling of its empty cells that keeps its placed cells, the quota,
//! the ban on three equal hands in a row and the signs inside the line. A
//! *relation* of two cells is [`Relation::Same`] or [`Relation::Differ`].
//!
//! ## Links
//!
//! A *link* joins two different empty cells of one line and gives their
//! relation. There are four kinds. They are tried in this order, and the first
//! that joins two cells is the link of the two, so they have one at most:
//!
//! 1. [`Link::Sign`]: the cells are neighbours and the edge between them
//!    carries a sign. `=` gives `same` and `x` gives `differ`.
//! 2. [`Link::EqualPair`]: an edge of the line carries `=` between two empty
//!    cells, one of the two cells is an end of this pair, and the other one is
//!    the cell of the line directly before or directly behind the pair. They
//!    `differ`: with the same hand the three would be three in a row. Of two
//!    such pairs, the link names the one that comes first in the line.
//! 3. [`Link::Count`]: the cells are the only empty cells of the line outside
//!    the pairs that `cross-pair-count` counts, which are the slots that carry
//!    `x` between two empty cells, chosen from the start of the line, a slot
//!    being taken when it qualifies and the slot before it was not taken. The
//!    quota less the cells that hold rock and less the number of pairs is 1,
//!    and then the same holds for paper. The cells `differ`: every pair takes
//!    one of each hand, and so do the two that are left. The line may have no
//!    such pair; then the two are its last two empty cells.
//! 4. [`Link::List`]: the line has at least one way and at most
//!    `max_completions`, and the cells hold equal hands in all of them (`same`)
//!    or different hands in all of them (`differ`).
//!
//! ## Rectangles
//!
//! A rectangle is given by a line, L, by two empty cells u and v of L, u
//! before v, and by another line M that is parallel to L. The cell a of M is
//! the one in the line that crosses L at u, and the cell b of M the one in the
//! line that crosses L at v. The rectangle exists when a and b are empty and
//! each of its three *sides* has a link: u and a in the line that crosses at
//! u, a and b in M, and b and v in the line that crosses at v. The relation of
//! u and v is `same` when none or two of the three links say `differ`, and
//! `differ` when one or all three do.
//!
//! The rectangle is an *instance* of the technique when the ways of L in which
//! u and v are in this relation
//!
//! - are at least one and at most `max_completions`,
//! - are fewer than all ways of L: the relation rules a way out, and
//! - agree on at least one empty cell of L.
//!
//! Its step puts into every empty cell of L that holds the same hand in all of
//! these ways that hand.
//!
//! All ways of L can agree on such a cell as well, and it counts like any
//! other. Where L has at most `max_completions` ways, `line-enumeration` fills
//! the cell before the solver looks for a rectangle. Where it has more, they
//! are too many for a step to list, and the relation is what makes the list
//! short enough. Right entries of a player lead to such lines: each one takes
//! ways of L away, until those that are left agree on a cell that only the
//! relation gave before. The ways with the relation agree on it all along.
//!
//! ## Order
//!
//! The instances of a board are ordered by L, the rows before the columns,
//! then by the position of u, then by that of v, then by M. The step of the
//! solver is the first one. The solver asks for it where no technique of a
//! single line has an instance.
//!
//! # What the scan notes down
//!
//! The solver asks on every board on which the techniques of one line are
//! stuck, so the scan makes the ways and the links of every line once and
//! keeps the links as bit sets: for each cell of a line the cells with the
//! same hand and those with a different one. The lines M of a pair u and v
//! are then the common elements of two sets. The kind of a link is of no
//! interest until a step is written out, and [`why`] finds it by the same
//! order again.
//!
//! What a relation of u and v leaves of L does not depend on M, so it is
//! looked at once for each of the two relations.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Hand, Line, MAX_SIZE};

use super::state::{LineView, State};
use super::step::{Action, Link, Reason, Relation, Side, Step, Technique};
use super::techniques::{Completions, bits, cross_pairs, edges, placements};

/// One instance of the technique: a rectangle and the cells that follow from
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rectangle {
    /// The line L that the step is about.
    line: Line,
    /// The positions of u and v in L.
    corners: [u8; 2],
    /// The line M on the other side of the rectangle.
    opposite: Line,
    /// The relation of u and v.
    relation: Relation,
    /// The positions of L that take rock and those that take paper.
    place: [u16; 2],
}

impl Rectangle {
    /// Iterates over the cells that the instance fills, with their hands, in
    /// the order of their positions in the line.
    pub(super) fn placements(&self) -> impl Iterator<Item = (Cell, Hand)> + use<> {
        placements(self.line, self.place)
    }

    /// The instance as a step of a solution. `state` is the board on which it
    /// was found, with the same `max_completions`.
    pub(super) fn step(&self, state: &State, max_completions: usize) -> Step {
        let [u, v] = self.corners;
        let across = |pos: u8| crossing(self.line, pos);
        let (from, to) = (position(self.line), position(self.opposite));
        // Every side with its line and the positions of its two cells there.
        let sides = [
            (across(u), [from, to]),
            (self.opposite, [u, v]),
            (across(v), [to, from]),
        ];
        let completions = Completions::of(&state.view(self.line));
        let completions = completions.with(self.corners, self.relation).listed();
        Step {
            technique: Technique::Rectangle,
            actions: self
                .placements()
                .map(|(cell, hand)| Action::Place { cell, hand })
                .collect(),
            reason: Reason::Rectangle {
                line: self.line,
                cells: self.corners.map(|pos| self.line.cell(pos)),
                relation: self.relation,
                sides: sides.map(|(line, ends)| {
                    let known = Known::of(state.view(line), max_completions);
                    known.side(ends).expect("every side has a link")
                }),
                total: u16::try_from(completions.len()).expect("a line has few completions"),
                completions,
            },
        }
    }
}

/// Visits the instances of the technique on the board of `state`, in the
/// order of the definition, and returns [`ControlFlow::Break`] when the
/// visitor ended the scan.
pub(super) fn scan(
    state: &State,
    max_completions: usize,
    visit: &mut dyn FnMut(&Rectangle) -> ControlFlow<()>,
) -> ControlFlow<()> {
    let known: Vec<Known> = state
        .lines()
        .map(|view| Known::of(view, max_completions))
        .collect();
    let (rows, columns) = known.split_at(usize::from(state.size()));
    for (along, across) in [(rows, columns), (columns, rows)] {
        for lines in along {
            scan_line(lines, along, across, max_completions, visit)?;
        }
    }
    ControlFlow::Continue(())
}

/// The first instance of the technique on the board of `state`.
pub(super) fn first(state: &State, max_completions: usize) -> Option<Rectangle> {
    let mut first = None;
    let _ = scan(state, max_completions, &mut |rectangle| {
        first = Some(*rectangle);
        ControlFlow::Break(())
    });
    first
}

/// Visits the instances whose step is about the line of `this`, one of the
/// parallel lines of `along`, which the lines of `across` cross.
fn scan_line(
    this: &Known,
    along: &[Known],
    across: &[Known],
    max_completions: usize,
    visit: &mut dyn FnMut(&Rectangle) -> ControlFlow<()>,
) -> ControlFlow<()> {
    let line = this.view.line();
    let at = usize::from(position(line));
    let total = this.completions.len();
    let empty = this.view.empty();
    for u in bits(empty) {
        let from_u = &across[usize::from(u)].links;
        for v in bits(empty & !up_to(u)) {
            let from_v = &across[usize::from(v)].links;
            // For each relation, what it fills, once that is known.
            let mut fills: [Option<Option<[u16; 2]>>; 2] = [None; 2];
            for m in bits(from_u.linked(at) & from_v.linked(at)) {
                let opposite = &along[usize::from(m)];
                let sides = [
                    from_u.between(at, m),
                    opposite.links.between(usize::from(u), v),
                    from_v.between(at, m),
                ];
                let Some(relation) = around(sides) else {
                    continue;
                };
                let fill = *fills[relation as usize].get_or_insert_with(|| {
                    let ways = this.completions.with([u, v], relation);
                    settles(&ways, total, empty, max_completions)
                });
                if let Some(place) = fill {
                    visit(&Rectangle {
                        line,
                        corners: [u, v],
                        opposite: opposite.view.line(),
                        relation,
                        place,
                    })?;
                }
            }
        }
    }
    ControlFlow::Continue(())
}

/// The relation of the two cells that three sides lead around to, or `None`
/// when one of the sides has no link.
fn around(sides: [Option<Relation>; 3]) -> Option<Relation> {
    let mut differs = false;
    for side in sides {
        differs ^= side? == Relation::Differ;
    }
    Some(if differs {
        Relation::Differ
    } else {
        Relation::Same
    })
}

/// The positions at `empty` that take rock and those that take paper when a
/// relation leaves `ways` of the `total` ways of a line, or `None` when these
/// are no instance: when there is none or more than `max_completions`, when
/// the relation rules none out, or when they agree on no empty cell.
fn settles(
    ways: &Completions,
    total: usize,
    empty: u16,
    max_completions: usize,
) -> Option<[u16; 2]> {
    let left = ways.len();
    if !(1..=max_completions).contains(&left) || left == total {
        return None;
    }
    let place = ways.settled().map(|positions| positions & empty);
    (place != [0, 0]).then_some(place)
}

/// What the scan knows about one line of a board.
pub(super) struct Known {
    view: LineView,
    completions: Completions,
    links: Links,
}

impl Known {
    /// The ways and the links of the line of `view`.
    pub(super) fn of(view: LineView, max_completions: usize) -> Known {
        let completions = Completions::of(&view);
        let links = Links::of(&view, &completions, max_completions);
        Known {
            view,
            completions,
            links,
        }
    }

    /// The side of a rectangle from the cell at the first of the positions
    /// `ends` to the one at the second, or `None` when the two have no link.
    pub(super) fn side(&self, ends: [u8; 2]) -> Option<Side> {
        let line = self.view.line();
        let [from, to] = ends;
        let relation = self.links.between(usize::from(from), to)?;
        Some(Side {
            cells: [line.cell(from), line.cell(to)],
            relation,
            why: why(&self.view, &self.completions, [from.min(to), from.max(to)]),
        })
    }
}

/// The links of a line. For the cell at each position it has the positions
/// of the cells that a link joins to it, by the relation that the link gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Links {
    same: [u16; MAX_SIZE as usize],
    differ: [u16; MAX_SIZE as usize],
}

impl Links {
    /// The links of the line of `view`, whose ways are `completions`.
    fn of(view: &LineView, completions: &Completions, max_completions: usize) -> Links {
        let mut links = Links {
            same: [0; MAX_SIZE as usize],
            differ: [0; MAX_SIZE as usize],
        };
        let empty = view.empty();
        // The slots with two empty ends.
        let open = empty & (empty >> 1);
        for pos in bits(view.same() & open) {
            links.join(pos, 0b10 << pos, Relation::Same);
        }
        for pos in bits(view.differ() & open) {
            links.join(pos, 0b10 << pos, Relation::Differ);
        }
        for pos in bits(view.same() & open) {
            let pair = 0b11 << pos;
            for beside in bits(beside(pair) & empty) {
                links.join(beside, pair, Relation::Differ);
            }
        }
        if let Some([x, y]) = last_two(view) {
            links.join(x, 1 << y, Relation::Differ);
        }
        if (1..=max_completions).contains(&completions.len()) {
            for pos in bits(empty) {
                let [same, differ] = completions.compared(pos);
                links.join(pos, same & empty, Relation::Same);
                links.join(pos, differ & empty, Relation::Differ);
            }
        }
        links
    }

    /// Joins the cell at `pos` to those at the positions of `others`, except
    /// for itself and for the cells that it is joined to already.
    fn join(&mut self, pos: u8, others: u16, relation: Relation) {
        let at = usize::from(pos);
        let new = others & !self.linked(at) & !(1 << pos);
        let sets = match relation {
            Relation::Same => &mut self.same,
            Relation::Differ => &mut self.differ,
        };
        sets[at] |= new;
        for other in bits(new) {
            sets[usize::from(other)] |= 1 << pos;
        }
    }

    /// The positions of the cells that a link joins to the one at `at`.
    fn linked(&self, at: usize) -> u16 {
        self.same[at] | self.differ[at]
    }

    /// The relation that the link between the cells at `at` and at `other`
    /// gives, or `None` when they have none.
    fn between(&self, at: usize, other: u8) -> Option<Relation> {
        if self.same[at] >> other & 1 != 0 {
            Some(Relation::Same)
        } else if self.differ[at] >> other & 1 != 0 {
            Some(Relation::Differ)
        } else {
            None
        }
    }
}

/// The link of the cells at `x` and `y`, x before y, in the line of `view`,
/// whose ways are `completions`. The two have a link, so it is a list where
/// no other kind joins them.
fn why(view: &LineView, completions: &Completions, [x, y]: [u8; 2]) -> Link {
    let line = view.line();
    let cells = 1 << x | 1 << y;
    if y == x + 1 && (view.same() | view.differ()) >> x & 1 != 0 {
        return Link::Sign { edge: line.edge(x) };
    }
    let empty = view.empty();
    let joins = |&pos: &u8| {
        let pair = 0b11 << pos;
        cells & pair != 0 && cells & beside(pair) != 0
    };
    if let Some(pos) = bits(view.same() & empty & (empty >> 1)).find(joins) {
        return Link::EqualPair {
            edge: line.edge(pos),
        };
    }
    if last_two(view) == Some([x, y]) {
        return Link::Count {
            line,
            pairs: edges(line, cross_pairs(view)),
        };
    }
    let completions = completions.listed();
    Link::List {
        line,
        total: u16::try_from(completions.len()).expect("a line has few completions"),
        completions,
    }
}

/// The positions of the two cells that [`Link::Count`] joins in the line of
/// `view`, if it joins two.
fn last_two(view: &LineView) -> Option<[u8; 2]> {
    let pairs = cross_pairs(view);
    let outside = view.empty() & !(pairs | pairs << 1);
    let lacking = view.count(Hand::Rock) + pairs.count_ones() + 1 == view.quota();
    let mut left = bits(outside);
    match (left.next(), left.next(), left.next()) {
        (Some(x), Some(y), None) if lacking => Some([x, y]),
        _ => None,
    }
}

/// The positions directly before and directly behind the neighbours at the
/// positions of `pair`. The one behind can lie outside the line.
fn beside(pair: u16) -> u16 {
    (pair << 1 | pair >> 1) & !pair
}

/// The positions from the start of a line up to `pos`.
fn up_to(pos: u8) -> u16 {
    u16::MAX >> (15 - pos)
}

/// The position of the cells of `line` in every line that crosses it.
fn position(line: Line) -> u8 {
    let (Line::Row(index) | Line::Col(index)) = line;
    index
}

/// The line that crosses `line` at the position `pos`.
fn crossing(line: Line, pos: u8) -> Line {
    match line {
        Line::Row(_) => Line::Col(pos),
        Line::Col(_) => Line::Row(pos),
    }
}

#[cfg(test)]
mod tests;
