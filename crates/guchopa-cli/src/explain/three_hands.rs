//! The words for the three-hand game.
//!
//! A cell that does not hold one hand still has two left, so most of what a
//! step rests on is what cells *cannot* hold ([`exclusions`]), and a step
//! can rule a hand out in a cell without filling it.
//!
//! This module has the reasons of one cell and of one hand, which are `sign`,
//! `last-hand` and `last-place` with their `linked-` and `chained-` forms, and
//! the last lines of every hint: what follows, and what to write into the
//! notes. The reasons of a whole line are in [`lines`] and the what-if is in
//! [`what_if`].
//!
//! Every sentence speaks of a [`Scene`], the board on which it is true. For a
//! step that is the board of the hint, and for a deduction of a what-if the
//! board that the rounds before it have led to.

use guchopa_core::{Board, Cell, Edge, Grid, Hand, HandSet, Hands, Line, Puzzle, Sign};
use guchopa_solver::logic::{Action, Excluded, Reason, Step};

use super::line_of;
use super::what_if::WhatIf;
use super::words::{
    a_sign, capitalised, cell_name, count_of_cells, ends, line_name, listed_apart, noun, places,
    the_cells,
};

mod exclusions;
mod lines;
mod what_if;

#[cfg(test)]
mod tests;

/// The board that a sentence speaks of: a puzzle and its filled cells.
#[derive(Clone, Copy)]
struct Scene<'a> {
    puzzle: &'a Puzzle,
    placed: &'a Grid,
}

impl Scene<'_> {
    /// How often a full line holds each hand.
    fn quota(self) -> usize {
        usize::from(self.puzzle.rules().quota(self.puzzle.size()))
    }

    /// The empty cells of `line`.
    fn empty_cells(self, line: Line) -> impl Iterator<Item = Cell> {
        line.cells(self.puzzle.size())
            .filter(move |&cell| self.placed.get(cell).is_none())
    }
}

/// What `step` rests on, what follows and what to write into the notes, for
/// a step on `board`.
pub(super) fn step_text(puzzle: &Puzzle, board: &Board, step: &Step) -> String {
    let scene = Scene {
        puzzle,
        placed: board.cells(),
    };
    let reason = &step.reason;
    let line = line_of(reason);
    let mut text = match WhatIf::of(reason) {
        Some(what_if) => what_if::text(scene, what_if) + ".",
        None => format!(
            "{}\nSo {}.",
            capitalised(&premise(scene, reason, &step.actions)),
            conclusion(line, &step.actions)
        ),
    };
    if let Some(notes) = notes(board, line, &step.actions) {
        text += &format!("\n{notes}");
    }
    text
}

/// What a reason other than a what-if rests on, as one or more sentences that
/// start with a small letter. `actions` are what its step does.
///
/// # Panics
///
/// Panics if the reason is a what-if or belongs to the two-hand game.
fn premise(scene: Scene<'_>, reason: &Reason, actions: &[Action]) -> String {
    match reason {
        Reason::Sign {
            edge,
            sign,
            from,
            hand,
        } => known_end(*edge, *sign, *from, *hand),
        Reason::LastHand {
            cell,
            hand,
            excluded: [first, second],
        } => format!(
            "{} {} That leaves {hand}.",
            exclusions::sentence(scene, &cell_name(*cell), first),
            exclusions::sentence(scene, "It", second)
        ),
        Reason::LastPlace {
            line,
            hand,
            cells,
            blocked,
        } => last_place(scene, *line, *hand, cells, blocked),
        Reason::LineCount {
            line,
            hand,
            need,
            cells,
            units,
        } => lines::line_count(scene, *line, *hand, usize::from(*need), cells, units),
        Reason::HandFit {
            line,
            hand,
            need,
            cells,
            units,
            fits,
        } => lines::hand_fit(scene, *line, *hand, usize::from(*need), cells, units, fits),
        Reason::LineFit {
            line,
            completions,
            excluded,
            ..
        } => lines::line_fit(scene, *line, completions, excluded, actions),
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
        | Reason::LineEnumeration { .. }
        | Reason::WhatIf { .. } => {
            panic!("no line of the three-hand game gives this reason: {reason:?}")
        }
    }
}

/// The reason of a `sign`: what the sign says, the hand in the cell `from`
/// and, for a sign that names the winner, which hand goes with it.
fn known_end(edge: Edge, sign: Sign, from: Cell, hand: Hand) -> String {
    let line = edge.line();
    // The end that the sign names as the winner.
    let winner = match sign {
        Sign::FirstWins => Some(edge.first()),
        Sign::SecondWins => Some(edge.second()),
        Sign::Same | Sign::Differ => None,
    };
    let meaning = match winner {
        Some(winner) => format!("the one in {} wins", places(line, &[winner])),
        None => String::from("they hold the same hand"),
    };
    let text = format!(
        "in {}, {} joins {}: {meaning}. {} holds {hand}",
        line_name(line),
        a_sign(sign, edge.dir),
        the_cells(line, &ends(edge)),
        capitalised(&the_cells(line, &[from])),
    );
    // With a winner, the hand at the other end is the one that `hand` beats
    // or that beats it.
    let wins = winner == Some(from);
    let other = Hand::ALL.into_iter().find(|&other| match winner {
        Some(_) if wins => hand.beats(other),
        Some(_) => other.beats(hand),
        None => false,
    });
    match other {
        Some(other) if wins => format!("{text}, and {hand} beats {other}."),
        Some(other) => format!("{text}, and {other} beats {hand}."),
        None => text + ".",
    }
}

/// The reason of the `last-place` techniques: how often the line needs the
/// hand, why it cannot go into each of the `blocked` cells, and the cells
/// that are left. `cells` hold the hand already.
fn last_place(
    scene: Scene<'_>,
    line: Line,
    hand: Hand,
    cells: &[Cell],
    blocked: &[Excluded],
) -> String {
    let mut text = needs(scene, line, hand, cells.len());
    for excluded in blocked {
        let subject = capitalised(&the_cells(line, &[excluded.cell]));
        text += &format!(" {}", exclusions::sentence(scene, &subject, excluded));
    }
    let free = free_cells(scene, line, blocked);
    // One cell needs no count.
    let alone = free.len() == 1;
    let left = the_cells(line, &free);
    text += &if blocked.is_empty() {
        let are = if alone { "is" } else { "are" };
        format!(" Only {left} {are} empty")
    } else {
        format!(" That leaves only {left} for {hand}")
    };
    if !alone {
        text += &format!(", as many as the {} needs", noun(line));
    }
    text + "."
}

/// The empty cells of `line` that are not `blocked`.
fn free_cells(scene: Scene<'_>, line: Line, blocked: &[Excluded]) -> Vec<Cell> {
    let is_free = |cell: &Cell| blocked.iter().all(|excluded| excluded.cell != *cell);
    scene.empty_cells(line).filter(is_free).collect()
}

/// How often `line`, which holds `hand` in `count` cells, needs it: `row 5 holds
/// scissors in 1 cell and needs it in 1 more.`
fn needs(scene: Scene<'_>, line: Line, hand: Hand, count: usize) -> String {
    let need = scene.quota().saturating_sub(count);
    match count {
        0 => format!(
            "{} holds no {hand} yet and needs it in {}.",
            line_name(line),
            count_of_cells(need)
        ),
        count => format!(
            "{} holds {hand} in {} and needs it in {need} more.",
            line_name(line),
            count_of_cells(count)
        ),
    }
}

/// What follows from a step, as the main part of a sentence: `row 2, column 3
/// is paper` or `row 2, column 3 cannot be rock` for a single cell, and `in
/// row 2, the cells in columns 1 and 4 cannot be paper, and the cell in
/// column 3 is rock` for several, where cells that take or that lose the
/// same hand stand together.
fn conclusion(line: Line, actions: &[Action]) -> String {
    let told = |action: &Action| match action {
        Action::Place { hand, .. } => (true, *hand),
        Action::Eliminate { hand, .. } => (false, *hand),
    };
    if let [action] = actions {
        let (placed, hand) = told(action);
        let verb = if placed { "is" } else { "cannot be" };
        return format!("{} {verb} {hand}", cell_name(action.cell()));
    }
    let mut groups: Vec<((bool, Hand), Vec<Cell>)> = Vec::new();
    for action in actions {
        let told = told(action);
        match groups.iter_mut().find(|(group, _)| *group == told) {
            Some((_, cells)) => cells.push(action.cell()),
            None => groups.push((told, vec![action.cell()])),
        }
    }
    let parts: Vec<String> = groups
        .iter()
        .map(|((placed, hand), cells)| {
            let verb = match (placed, cells.len()) {
                (false, _) => "cannot be",
                (true, 1) => "is",
                (true, _) => "are",
            };
            format!("{} {verb} {hand}", the_cells(line, cells))
        })
        .collect();
    format!("in {}, {}", line_name(line), listed_apart(&parts))
}

/// What a player writes into the notes of `board` once `actions`, which lie
/// in `line`, are done, or `None` when they rule nothing out. Without it the
/// player would get the same hint again.
fn notes(board: &Board, line: Line, actions: &[Action]) -> Option<String> {
    let told = |note: HandSet| {
        let letters: String = note.iter().map(Hand::letter).collect();
        let names: Vec<String> = note.iter().map(|hand| hand.to_string()).collect();
        format!("{letters} ({})", names.join(" or "))
    };
    // The cells that are left with the same hands stand together.
    let mut groups: Vec<(HandSet, Vec<Cell>)> = Vec::new();
    for (cell, note) in left_over(board, actions) {
        match groups.iter_mut().find(|(group, _)| *group == note) {
            Some((_, cells)) => cells.push(cell),
            None => groups.push((note, vec![cell])),
        }
    }
    if groups.is_empty() {
        return None;
    }
    if let [(note, cells)] = &groups[..] {
        if let [cell] = cells[..] {
            let note = told(*note);
            return Some(format!(
                "In the notes, write {note} for {}.",
                cell_name(cell)
            ));
        }
    }
    let parts: Vec<String> = groups
        .iter()
        .map(|(note, cells)| format!("{} in {}", told(*note), places(line, cells)))
        .collect();
    Some(format!(
        "In the notes of {}, write {}.",
        line_name(line),
        listed_apart(&parts)
    ))
}

/// The cells in which `actions` rule a hand out, with the hands that stay
/// possible there: those of the note on `board`, or all when the cell has
/// none, without the ones that are ruled out. A note that would hold no hand
/// then was wrong, and the cell starts from all of them again.
fn left_over(board: &Board, actions: &[Action]) -> Vec<(Cell, HandSet)> {
    let mut out: Vec<(Cell, HandSet)> = Vec::new();
    for action in actions {
        let Action::Eliminate { cell, hand } = *action else {
            continue;
        };
        match out.iter_mut().find(|(known, _)| *known == cell) {
            Some((_, hands)) => drop(hands.insert(hand)),
            None => out.push((cell, HandSet::only(hand))),
        }
    }
    for (cell, hands) in &mut out {
        let noted = board.note(*cell).difference(*hands);
        let all = HandSet::full(Hands::Three).difference(*hands);
        *hands = if noted.is_empty() { all } else { noted };
    }
    out
}
