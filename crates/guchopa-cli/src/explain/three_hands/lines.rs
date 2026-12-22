//! The reasons of a whole line of the three-hand game.
//!
//! `line-count` and `hand-fit` look at one hand in a line. Signs tie some of
//! its empty cells together into a *group*, which the solver calls a
//! [`Unit`]: the hand of one cell decides those of the others, so there are
//! three ways to fill it, one for each hand of its first cell. The text
//! first names the groups with their ways, then what is out from the start
//! and why, then what the count or the fits rule out, and last what is left.
//! An empty cell that no sign ties to its neighbours is told by itself.
//!
//! `line-fit` lists the ways to complete the line, after the hands that are
//! out there.

use std::cmp::Reverse;

use guchopa_core::{Cell, Hand, Line};
use guchopa_solver::logic::{Action, Excluded, Exclusion, Unit, UnitState, UnitStatus};

use super::exclusions::{self, Teller, by_likeness};
use super::{Scene, needs};
use crate::explain::words::{
    capitalised, cells_or, either, either_apart, group_places, letters, line_name, listed,
    listed_apart, noun, places, signs_at, the_cells,
};

#[cfg(test)]
mod tests;

/// The reason of a `line-count`: the line needs `hand` `need` times more, and
/// `cells` hold it already.
pub(super) fn line_count(
    scene: Scene<'_>,
    line: Line,
    hand: Hand,
    need: usize,
    cells: &[Cell],
    units: &[Unit],
) -> String {
    let mut text = opening(scene, line, hand, cells, units);
    for miscount in miscounts(units, need) {
        text += &format!(" {}", miscount.told(line, hand, need, units));
    }
    text + &left_over(line, units)
}

/// The reason of a `hand-fit`: like that of a `line-count`, with every way to
/// choose the cells for the hand in `fits`.
pub(super) fn hand_fit(
    scene: Scene<'_>,
    line: Line,
    hand: Hand,
    need: usize,
    cells: &[Cell],
    units: &[Unit],
    fits: &[Vec<Cell>],
) -> String {
    let mut text = opening(scene, line, hand, cells, units);
    let choices: Vec<String> = fits
        .iter()
        .map(|cells| format!("in {}", places(line, cells)))
        .collect();
    let needed = match need {
        1 => String::from("one"),
        need => need.to_string(),
    };
    let ways = match fits.len() {
        1 => String::from("one way"),
        count => format!("{count} ways"),
    };
    text += &format!(
        " The {} can take the {needed} {hand} that it needs in {ways} only: {}.",
        noun(line),
        either_apart(&choices)
    );
    text += &other_choices(line, hand, need, units, fits);
    for unit in units.iter().filter(|unit| unit.cells.len() > 1) {
        let refuted: Vec<&UnitState> = unit.states.iter().filter(|s| is_refuted(s)).collect();
        if !refuted.is_empty() {
            let none = match fits.len() {
                1 => "This way does not go",
                2 => "Neither of the two ways goes",
                _ => "None of these ways goes",
            };
            text += &format!(
                " {none} with {} in {}.",
                ways_or(&refuted),
                group_places(line, &unit.cells)
            );
        }
    }
    // A cell by itself has the hand or not.
    for (count, quantity) in [
        (
            1,
            [
                "This way has no",
                "Neither of the two ways has",
                "None of these ways has",
            ],
        ),
        (
            0,
            ["This way has", "Both ways have", "All of these ways have"],
        ),
    ] {
        let cells = lone_cells(units, |state| {
            usize::from(state.count) == count && is_refuted(state)
        });
        if !cells.is_empty() {
            let quantity = quantity[fits.len().clamp(1, 3) - 1];
            let cells = if count == 1 {
                cells_or(line, &cells)
            } else {
                places(line, &cells)
            };
            text += &format!(" {quantity} {hand} in {cells}.");
        }
    }
    text + &left_over(line, units)
}

/// The reason of a `line-fit`: the hands that are out in the line, and every
/// way to complete it without them.
pub(super) fn line_fit(
    scene: Scene<'_>,
    line: Line,
    completions: &[Vec<Hand>],
    excluded: &[Excluded],
    actions: &[Action],
) -> String {
    let outs = outs(scene, line, excluded);
    let mut rules: Vec<String> = Vec::new();
    let needed: Vec<String> = Hand::ALL
        .into_iter()
        .filter_map(|hand| {
            let cells = line.cells(scene.puzzle.size());
            let held = cells.filter(|&cell| scene.placed.get(cell) == Some(hand));
            let need = scene.quota().saturating_sub(held.count());
            (need > 0).then(|| format!("{need} more {hand}"))
        })
        .collect();
    rules.push(format!("the {} needs {}", noun(line), listed(&needed)));
    let is_empty = |cell| scene.placed.get(cell).is_none();
    rules.extend(signs_at(scene.puzzle, line, is_empty));
    rules.push(String::from("no three equal hands may stand in a row"));
    let rules = listed_apart(&rules);

    let name = line_name(line);
    let (start, uses, without) = if outs.is_empty() {
        (name, "", "")
    } else {
        let start = format!("{} With that, {name}", outs.trim_start());
        let without = "a hand that is out and without ";
        (start, "uses a hand that is out or ", without)
    };
    let direction = direction(line);
    let ways: Vec<String> = completions.iter().map(|hands| letters(hands)).collect();
    if let [way] = &ways[..] {
        return format!(
            "{start} can be completed in one way only, {direction}: {way}. \
             Every other way to fill the {} {uses}breaks a rule: {rules}.",
            noun(line)
        );
    }
    let places = |action: &Action| matches!(action, Action::Place { .. });
    let same = "that holds the same hand in all of them is certain";
    let none = "a hand that a cell holds in none of them is out there";
    let follows = match (actions.iter().any(places), actions.iter().all(places)) {
        (true, true) => format!("A cell {same}"),
        (true, false) => format!("A cell {same}, and {none}"),
        (false, _) => capitalised(none),
    };
    format!(
        "{start} can be completed in {} ways, {direction}: {}. These are all the ways to \
         fill the {} without {without}breaking a rule: {rules}. {follows}.",
        ways.len(),
        listed(&ways),
        noun(line)
    )
}

/// What a `line-count` and a `hand-fit` start with: how often the line needs
/// the hand, the groups of cells with the ways to fill them, and what is out
/// from the start.
fn opening(scene: Scene<'_>, line: Line, hand: Hand, cells: &[Cell], units: &[Unit]) -> String {
    let mut text = needs(scene, line, hand, cells.len());
    let tied = units.iter().filter(|unit| unit.cells.len() > 1);
    for (index, unit) in tied.enumerate() {
        let signs = match unit.cells.len() {
            2 => "A sign ties",
            _ => "Signs tie",
        };
        let direction = match index {
            0 => format!("{} ", direction(line)),
            _ => String::new(),
        };
        let ways: Vec<&UnitState> = unit.states.iter().collect();
        text += &format!(
            " {signs} the empty cells in {} together: {direction}they are {}.",
            group_places(line, &unit.cells),
            ways_or(&ways)
        );
    }

    let mut dead: Vec<(&Unit, &UnitState, Excluded)> = Vec::new();
    for unit in units {
        for state in &unit.states {
            if let UnitStatus::Dead(excluded) = &state.status {
                dead.push((unit, state, inside(unit, excluded)));
            }
        }
    }
    let mut out = Teller::new(scene, line, true);
    for group in by_likeness(dead, |(_, _, excluded)| excluded) {
        let excluded: Vec<&Excluded> = group.iter().map(|(_, _, excluded)| excluded).collect();
        out.tell(&excluded);
        // With a hand of one of its cells, a whole way of a group falls.
        let falls: Vec<String> = group
            .chunk_by(|one, other| std::ptr::eq(one.0, other.0))
            .filter(|ways| ways[0].0.cells.len() > 1)
            .map(|ways| {
                let hands: Vec<String> = ways.iter().map(|way| letters(&way.1.hands)).collect();
                let places = group_places(line, &ways[0].0.cells);
                format!("{} in {places}", listed(&hands))
            })
            .collect();
        if !falls.is_empty() {
            out.add(&format!("That rules out {}.", listed_apart(&falls)));
        }
    }
    text + &out.text()
}

/// Why a way to fill `unit` is out, told of the cell where it goes wrong. The
/// certificate of the first cell can lead through the signs of the group,
/// which the ways follow already, so it starts where it leaves them.
fn inside(unit: &Unit, excluded: &Excluded) -> Excluded {
    let mut at = excluded.clone();
    while let Exclusion::Linked { via, hand, why, .. } = &at.why {
        if !unit.cells.contains(via) {
            break;
        }
        at = Excluded {
            cell: *via,
            hand: *hand,
            why: (**why).clone(),
        };
    }
    at
}

/// The hands that are out in a line, each with its certificate, as sentences
/// with a space in front of each, the first of which names the line. A hand
/// that the certificate of another one shows to be out on its way is told with
/// that one.
fn outs(scene: Scene<'_>, line: Line, excluded: &[Excluded]) -> String {
    let key = |excluded: &Excluded| (excluded.cell, excluded.hand);
    let groups = by_likeness(excluded.iter().collect(), |excluded| excluded);
    let (shared, single): (Vec<_>, Vec<_>) = groups.into_iter().partition(|group| group.len() > 1);
    let mut told: Vec<(Cell, Hand)> = shared.iter().flatten().map(|item| key(item)).collect();
    // The ones that look furthest show the most.
    let mut single = single.concat();
    single.sort_by_key(|item| Reverse(item.why.reach()));
    let mut alone: Vec<(&Excluded, Vec<(Cell, Hand)>)> = Vec::new();
    for item in single {
        if told.contains(&key(item)) {
            continue;
        }
        told.push(key(item));
        let mut also = exclusions::on_the_way(item);
        also.retain(|shown| {
            !told.contains(shown) && excluded.iter().any(|other| key(other) == *shown)
        });
        told.extend(&also);
        alone.push((item, also));
    }
    // The ones that need no look through a sign are told first.
    alone.sort_by_key(|(item, _)| (item.why.reach(), line.position(item.cell)));

    let mut out = Teller::new(scene, line, false);
    for group in &shared {
        out.tell(group);
    }
    for (item, also) in alone {
        out.tell(&[item]);
        // The cells that lose the same hand stand together.
        let mut hands: Vec<(Hand, Vec<Cell>)> = Vec::new();
        for (cell, hand) in also {
            match hands.iter_mut().find(|(known, _)| *known == hand) {
                Some((_, cells)) => cells.push(cell),
                None => hands.push((hand, vec![cell])),
            }
        }
        let told = |(hand, mut cells): (Hand, Vec<Cell>)| {
            cells.sort_by_key(|&cell| line.position(cell));
            format!("{hand} for {}", the_cells(line, &cells))
        };
        let parts: Vec<String> = hands.into_iter().map(told).collect();
        if !parts.is_empty() {
            out.add(&format!("That also rules out {}.", listed_apart(&parts)));
        }
    }
    out.text()
}

/// A way to fill cells of a line that a count rules out, or several that it
/// rules out in the same words.
struct Miscount {
    /// The numbers of the units.
    units: Vec<usize>,
    /// The ways of a group of cells, or nothing for cells by themselves,
    /// which hold the hand or not.
    ways: Vec<Vec<Hand>>,
    /// How many cells of one unit hold the hand.
    count: usize,
    /// Whether the line would get too many, and not too few.
    excess: bool,
}

/// What the count rules out, in the order of the units.
fn miscounts(units: &[Unit], need: usize) -> Vec<Miscount> {
    let least: usize = units.iter().map(|unit| bounds(unit).0).sum();
    let mut out: Vec<Miscount> = Vec::new();
    for (index, unit) in units.iter().enumerate() {
        let alone = unit.cells.len() == 1;
        for state in unit.states.iter().filter(|state| is_refuted(state)) {
            let count = usize::from(state.count);
            let excess = count + least - bounds(unit).0 > need;
            let same = out.iter_mut().find(|known| {
                let is_alone = known.ways.is_empty();
                known.count == count && is_alone == alone && (alone || known.units == [index])
            });
            match same {
                Some(known) if alone => {
                    if !known.units.contains(&index) {
                        known.units.push(index);
                    }
                }
                Some(known) => known.ways.push(state.hands.clone()),
                None => out.push(Miscount {
                    units: vec![index],
                    ways: if alone {
                        vec![]
                    } else {
                        vec![state.hands.clone()]
                    },
                    count,
                    excess,
                }),
            }
        }
    }
    out
}

impl Miscount {
    /// The sentence that counts: what the way brings, what the other empty
    /// cells bring at least or at most, and how that misses the need.
    fn told(&self, line: Line, hand: Hand, need: usize, units: &[Unit]) -> String {
        let cells: Vec<Cell> = self
            .units
            .iter()
            .flat_map(|&index| units[index].cells.iter().copied())
            .collect();
        // Several cells that each lack the hand: it is enough that one does.
        let several = self.ways.is_empty() && self.count == 0 && cells.len() > 1;
        let subject = if !self.ways.is_empty() {
            let ways: Vec<String> = self.ways.iter().map(|hands| letters(hands)).collect();
            format!("With {} in {}", either(&ways), group_places(line, &cells))
        } else if self.count > 0 {
            format!("With {hand} in {}", cells_or(line, &cells))
        } else if several {
            format!("With no {hand} in one of {}", the_cells(line, &cells))
        } else {
            format!("With no {hand} in {}", places(line, &cells))
        };

        let mut parts: Vec<String> = Vec::new();
        if !several {
            parts.push(match self.count {
                0 => String::from("none there"),
                count => format!("{count} there"),
            });
        }
        let mut sum = self.count;
        // Cells by themselves that bring as much stand together.
        let mut alone: [Vec<Cell>; 2] = [vec![], vec![]];
        for (index, unit) in units.iter().enumerate() {
            let (least, most) = bounds(unit);
            let brings = if self.excess { least } else { most };
            if self.units.contains(&index) || brings == 0 {
                continue;
            }
            sum += brings;
            let exact = least == most;
            if let [cell] = unit.cells[..] {
                alone[usize::from(exact)].push(cell);
            } else {
                let places = group_places(line, &unit.cells);
                parts.push(format!("{}{brings} in {places}", self.bound(exact)));
            }
        }
        for (exact, cells) in [(true, &alone[1]), (false, &alone[0])] {
            let each = if cells.len() > 1 { "each of " } else { "" };
            if !cells.is_empty() {
                let places = places(line, cells);
                parts.push(format!("{}1 in {each}{places}", self.bound(exact)));
            }
        }
        if several {
            let others = cells.len() - 1;
            sum += others;
            parts.push(match (parts.is_empty(), others) {
                (true, 1) => String::from("the other one"),
                (true, _) => format!("the other {others}"),
                (false, 1) => String::from("1 in the other"),
                (false, _) => String::from("1 in each of the others"),
            });
        }

        let noun = noun(line);
        if sum == 0 {
            return format!("{subject}, the {noun} would get no more {hand}, but it needs {need}.");
        }
        let (bound, only) = if self.excess {
            ("at least", "only ")
        } else {
            ("at most", "")
        };
        let more = if sum == 1 { "cell" } else { "cells" };
        let parts = match parts.len() {
            1 if !several => String::new(),
            1 | 2 => format!(", {}", listed(&parts)),
            _ => format!(", {}", listed_apart(&parts)),
        };
        format!(
            "{subject}, the {noun} would get {hand} in {bound} {sum} more {more}{parts}, but it \
             needs {only}{need}."
        )
    }

    /// The word before a number of cells that bring the hand.
    fn bound(&self, exact: bool) -> &'static str {
        match (exact, self.excess) {
            (true, _) => "",
            (false, true) => "at least ",
            (false, false) => "at most ",
        }
    }
}

/// What is wrong with the choices of cells for `hand` that are no fits, as a
/// sentence with a space in front of it, or nothing where every choice is one.
/// Each of them has one of the faults that the sentence names. Three in a row is
/// only told where it is all that is wrong.
fn other_choices(
    line: Line,
    hand: Hand,
    need: usize,
    units: &[Unit],
    fits: &[Vec<Cell>],
) -> String {
    let empty: Vec<Cell> = units.iter().flat_map(|unit| unit.cells.clone()).collect();
    let agrees = |chosen: &[Cell], unit: &Unit| {
        live(unit).any(|state| {
            let mut cells = unit.cells.iter().zip(&state.hands);
            cells.all(|(cell, &other)| chosen.contains(cell) == (other == hand))
        })
    };
    let (mut takes, mut lacks, mut three) = (false, false, false);
    let mut groups: Vec<bool> = vec![false; units.len()];
    for bits in (0_u32..1 << empty.len()).filter(|bits| bits.count_ones() as usize == need) {
        let chosen = (0..empty.len()).filter(|at| bits >> at & 1 != 0);
        let chosen: Vec<Cell> = chosen.map(|at| empty[at]).collect();
        if fits.contains(&chosen) {
            continue;
        }
        let mut only_three = true;
        for (index, unit) in units.iter().enumerate() {
            if agrees(&chosen, unit) {
                continue;
            }
            only_three = false;
            match unit.cells[..] {
                [cell] if chosen.contains(&cell) => takes = true,
                [_] => lacks = true,
                _ => groups[index] = true,
            }
        }
        three |= only_three;
    }

    let mut faults = Vec::new();
    if takes {
        faults.push(format!("takes a cell that cannot be {hand}"));
    }
    if lacks {
        faults.push(format!("leaves out a cell that can only be {hand}"));
    }
    let groups: Vec<String> = units
        .iter()
        .zip(groups)
        .filter(|(_, breaks)| *breaks)
        .map(|(unit, _)| format!("in {}", group_places(line, &unit.cells)))
        .collect();
    if !groups.is_empty() {
        if faults.is_empty() && !three {
            let places = listed(&groups);
            return format!(" No other choice goes with what is left {places}.");
        }
        let places = either(&groups);
        faults.push(format!("does not go with what is left {places}"));
    }
    if three {
        faults.push(String::from("makes three in a row"));
    }
    if faults.is_empty() {
        return String::new();
    }
    format!(" Every other choice {}.", either_apart(&faults))
}

/// What is left for the cells for which the step rules something out, as
/// sentences with a space in front of each. A cell by itself needs none when
/// it takes the hand that is counted or when two hands are left for it: the
/// end of the hint says it in the same words.
fn left_over(line: Line, units: &[Unit]) -> String {
    let mut text = String::new();
    for unit in units.iter().filter(|unit| unit.cells.len() > 1) {
        if unit.states.iter().any(is_refuted) {
            let kept: Vec<&UnitState> = unit.states.iter().filter(|s| is_kept(s)).collect();
            let only = if kept.len() == 1 { "only " } else { "" };
            let places = group_places(line, &unit.cells);
            text += &format!(" That leaves {only}{} in {places}.", ways_or(&kept));
        }
    }
    for hand in Hand::ALL {
        let cells: Vec<Cell> = units
            .iter()
            .filter(|unit| unit.cells.len() == 1 && unit.states.iter().any(is_refuted))
            .filter(|unit| {
                let mut kept = unit.states.iter().filter(|state| is_kept(state));
                let last = kept.next().filter(|_| kept.next().is_none());
                last.is_some_and(|state| state.count == 0 && state.hands == [hand])
            })
            .map(|unit| unit.cells[0])
            .collect();
        if !cells.is_empty() {
            text += &format!(" That leaves only {hand} for {}.", the_cells(line, &cells));
        }
    }
    text
}

fn is_refuted(state: &UnitState) -> bool {
    state.status == UnitStatus::Refuted
}

fn is_kept(state: &UnitState) -> bool {
    state.status == UnitStatus::Kept
}

/// The ways to fill `unit` that were possible before the step.
fn live(unit: &Unit) -> impl Iterator<Item = &UnitState> {
    let is_live = |state: &&UnitState| !matches!(state.status, UnitStatus::Dead(_));
    unit.states.iter().filter(is_live)
}

/// In how many cells `unit` holds the hand at least and at most.
fn bounds(unit: &Unit) -> (usize, usize) {
    let counts = || live(unit).map(|state| usize::from(state.count));
    (counts().min().unwrap_or(0), counts().max().unwrap_or(0))
}

/// The cells that are no part of a group and have a state for which `wanted`
/// holds.
fn lone_cells(units: &[Unit], wanted: impl Fn(&UnitState) -> bool) -> Vec<Cell> {
    units
        .iter()
        .filter(|unit| unit.cells.len() == 1 && unit.states.iter().any(&wanted))
        .map(|unit| unit.cells[0])
        .collect()
}

/// Ways to fill the cells of a group: `R P S, P S R or S R P`.
fn ways_or(states: &[&UnitState]) -> String {
    let ways: Vec<String> = states.iter().map(|state| letters(&state.hands)).collect();
    either(&ways)
}

/// How the hands of `line` are read when they stand as letters.
fn direction(line: Line) -> &'static str {
    match line {
        Line::Row(_) => "from left to right",
        Line::Col(_) => "from top to bottom",
    }
}
