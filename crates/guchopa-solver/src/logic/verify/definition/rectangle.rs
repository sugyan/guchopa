//! The definition of the technique `rectangle`, followed to the letter:
//! every line, every two of its cells and every other line of the same
//! direction in order, and for every side every kind of link in order.

use guchopa_core::{Cell, Grid, Hand, Hands, Line, Puzzle, Sign};

use super::super::{Groups, Reading, View, conclusions};
use crate::logic::LogicConfig;
use crate::logic::step::{Link, Reason, Relation, Side, Step, Technique};

/// Every instance of the technique `rectangle` on the board of `puzzle` when
/// the cells of `placed` are known, each as the step that it makes, in the
/// order of the solver: by the line that the step is about, the rows before
/// the columns, by the first and by the second of its two cells, and by the
/// line on the other side of the rectangle.
///
/// The first one is the step of the solver where no technique of a single
/// line has an instance and `config` allows the technique. Its limit on the
/// completions counts here; its tier is not looked at.
///
/// # Panics
///
/// Panics if the puzzle is one of the three-hand game, which does not have the
/// technique, or if `placed` and the puzzle differ in size.
pub fn rectangles(
    puzzle: &Puzzle,
    placed: &Grid,
    config: &LogicConfig,
) -> impl Iterator<Item = Step> {
    assert_eq!(
        puzzle.rules().hands,
        Hands::Two,
        "a rectangle is a technique of the two-hand game"
    );
    let n = puzzle.size();
    assert_eq!(placed.size(), n, "the board and the puzzle differ in size");
    let most = usize::from(config.max_completions);
    let seen: Vec<Seen> = Line::all(n)
        .map(|line| {
            let view = View::read(puzzle, placed, line).expect("a line of the board");
            let ways = view.completions();
            Seen { view, ways }
        })
        .collect();
    let mut places = Vec::new();
    for line in Line::all(n) {
        for from in 0..n {
            for to in from + 1..n {
                for opposite in Line::all(n) {
                    if opposite != line && opposite.dir() == line.dir() {
                        places.push((line, [from, to], opposite));
                    }
                }
            }
        }
    }
    places
        .into_iter()
        .filter_map(move |(line, ends, opposite)| {
            let reason = rectangle(placed, &seen, line, ends, opposite, most)?;
            let actions = conclusions(puzzle, placed, &reason, Reading::Step)
                .unwrap_or_else(|error| panic!("{reason:?} is no certificate: {error}"));
            Some(Step {
                technique: Technique::Rectangle,
                actions,
                reason,
            })
        })
}

/// A line of the board with every way to complete it.
struct Seen {
    view: View,
    ways: Vec<Vec<Hand>>,
}

/// The reason of the rectangle between `line` and `opposite` at the positions
/// `ends`, if there is one and it is an instance.
fn rectangle(
    placed: &Grid,
    seen: &[Seen],
    line: Line,
    ends: [u8; 2],
    opposite: Line,
    most: usize,
) -> Option<Reason> {
    let [u, v] = ends.map(|pos| line.cell(pos));
    let [a, b] = ends.map(|pos| opposite.cell(pos));
    if [u, v, a, b].iter().any(|&cell| placed.get(cell).is_some()) {
        return None;
    }
    let side = |x: Cell, y: Cell| {
        let shared = if x.row == y.row {
            Line::Row(x.row)
        } else {
            Line::Col(x.col)
        };
        let (relation, why) = link(&seen[shared.index(placed.size())], [x, y], most)?;
        Some(Side {
            cells: [x, y],
            relation,
            why,
        })
    };
    let sides = [side(u, a)?, side(a, b)?, side(b, v)?];
    let differ = sides
        .iter()
        .filter(|side| side.relation == Relation::Differ);
    let relation = match differ.count() {
        0 | 2 => Relation::Same,
        _ => Relation::Differ,
    };

    let Seen { view, ways } = &seen[line.index(placed.size())];
    let [from, to] = ends.map(usize::from);
    let kept = ways.iter().filter(|way| match relation {
        Relation::Same => way[from] == way[to],
        Relation::Differ => way[from] != way[to],
    });
    let completions: Vec<Vec<Hand>> = kept.cloned().collect();
    // At least one way and at most the limit, and fewer than without the
    // relation.
    if completions.is_empty() || completions.len() > most || completions.len() >= ways.len() {
        return None;
    }
    // An empty cell with the same hand in all of them.
    let first = &completions[0];
    let agree = |pos: usize| completions.iter().all(|way| way[pos] == first[pos]);
    if !view.open().into_iter().any(agree) {
        return None;
    }
    Some(Reason::Rectangle {
        line,
        cells: [u, v],
        relation,
        sides,
        total: u16::try_from(completions.len()).expect("a number of completions below 256"),
        completions,
    })
}

/// The link of two empty cells of a line: that of the first kind that joins
/// them.
fn link(seen: &Seen, cells: [Cell; 2], most: usize) -> Option<(Relation, Link)> {
    let Seen { view, ways } = seen;
    let line = view.line;
    let mut ends = cells.map(|cell| view.position(cell).expect("a cell of the line"));
    ends.sort_unstable();
    let [x, y] = ends;

    // A sign between the two cells.
    if y == x + 1 {
        let relation = match view.signs[x] {
            Some(Sign::Same) => Some(Relation::Same),
            Some(Sign::Differ) => Some(Relation::Differ),
            _ => None,
        };
        if let Some(relation) = relation {
            let edge = view.edge(x);
            return Some((relation, Link::Sign { edge }));
        }
    }

    // One cell of a pair with `=`, and the cell before or behind the pair.
    for slot in 0..view.len() - 1 {
        if view.open_pair(slot, Sign::Same).is_err() {
            continue;
        }
        let in_pair = |pos: usize| pos == slot || pos == slot + 1;
        let beside = |pos: usize| pos + 1 == slot || pos == slot + 2;
        if in_pair(x) && beside(y) || in_pair(y) && beside(x) {
            let edge = view.edge(slot);
            return Some((Relation::Differ, Link::EqualPair { edge }));
        }
    }

    // The last two cells beside the pairs with `x`.
    let matching = Groups::walk(view, false);
    let covered = matching.covered(view);
    let mut outside = view.open();
    outside.retain(|&pos| !covered[pos]);
    let rocks = view.cells.iter().filter(|&&hand| hand == Some(Hand::Rock));
    if outside == [x, y] && rocks.count() + matching.pairs.len() + 1 == view.quota() {
        let pairs = matching.pairs.iter().map(|&slot| view.edge(slot)).collect();
        return Some((Relation::Differ, Link::Count { line, pairs }));
    }

    // All ways to complete the line.
    if ways.is_empty() || ways.len() > most {
        return None;
    }
    let relation = if ways.iter().all(|way| way[x] == way[y]) {
        Relation::Same
    } else if ways.iter().all(|way| way[x] != way[y]) {
        Relation::Differ
    } else {
        return None;
    };
    Some((
        relation,
        Link::List {
            line,
            total: u16::try_from(ways.len()).expect("a number of completions below 256"),
            completions: ways.clone(),
        },
    ))
}

#[cfg(test)]
mod tests;
