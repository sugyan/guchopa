//! The definition of the technique `group-count`, followed to the letter:
//! every group of a line, every family of groups that share no cell, and the
//! family that makes the instance.

use guchopa_core::{Hand, Sign};

use super::super::View;
use super::HANDS;
use crate::logic::step::{CappedPair, Reason};

/// A set of empty cells that holds the counted hand at least once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    /// The cells at `first` and `first + 1`, which an `x` joins.
    Pair { first: usize },
    /// The two cells at `cells`, which make three in a row together with the
    /// cell at `cap`, a cell with the other hand.
    Capped { cells: [usize; 2], cap: usize },
    /// The cells at `first`, `first + 1` and `first + 2`.
    Triple { first: usize },
}

impl Group {
    /// The positions of the cells of the group, in ascending order.
    fn cells(self) -> Vec<usize> {
        match self {
            Group::Pair { first } => vec![first, first + 1],
            Group::Capped { cells, .. } => cells.to_vec(),
            Group::Triple { first } => vec![first, first + 1, first + 2],
        }
    }

    /// The place of the group among those that start at the same position, for
    /// the order of the families: the pair of two neighbours, the triple, the
    /// pair around a cap.
    fn rank(self) -> usize {
        match self {
            Group::Pair { .. } => 0,
            Group::Capped { cells, .. } if cells[1] == cells[0] + 1 => 0,
            Group::Triple { .. } => 1,
            Group::Capped { .. } => 2,
        }
    }
}

/// The reasons of the instances in the line of `view`, rock as the counted
/// hand first.
pub(super) fn reasons(view: &View) -> Vec<Reason> {
    let mut found = Vec::new();
    for (hand, rest) in HANDS {
        if let Some(family) = family(view, hand, rest) {
            found.push(reason(view, hand, &family));
        }
    }
    found
}

/// The family of the instance for `hand`, if the line has one: the family of
/// the two walks when it counts, and otherwise the first in order among the
/// families with the largest number of groups that count.
fn family(view: &View, hand: Hand, rest: Hand) -> Option<Vec<Group>> {
    let walked = two_walks(view, rest);
    if counts(view, hand, &walked) {
        return Some(walked);
    }
    let every = families(&groups(view, rest));
    let largest = every.iter().map(Vec::len).max()?;
    every
        .into_iter()
        .filter(|family| family.len() == largest && counts(view, hand, family))
        .min_by_key(|family| order(view, family))
}

/// Whether the family fills the quota of `hand` together with the cells that
/// hold it, is made of more than pairs of `x` and leaves an empty cell.
fn counts(view: &View, hand: Hand, family: &[Group]) -> bool {
    let holding = view.cells.iter().filter(|&&held| held == Some(hand));
    let more_than_pairs = family
        .iter()
        .any(|group| !matches!(group, Group::Pair { .. }));
    let covered: Vec<usize> = family.iter().flat_map(|group| group.cells()).collect();
    let left = view.open().into_iter().any(|pos| !covered.contains(&pos));
    holding.count() + family.len() == view.quota() && more_than_pairs && left
}

/// What the order of the families looks at, the smallest first: for every
/// position of the line the rank of the group that starts there, and a rank
/// behind those of all groups where none does.
fn order(view: &View, family: &[Group]) -> Vec<usize> {
    let rank = |pos: usize| {
        let here = family.iter().find(|group| group.cells()[0] == pos);
        here.map_or(3, |group| group.rank())
    };
    (0..view.len()).map(rank).collect()
}

/// Every group of the line for the hand whose other hand is `rest`.
fn groups(view: &View, rest: Hand) -> Vec<Group> {
    let mut found = Vec::new();
    for first in 0..view.len() {
        found.extend(neighbours(view, rest, first));
        if (first..first + 3).all(|pos| is_empty(view, pos)) {
            found.push(Group::Triple { first });
        }
        let (cap, last) = (first + 1, first + 2);
        if is_empty(view, first) && holds(view, cap, rest) && is_empty(view, last) {
            let cells = [first, last];
            found.push(Group::Capped { cells, cap });
        }
    }
    found
}

/// The group that the cell at `first` and the next one make: two empty cells
/// with an `x` between them, or else behind a cell with `rest`, or else before
/// one.
fn neighbours(view: &View, rest: Hand, first: usize) -> Option<Group> {
    if !(is_empty(view, first) && is_empty(view, first + 1)) {
        return None;
    }
    if view.signs[first] == Some(Sign::Differ) {
        return Some(Group::Pair { first });
    }
    let cells = [first, first + 1];
    if first > 0 && holds(view, first - 1, rest) {
        let cap = first - 1;
        return Some(Group::Capped { cells, cap });
    }
    let cap = first + 2;
    holds(view, cap, rest).then_some(Group::Capped { cells, cap })
}

/// Whether the line has an empty cell at `pos`.
fn is_empty(view: &View, pos: usize) -> bool {
    pos < view.len() && view.cells[pos].is_none()
}

/// Whether the line has a cell with `hand` at `pos`.
fn holds(view: &View, pos: usize, hand: Hand) -> bool {
    pos < view.len() && view.cells[pos] == Some(hand)
}

/// Every set of the groups in `groups` of which no two share a cell, the empty
/// set among them.
fn families(groups: &[Group]) -> Vec<Vec<Group>> {
    let mut found: Vec<Vec<Group>> = vec![Vec::new()];
    for &group in groups {
        let cells = group.cells();
        let apart = |other: &Group| !other.cells().iter().any(|pos| cells.contains(pos));
        let with_group: Vec<Vec<Group>> = found
            .iter()
            .filter(|family| family.iter().all(apart))
            .map(|family| [family.as_slice(), &[group]].concat())
            .collect();
        found.extend(with_group);
    }
    found
}

/// The family of the two walks. The first one takes a pair of neighbours
/// where it stands on its first cell, and goes on behind the pair, or else at
/// the next cell. The second one takes three neighbouring empty cells of which
/// none is in a pair in the same way.
fn two_walks(view: &View, rest: Hand) -> Vec<Group> {
    let mut family = Vec::new();
    let mut paired = vec![false; view.len()];
    let mut pos = 0;
    while pos < view.len() {
        if let Some(pair) = neighbours(view, rest, pos) {
            family.push(pair);
            paired[pos..pos + 2].fill(true);
            pos += 2;
        } else {
            pos += 1;
        }
    }
    let mut pos = 0;
    while pos < view.len() {
        if (pos..pos + 3).all(|at| is_empty(view, at) && !paired[at]) {
            family.push(Group::Triple { first: pos });
            pos += 3;
        } else {
            pos += 1;
        }
    }
    family
}

/// The reason that names the groups of `family`, each kind in the order of
/// their first cells.
fn reason(view: &View, hand: Hand, family: &[Group]) -> Reason {
    let mut family = family.to_vec();
    family.sort_by_key(|group| group.cells());
    let (mut pairs, mut capped, mut triples) = (Vec::new(), Vec::new(), Vec::new());
    for group in family {
        match group {
            Group::Pair { first } => pairs.push(view.edge(first)),
            Group::Capped { cells, cap } => capped.push(CappedPair {
                cells: cells.map(|pos| view.cell(pos)),
                cap: view.cell(cap),
            }),
            Group::Triple { first } => {
                triples.push([first, first + 1, first + 2].map(|pos| view.cell(pos)));
            }
        }
    }
    let holding = (0..view.len()).filter(|&pos| view.cells[pos] == Some(hand));
    Reason::GroupCount {
        line: view.line,
        hand,
        cells: holding.map(|pos| view.cell(pos)).collect(),
        pairs,
        capped,
        triples,
    }
}
