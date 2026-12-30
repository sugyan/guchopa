//! Certificates: a reader who checks the reason of a step without the
//! solver.
//!
//! The reason of a step is a certificate: together with the board that the
//! step was found on, its fields are enough to see that the actions follow.
//! This module is the reader who does that, for the tests of the solver. It
//! is written from the definitions of the techniques and shares nothing with
//! the code that finds the steps: a line is read cell by cell from the
//! puzzle and from the grid of the placed cells, the completions of a line
//! are tried out one by one, and a chain is replayed move by move.
//!
//! [`verify_reason`] checks one reason against the board and the actions
//! that are stated with it:
//!
//! - every cell that the reason calls placed holds the stated hand, and
//!   every cell that it treats as empty is empty;
//! - the cells and the edges lie in the named line, the edges carry the
//!   stated signs, and the structure is the one that the technique asks for
//!   (neighbours, pairs that share no cell, counts that add up to the quota);
//! - the actions are exactly the ones that follow, none missing, none added
//!   and none for a cell that is filled already, in the order of their
//!   positions in the line;
//! - what the definition of the solver fixes beyond that: the pairs and the
//!   blocks are the ones that the walk from the first cell of the line picks,
//!   the cap of an `=` pair is the cell before it when both neighbours hold
//!   the hand, and the witness of a blocked cell or of a `last-pair` is the
//!   first flaw of its completion.
//!
//! The groups of a `group-count` are the exception to the last point. Any
//! groups that share no cell and hold the hand at least once each make a
//! certificate, and the reader accepts them all: the two ends of an `x`; two
//! empty cells that make three cells in a row together with their cap, a cell
//! with the other hand before them, behind them or between them; and three
//! empty cells in a row. That the solver names the groups which its definition
//! asks for shows in the comparison with [`first_step`].
//! So are the links of a `rectangle`: two cells can be linked in several
//! ways, and every link that holds is a certificate. Of a rectangle the
//! reader checks that
//!
//! - its four cells are empty, the first two are in the named line in the
//!   order of their positions, and the other two lie across from them in one
//!   other line of the same direction;
//! - the sides are the way from the first cell to the second one, and each has
//!   a link of its line that holds: a sign between the two cells; an `=`
//!   between two empty cells, of which the side has one next to the other
//!   cell of the side; the pairs of the walk along the line, outside of which
//!   the two cells are the only empty ones and take the last rock and the last
//!   paper; or all completions of the line, in which the two cells are always
//!   the same or never;
//! - each side has the relation of its link, and the two cells differ when
//!   an odd number of the sides does;
//! - the completions are the ones of the line in which the two cells are in
//!   that relation, all of them, and the line has others besides: the relation
//!   rules a completion out. They agree on at least one empty cell, and the
//!   actions are for all cells on which they agree.
//!
//! The chain of a [`Reason::WhatIf`] is replayed round by round. A move of
//! round `r` is read on the board with the assumed hand and the moves of the
//! chain from the rounds before `r`, and on nothing else. On that board its
//! reason has to hold as a certificate, and the move has to be one of the
//! actions that follow from it; there may be more of them, and the pairs
//! need not be the ones that a walk over this sparser line would pick. Then
//! the round is applied. No rule may be broken before the last round, and
//! only in the last round may two moves disagree on a cell, which then stays
//! empty. At the end the contradiction has to be there, and every move has
//! to be needed: it fills a cell of the contradiction or a premise of a later
//! move that is needed.
//!
//! The moves of a round stand in the order in which the solver finds their
//! deductions, and the moves of one deduction, which share its reason, by
//! the positions of their cells. So the moves of a deduction stand
//! together, and the length of a chain, which the limits of a configuration
//! are about, is the number of its runs of moves with one round and one
//! reason. The reader counts them itself. It cannot see whether the chain
//! takes the deductions that the definition asks for, the ones that give
//! the most of what is needed: that takes every instance of a round, and
//! [`first_step`] has them.
//!
//! The solver looks for a contradiction at the end of a round, and so never
//! before the first one. The board with nothing but the assumed hand may
//! therefore break a rule already, and the chain then ends with its first
//! round. Three equal hands in a row and a broken sign are a contradiction
//! that rests on no move, so the chain is empty. A hand too many in a line
//! is another matter: the moves of the first round may put the hand into
//! that line once more, and the contradiction then counts them. The reader
//! lets such a chain of one round pass and cannot tell whether the solver
//! would have found a shorter one. A solver only gets there on a board that
//! broke a rule before the assumption, which is a board with a mistake: on
//! any other board a cheaper technique fills a cell whose assumed hand
//! breaks a rule, and a what-if is not asked for.
//!
//! [`verify_step`] also compares the technique of a step with its reason
//! and with the configuration of the solver.
//!
//! # Three hands
//!
//! What is known about a board of the three-hand game is its placed cells
//! and the marks of the earlier steps ([`Marks`]), and most of a reason is
//! about hands that an empty cell *cannot* hold. Each comes with a
//! certificate, an [`Exclusion`](crate::logic::Exclusion), and the reader
//! checks it down to the last certificate that it rests on:
//!
//! - `noted`: the hand is marked in the cell;
//! - `quota`: the line holds the cell, and the listed cells are the placed
//!   cells of the line with the hand, all of them and as many as the quota
//!   allows or more;
//! - `triple`: the two listed cells hold the hand and are three consecutive
//!   cells of one line together with the cell;
//! - `differ`: the edge carries `differ`, and its other end holds the hand;
//! - `pair-quota`: the edge carries `=`, its other end is empty, the line is
//!   the one of the edge, and the listed cells are the placed cells of the
//!   line with the hand, one fewer than the quota;
//! - `pair-capped`: the edge as before, and the cap lies in its line, next
//!   to the pair, and holds the hand;
//! - `linked`: the edge carries `=` or a sign that names the winner, `via`
//!   is its other end and is empty, the hand is the one that the sign
//!   forces there, and the inner certificate rules that hand out in `via`.
//!
//! A `last-hand` holds when its two certificates rule out the two other
//! hands of the empty cell, and a `last-place` when its cells are the placed
//! cells of the line with the hand and the empty cells that it does not
//! block are exactly as many as the line still needs. The largest reach of
//! a certificate in the reason decides which of the three techniques with
//! that reason the step belongs to.
//!
//! A `line-count` and a `hand-fit` list the units of a line, which have to be
//! all of its runs of empty cells that signs tie together, with the hands and
//! the counts that the signs give each state. A dead state has a certificate
//! against one of its own hands, and every unit has a state that is not
//! dead. The states that the reason calls refuted have to be exactly the
//! ones that the definition refutes: for a `line-count` by the sums of the
//! smallest and of the largest counts, for a `hand-fit` because none of the
//! fits agrees with them. The reader tries every choice of cells to find
//! the fits itself. For a `line-fit` it fills the line cell by cell in every
//! way that keeps the rules and avoids the listed hands, each of which has a
//! certificate, and has to come to the listed completions. A `long-line-fit`
//! has the same reason: the number of the completions decides which of the two
//! the step is.
//!
//! Of the two kinds of actions, the one that rules a hand out has to say
//! something new: the reason knows of no certificate against the hand there.
//!
//! A what-if rules its assumed hand out. Its chain is replayed as with two
//! hands: the rounds start at 1 and ascend, and every move is one of a `sign`,
//! a `last-hand` or a `last-place` that holds on the board with the moves of
//! the earlier rounds, with certificates that look through one sign at most.
//! A cell that takes two hands stays empty, ends the chain and has to be the
//! one of the conflict. The other contradictions have to be there on the
//! board that is left: the broken rule, with the stated count of a hand too
//! many; a certificate against every hand of an empty cell; or, for a line
//! without enough places, all cells that hold the hand and certificates for
//! empty cells, so that the other empty cells are too few. The last two count
//! as one more deduction. Unlike with two hands the reader does not ask
//! whether every move is needed: a line can be short of places by more than
//! one, and then it does not take all that the chain shows. Nor does it ask
//! whether the assumed hand has a certificate against it on the board. The
//! solver assumes no such hand, but a hint can.
//!
//! A cell can have several certificates for the same hand. The reader
//! accepts every valid one and cannot tell whether it is the one that the
//! definition of the solver keeps.
//!
//! # What the reader cannot see
//!
//! A reason can pass the reader and still not be the one that the solver
//! has to give: the reader cannot see whether an earlier line has an
//! instance too, or whether another assumption has a shorter chain.
//! [`first_step`] answers that. It follows the definition of the solver to
//! the letter and returns the one step that comes first on a board, so that
//! a test can compare it with the step of the solver.

use guchopa_core::{Cell, Edge, Grid, Hand, Hands, Line, Puzzle, Sign, Violation, violations};

use super::step::{Action, Contradiction, Implication, Link, Reason, Step, Technique, Witness};
use super::{LogicConfig, Marks};

mod definition;
mod rectangle;
mod three;

pub use definition::{
    first_step, first_step_with_marks, instances, instances_with_marks, rectangles,
};

use three::Known;

/// Checks a step that a solver with the configuration `config` found on
/// the board `placed` of `puzzle`: the technique is the one of the reason
/// and one that the configuration allows, a chain and every list of
/// completions or of fits are no longer than the configuration says, and the
/// reason is a certificate for the actions as [`verify_reason`] defines it.
///
/// A board of the three-hand game is read without a mark; see
/// [`verify_step_with_marks`].
///
/// # Errors
///
/// Returns what is wrong with the step.
pub fn verify_step(
    puzzle: &Puzzle,
    placed: &Grid,
    step: &Step,
    config: &LogicConfig,
) -> Result<(), String> {
    verify_step_with_marks(puzzle, placed, &Marks::new(puzzle.size()), step, config)
}

/// Checks a step like [`verify_step`], on a board on which earlier steps
/// have ruled out the hands of `marks`.
///
/// In a solution of the three-hand game these are the eliminations of the
/// steps before this one. The two-hand game has no marks, and none are read
/// there.
///
/// # Errors
///
/// Returns what is wrong with the step.
pub fn verify_step_with_marks(
    puzzle: &Puzzle,
    placed: &Grid,
    marks: &Marks,
    step: &Step,
    config: &LogicConfig,
) -> Result<(), String> {
    if puzzle.rules().hands == Hands::Three {
        return three::verify_step(Known::new(puzzle, placed, marks)?, step, config);
    }
    let listed = |total: u16| {
        if total > u16::from(config.max_completions) {
            return Err(format!(
                "the reason lists {total} completions, more than the {} that a step may list",
                config.max_completions
            ));
        }
        Ok(())
    };
    let technique = match &step.reason {
        Reason::Pair { .. } => Technique::Pair,
        Reason::Sandwich { .. } => Technique::Sandwich,
        Reason::Sign { .. } => Technique::Sign,
        Reason::QuotaFull { .. } => Technique::QuotaFull,
        Reason::EqualPairCapped { .. } => Technique::EqualPairCapped,
        Reason::EqualPairQuota { .. } => Technique::EqualPairQuota,
        Reason::CrossPairCount { .. } => Technique::CrossPairCount,
        Reason::LastOne { .. } => Technique::LastOne,
        Reason::LastPair { .. } => Technique::LastPair,
        Reason::GroupCount { .. } => Technique::GroupCount,
        Reason::BalancedBlock { .. } => Technique::BalancedBlock,
        Reason::LineEnumeration { total, .. } => {
            listed(*total)?;
            Technique::LineEnumeration
        }
        Reason::Rectangle { sides, total, .. } => {
            listed(*total)?;
            for side in sides {
                if let Link::List { total, .. } = side.why {
                    listed(total)?;
                }
            }
            Technique::Rectangle
        }
        Reason::LastHand { .. }
        | Reason::LastPlace { .. }
        | Reason::LineCount { .. }
        | Reason::HandFit { .. }
        | Reason::LineFit { .. } => return Err(of_three_hands()),
        Reason::WhatIf { chain, .. } => {
            let length = length(chain);
            match config.long_chain {
                _ if length <= usize::from(config.short_chain) => Technique::WhatIfShort,
                Some(limit) if length > usize::from(limit) => {
                    return Err(format!(
                        "the chain has {length} deductions, more than the {limit} that a step \
                         may have"
                    ));
                }
                _ => Technique::WhatIfLong,
            }
        }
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
    verify_reason(puzzle, placed, &step.actions, &step.reason)
}

/// Checks that `reason` is a certificate for exactly the `actions` on the
/// board `placed` of `puzzle`, as the documentation of this module spells
/// out.
///
/// A board of the three-hand game is read without a mark; see
/// [`verify_reason_with_marks`].
///
/// # Errors
///
/// Returns what is wrong: the first cell, edge, count or action that does
/// not fit.
pub fn verify_reason(
    puzzle: &Puzzle,
    placed: &Grid,
    actions: &[Action],
    reason: &Reason,
) -> Result<(), String> {
    verify_reason_with_marks(puzzle, placed, &Marks::new(puzzle.size()), actions, reason)
}

/// Checks a reason like [`verify_reason`], on a board on which earlier
/// steps have ruled out the hands of `marks`, as [`verify_step_with_marks`]
/// reads them.
///
/// # Errors
///
/// Returns what is wrong: the first cell, edge, count or action that does
/// not fit.
pub fn verify_reason_with_marks(
    puzzle: &Puzzle,
    placed: &Grid,
    marks: &Marks,
    actions: &[Action],
    reason: &Reason,
) -> Result<(), String> {
    if puzzle.rules().hands == Hands::Three {
        return three::verify_reason(Known::new(puzzle, placed, marks)?, actions, reason);
    }
    if placed.size() != puzzle.size() {
        return Err("the board and the puzzle differ in size".to_owned());
    }
    let follow = conclusions(puzzle, placed, reason, Reading::Step)?;
    if follow.is_empty() {
        return Err("no action follows from the reason: every cell is filled already".to_owned());
    }
    for (index, action) in actions.iter().enumerate() {
        let Action::Place { cell, hand } = *action else {
            return Err("an action of the two-hand game always fills a cell".to_owned());
        };
        if actions[..index]
            .iter()
            .any(|earlier| earlier.cell() == cell)
        {
            return Err(format!("two actions fill the cell {}", at(cell)));
        }
        if !follow.contains(action) {
            let filled = cell.is_inside(placed.size()) && placed.get(cell).is_some();
            return Err(if filled {
                format!("an action fills the cell {}, which is not empty", at(cell))
            } else {
                format!(
                    "the action {hand} in {} does not follow from the reason",
                    at(cell)
                )
            });
        }
    }
    if let Some(missing) = follow.iter().find(|action| !actions.contains(action)) {
        return Err(format!(
            "the action {} in {} follows from the reason and is missing",
            missing.hand(),
            at(missing.cell())
        ));
    }
    if actions != follow {
        return Err("the actions are not in the order of their positions".to_owned());
    }
    Ok(())
}

/// How a reason is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// As the reason of a step, on the board that the step was found on.
    Step,
    /// As the reason of a move of a chain, on the board that the earlier
    /// rounds of the chain built. That board shows fewer cells than the
    /// solver saw when it found the move.
    Link,
}

/// One line of a board as a reader sees it.
struct View {
    line: Line,
    /// What the cells hold, by position.
    cells: Vec<Option<Hand>>,
    /// The signs between the positions `pos` and `pos + 1`, by `pos`.
    signs: Vec<Option<Sign>>,
    /// How often the line holds each hand when it is full.
    quota: usize,
}

impl View {
    fn read(puzzle: &Puzzle, placed: &Grid, line: Line) -> Result<View, String> {
        if !line.is_inside(puzzle.size()) {
            return Err(format!("{line:?} is not a line of the board"));
        }
        Ok(View {
            line,
            cells: placed.line(line).collect(),
            signs: puzzle.signs().line(line).collect(),
            quota: usize::from(puzzle.rules().quota(puzzle.size())),
        })
    }

    fn len(&self) -> usize {
        self.cells.len()
    }

    /// How often the line holds each hand when it is full.
    fn quota(&self) -> usize {
        self.quota
    }

    fn cell(&self, pos: usize) -> Cell {
        let pos = u8::try_from(pos).expect("a position fits into a coordinate");
        self.line.cell(pos)
    }

    fn edge(&self, slot: usize) -> Edge {
        let slot = u8::try_from(slot).expect("a position fits into a coordinate");
        self.line.edge(slot)
    }

    /// The position of `cell`, which has to lie in the line.
    fn position(&self, cell: Cell) -> Result<usize, String> {
        match self.line.position(cell) {
            Some(pos) if usize::from(pos) < self.len() => Ok(usize::from(pos)),
            _ => Err(format!(
                "the cell {} does not lie in {:?}",
                at(cell),
                self.line
            )),
        }
    }

    /// The position of the first cell of `edge`, which has to lie in the
    /// line.
    fn slot(&self, edge: Edge) -> Result<usize, String> {
        let pos = usize::from(edge.position());
        if edge.line() == self.line && pos + 1 < self.len() {
            Ok(pos)
        } else {
            Err(format!(
                "the edge {} does not lie in {:?}",
                between(edge),
                self.line
            ))
        }
    }

    /// Checks that the cell at `pos` is placed and holds `hand`.
    fn holds(&self, pos: usize, hand: Hand) -> Result<(), String> {
        match self.cells[pos] {
            Some(held) if held == hand => Ok(()),
            Some(held) => Err(format!(
                "the cell {} holds {held}, not {hand}",
                at(self.cell(pos))
            )),
            None => Err(format!(
                "the cell {} is empty and does not hold {hand}",
                at(self.cell(pos))
            )),
        }
    }

    /// Checks that the cell at `pos` is empty.
    fn is_open(&self, pos: usize) -> Result<(), String> {
        match self.cells[pos] {
            None => Ok(()),
            Some(_) => Err(format!("the cell {} is not empty", at(self.cell(pos)))),
        }
    }

    /// Checks that the edge at `slot` carries `sign` and that both of its
    /// ends are empty.
    fn open_pair(&self, slot: usize, sign: Sign) -> Result<(), String> {
        if self.signs[slot] != Some(sign) {
            return Err(format!(
                "the edge {} does not carry the sign {sign}",
                between(self.edge(slot))
            ));
        }
        self.is_open(slot)?;
        self.is_open(slot + 1)
    }

    /// The positions of the empty cells.
    fn open(&self) -> Vec<usize> {
        (0..self.len())
            .filter(|&pos| self.cells[pos].is_none())
            .collect()
    }

    /// Checks that `cells` lists the cells of the line that hold `hand`:
    /// all of them, in the order of their positions.
    fn counted(&self, hand: Hand, cells: &[Cell]) -> Result<(), String> {
        let mut last = None;
        for &cell in cells {
            let pos = self.position(cell)?;
            self.holds(pos, hand)?;
            if last.is_some_and(|last| last >= pos) {
                return Err("the cells are not in the order of their positions".to_owned());
            }
            last = Some(pos);
        }
        let held = self
            .cells
            .iter()
            .filter(|&&cell| cell == Some(hand))
            .count();
        if held != cells.len() {
            return Err(format!(
                "the line holds {hand} in {held} cells, and the reason lists {}",
                cells.len()
            ));
        }
        Ok(())
    }

    /// The line with `hand` at the empty position `pos` and `rest` in every
    /// other empty cell.
    fn with_one(&self, pos: usize, hand: Hand, rest: Hand) -> Vec<Hand> {
        (0..self.len())
            .map(|at| self.cells[at].unwrap_or(if at == pos { hand } else { rest }))
            .collect()
    }

    /// The line with `hand` at the empty positions `slot` and `slot + 1`
    /// and `rest` in every other empty cell.
    fn with_pair(&self, slot: usize, hand: Hand, rest: Hand) -> Vec<Hand> {
        (0..self.len())
            .map(|at| {
                let taken = if at == slot || at == slot + 1 {
                    hand
                } else {
                    rest
                };
                self.cells[at].unwrap_or(taken)
            })
            .collect()
    }

    /// What is wrong with the full line `hands`, in the order in which a
    /// witness is chosen: three equal hands in a row by their start, then
    /// the broken signs by their position.
    fn flaws(&self, hands: &[Hand]) -> Vec<Witness> {
        let mut found = Vec::new();
        for start in 0..self.len().saturating_sub(2) {
            if hands[start] == hands[start + 1] && hands[start] == hands[start + 2] {
                found.push(Witness::Triple {
                    cells: [self.cell(start), self.cell(start + 1), self.cell(start + 2)],
                    hand: hands[start],
                });
            }
        }
        for (slot, sign) in self.signs.iter().enumerate() {
            let broken =
                sign.is_some_and(|sign| !sign.allows(hands[slot], hands[slot + 1], Hands::Two));
            if broken {
                found.push(Witness::Sign {
                    edge: self.edge(slot),
                });
            }
        }
        found
    }

    /// Checks that `witness` names something that is wrong with the full
    /// line `hands`.
    fn is_broken(&self, hands: &[Hand], witness: &Witness) -> Result<(), String> {
        match *witness {
            Witness::Triple { cells, hand } => {
                let start = self.position(cells[0])?;
                if self.position(cells[1])? != start + 1 || self.position(cells[2])? != start + 2 {
                    return Err("the three cells of a witness are not consecutive".to_owned());
                }
                if (start..start + 3).any(|pos| hands[pos] != hand) {
                    return Err(format!(
                        "the three cells from {} on would not all hold {hand}",
                        at(cells[0])
                    ));
                }
                Ok(())
            }
            Witness::Sign { edge } => {
                let slot = self.slot(edge)?;
                let Some(sign) = self.signs[slot] else {
                    return Err(format!("the edge {} carries no sign", between(edge)));
                };
                if sign.allows(hands[slot], hands[slot + 1], Hands::Two) {
                    return Err(format!(
                        "the sign on the edge {} would be kept",
                        between(edge)
                    ));
                }
                Ok(())
            }
        }
    }

    /// Every way to fill the empty cells that gives the line its quota of
    /// both hands, no three equal hands in a row and no broken sign, in
    /// lexicographic order with rock before paper.
    fn completions(&self) -> Vec<Vec<Hand>> {
        let open = self.open();
        let mut found = Vec::new();
        for choice in 0u32..1 << open.len() {
            let mut hands: Vec<Hand> = self
                .cells
                .iter()
                .map(|cell| cell.unwrap_or(Hand::Rock))
                .collect();
            // The first empty cell is the most significant digit of the
            // choice, so that the choices count up in lexicographic order.
            for (digit, &pos) in open.iter().rev().enumerate() {
                if choice >> digit & 1 == 1 {
                    hands[pos] = Hand::Paper;
                }
            }
            let rocks = hands.iter().filter(|&&hand| hand == Hand::Rock).count();
            let papers = hands.iter().filter(|&&hand| hand == Hand::Paper).count();
            if rocks == self.quota() && papers == self.quota() && self.flaws(&hands).is_empty() {
                found.push(hands);
            }
        }
        found
    }

    /// The action `hand` in every empty cell whose position `covered` does
    /// not hold, in the order of the positions.
    fn fill_outside(&self, covered: &[bool], hand: Hand) -> Vec<Action> {
        self.open()
            .into_iter()
            .filter(|&pos| !covered[pos])
            .map(|pos| place(self.cell(pos), hand))
            .collect()
    }
}

/// Checks that `completions` lists `all`, which are all completions of what
/// `line` names in a message, and that `total` is their number. There has to
/// be one.
fn check_list(
    line: &str,
    completions: &[Vec<Hand>],
    total: u16,
    all: &[Vec<Hand>],
) -> Result<(), String> {
    if let Some(wrong) = completions.iter().find(|listed| !all.contains(listed)) {
        return Err(format!("{} is not a completion of {line}", letters(wrong)));
    }
    if let Some(missing) = all.iter().find(|found| !completions.contains(found)) {
        return Err(format!(
            "the completion {} of {line} is missing",
            letters(missing)
        ));
    }
    if completions != all {
        return Err("the completions are not in lexicographic order".to_owned());
    }
    if usize::from(total) != all.len() {
        return Err(format!("{line} has {} completions, not {total}", all.len()));
    }
    if all.is_empty() {
        return Err(format!("{line} has no completion"));
    }
    Ok(())
}

/// Checks `reason` as a certificate on the board `placed` and returns the
/// actions that follow from it, in the order of their positions. No action
/// fills a cell that is placed already, so the list may be empty.
fn conclusions(
    puzzle: &Puzzle,
    placed: &Grid,
    reason: &Reason,
    reading: Reading,
) -> Result<Vec<Action>, String> {
    match reason {
        Reason::Pair { line, cells, hand } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let first = view.position(cells[0])?;
            if view.position(cells[1])? != first + 1 {
                return Err("the two cells of the pair are not neighbours".to_owned());
            }
            view.holds(first, *hand)?;
            view.holds(first + 1, *hand)?;
            let mut follow = Vec::new();
            if first > 0 && view.cells[first - 1].is_none() {
                follow.push(place(view.cell(first - 1), rest));
            }
            if first + 2 < view.len() && view.cells[first + 2].is_none() {
                follow.push(place(view.cell(first + 2), rest));
            }
            Ok(follow)
        }
        Reason::Sandwich { line, cells, hand } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let first = view.position(cells[0])?;
            if view.position(cells[1])? != first + 2 {
                return Err("the two cells do not have exactly one cell between them".to_owned());
            }
            view.holds(first, *hand)?;
            view.holds(first + 2, *hand)?;
            view.is_open(first + 1)?;
            Ok(vec![place(view.cell(first + 1), rest)])
        }
        Reason::Sign {
            edge,
            sign,
            from,
            hand,
        } => {
            let rest = other(*hand)?;
            if !edge.is_inside(puzzle.size()) {
                return Err("the edge of the sign is not on the board".to_owned());
            }
            if puzzle.signs().get(*edge) != Some(*sign) {
                return Err(format!(
                    "the edge {} does not carry the sign {sign}",
                    between(*edge)
                ));
            }
            let to = if *from == edge.first() {
                edge.second()
            } else if *from == edge.second() {
                edge.first()
            } else {
                return Err(format!(
                    "the cell {} is not an end of the edge {}",
                    at(*from),
                    between(*edge)
                ));
            };
            match placed.get(*from) {
                Some(held) if held == *hand => {}
                Some(held) => {
                    return Err(format!("the cell {} holds {held}, not {hand}", at(*from)));
                }
                None => {
                    return Err(format!(
                        "the cell {} is empty and does not hold {hand}",
                        at(*from)
                    ));
                }
            }
            if placed.get(to).is_some() {
                return Err(format!("the cell {} is not empty", at(to)));
            }
            let forced = match sign {
                Sign::Same => *hand,
                Sign::Differ => rest,
                Sign::FirstWins | Sign::SecondWins => {
                    return Err(format!("{sign} is not a sign of the two-hand game"));
                }
            };
            Ok(vec![place(to, forced)])
        }
        Reason::QuotaFull { line, hand, cells } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            view.counted(*hand, cells)?;
            if cells.len() != view.quota() {
                return Err(format!(
                    "the line holds {hand} {} times, and its quota is {}",
                    cells.len(),
                    view.quota()
                ));
            }
            Ok(view.fill_outside(&vec![false; view.len()], rest))
        }
        Reason::EqualPairCapped {
            line,
            edge,
            cap,
            hand,
        } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let slot = view.slot(*edge)?;
            view.open_pair(slot, Sign::Same)?;
            let cap = view.position(*cap)?;
            if cap + 1 == slot {
                view.holds(cap, *hand)?;
            } else if cap == slot + 2 {
                view.holds(cap, *hand)?;
                if slot > 0 && view.cells[slot - 1] == Some(*hand) {
                    return Err(
                        "both neighbours of the pair hold the hand, and the cap is not the first"
                            .to_owned(),
                    );
                }
            } else {
                return Err(format!(
                    "the cap {} is not next to the pair",
                    at(view.cell(cap))
                ));
            }
            Ok(vec![
                place(view.cell(slot), rest),
                place(view.cell(slot + 1), rest),
            ])
        }
        Reason::EqualPairQuota {
            line,
            edge,
            hand,
            cells,
        } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let slot = view.slot(*edge)?;
            view.open_pair(slot, Sign::Same)?;
            view.counted(*hand, cells)?;
            if cells.len() + 1 != view.quota() {
                return Err(format!(
                    "the line holds {hand} {} times and does not lack exactly one of its {}",
                    cells.len(),
                    view.quota()
                ));
            }
            Ok(vec![
                place(view.cell(slot), rest),
                place(view.cell(slot + 1), rest),
            ])
        }
        Reason::CrossPairCount {
            line,
            pairs,
            hand,
            cells,
        } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let groups = Groups::read(&view, &[], pairs)?;
            if pairs.is_empty() {
                return Err(
                    "the reason counts no pair, and a full quota alone is `quota-full`".to_owned(),
                );
            }
            view.counted(*hand, cells)?;
            if cells.len() + pairs.len() != view.quota() {
                return Err(format!(
                    "{} placed cells and {} pairs do not add up to the quota of {}",
                    cells.len(),
                    pairs.len(),
                    view.quota()
                ));
            }
            if reading == Reading::Step && groups != Groups::walk(&view, false) {
                return Err(
                    "the pairs are not the ones that the walk along the line picks".to_owned(),
                );
            }
            Ok(view.fill_outside(&groups.covered(&view), rest))
        }
        Reason::LastOne {
            line,
            hand,
            cells,
            blocked,
            free,
        } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            view.counted(*hand, cells)?;
            if cells.len() + 1 != view.quota() {
                return Err(format!(
                    "the line holds {hand} {} times and does not lack exactly one of its {}",
                    cells.len(),
                    view.quota()
                ));
            }
            let open = view.open();
            if open.len() < 2 {
                return Err("the line has fewer than two empty cells".to_owned());
            }
            // Where each empty cell is listed: `Some(true)` among the
            // blocked cells, `Some(false)` among the free ones.
            let mut listed: Vec<Option<bool>> = vec![None; view.len()];
            let mut last = None;
            for entry in blocked {
                let pos = view.position(entry.cell)?;
                view.is_open(pos)?;
                if last.is_some_and(|last| last >= pos) {
                    return Err(
                        "the blocked cells are not in the order of their positions".to_owned()
                    );
                }
                last = Some(pos);
                listed[pos] = Some(true);
                let hands = view.with_one(pos, *hand, rest);
                view.is_broken(&hands, &entry.witness).map_err(|error| {
                    format!("the cell {} is not blocked: {error}", at(entry.cell))
                })?;
                if view.flaws(&hands).first() != Some(&entry.witness) {
                    return Err(format!(
                        "the witness of the cell {} is not the first flaw of its completion",
                        at(entry.cell)
                    ));
                }
            }
            let mut last = None;
            for &cell in free {
                let pos = view.position(cell)?;
                view.is_open(pos)?;
                if last.is_some_and(|last| last >= pos) {
                    return Err("the free cells are not in the order of their positions".to_owned());
                }
                last = Some(pos);
                if listed[pos].is_some() {
                    return Err(format!(
                        "the cell {} is listed as blocked and as free",
                        at(cell)
                    ));
                }
                listed[pos] = Some(false);
                if !view.flaws(&view.with_one(pos, *hand, rest)).is_empty() {
                    return Err(format!(
                        "the cell {} is listed as free, but {hand} there breaks a rule",
                        at(cell)
                    ));
                }
            }
            if let Some(&pos) = open.iter().find(|&&pos| listed[pos].is_none()) {
                return Err(format!(
                    "the empty cell {} is neither blocked nor free",
                    at(view.cell(pos))
                ));
            }
            let follow = open
                .into_iter()
                .filter_map(|pos| match listed[pos] {
                    Some(true) => Some(place(view.cell(pos), rest)),
                    Some(false) if free.len() == 1 => Some(place(view.cell(pos), *hand)),
                    _ => None,
                })
                .collect();
            Ok(follow)
        }
        Reason::LastPair {
            line,
            edge,
            hand,
            cells,
            witness,
        } => {
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let slot = view.slot(*edge)?;
            view.open_pair(slot, Sign::Same)?;
            view.counted(*hand, cells)?;
            if cells.len() + 2 != view.quota() {
                return Err(format!(
                    "the line holds {hand} {} times and does not lack exactly two of its {}",
                    cells.len(),
                    view.quota()
                ));
            }
            let hands = view.with_pair(slot, *hand, rest);
            view.is_broken(&hands, witness)
                .map_err(|error| format!("the pair is not ruled out: {error}"))?;
            if view.flaws(&hands).first() != Some(witness) {
                return Err("the witness is not the first flaw of the completion".to_owned());
            }
            Ok(vec![
                place(view.cell(slot), rest),
                place(view.cell(slot + 1), rest),
            ])
        }
        Reason::GroupCount {
            line,
            hand,
            cells,
            pairs,
            capped,
            triples,
        } => {
            if reading == Reading::Link {
                return Err("a chain has no move of the technique group-count".to_owned());
            }
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            view.counted(*hand, cells)?;
            // The positions of the cells of every group, kind by kind.
            let mut groups: Vec<Vec<usize>> = Vec::new();
            for &edge in pairs {
                let slot = view.slot(edge)?;
                view.open_pair(slot, Sign::Differ)?;
                groups.push(vec![slot, slot + 1]);
            }
            if !groups.is_sorted_by(|a, b| a < b) {
                return Err("the pairs are not in the order of their positions".to_owned());
            }
            let kinds = groups.len();
            for entry in capped {
                let first = view.position(entry.cells[0])?;
                let second = view.position(entry.cells[1])?;
                if second != first + 1 && second != first + 2 {
                    return Err(format!(
                        "the cells {} and {} of a capped pair are not in order with at most one \
                         cell between them",
                        at(entry.cells[0]),
                        at(entry.cells[1])
                    ));
                }
                view.is_open(first)?;
                view.is_open(second)?;
                // The two cells and the cap are three in a row: the cap is the
                // cell before two neighbours or the one behind them, and
                // between two cells that are no neighbours.
                let cap = view.position(entry.cap)?;
                let in_a_row = if second == first + 1 {
                    cap + 1 == first || cap == second + 1
                } else {
                    cap == first + 1
                };
                if !in_a_row {
                    return Err(format!(
                        "the cap {} does not make three in a row with its pair",
                        at(entry.cap)
                    ));
                }
                view.holds(cap, rest)?;
                groups.push(vec![first, second]);
            }
            if !groups[kinds..].is_sorted_by(|a, b| a < b) {
                return Err("the capped pairs are not in the order of their positions".to_owned());
            }
            let kinds = groups.len();
            for triple in triples {
                let first = view.position(triple[0])?;
                if view.position(triple[1])? != first + 1 || view.position(triple[2])? != first + 2
                {
                    return Err(format!(
                        "the three cells of the triple from {} on are not consecutive",
                        at(triple[0])
                    ));
                }
                for pos in first..first + 3 {
                    view.is_open(pos)?;
                }
                groups.push((first..first + 3).collect());
            }
            if !groups[kinds..].is_sorted_by(|a, b| a < b) {
                return Err("the triples are not in the order of their positions".to_owned());
            }
            if capped.is_empty() && triples.is_empty() {
                return Err("the reason names no capped pair and no triple".to_owned());
            }
            let mut covered = vec![false; view.len()];
            for &pos in groups.iter().flatten() {
                if covered[pos] {
                    return Err(format!(
                        "the cell {} belongs to two of the groups",
                        at(view.cell(pos))
                    ));
                }
                covered[pos] = true;
            }
            if cells.len() + groups.len() != view.quota() {
                return Err(format!(
                    "{} placed cells and {} groups do not add up to the quota of {}",
                    cells.len(),
                    groups.len(),
                    view.quota()
                ));
            }
            Ok(view.fill_outside(&covered, rest))
        }
        Reason::BalancedBlock {
            line,
            blocks,
            pairs,
            hand,
            cells,
        } => {
            if reading == Reading::Link {
                return Err("a chain has no move of the technique balanced-block".to_owned());
            }
            let view = View::read(puzzle, placed, *line)?;
            let rest = other(*hand)?;
            let groups = Groups::read(&view, blocks, pairs)?;
            if blocks.is_empty() {
                return Err("the reason names no block".to_owned());
            }
            view.counted(*hand, cells)?;
            if cells.len() + 2 * blocks.len() + pairs.len() != view.quota() {
                return Err(format!(
                    "{} placed cells, {} blocks and {} pairs do not add up to the quota of {}",
                    cells.len(),
                    blocks.len(),
                    pairs.len(),
                    view.quota()
                ));
            }
            if groups != Groups::walk(&view, true) {
                return Err(
                    "the blocks and pairs are not the ones that the walk along the line picks"
                        .to_owned(),
                );
            }
            Ok(view.fill_outside(&groups.covered(&view), rest))
        }
        Reason::LineEnumeration {
            line,
            total,
            completions,
        } => {
            if reading == Reading::Link {
                return Err("a chain has no move of the technique line-enumeration".to_owned());
            }
            let view = View::read(puzzle, placed, *line)?;
            let all = view.completions();
            check_list("the line", completions, *total, &all)?;
            let follow = view
                .open()
                .into_iter()
                .filter(|&pos| all.iter().all(|hands| hands[pos] == all[0][pos]))
                .map(|pos| place(view.cell(pos), all[0][pos]))
                .collect();
            Ok(follow)
        }
        Reason::Rectangle {
            line,
            cells,
            relation,
            sides,
            total,
            completions,
        } => {
            if reading == Reading::Link {
                return Err("a chain has no move of the technique rectangle".to_owned());
            }
            let claim = rectangle::Claim {
                line: *line,
                cells: *cells,
                relation: *relation,
                sides,
                total: *total,
                completions,
            };
            rectangle::conclusions(puzzle, placed, &claim)
        }
        Reason::LastHand { .. }
        | Reason::LastPlace { .. }
        | Reason::LineCount { .. }
        | Reason::HandFit { .. }
        | Reason::LineFit { .. } => Err(of_three_hands()),
        Reason::WhatIf {
            cell,
            assumed,
            chain,
            contradiction,
        } => {
            if reading == Reading::Link {
                return Err("a chain has no what-if inside".to_owned());
            }
            let rest = other(*assumed)?;
            replay(puzzle, placed, *cell, *assumed, chain, contradiction)?;
            Ok(vec![place(*cell, rest)])
        }
    }
}

/// The blocks and the pairs of a line: the positions of their signs.
///
/// A block is an `=` between two empty cells whose two neighbours in the
/// line are empty too; it covers these four cells. A pair is an `x` between
/// two empty cells and covers the two.
#[derive(Debug, PartialEq, Eq)]
struct Groups {
    blocks: Vec<usize>,
    pairs: Vec<usize>,
}

impl Groups {
    /// Reads the blocks and the pairs that a reason names and checks each of
    /// them, their order and that no two of them share a cell.
    fn read(view: &View, blocks: &[Edge], pairs: &[Edge]) -> Result<Groups, String> {
        let mut groups = Groups {
            blocks: Vec::new(),
            pairs: Vec::new(),
        };
        for &edge in blocks {
            let slot = view.slot(edge)?;
            view.open_pair(slot, Sign::Same)?;
            if slot == 0 || slot + 2 >= view.len() {
                return Err(format!(
                    "the pair at the edge {} has no neighbour on one side",
                    between(edge)
                ));
            }
            view.is_open(slot - 1)?;
            view.is_open(slot + 2)?;
            groups.blocks.push(slot);
        }
        for &edge in pairs {
            let slot = view.slot(edge)?;
            view.open_pair(slot, Sign::Differ)?;
            groups.pairs.push(slot);
        }
        if !groups.blocks.is_sorted_by(|a, b| a < b) || !groups.pairs.is_sorted_by(|a, b| a < b) {
            return Err("the edges are not in the order of their positions".to_owned());
        }
        let mut taken = vec![false; view.len()];
        let block_cells = groups.blocks.iter().flat_map(|&slot| slot - 1..=slot + 2);
        let pair_cells = groups.pairs.iter().flat_map(|&slot| slot..=slot + 1);
        for pos in block_cells.chain(pair_cells) {
            if taken[pos] {
                return Err(format!(
                    "the cell {} belongs to two of the pairs or blocks",
                    at(view.cell(pos))
                ));
            }
            taken[pos] = true;
        }
        Ok(groups)
    }

    /// The blocks and the pairs that the walk along the line picks: from
    /// the first position on, a block that starts at the position if there
    /// is one (and `with_blocks` asks for blocks), or else a pair that
    /// starts there, and on behind what was picked.
    fn walk(view: &View, with_blocks: bool) -> Groups {
        let open = |pos: usize| pos < view.len() && view.cells[pos].is_none();
        let mut groups = Groups {
            blocks: Vec::new(),
            pairs: Vec::new(),
        };
        let mut pos = 0;
        while pos + 1 < view.len() {
            let block =
                with_blocks && (pos..pos + 4).all(open) && view.signs[pos + 1] == Some(Sign::Same);
            if block {
                groups.blocks.push(pos + 1);
                pos += 4;
            } else if open(pos) && open(pos + 1) && view.signs[pos] == Some(Sign::Differ) {
                groups.pairs.push(pos);
                pos += 2;
            } else {
                pos += 1;
            }
        }
        groups
    }

    /// Which positions of the line the blocks and the pairs cover.
    fn covered(&self, view: &View) -> Vec<bool> {
        let mut covered = vec![false; view.len()];
        for &slot in &self.blocks {
            covered[slot - 1..=slot + 2].fill(true);
        }
        for &slot in &self.pairs {
            covered[slot..=slot + 1].fill(true);
        }
        covered
    }
}

/// The length of a chain: the number of its deductions, which are its runs
/// of moves with one round and one reason.
fn length(chain: &[Implication]) -> usize {
    let starts_a_run = |index: &usize| {
        let Some(before) = index.checked_sub(1) else {
            return true;
        };
        chain[before].round != chain[*index].round || chain[before].reason != chain[*index].reason
    };
    (0..chain.len()).filter(starts_a_run).count()
}

/// Replays the chain of a what-if on the board `placed` with `assumed` in
/// `cell` and checks that it ends in `contradiction` and holds no move that
/// the contradiction does not rest on.
fn replay(
    puzzle: &Puzzle,
    placed: &Grid,
    cell: Cell,
    assumed: Hand,
    chain: &[Implication],
    contradiction: &Contradiction,
) -> Result<(), String> {
    let n = puzzle.size();
    if !cell.is_inside(n) {
        return Err("the assumed cell is not on the board".to_owned());
    }
    if placed.get(cell).is_some() {
        return Err(format!("the assumed cell {} is not empty", at(cell)));
    }
    let mut state = placed.clone();
    state.set(cell, Some(assumed));

    // For every move of the chain, the placed cells that its reason relies
    // on.
    let mut premises: Vec<Vec<Cell>> = Vec::with_capacity(chain.len());
    let mut start = 0;
    while start < chain.len() {
        let round = chain[start].round;
        let length = chain[start..]
            .iter()
            .take_while(|link| link.round == round)
            .count();
        let links = &chain[start..start + length];
        let last_round = start + length == chain.len();
        if round == 0 {
            return Err("the rounds of a chain start at 1".to_owned());
        }
        if start > 0 && chain[start - 1].round > round {
            return Err("the chain is not sorted by its rounds".to_owned());
        }
        // The solver looks for a contradiction at the end of every round
        // and stops at the first one, so no rule is broken on the board
        // that a later round starts from. The first round starts from the
        // board with the assumed hand, which nobody has looked at. If
        // three equal hands lie in a row there or a sign is broken, that
        // is a contradiction without any move. A hand too many in a line
        // is another matter: the moves of the first round may add to it,
        // and then the contradiction rests on them.
        let stops = |broken: &Violation| round > 1 || !matches!(broken, Violation::Quota { .. });
        if let Some(broken) = violations(puzzle, &state).into_iter().find(stops) {
            return Err(format!(
                "a rule is broken before round {round}, where the chain goes on: {broken}"
            ));
        }
        let mut last_place = None;
        for link in links {
            let Action::Place { cell, hand } = link.action else {
                return Err("a move of the two-hand game always fills a cell".to_owned());
            };
            let context = |error: String| format!("round {round}, {hand} in {}: {error}", at(cell));
            let follow =
                conclusions(puzzle, &state, &link.reason, Reading::Link).map_err(context)?;
            if !follow.contains(&link.action) {
                return Err(context(
                    "the move does not follow from its reason".to_owned(),
                ));
            }
            premises.push(relied_on(puzzle, &state, &link.reason));
            // Two moves with one reason differ in the last part of their
            // places only, the positions of their cells, so the moves of
            // one deduction stand together in a chain that is in order.
            let place = order(n, link);
            if last_place.is_some_and(|last| last >= place) {
                return Err(context(
                    "the move is not in the order in which the solver finds the moves of a round"
                        .to_owned(),
                ));
            }
            last_place = Some(place);
        }
        for (index, link) in links.iter().enumerate() {
            let (cell, hand) = (link.action.cell(), link.action.hand());
            let twice = links[..index]
                .iter()
                .any(|earlier| earlier.action == link.action);
            if twice {
                return Err(format!(
                    "round {round} has the move {hand} in {} twice",
                    at(cell)
                ));
            }
            let disputed = links
                .iter()
                .any(|rival| rival.action.cell() == cell && rival.action != link.action);
            if !disputed {
                state.set(cell, Some(hand));
            } else if !last_round {
                return Err(format!(
                    "two moves of round {round} disagree on the cell {}, and the chain goes on",
                    at(cell)
                ));
            }
        }
        start += length;
    }

    // The moves that the contradiction rests on directly.
    let mut pending: Vec<usize> = Vec::new();
    match *contradiction {
        Contradiction::Conflict { cell } => {
            let last = chain.last().map(|link| link.round);
            let sides: Vec<usize> = (0..chain.len())
                .filter(|&index| {
                    Some(chain[index].round) == last && chain[index].action.cell() == cell
                })
                .collect();
            // Two moves of one round that fill the same cell differ in
            // their hands: the same move twice was refused above.
            if sides.len() != 2 {
                return Err(format!(
                    "no two moves of the last round disagree on the cell {}",
                    at(cell)
                ));
            }
            pending.extend(sides);
        }
        Contradiction::Rule { violation } => {
            if !violations(puzzle, &state).contains(&violation) {
                return Err(format!(
                    "the chain does not end in the stated break of a rule: {violation}"
                ));
            }
            let involved: Vec<Cell> = match violation {
                Violation::Triple { line, start, .. } => {
                    (start..start + 3).map(|pos| line.cell(pos)).collect()
                }
                Violation::Sign { edge } => vec![edge.first(), edge.second()],
                Violation::Quota { line, hand, .. } => line
                    .cells(n)
                    .filter(|&cell| state.get(cell) == Some(hand))
                    .collect(),
            };
            for cell in involved {
                let source = chain.iter().position(|link| {
                    link.action.cell() == cell && state.get(cell) == Some(link.action.hand())
                });
                pending.extend(source);
            }
        }
        Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => {
            return Err("the contradiction is one of the three-hand game".to_owned());
        }
    }
    let mut needed = vec![false; chain.len()];
    while let Some(index) = pending.pop() {
        if needed[index] {
            continue;
        }
        needed[index] = true;
        for &premise in &premises[index] {
            let source = chain[..index]
                .iter()
                .position(|link| link.action.cell() == premise);
            pending.extend(source);
        }
    }
    if let Some(index) = needed.iter().position(|&needed| !needed) {
        let link = &chain[index];
        return Err(format!(
            "the contradiction does not rest on the move {} in {} of round {}",
            link.action.hand(),
            at(link.action.cell()),
            link.round
        ));
    }
    Ok(())
}

/// The placed cells that the reason of a move of a chain relies on, on the
/// board `state` that the move was read on: every placed cell that the
/// reason names and, for a `last-one`, every placed cell of the line. A
/// `last-pair` names the cells that hold its hand and, with its witness,
/// the three cells or the two ends of the sign that show what breaks; of
/// those it relies on the placed ones.
///
/// The reason has passed [`conclusions`] on that board.
fn relied_on(puzzle: &Puzzle, state: &Grid, reason: &Reason) -> Vec<Cell> {
    match reason {
        Reason::Pair { cells, .. } | Reason::Sandwich { cells, .. } => cells.to_vec(),
        Reason::Sign { from, .. } => vec![*from],
        Reason::EqualPairCapped { cap, .. } => vec![*cap],
        Reason::QuotaFull { cells, .. }
        | Reason::EqualPairQuota { cells, .. }
        | Reason::CrossPairCount { cells, .. } => cells.clone(),
        Reason::LastOne { line, .. } => line
            .cells(puzzle.size())
            .filter(|&cell| state.get(cell).is_some())
            .collect(),
        Reason::LastPair { cells, witness, .. } => {
            let shown = match *witness {
                Witness::Triple { cells, .. } => cells.to_vec(),
                Witness::Sign { edge } => vec![edge.first(), edge.second()],
            };
            let mut relied = cells.clone();
            for cell in shown {
                if state.get(cell).is_some() && !relied.contains(&cell) {
                    relied.push(cell);
                }
            }
            relied
        }
        Reason::GroupCount { .. }
        | Reason::BalancedBlock { .. }
        | Reason::LineEnumeration { .. }
        | Reason::Rectangle { .. }
        | Reason::LastHand { .. }
        | Reason::LastPlace { .. }
        | Reason::LineCount { .. }
        | Reason::HandFit { .. }
        | Reason::LineFit { .. }
        | Reason::WhatIf { .. } => Vec::new(),
    }
}

/// Where the solver finds a move within its round: the rung of the
/// technique, the line (rows first), the place of the instance in the scan
/// of the line, and the position of the filled cell.
///
/// The techniques `pair`, `sandwich`, `sign` and `equal-pair-capped` scan
/// the positions of a line; the last one meets the cap before the pair ahead
/// of the cap behind it. `quota-full`, `cross-pair-count` and `last-one` try
/// rock and then paper, and `equal-pair-quota` and `last-pair` scan the
/// positions for each hand. A sign belongs to the line that its edge lies
/// in.
///
/// The reason and the action have passed [`conclusions`].
fn order(n: u8, link: &Implication) -> [usize; 5] {
    let position = |line: Line, cell: Cell| line.position(cell).map_or(0, usize::from);
    let (rung, line, first, second) = match &link.reason {
        Reason::Pair { line, cells, .. } => (0, *line, position(*line, cells[0]), 0),
        Reason::Sandwich { line, cells, .. } => (1, *line, position(*line, cells[0]), 0),
        Reason::Sign { edge, .. } => (2, edge.line(), usize::from(edge.position()), 0),
        Reason::QuotaFull { line, hand, .. } => (3, *line, hand.index(), 0),
        Reason::EqualPairCapped {
            line, edge, cap, ..
        } => {
            let slot = usize::from(edge.position());
            let behind = usize::from(position(*line, *cap) > slot);
            (4, *line, slot, behind)
        }
        Reason::EqualPairQuota {
            line, edge, hand, ..
        } => (5, *line, hand.index(), usize::from(edge.position())),
        Reason::CrossPairCount { line, hand, .. } => (6, *line, hand.index(), 0),
        Reason::LastOne { line, hand, .. } => (7, *line, hand.index(), 0),
        Reason::LastPair {
            line, edge, hand, ..
        } => (8, *line, hand.index(), usize::from(edge.position())),
        Reason::GroupCount { line, .. }
        | Reason::BalancedBlock { line, .. }
        | Reason::LineEnumeration { line, .. }
        | Reason::Rectangle { line, .. }
        | Reason::LastPlace { line, .. }
        | Reason::LineCount { line, .. }
        | Reason::HandFit { line, .. }
        | Reason::LineFit { line, .. } => (9, *line, 0, 0),
        Reason::LastHand { cell, .. } | Reason::WhatIf { cell, .. } => {
            (9, Line::Row(cell.row), 0, 0)
        }
    };
    [
        rung,
        line.index(n),
        first,
        second,
        position(line, link.action.cell()),
    ]
}

/// What is wrong with a reason of the three-hand game on a board of the
/// two-hand game.
fn of_three_hands() -> String {
    "the reason is one of the three-hand game".to_owned()
}

/// The other hand of the two-hand game.
fn other(hand: Hand) -> Result<Hand, String> {
    match hand {
        Hand::Rock => Ok(Hand::Paper),
        Hand::Paper => Ok(Hand::Rock),
        Hand::Scissors => Err("scissors are not a hand of the two-hand game".to_owned()),
    }
}

fn place(cell: Cell, hand: Hand) -> Action {
    Action::Place { cell, hand }
}

/// A cell in a message: its row and its column, counted from 0.
fn at(cell: Cell) -> String {
    format!("({}, {})", cell.row, cell.col)
}

/// An edge in a message: its two cells.
fn between(edge: Edge) -> String {
    let Cell { row, col } = edge.cell;
    match edge.line() {
        Line::Row(_) => format!("({row}, {col})-({row}, {})", usize::from(col) + 1),
        Line::Col(_) => format!("({row}, {col})-({}, {col})", usize::from(row) + 1),
    }
}

/// A full line in a message: the letters of its hands.
fn letters(hands: &[Hand]) -> String {
    hands.iter().map(|hand| hand.letter()).collect()
}

#[cfg(test)]
mod tests;
