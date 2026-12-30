//! The reader of a `rectangle`: whether the relation of two cells follows
//! from three sides, and what it leaves of their line.

use guchopa_core::{Cell, Grid, Hand, Line, Puzzle, Sign};

use super::{Groups, View, at, between, check_list, place};
use crate::logic::step::{Action, Link, Relation, Side};

/// The fields of a [`Reason::Rectangle`](crate::logic::Reason::Rectangle).
pub(super) struct Claim<'a> {
    pub(super) line: Line,
    pub(super) cells: [Cell; 2],
    pub(super) relation: Relation,
    pub(super) sides: &'a [Side; 3],
    pub(super) total: u16,
    pub(super) completions: &'a [Vec<Hand>],
}

/// Checks the rectangle on the board `placed` and returns the actions that
/// follow from it, in the order of their positions.
pub(super) fn conclusions(
    puzzle: &Puzzle,
    placed: &Grid,
    claim: &Claim<'_>,
) -> Result<Vec<Action>, String> {
    let view = View::read(puzzle, placed, claim.line)?;
    let [u, v] = claim.cells;
    let from = view.position(u)?;
    let to = view.position(v)?;
    if from >= to {
        return Err("the two cells are not in the order of their positions".to_owned());
    }

    // The way from u over a and b to v.
    let [first, middle, last] = claim.sides;
    let [a, b] = middle.cells;
    if first.cells != [u, a] || last.cells != [b, v] {
        return Err("the sides are no way from the first cell to the second one".to_owned());
    }
    // The coordinate of a cell that its line of the direction of L has, and
    // the one that tells it apart there.
    let split = |cell: Cell| match claim.line {
        Line::Row(_) => (cell.row, cell.col),
        Line::Col(_) => (cell.col, cell.row),
    };
    let line_at = |index: u8| match claim.line {
        Line::Row(_) => Line::Row(index),
        Line::Col(_) => Line::Col(index),
    };
    let crossing_at = |index: u8| match claim.line {
        Line::Row(_) => Line::Col(index),
        Line::Col(_) => Line::Row(index),
    };
    let ((of_l, at_u), (_, at_v)) = (split(u), split(v));
    let ((of_m, at_a), (of_b, at_b)) = (split(a), split(b));
    if at_a != at_u || at_b != at_v {
        return Err(format!(
            "the cells {} and {} do not lie across from the two cells",
            at(a),
            at(b)
        ));
    }
    if of_m != of_b || of_m == of_l {
        return Err(format!(
            "the cells {} and {} do not lie in another line of the same direction",
            at(a),
            at(b)
        ));
    }

    let mut differ = 0;
    for (side, line) in [
        (first, crossing_at(at_u)),
        (middle, line_at(of_m)),
        (last, crossing_at(at_v)),
    ] {
        let relation = link(&View::read(puzzle, placed, line)?, side)?;
        if side.relation != relation {
            return Err(format!(
                "the link of the cells {} and {} says {relation}, not {}",
                at(side.cells[0]),
                at(side.cells[1]),
                side.relation
            ));
        }
        differ += usize::from(relation == Relation::Differ);
    }
    let follows = if differ == 0 || differ == 2 {
        Relation::Same
    } else {
        Relation::Differ
    };
    if claim.relation != follows {
        return Err(format!(
            "{differ} of the three sides differ, so the two cells are {follows}, not {}",
            claim.relation
        ));
    }

    let all = view.completions();
    let mut left = all.clone();
    left.retain(|hands| related(hands[from], hands[to]) == claim.relation);
    let line = "the line with this relation";
    check_list(line, claim.completions, claim.total, &left)?;
    if left.len() == all.len() {
        return Err("the relation of the two cells rules out no way of the line".to_owned());
    }
    let mut settled = view.open();
    settled.retain(|&pos| left.iter().all(|way| way[pos] == left[0][pos]));
    if settled.is_empty() {
        return Err("the ways with this relation agree on no empty cell".to_owned());
    }
    let filled = settled.into_iter();
    Ok(filled
        .map(|pos| place(view.cell(pos), left[0][pos]))
        .collect())
}

/// Checks the link of `side`, whose cells have to be two empty cells of the
/// line of `view`, and returns the relation that it gives.
fn link(view: &View, side: &Side) -> Result<Relation, String> {
    let [x, y] = [view.position(side.cells[0])?, view.position(side.cells[1])?];
    view.is_open(x)?;
    view.is_open(y)?;
    let (low, high) = (x.min(y), x.max(y));
    let named = |line: Line| {
        if line == view.line {
            Ok(())
        } else {
            Err(format!(
                "the link is one of {line:?}, not of {:?}",
                view.line
            ))
        }
    };
    match &side.why {
        Link::Sign { edge } => {
            let slot = view.slot(*edge)?;
            if (low, high) != (slot, slot + 1) {
                return Err(format!(
                    "the edge {} does not join the two cells",
                    between(*edge)
                ));
            }
            match view.signs[slot] {
                Some(Sign::Same) => Ok(Relation::Same),
                Some(Sign::Differ) => Ok(Relation::Differ),
                Some(Sign::FirstWins | Sign::SecondWins) | None => {
                    Err(format!("the edge {} carries no sign", between(*edge)))
                }
            }
        }
        Link::EqualPair { edge } => {
            let slot = view.slot(*edge)?;
            view.open_pair(slot, Sign::Same)?;
            // The three cells are consecutive, and the pair is two of them.
            let ahead = low + 1 == slot && (high == slot || high == slot + 1);
            let behind = high == slot + 2 && (low == slot || low == slot + 1);
            if !ahead && !behind {
                return Err(format!(
                    "the two cells are not one of the pair {} and one next to it",
                    between(*edge)
                ));
            }
            Ok(Relation::Differ)
        }
        Link::Count { line, pairs } => {
            named(*line)?;
            let groups = Groups::read(view, &[], pairs)?;
            if groups != Groups::walk(view, false) {
                return Err(
                    "the pairs are not the ones that the walk along the line picks".to_owned(),
                );
            }
            let covered = groups.covered(view);
            let mut outside = view.open();
            outside.retain(|&pos| !covered[pos]);
            if outside != [low, high] {
                return Err(format!(
                    "{} empty cells lie outside the pairs, and they are not the two",
                    outside.len()
                ));
            }
            for hand in [Hand::Rock, Hand::Paper] {
                let held = view.cells.iter().filter(|&&cell| cell == Some(hand));
                let held = held.count();
                if held + pairs.len() + 1 != view.quota() {
                    return Err(format!(
                        "beside {} pairs the line holds {hand} in {held} cells, \
                         and does not lack it once",
                        pairs.len()
                    ));
                }
            }
            Ok(Relation::Differ)
        }
        Link::List {
            line,
            total,
            completions,
        } => {
            named(*line)?;
            check_list("the line", completions, *total, &view.completions())?;
            let first = related(completions[0][x], completions[0][y]);
            let mut others = completions.iter();
            if others.any(|hands| related(hands[x], hands[y]) != first) {
                return Err(format!(
                    "the cells {} and {} are the same in some completions and differ in others",
                    at(side.cells[0]),
                    at(side.cells[1])
                ));
            }
            Ok(first)
        }
    }
}

/// The relation of two cells that hold the hands `x` and `y`.
fn related(x: Hand, y: Hand) -> Relation {
    if x == y {
        Relation::Same
    } else {
        Relation::Differ
    }
}

#[cfg(test)]
mod tests;
