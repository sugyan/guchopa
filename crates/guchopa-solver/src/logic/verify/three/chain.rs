//! The reader for a what-if of the three-hand game: the chain is replayed
//! round by round, and the contradiction has to be there at its end.

use guchopa_core::{Cell, Grid, Hand, Line, violations};

use super::{Known, View, at};
use crate::logic::step::{Action, Contradiction, Implication, Reason};

/// The largest reach of a certificate inside a what-if.
const REACH: usize = 1;

/// What a chain has made of the board.
struct Replayed {
    /// The board with the assumed hand and with every move of the chain. A
    /// cell that a round fills with two hands is empty.
    board: Grid,
    /// The cells of the last round with two hands.
    disputed: Vec<Cell>,
}

/// The length of a what-if: the number of runs of moves with one round and
/// one reason, and one more when the contradiction is something that is
/// missing on the board.
pub(super) fn length(chain: &[Implication], contradiction: &Contradiction) -> usize {
    let mut runs = 0;
    let mut before: Option<&Implication> = None;
    for link in chain {
        if before.is_none_or(|before| (before.round, &before.reason) != (link.round, &link.reason))
        {
            runs += 1;
        }
        before = Some(link);
    }
    match contradiction {
        Contradiction::Conflict { .. } | Contradiction::Rule { .. } => runs,
        Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => runs + 1,
    }
}

impl Known<'_> {
    /// Checks that `assumed` in the empty cell `cell` leads through `chain`
    /// to `contradiction`.
    pub(super) fn refutes(
        &self,
        cell: Cell,
        assumed: Hand,
        chain: &[Implication],
        contradiction: &Contradiction,
    ) -> Result<(), String> {
        self.is_empty(cell)?;
        let Replayed { board, disputed } = self.replay(cell, assumed, chain)?;
        let last = Known {
            placed: &board,
            ..*self
        };
        match contradiction {
            Contradiction::Conflict { cell } => {
                if disputed != [*cell] {
                    return Err(format!(
                        "the last round of the chain does not put two hands into {} and into no \
                         other cell",
                        at(*cell)
                    ));
                }
                return Ok(());
            }
            _ if !disputed.is_empty() => {
                return Err(format!(
                    "the chain puts two hands into {}, and the contradiction is another one",
                    at(disputed[0])
                ));
            }
            Contradiction::Rule { violation } => {
                if !violations(self.puzzle, &board).contains(violation) {
                    return Err(format!(
                        "the chain does not end in the stated break of a rule: {violation}"
                    ));
                }
            }
            Contradiction::NoHand { cell, excluded } => {
                for (entry, hand) in excluded.iter().zip(Hand::ALL) {
                    if (entry.cell, entry.hand) != (*cell, hand) {
                        return Err(format!(
                            "the contradiction rules out {} in {} where {hand} in {} is due",
                            entry.hand,
                            at(entry.cell),
                            at(*cell)
                        ));
                    }
                    looks_nearby(last.excludes(entry)?)?;
                }
            }
            Contradiction::NoPlace {
                line,
                hand,
                cells,
                blocked,
            } => {
                let view = View::read(self.puzzle, &board, *line)?;
                view.counted(*hand, cells)?;
                if cells.len() >= view.quota() {
                    return Err(format!(
                        "the line holds {hand} {} times and needs no more of them",
                        cells.len()
                    ));
                }
                let (free, reach) = last.left_for(&view, *hand, blocked)?;
                looks_nearby(reach)?;
                if cells.len() + free.len() >= view.quota() {
                    return Err(format!(
                        "the line holds {hand} {} times and has {} cells left for it, which is \
                         enough for its quota of {}",
                        cells.len(),
                        free.len(),
                        view.quota()
                    ));
                }
            }
        }
        Ok(())
    }

    /// Goes through the chain with `assumed` in `cell`. The moves of a round
    /// are read on the board with the moves of the rounds before it and are
    /// made together.
    fn replay(&self, cell: Cell, assumed: Hand, chain: &[Implication]) -> Result<Replayed, String> {
        let mut board = self.placed.clone();
        board.set(cell, Some(assumed));
        let mut disputed: Vec<Cell> = Vec::new();
        let mut before = 0;
        for links in chain.chunk_by(|a, b| a.round == b.round) {
            let round = links[0].round;
            if round <= before {
                return Err(format!(
                    "round {round} follows on round {before}: the rounds start at 1 and ascend"
                ));
            }
            before = round;
            if let Some(cell) = disputed.first() {
                return Err(format!(
                    "the cell {} takes two hands, and the chain goes on",
                    at(*cell)
                ));
            }
            let known = Known {
                placed: &board,
                ..*self
            };
            let mut last = None;
            for link in links {
                let context = |error: String| format!("a move of round {round}: {error}");
                let place = known.follows(link).map_err(context)?;
                // The same move twice has the same place.
                if last.is_some_and(|last| last >= place) {
                    return Err(context(
                        "it is not in the order in which the solver finds the moves of a round"
                            .to_owned(),
                    ));
                }
                last = Some(place);
            }
            // The hands that the round puts into every cell.
            let mut given: Vec<(Cell, Vec<Hand>)> = Vec::new();
            for link in links {
                let (cell, hand) = (link.action.cell(), link.action.hand());
                match given.iter_mut().find(|(other, _)| *other == cell) {
                    Some((_, hands)) if hands.contains(&hand) => {
                        return Err(format!("round {round} puts {hand} into {} twice", at(cell)));
                    }
                    Some((_, hands)) => hands.push(hand),
                    None => given.push((cell, vec![hand])),
                }
            }
            for (cell, hands) in given {
                match hands[..] {
                    [hand] => board.set(cell, Some(hand)),
                    [_, _] => disputed.push(cell),
                    _ => {
                        return Err(format!(
                            "round {round} puts three hands into {}, where two say enough",
                            at(cell)
                        ));
                    }
                }
            }
        }
        Ok(Replayed { board, disputed })
    }

    /// Checks that the move `link` of a chain follows from its reason on
    /// this board and returns its place among the moves of its round: by
    /// the technique, by where the technique finds the reason and by the
    /// position of the cell.
    fn follows(&self, link: &Implication) -> Result<[usize; 4], String> {
        let Action::Place { cell, hand } = link.action else {
            return Err("it fills no cell".to_owned());
        };
        // The number of the technique without the look through a sign.
        let family = match &link.reason {
            Reason::Sign { .. } => 0,
            Reason::LastHand { .. } => 1,
            Reason::LastPlace { .. } => 2,
            _ => return Err("a chain has no move for such a reason".to_owned()),
        };
        let conclusion = self.conclude(&link.reason)?;
        looks_nearby(conclusion.reach)?;
        if !conclusion.actions.contains(&link.action) {
            return Err(format!(
                "{hand} in {} does not follow from its reason",
                at(cell)
            ));
        }
        let n = self.puzzle.size();
        let position = |line: Line| line.position(cell).map_or(0, usize::from);
        let [scan, detail, position] = match &link.reason {
            Reason::LastPlace { line, hand, .. } => [line.index(n), hand.index(), position(*line)],
            Reason::Sign { edge, .. } => {
                let line = edge.line();
                [line.index(n), usize::from(edge.position()), position(line)]
            }
            _ => [cell.index(n), 0, 0],
        };
        // The two families come once more, with a look through a sign.
        let rung = family + 2 * conclusion.reach;
        Ok([rung, scan, detail, position])
    }
}

/// Checks the reach of a certificate inside a what-if.
fn looks_nearby(reach: usize) -> Result<(), String> {
    if reach > REACH {
        return Err(format!(
            "a certificate looks through {reach} signs, more than a what-if may"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
