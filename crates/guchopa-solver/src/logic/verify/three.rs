//! The reader for the three-hand game: the certificates for the hands that
//! an empty cell cannot hold, and the reasons that are made of them. The
//! documentation of the module above says what each has to show.

use guchopa_core::{Cell, Edge, Grid, Hand, Hands, Puzzle, Sign};

use super::{View, at, between, letters, place};
use crate::logic::step::{Action, Excluded, Exclusion, Reason, Step, Technique, Unit, UnitStatus};
use crate::logic::{LogicConfig, Marks};
use units::{PerState, Run};

mod chain;
pub(super) mod definition;
mod units;

/// What is known about a board.
#[derive(Clone, Copy)]
pub(super) struct Known<'a> {
    puzzle: &'a Puzzle,
    placed: &'a Grid,
    marks: &'a Marks,
}

/// The units of a line as a reason lists them.
struct Listed {
    runs: Vec<Run>,
    /// The states that the reason does not call dead.
    live: PerState,
    /// The states that it calls refuted.
    refuted: PerState,
}

/// What follows from a reason.
struct Conclusion {
    /// The actions, in the order in which the step has to list them.
    actions: Vec<Action>,
    /// The largest reach of a certificate in the reason, or 0 without one.
    reach: usize,
}

/// Checks a step, as [`verify_step_with_marks`](super::verify_step_with_marks)
/// says.
pub(super) fn verify_step(
    known: Known<'_>,
    step: &Step,
    config: &LogicConfig,
) -> Result<(), String> {
    let conclusion = known.conclude(&step.reason)?;
    let technique = match (&step.reason, conclusion.reach) {
        (Reason::LastHand { .. }, 0) => Technique::LastHand,
        (Reason::LastHand { .. }, 1) => Technique::LinkedLastHand,
        (Reason::LastHand { .. }, _) => Technique::ChainedLastHand,
        (Reason::LastPlace { .. }, 0) => Technique::LastPlace,
        (Reason::LastPlace { .. }, 1) => Technique::LinkedLastPlace,
        (Reason::LastPlace { .. }, _) => Technique::ChainedLastPlace,
        (Reason::LineCount { .. }, _) => Technique::LineCount,
        (Reason::HandFit { fits, .. }, _) => {
            check_length("fits", fits.len(), config.max_fits)?;
            Technique::HandFit
        }
        (Reason::LineFit { completions, .. }, _) => {
            if completions.len() <= usize::from(config.max_completions) {
                Technique::LineFit
            } else {
                let most = config.max_completions.max(config.max_long_completions);
                check_length("completions", completions.len(), most)?;
                Technique::LongLineFit
            }
        }
        (
            Reason::WhatIf {
                chain,
                contradiction,
                ..
            },
            _,
        ) => {
            let length = chain::length(chain, contradiction);
            match config.long_chain {
                _ if length <= usize::from(config.short_chain) => Technique::WhatIfShort,
                Some(limit) if length > usize::from(limit) => {
                    return Err(format!(
                        "the what-if has the length {length}, more than the {limit} that a step \
                         may have"
                    ));
                }
                _ => Technique::WhatIfLong,
            }
        }
        // No other reason passes `conclude`.
        _ => Technique::Sign,
    };
    if step.technique != technique {
        return Err(format!(
            "the step names the technique {}, but its reason is one of {technique}",
            step.technique
        ));
    }
    if technique.difficulty() > config.max_tier {
        return Err(format!(
            "the technique {technique} is {}, above the tier {} of the solver",
            technique.difficulty(),
            config.max_tier
        ));
    }
    agree(&step.actions, &conclusion.actions)
}

/// Checks a reason, as
/// [`verify_reason_with_marks`](super::verify_reason_with_marks) says.
pub(super) fn verify_reason(
    known: Known<'_>,
    actions: &[Action],
    reason: &Reason,
) -> Result<(), String> {
    agree(actions, &known.conclude(reason)?.actions)
}

/// Checks that a list of a reason, which is about `what`, has no more
/// entries than the configuration allows.
fn check_length(what: &str, length: usize, most: u8) -> Result<(), String> {
    if length > usize::from(most) {
        return Err(format!(
            "the reason lists {length} {what}, more than the {most} that a step may list"
        ));
    }
    Ok(())
}

/// Checks that `actions` are the ones that `follow`: all of them, no other,
/// and in the same order.
fn agree(actions: &[Action], follow: &[Action]) -> Result<(), String> {
    if let Some(stray) = actions.iter().find(|action| !follow.contains(action)) {
        return Err(format!(
            "the action {} does not follow from the reason",
            told(*stray)
        ));
    }
    if let Some(missing) = follow.iter().find(|action| !actions.contains(action)) {
        return Err(format!(
            "the action {} follows from the reason and is missing",
            told(*missing)
        ));
    }
    if actions != follow {
        return Err("the actions are not listed once each and in their order".to_owned());
    }
    Ok(())
}

impl<'a> Known<'a> {
    /// The board of `puzzle` with the cells of `placed` and the marks of
    /// the earlier steps.
    pub(super) fn new(
        puzzle: &'a Puzzle,
        placed: &'a Grid,
        marks: &'a Marks,
    ) -> Result<Known<'a>, String> {
        if placed.size() != puzzle.size() || marks.size() != puzzle.size() {
            return Err("the board or its marks and the puzzle differ in size".to_owned());
        }
        Ok(Known {
            puzzle,
            placed,
            marks,
        })
    }

    /// Checks `reason` as a certificate and returns what follows from it.
    fn conclude(&self, reason: &Reason) -> Result<Conclusion, String> {
        match reason {
            Reason::Sign {
                edge,
                sign,
                from,
                hand,
            } => {
                let to = self.other_end(*edge, *from)?;
                if self.puzzle.signs().get(*edge) != Some(*sign) {
                    return Err(format!(
                        "the edge {} does not carry the sign {sign}",
                        between(*edge)
                    ));
                }
                self.holds(*from, *hand)?;
                self.is_empty(to)?;
                Ok(Conclusion {
                    actions: vec![place(to, self.forced(*edge, *from, *hand)?)],
                    reach: 0,
                })
            }
            Reason::LastHand {
                cell,
                hand,
                excluded,
            } => {
                self.is_empty(*cell)?;
                let others = Hand::ALL.into_iter().filter(|other| other != hand);
                let mut reach = 0;
                for (entry, other) in excluded.iter().zip(others) {
                    if (entry.cell, entry.hand) != (*cell, other) {
                        return Err(format!(
                            "the reason rules out {} in {} where {other} in {} is due",
                            entry.hand,
                            at(entry.cell),
                            at(*cell)
                        ));
                    }
                    reach = reach.max(self.excludes(entry)?);
                }
                Ok(Conclusion {
                    actions: vec![place(*cell, *hand)],
                    reach,
                })
            }
            Reason::LastPlace {
                line,
                hand,
                cells,
                blocked,
            } => {
                let view = View::read(self.puzzle, self.placed, *line)?;
                view.counted(*hand, cells)?;
                if cells.len() >= view.quota() {
                    return Err(format!(
                        "the line holds {hand} {} times and needs no more of them",
                        cells.len()
                    ));
                }
                let (taking, reach) = self.left_for(&view, *hand, blocked)?;
                if cells.len() + taking.len() != view.quota() {
                    return Err(format!(
                        "the line holds {hand} {} times and has {} cells left for it, which is \
                         not its quota of {}",
                        cells.len(),
                        taking.len(),
                        view.quota()
                    ));
                }
                let actions = taking.into_iter().map(|pos| place(view.cell(pos), *hand));
                Ok(Conclusion {
                    actions: actions.collect(),
                    reach,
                })
            }
            Reason::LineCount {
                line,
                hand,
                need,
                cells,
                units,
            } => {
                let view = View::read(self.puzzle, self.placed, *line)?;
                let need = lacking(&view, *hand, *need, cells)?;
                let listed = self.listed(&view, *hand, units)?;
                let refuted = units::refuted_by_count(&listed.runs, &listed.live, *hand, need);
                listed.conclude(&view, &refuted)
            }
            Reason::HandFit {
                line,
                hand,
                need,
                cells,
                units,
                fits,
            } => {
                let view = View::read(self.puzzle, self.placed, *line)?;
                let need = lacking(&view, *hand, *need, cells)?;
                let listed = self.listed(&view, *hand, units)?;
                let all = units::fits(&view, &listed.runs, &listed.live, *hand, need);
                let told: Vec<Vec<Cell>> = all
                    .iter()
                    .map(|fit| fit.iter().map(|&pos| view.cell(pos)).collect())
                    .collect();
                if let Some(missing) = told.iter().find(|fit| !fits.contains(fit)) {
                    let cells: Vec<String> = missing.iter().map(|&cell| at(cell)).collect();
                    return Err(format!("the fit {} is missing", cells.join(" ")));
                }
                if *fits != told {
                    return Err(format!(
                        "the fits are not the {} of the line, once each and in their order",
                        told.len()
                    ));
                }
                if fits.is_empty() {
                    return Err(format!("the line has no fit for {hand}"));
                }
                let refuted = units::refuted_by_fits(&listed.runs, &listed.live, *hand, &all);
                listed.conclude(&view, &refuted)
            }
            Reason::LineFit {
                line,
                total,
                completions,
                excluded,
            } => {
                let view = View::read(self.puzzle, self.placed, *line)?;
                let mut lost = vec![Vec::new(); view.len()];
                let mut last = None;
                for entry in excluded {
                    let pos = view.position(entry.cell)?;
                    self.excludes(entry)?;
                    let place = (pos, entry.hand.index());
                    if last.is_some_and(|last| last >= place) {
                        return Err(
                            "the excluded hands are not in the order of the cells and the hands"
                                .to_owned(),
                        );
                    }
                    last = Some(place);
                    lost[pos].push(entry.hand);
                }
                // One more than the reason lists is enough to refuse it.
                let all = units::completions(&view, &lost, completions.len() + 1);
                if let Some(missing) = all.iter().find(|found| !completions.contains(found)) {
                    return Err(format!(
                        "the completion {} of the line is missing",
                        letters(missing)
                    ));
                }
                if *completions != all {
                    return Err(format!(
                        "the completions are not the {} of the line, once each and in their order",
                        all.len()
                    ));
                }
                if usize::from(*total) != all.len() {
                    return Err(format!(
                        "the line has {} completions, not {total}",
                        all.len()
                    ));
                }
                if all.is_empty() {
                    return Err("the line has no completion".to_owned());
                }
                conclusion(units::fit_actions(&view, &lost, &all))
            }
            Reason::WhatIf {
                cell,
                assumed,
                chain,
                contradiction,
            } => {
                self.refutes(*cell, *assumed, chain, contradiction)?;
                let (cell, hand) = (*cell, *assumed);
                conclusion(vec![Action::Eliminate { cell, hand }])
            }
            _ => Err("the reason is no reason of the three-hand game".to_owned()),
        }
    }

    /// Reads `blocked`, the empty cells of the line that a reason names
    /// because they cannot hold `hand`, each with its certificate and in the
    /// order of their positions. Returns the positions of the other empty
    /// cells and the largest reach of a certificate, or 0 without one.
    fn left_for(
        &self,
        view: &View,
        hand: Hand,
        blocked: &[Excluded],
    ) -> Result<(Vec<usize>, usize), String> {
        let mut left = view.open();
        let mut last = None;
        let mut reach = 0;
        for entry in blocked {
            let pos = view.position(entry.cell)?;
            if entry.hand != hand {
                return Err(format!(
                    "the entry of the cell {} is about {}, not {hand}",
                    at(entry.cell),
                    entry.hand
                ));
            }
            if last.is_some_and(|last| last >= pos) {
                return Err("the blocked cells are not in the order of their positions".to_owned());
            }
            last = Some(pos);
            reach = reach.max(self.excludes(entry)?);
            left.retain(|&free| free != pos);
        }
        Ok((left, reach))
    }

    /// Reads `units`, which a reason about `hand` lists for the line: they
    /// are all units of the line in the order of their positions, their
    /// states have the hands and the counts that the signs give them, and
    /// every state that is called dead has a certificate against one of its
    /// hands. Every unit needs a state that is not dead.
    fn listed(&self, view: &View, hand: Hand, units: &[Unit]) -> Result<Listed, String> {
        let runs = self.runs(view);
        if runs.is_empty() {
            return Err("the line has no empty cell".to_owned());
        }
        if units.len() != runs.len() {
            return Err(format!(
                "the line has {} units, and the reason lists {}",
                runs.len(),
                units.len()
            ));
        }
        let mut live = Vec::new();
        let mut refuted = Vec::new();
        for (index, (unit, run)) in units.iter().zip(&runs).enumerate() {
            let right = units::written(view, run, hand, [const { UnitStatus::Kept }; 3]);
            if unit.cells != right.cells {
                return Err(format!("the cells of the unit {index} are not its cells"));
            }
            for (number, (state, right)) in unit.states.iter().zip(&right.states).enumerate() {
                let context =
                    |error: String| format!("state {number} of the unit {index}: {error}");
                if state.hands != right.hands {
                    return Err(context(format!(
                        "the signs ask for {}, not {}",
                        letters(&right.hands),
                        letters(&state.hands)
                    )));
                }
                if state.count != right.count {
                    return Err(context(format!(
                        "it holds {hand} {} times, not {}",
                        right.count, state.count
                    )));
                }
                if let UnitStatus::Dead(entry) = &state.status {
                    let pos = unit.cells.iter().position(|&cell| cell == entry.cell);
                    if pos.map(|pos| state.hands[pos]) != Some(entry.hand) {
                        return Err(context(format!(
                            "it does not put {} into {}",
                            entry.hand,
                            at(entry.cell)
                        )));
                    }
                    self.excludes(entry).map_err(context)?;
                }
            }
            let is = |wanted: fn(&UnitStatus) -> bool| {
                [0, 1, 2].map(|number| wanted(&unit.states[number].status))
            };
            live.push(is(|status| !matches!(status, UnitStatus::Dead(_))));
            refuted.push(is(|status| matches!(status, UnitStatus::Refuted)));
            if live[index] == [false; 3] {
                return Err(format!("every state of the unit {index} is dead"));
            }
        }
        Ok(Listed {
            runs,
            live,
            refuted,
        })
    }

    /// Checks that the certificate of `entry` rules its hand out in its
    /// cell, which has to be empty, and returns the reach of the
    /// certificate.
    fn excludes(&self, entry: &Excluded) -> Result<usize, String> {
        let Excluded { cell, hand, why } = entry;
        self.rules_out(*cell, *hand, why).map_err(|error| {
            format!(
                "the certificate against {hand} in {} fails: {error}",
                at(*cell)
            )
        })
    }

    /// Checks that `why` rules `hand` out in the empty cell `cell` and
    /// returns its reach.
    fn rules_out(&self, cell: Cell, hand: Hand, why: &Exclusion) -> Result<usize, String> {
        self.is_empty(cell)?;
        match why {
            Exclusion::Noted => {
                if !self.marks.contains(cell, hand) {
                    return Err("no earlier step has ruled the hand out".to_owned());
                }
                Ok(0)
            }
            Exclusion::Quota { line, cells } => {
                let view = View::read(self.puzzle, self.placed, *line)?;
                view.position(cell)?;
                view.counted(hand, cells)?;
                if cells.len() < view.quota() {
                    return Err(format!(
                        "the line holds the hand {} times, and its quota is {}",
                        cells.len(),
                        view.quota()
                    ));
                }
                Ok(0)
            }
            Exclusion::Triple { cells } => {
                for holder in cells {
                    self.holds(*holder, hand)?;
                }
                let in_a_row = cell.lines().into_iter().any(|line| {
                    let [a, b] = cells.map(|cell| line.position(cell));
                    match (a, b, line.position(cell)) {
                        (Some(a), Some(b), Some(pos)) => {
                            let mut window = [a, b, pos];
                            window.sort_unstable();
                            a < b && window[1] == window[0] + 1 && window[2] == window[1] + 1
                        }
                        _ => false,
                    }
                });
                if !in_a_row {
                    return Err(
                        "the two cells, in their order, make no three in a row with it".to_owned(),
                    );
                }
                Ok(0)
            }
            Exclusion::Differ { edge } => {
                let other = self.other_end(*edge, cell)?;
                self.carries(*edge, Sign::Differ)?;
                self.holds(other, hand)?;
                Ok(0)
            }
            Exclusion::PairQuota { edge, line, cells } => {
                self.is_open_pair(*edge, cell)?;
                if *line != edge.line() {
                    return Err(format!(
                        "{line:?} is not the line of the edge {}",
                        between(*edge)
                    ));
                }
                let view = View::read(self.puzzle, self.placed, *line)?;
                view.counted(hand, cells)?;
                if cells.len() + 1 != view.quota() {
                    return Err(format!(
                        "the line holds the hand {} times and does not lack exactly one of its {}",
                        cells.len(),
                        view.quota()
                    ));
                }
                Ok(1)
            }
            Exclusion::PairCapped { edge, cap } => {
                self.is_open_pair(*edge, cell)?;
                let first = edge.position();
                let next_to_it = edge
                    .line()
                    .position(*cap)
                    .is_some_and(|pos| pos + 1 == first || pos == first + 2);
                if !next_to_it {
                    return Err(format!("the cap {} is not next to the pair", at(*cap)));
                }
                self.holds(*cap, hand)?;
                Ok(1)
            }
            Exclusion::Linked {
                edge,
                via,
                hand: needed,
                why,
            } => {
                if self.other_end(*edge, cell)? != *via {
                    return Err(format!(
                        "the cell {} is not the other end of the edge {}",
                        at(*via),
                        between(*edge)
                    ));
                }
                let forced = self.forced(*edge, cell, hand)?;
                if forced != *needed {
                    return Err(format!(
                        "the sign asks for {forced} in {}, not {needed}",
                        at(*via)
                    ));
                }
                let reach = self
                    .rules_out(*via, *needed, why)
                    .map_err(|error| format!("{needed} in {}: {error}", at(*via)))?;
                Ok(reach + 1)
            }
        }
    }

    /// Checks that `cell` is on the board and empty.
    fn is_empty(&self, cell: Cell) -> Result<(), String> {
        if !cell.is_inside(self.puzzle.size()) {
            return Err(format!("the cell {} is not on the board", at(cell)));
        }
        match self.placed.get(cell) {
            None => Ok(()),
            Some(_) => Err(format!("the cell {} is not empty", at(cell))),
        }
    }

    /// Checks that `cell` is on the board and holds `hand`.
    fn holds(&self, cell: Cell, hand: Hand) -> Result<(), String> {
        if !cell.is_inside(self.puzzle.size()) {
            return Err(format!("the cell {} is not on the board", at(cell)));
        }
        match self.placed.get(cell) {
            Some(held) if held == hand => Ok(()),
            Some(held) => Err(format!("the cell {} holds {held}, not {hand}", at(cell))),
            None => Err(format!(
                "the cell {} is empty and does not hold {hand}",
                at(cell)
            )),
        }
    }

    /// The end of `edge` across from `cell`, which has to be an end of it.
    fn other_end(&self, edge: Edge, cell: Cell) -> Result<Cell, String> {
        if !edge.is_inside(self.puzzle.size()) {
            return Err("the edge is not on the board".to_owned());
        }
        let ends = [edge.first(), edge.second()];
        match ends.iter().position(|&end| end == cell) {
            Some(end) => Ok(ends[1 - end]),
            None => Err(format!(
                "the cell {} is not an end of the edge {}",
                at(cell),
                between(edge)
            )),
        }
    }

    /// Checks that `edge`, which is on the board, carries `sign`.
    fn carries(&self, edge: Edge, sign: Sign) -> Result<(), String> {
        if self.puzzle.signs().get(edge) == Some(sign) {
            Ok(())
        } else {
            Err(format!(
                "the edge {} does not carry the sign {sign}",
                between(edge)
            ))
        }
    }

    /// Checks that `cell` is one end of an `=` at `edge` whose other end is
    /// empty.
    fn is_open_pair(&self, edge: Edge, cell: Cell) -> Result<(), String> {
        let other = self.other_end(edge, cell)?;
        self.carries(edge, Sign::Same)?;
        self.is_empty(other)
    }

    /// The only hand that the sign on `edge` leaves for the other end when
    /// its end `cell` holds `hand`.
    fn forced(&self, edge: Edge, cell: Cell, hand: Hand) -> Result<Hand, String> {
        let Some(sign) = self.puzzle.signs().get(edge) else {
            return Err(format!("the edge {} carries no sign", between(edge)));
        };
        let allowed = Hand::ALL.into_iter().filter(|&other| {
            let (first, second) = if cell == edge.first() {
                (hand, other)
            } else {
                (other, hand)
            };
            sign.allows(first, second, Hands::Three)
        });
        match allowed.collect::<Vec<Hand>>().as_slice() {
            [only] => Ok(*only),
            _ => Err(format!(
                "the sign {sign} on the edge {} leaves two hands",
                between(edge)
            )),
        }
    }
}

impl Listed {
    /// What follows from the units when `refuted` are the states that the
    /// definition of the technique refutes. The reason has to say the same.
    fn conclude(&self, view: &View, refuted: &PerState) -> Result<Conclusion, String> {
        for (index, (told, right)) in self.refuted.iter().zip(refuted).enumerate() {
            for number in 0..3 {
                if told[number] != right[number] {
                    let verdict = if right[number] { "is" } else { "is not" };
                    return Err(format!(
                        "state {number} of the unit {index} {verdict} refuted"
                    ));
                }
            }
        }
        conclusion(units::unit_actions(view, &self.runs, &self.live, refuted)?)
    }
}

/// The conclusion with `actions`, of which there has to be one, from a
/// reason whose technique does not depend on the reach.
fn conclusion(actions: Vec<Action>) -> Result<Conclusion, String> {
    if actions.is_empty() {
        return Err("nothing follows from the reason".to_owned());
    }
    Ok(Conclusion { actions, reach: 0 })
}

/// Checks that the line holds `hand` in `cells` and needs it `need` times
/// more, at least once, and returns that number.
fn lacking(view: &View, hand: Hand, need: u8, cells: &[Cell]) -> Result<usize, String> {
    view.counted(hand, cells)?;
    let right = view.quota().saturating_sub(cells.len());
    if right == 0 {
        return Err(format!(
            "the line holds {hand} {} times and needs no more of them",
            cells.len()
        ));
    }
    if usize::from(need) != right {
        return Err(format!(
            "the line needs {hand} {right} times more, not {need}"
        ));
    }
    Ok(right)
}

/// An action in a message.
fn told(action: Action) -> String {
    match action {
        Action::Place { cell, hand } => format!("{hand} in {}", at(cell)),
        Action::Eliminate { cell, hand } => format!("no {hand} in {}", at(cell)),
    }
}

#[cfg(test)]
mod tests;
