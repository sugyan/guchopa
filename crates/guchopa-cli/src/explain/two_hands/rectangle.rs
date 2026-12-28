//! The words for a `rectangle`: what holds for two cells of a line, the three
//! sides that show it, each on a line of its own, why it follows from them,
//! and the ways to complete the line that are left.
//!
//! The sides are told on the way from the first of the two cells to the second
//! one, and so are the two cells of a side: `columns 2 and 1` are a side that
//! goes from column 2 to column 1.

use guchopa_core::{Cell, Hand, Line, Puzzle, Sign};
use guchopa_solver::logic::{Action, Link, Relation, Side};

use super::{completed, direction, restrictions, ways};
use crate::explain::words::{a_sign, ends, line_name, listed_apart, noun, places, span};

#[cfg(test)]
mod tests;

/// The parts of a [`Reason::Rectangle`](guchopa_solver::logic::Reason) on a
/// board of `puzzle`. Its number of ways is the length of their list.
pub(super) struct Rectangle<'a> {
    pub(super) puzzle: &'a Puzzle,
    pub(super) line: Line,
    pub(super) cells: [Cell; 2],
    pub(super) relation: Relation,
    pub(super) sides: &'a [Side; 3],
    pub(super) completions: &'a [Vec<Hand>],
}

impl Rectangle<'_> {
    /// What the step rests on: one or more lines, of which the first one starts
    /// with a small letter. `actions` are the moves of the step.
    pub(super) fn premise(&self, actions: &[Action]) -> String {
        let line = self.line;
        let across = shared(self.sides[1].cells);
        let mut lines = vec![format!(
            "in {}, the empty cells in {} {}. With two empty cells of {} they are \
             the corners of a rectangle, and its other three sides show this:",
            line_name(line),
            places(line, &self.cells),
            hold(self.relation),
            line_name(across)
        )];
        lines.extend(self.sides.iter().map(|side| {
            let line = shared(side.cells);
            format!(
                "  - In {}, the cells in {} {}: {}.",
                line_name(line),
                places(line, &side.cells),
                hold(side.relation),
                self.link(line, side)
            )
        }));
        lines.push(self.around());
        lines.push(self.left(actions));
        lines.join("\n")
    }

    /// Why the two cells of `side`, which lie in `line`, hold what they hold:
    /// the end of a sentence and what follows it, without the last full stop.
    fn link(&self, line: Line, side: &Side) -> String {
        match &side.why {
            Link::Sign { edge } => {
                let sign = match side.relation {
                    Relation::Same => Sign::Same,
                    Relation::Differ => Sign::Differ,
                };
                format!("{} joins them", a_sign(sign, edge.dir))
            }
            Link::EqualPair { edge } => {
                let pair = ends(*edge);
                let third = side.cells.iter().find(|cell| !pair.contains(cell));
                let third = third.copied().unwrap_or(pair[0]);
                let mut run = [pair[0], pair[1], third];
                run.sort_unstable();
                format!(
                    "an = sign joins the empty cells in {}, and with their hand in {} as well, \
                     {} would hold it three times in a row",
                    places(line, &pair),
                    places(line, &[third]),
                    span(line, run[0], run[2])
                )
            }
            Link::Count { pairs, .. } => {
                let taken: Vec<String> = pairs
                    .iter()
                    .map(|&pair| places(line, &ends(pair)))
                    .collect();
                let noun = noun(line);
                let taken = match taken.as_slice() {
                    [] => {
                        return format!(
                            "they are the last two empty cells of the {noun}, \
                             which needs one more rock and one more paper"
                        );
                    }
                    [pair] => format!(
                        "an x sign joins the empty cells in {pair}, \
                         which take one rock and one paper"
                    ),
                    pairs => format!(
                        "x signs join the empty cells in {}, \
                         and each pair takes one rock and one paper",
                        listed_apart(pairs)
                    ),
                };
                format!("{taken}. The {noun} needs one more of each for its other two empty cells")
            }
            // The list has several ways: a line with one way only is for the
            // techniques of one line, which come first.
            Link::List { completions, .. } => format!(
                "{}. The two cells {} in all of them",
                completed(self.puzzle, line, completions, &side.cells),
                hold(side.relation)
            ),
        }
    }

    /// Why the relation of the two cells follows from the sides.
    fn around(&self) -> String {
        let differ = |side: &&Side| side.relation == Relation::Differ;
        let along = match self.sides.iter().filter(differ).count() {
            0 => "The hand stays the same along all three sides",
            1 => "The hand changes along one of the three sides only",
            2 => {
                "The hand changes along two of the three sides, \
                 and the second change undoes the first"
            }
            _ => {
                "The hand changes along all three sides, \
                 and the second change undoes the first"
            }
        };
        format!(
            "{along}, so the two cells of {} {}.",
            line_name(self.line),
            hold(self.relation)
        )
    }

    /// The ways to complete the line that are left, and what rules out the
    /// others.
    fn left(&self, actions: &[Action]) -> String {
        let line = self.line;
        let filled: Vec<Cell> = actions.iter().map(|action| action.cell()).collect();
        let rules = restrictions(self.puzzle, line, self.completions, &filled);
        let otherwise = match self.relation {
            Relation::Same => "different hands",
            Relation::Differ => "the same hand",
        };
        let (count, certain) = match self.completions.len() {
            1 => (String::from("one way"), ""),
            count => (
                format!("{count} ways"),
                " A cell that holds the same hand in all of them is certain.",
            ),
        };
        format!(
            "That leaves {count} to complete {}, {}: {}. Every other way to fill the {} \
             gives the two cells {otherwise} or breaks a rule: {rules}.{certain}",
            line_name(line),
            direction(line),
            ways(self.completions),
            noun(line)
        )
    }
}

/// The line that two cells of a side share.
fn shared(cells: [Cell; 2]) -> Line {
    if cells[0].row == cells[1].row {
        Line::Row(cells[0].row)
    } else {
        Line::Col(cells[0].col)
    }
}

/// What two cells in this relation do.
fn hold(relation: Relation) -> &'static str {
    match relation {
        Relation::Same => "hold the same hand",
        Relation::Differ => "hold different hands",
    }
}
