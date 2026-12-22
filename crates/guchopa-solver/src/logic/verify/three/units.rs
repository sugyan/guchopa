//! What the reader knows of the empty cells of a line as a whole: the units
//! with their states, which of these a hand refutes, the fits of a hand and
//! the completions of the line.
//!
//! Everything is found by looking at the cells one by one and by trying out
//! one possibility after the other.

use guchopa_core::{Hand, Hands};

use super::super::{View, place};
use super::Known;
use crate::logic::step::{Action, Unit, UnitState, UnitStatus};

/// A unit as the signs of the puzzle make it.
pub(super) struct Run {
    /// The positions of its cells.
    pub(super) positions: Vec<usize>,
    /// The hands of these cells in each of the three states.
    pub(super) states: [Vec<Hand>; 3],
}

/// One truth value for every state of every unit of a line.
pub(super) type PerState = Vec<[bool; 3]>;

impl Run {
    /// The positions of the cells that hold `hand` in the state `state`.
    fn holding(&self, state: usize, hand: Hand) -> Vec<usize> {
        let hands = self.positions.iter().zip(&self.states[state]);
        hands
            .filter(|&(_, &held)| held == hand)
            .map(|(&pos, _)| pos)
            .collect()
    }

    /// The part of `positions` that lies in the unit.
    fn part(&self, positions: &[usize]) -> Vec<usize> {
        let inside = |pos: &&usize| self.positions.contains(*pos);
        positions.iter().filter(inside).copied().collect()
    }
}

impl Known<'_> {
    /// The units of the line, from its first cell on. A cell joins the unit
    /// of the cell before it when both are empty and the sign between them
    /// leaves one hand for it.
    pub(super) fn runs(&self, view: &View) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        for pos in view.open() {
            let last = runs.last_mut();
            let joined = last.filter(|run| pos > 0 && run.positions.last() == Some(&(pos - 1)));
            let follows = joined.and_then(|run| {
                let before = view.cell(pos - 1);
                let next = |state: &Vec<Hand>| {
                    let hand = *state.last().expect("a unit has a cell");
                    self.forced(view.edge(pos - 1), before, hand).ok()
                };
                let hands: Option<Vec<Hand>> = run.states.iter().map(next).collect();
                hands.map(|hands| (run, hands))
            });
            match follows {
                Some((run, hands)) => {
                    run.positions.push(pos);
                    for (state, hand) in run.states.iter_mut().zip(hands) {
                        state.push(hand);
                    }
                }
                None => runs.push(Run {
                    positions: vec![pos],
                    states: Hand::ALL.map(|hand| vec![hand]),
                }),
            }
        }
        runs
    }
}

/// The states among the live ones that the count of `hand` refutes: with
/// what the other units hold at least the line has the hand more than `need`
/// times, or with what they hold at most fewer times.
pub(super) fn refuted_by_count(runs: &[Run], live: &PerState, hand: Hand, need: usize) -> PerState {
    let counts = |index: usize| -> Vec<usize> {
        let states = (0..3).filter(|&state| live[index][state]);
        states
            .map(|state| runs[index].holding(state, hand).len())
            .collect()
    };
    let others = |index: usize| (0..runs.len()).filter(move |&other| other != index);
    let refutes = |index: usize, state: usize| {
        let count = runs[index].holding(state, hand).len();
        let least: usize = others(index)
            .filter_map(|x| counts(x).into_iter().min())
            .sum();
        let most: usize = others(index)
            .filter_map(|x| counts(x).into_iter().max())
            .sum();
        count + least > need || count + most < need
    };
    (0..runs.len())
        .map(|index| [0, 1, 2].map(|state| live[index][state] && refutes(index, state)))
        .collect()
}

/// The fits of `hand` in the line, in lexicographic order: every choice of
/// `need` empty cells is tried. Inside each unit it has to be the cells that
/// hold the hand in one of the live states, and with the placed cells it
/// makes no three in a row.
pub(super) fn fits(
    view: &View,
    runs: &[Run],
    live: &PerState,
    hand: Hand,
    need: usize,
) -> Vec<Vec<usize>> {
    // For every unit the parts that a fit may have in it.
    let parts = |(run, live): (&Run, &[bool; 3])| -> Vec<Vec<usize>> {
        let states = (0..3).filter(|&state| live[state]);
        states.map(|state| run.holding(state, hand)).collect()
    };
    let allowed: Vec<Vec<Vec<usize>>> = runs.iter().zip(live).map(parts).collect();
    let mut found = choices(&view.open(), need);
    found.retain(|chosen| {
        let holds = |pos: usize| view.cells[pos] == Some(hand) || chosen.contains(&pos);
        let mut units = runs.iter().zip(&allowed);
        !(2..view.len()).any(|pos| holds(pos - 2) && holds(pos - 1) && holds(pos))
            && units.all(|(run, allowed)| allowed.contains(&run.part(chosen)))
    });
    found
}

/// Every way to choose `count` of `positions`, in lexicographic order.
fn choices(positions: &[usize], count: usize) -> Vec<Vec<usize>> {
    if count == 0 {
        return vec![vec![]];
    }
    let mut found = Vec::new();
    for (index, &first) in positions.iter().enumerate() {
        for mut rest in choices(&positions[index + 1..], count - 1) {
            rest.insert(0, first);
            found.push(rest);
        }
    }
    found
}

/// The states among the live ones that agree with none of `fits`, which are
/// about `hand`.
pub(super) fn refuted_by_fits(
    runs: &[Run],
    live: &PerState,
    hand: Hand,
    fits: &[Vec<usize>],
) -> PerState {
    let refutes = |run: &Run, state: usize| {
        let part = run.holding(state, hand);
        !fits.iter().any(|fit| run.part(fit) == part)
    };
    runs.iter()
        .zip(live)
        .map(|(run, live)| [0, 1, 2].map(|state| live[state] && refutes(run, state)))
        .collect()
}

/// What follows when the states `refuted` are impossible beside those that
/// are not live, unit by unit and in each by the position of the cell. An
/// error when a unit would have no state left.
pub(super) fn unit_actions(
    view: &View,
    runs: &[Run],
    live: &PerState,
    refuted: &PerState,
) -> Result<Vec<Action>, String> {
    let mut actions = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let of = |wanted: bool| -> Vec<usize> {
            let states = (0..3).filter(|&state| live[index][state]);
            states
                .filter(|&state| refuted[index][state] == wanted)
                .collect()
        };
        let (gone, left) = (of(true), of(false));
        if gone.is_empty() {
            continue;
        }
        let cells = |state: usize| run.positions.iter().zip(&run.states[state]);
        match left[..] {
            [] => return Err(format!("no state is left for the unit {index}")),
            [only] => {
                actions.extend(cells(only).map(|(&pos, &hand)| place(view.cell(pos), hand)));
            }
            _ => {
                // Two of three states are left, so one is refuted.
                let lost = cells(gone[0]).map(|(&pos, &hand)| Action::Eliminate {
                    cell: view.cell(pos),
                    hand,
                });
                actions.extend(lost);
            }
        }
    }
    Ok(actions)
}

/// The unit `run` as a reason about `hand` writes it, with the status of each
/// of its states.
pub(super) fn written(view: &View, run: &Run, hand: Hand, status: [UnitStatus; 3]) -> Unit {
    let mut status = status.into_iter();
    Unit {
        cells: run.positions.iter().map(|&pos| view.cell(pos)).collect(),
        states: [0, 1, 2].map(|state| UnitState {
            hands: run.states[state].clone(),
            count: u8::try_from(run.holding(state, hand).len()).expect("a line is short"),
            status: status.next().expect("a unit has three states"),
        }),
    }
}

/// The ways to fill the line that keep its placed cells, give no empty cell
/// a hand that `excluded` lists for its position, and keep every rule inside
/// the line, in lexicographic order. The line is filled from its first cell
/// on. No more than `most` are returned.
pub(super) fn completions(view: &View, excluded: &[Vec<Hand>], most: usize) -> Vec<Vec<Hand>> {
    fn extend(
        view: &View,
        excluded: &[Vec<Hand>],
        most: usize,
        filled: &mut Vec<Hand>,
        found: &mut Vec<Vec<Hand>>,
    ) {
        if found.len() == most {
            return;
        }
        let pos = filled.len();
        if pos == view.len() {
            found.push(filled.clone());
            return;
        }
        for hand in Hand::ALL {
            let allowed = match view.cells[pos] {
                Some(held) => held == hand,
                None => !excluded[pos].contains(&hand),
            };
            let count = filled.iter().filter(|&&held| held == hand).count();
            let third = pos >= 2 && filled[pos - 2] == hand && filled[pos - 1] == hand;
            let sign = pos.checked_sub(1).and_then(|slot| view.signs[slot]);
            let kept = sign.is_none_or(|sign| sign.allows(filled[pos - 1], hand, Hands::Three));
            if allowed && count < view.quota() && !third && kept {
                filled.push(hand);
                extend(view, excluded, most, filled, found);
                filled.pop();
            }
        }
    }
    let mut found = Vec::new();
    extend(view, excluded, most, &mut Vec::new(), &mut found);
    found
}

/// What the completions of a line, of which there is at least one, say about
/// its empty cells, by the position of the cell: a cell that holds the same
/// hand in all of them takes it, and any other loses the hands that it holds
/// in none of them and that `excluded` does not list, in ascending order.
pub(super) fn fit_actions(
    view: &View,
    excluded: &[Vec<Hand>],
    completions: &[Vec<Hand>],
) -> Vec<Action> {
    let mut actions = Vec::new();
    for pos in view.open() {
        let cell = view.cell(pos);
        let first = completions[0][pos];
        if completions.iter().all(|hands| hands[pos] == first) {
            actions.push(place(cell, first));
            continue;
        }
        for hand in Hand::ALL {
            let held = completions.iter().any(|hands| hands[pos] == hand);
            if !held && !excluded[pos].contains(&hand) {
                actions.push(Action::Eliminate { cell, hand });
            }
        }
    }
    actions
}
