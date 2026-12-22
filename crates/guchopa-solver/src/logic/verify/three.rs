//! The reader for the three-hand game: the certificates for the hands that
//! an empty cell cannot hold, and the reasons that are made of them. The
//! documentation of the module above says what each has to show.

use guchopa_core::{Cell, Edge, Grid, Hand, Hands, Puzzle, Sign};

use super::{View, at, between, place};
use crate::logic::step::{Action, Excluded, Exclusion, Reason, Step, Technique};
use crate::logic::{LogicConfig, Marks};

pub(super) mod definition;

/// What is known about a board.
#[derive(Clone, Copy)]
pub(super) struct Known<'a> {
    puzzle: &'a Puzzle,
    placed: &'a Grid,
    marks: &'a Marks,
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
                let mut taking = view.open();
                let mut last = None;
                let mut reach = 0;
                for entry in blocked {
                    let pos = view.position(entry.cell)?;
                    if entry.hand != *hand {
                        return Err(format!(
                            "the entry of the cell {} is about {}, not {hand}",
                            at(entry.cell),
                            entry.hand
                        ));
                    }
                    if last.is_some_and(|last| last >= pos) {
                        return Err(
                            "the blocked cells are not in the order of their positions".to_owned()
                        );
                    }
                    last = Some(pos);
                    reach = reach.max(self.excludes(entry)?);
                    taking.retain(|&free| free != pos);
                }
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
            _ => Err("the reason is no reason of the three-hand game".to_owned()),
        }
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

/// An action in a message.
fn told(action: Action) -> String {
    match action {
        Action::Place { cell, hand } => format!("{hand} in {}", at(cell)),
        Action::Eliminate { cell, hand } => format!("no {hand} in {}", at(cell)),
    }
}

#[cfg(test)]
mod tests;
