//! What-if: a hand is tried in an empty cell, and what it forces is
//! followed until two forced moves contradict each other or a rule breaks.
//!
//! The search is defined step by step, so that everyone who follows the
//! definition finds the same chains:
//!
//! 1. The *assumptions* are tried in a fixed order: the empty cells in
//!    row-major order, and in each cell rock before paper.
//! 2. The board with the assumed hand is followed in *rounds*. A round
//!    takes the board as the round before left it and keeps every instance
//!    that a technique of [`IN_CHAIN`] has there, all of them and not only
//!    the first that fills a cell, in the order of the solver: by
//!    technique, by line with the rows first, and in the order of the scan.
//!    An instance gives one or more *pairs* of a cell and a hand, and it
//!    rests on its *premises*: the placed cells that its reason names,
//!    which for `last-one` are all placed cells of the line. The pairs of
//!    a round are applied together, and each of them is *derived* in that
//!    round.
//! 3. A round ends in a *contradiction* when it gives both hands to one
//!    cell, which then stays empty, or when the placed cells break a rule.
//!    The contradictions of a round have an order too: the conflicts by
//!    their cells in row-major order, then the broken rules as
//!    [`guchopa_core::violations`] lists them. The first round is the
//!    first that can end in one: the board with the assumed hand is not
//!    looked at before its moves are made. The end of the first round is
//!    looked at like that of any other, also when the round has no
//!    instance and makes no move: a hand that breaks a rule by itself is
//!    refuted there, with a chain of no deduction, whether or not another
//!    line of the board has an instance. On a board without a mistake the
//!    solver never asks about such a hand, because it is one that `pair`,
//!    `sandwich`, `sign` or `quota-full` rules out, and a what-if is
//!    tried only where no technique of a line applies. A board that
//!    breaks a rule before anything is assumed is outside of the
//!    definition: every assumption ends in the first round there, and the
//!    violation that it names may have nothing to do with its cell.
//! 4. A round without a contradiction and without an instance ends the
//!    search for this assumption: nothing follows from it. The
//!    contradiction is asked for first, in every round.
//! 5. The *chain* of a contradiction is what a reader has to follow to see
//!    it. It is made of *deductions*, each of which is one instance of one
//!    round with the pairs that the chain takes from it, and it is built
//!    from the contradiction backwards. Needed at first are the derived
//!    pairs of the cells of the contradiction: both pairs of the cell of a
//!    conflict, and for a broken rule the pair of every cell of it that
//!    the propagation filled. The cells of three equal hands are the
//!    three, those of a broken sign are its two ends, and those of a quota
//!    are all cells of the line that hold the hand. Then the rounds are
//!    gone through from the last to the first. While a pair of the round
//!    is needed, the instance of the round that gives the most needed
//!    pairs is taken, and of several the first in the order of the solver.
//!    The needed pairs that it gives are settled, with its reason, and the
//!    pairs that filled its premises are needed in their place. The
//!    *length* of the chain is the number of deductions taken: an instance
//!    counts once for everything that the chain takes from it, also where
//!    a cheaper technique gives one of its cells.
//! 6. The first round with a contradiction decides: the chain of the
//!    assumption is the shortest chain of that round, and the first of
//!    them in the order of the contradictions.
//! 7. The what-if of a board is the assumption with the shortest chain,
//!    and the first of them in the order of the assumptions. Its reason
//!    lists the deductions by their rounds and, within a round, in the
//!    order of the solver, and for each of them one move per pair taken,
//!    by the positions in its line.
//!
//! A chain never uses a what-if itself, nor a technique after `last-pair`.
//!
//! A pair belongs to one round. A cell is empty until the first round
//! with an instance that fills it, and that round either fills it or
//! leaves it in a conflict, which ends the propagation. So every instance
//! that gives a pair is of the same round, the cell of a conflict has two
//! pairs and every other cell that the propagation reached has one. The
//! premises of an instance were placed before its round, so their pairs
//! are of earlier rounds: the walk backwards never comes back to a round
//! that it has left, and it never takes a pair twice.
//!
//! # What the search leaves out
//!
//! [`Search::shortest`] finds the what-if of the definition, but it does
//! less work than the definition asks for, in five ways. Each of them
//! needs an argument, and each argument is about the definition above:
//! nine techniques in a chain, every instance kept, the length counted in
//! deductions.
//!
//! ## Assumptions that agree with a solution
//!
//! The search skips an assumption that agrees with a solution of the
//! board, which the exact solver provides. Every technique of a chain
//! concludes from one line, and what it concludes holds in every
//! completion of that line that keeps the rules, so it holds in every
//! solution of the board that it is applied to. By induction over the
//! rounds every pair of the propagation is one of that solution: no two
//! of them disagree on a cell, and the placed cells are a part of a board
//! that keeps every rule. The solution only saves work: whether and why
//! the other hand fails is still found by the techniques alone.
//!
//! ## Lines that did not change
//!
//! A round scans only the lines in which the round before placed a hand,
//! and the first round those of the assumed cell and the lines that have
//! an instance on the board as it is. No instance is lost: an instance of
//! a line sees nothing but that line, so a line that the round before
//! left alone had the same instance in that round, and its pairs were
//! applied then, which changed the line, or the round ended in a conflict
//! and with it the propagation. The lines are scanned technique by
//! technique in ascending order, rows first, so the instances arrive in
//! the order of the solver.
//!
//! ## Rules that cannot be broken yet
//!
//! After the first round every line is checked for a broken rule, later
//! only the lines in which the round placed a hand. A rule is about the
//! cells of one line, so a line without a new hand breaks nothing that it
//! did not break one round earlier, where the propagation would have
//! ended. Once a round is known to end in a contradiction, all broken
//! rules of the board are listed as the definition asks.
//!
//! ## Chains that are no shorter
//!
//! The what-if of a board is the first assumption among those with the
//! shortest chain, so an assumption matters only if its chain is shorter
//! than the best one so far: with a chain as long it comes too late. When
//! the best chain has no deduction, the search is over.
//!
//! ## Rounds that come too late
//!
//! The search also stops following an assumption once no shorter chain
//! can come any more. It relies on this: on a board that [`is_steady`], a
//! contradiction of round `r` has a chain of at least `r` deductions
//! whenever `r` is 2 or more. A chain may well have fewer deductions than
//! cells, since one deduction can fill several, but not fewer than
//! rounds. With a best chain of `b` deductions only the rounds up to
//! `b - 1` can end in a shorter one, and the first round, whose chains
//! have any length from none on.
//!
//! The chain of such a contradiction takes a deduction of round `r`: one
//! of the pairs needed at first is of that round, because the round
//! before would have ended in the contradiction otherwise. And whenever
//! the chain takes a deduction of a round `j` after the first, it takes
//! one of round `j - 1` as well, because every instance of round `j`, taken
//! or not, has a premise that round `j - 1` filled, and the pair of that
//! premise becomes needed. That gives one deduction per round back to
//! the first.
//!
//! To see that an instance of round `j` has such a premise, suppose that
//! all its premises were placed when round `j - 1` began, and look at its
//! line at that time. The cells that the instance fills were empty then.
//! It is enough to find an instance of round `j - 1` that fills one of
//! them: round `j - 1` did not end in a conflict, so it filled that cell,
//! which then is not empty in round `j`.
//!
//! - `pair`, `sandwich`, `sign` and `equal-pair-capped` ask for their
//!   premises, for empty cells and for signs. All of that was there, so
//!   the same instance was.
//! - `quota-full` and `equal-pair-quota` count the cells that hold a
//!   hand, and all of these are premises: the count was the same, and so
//!   was the instance, with at least the same cells to fill.
//! - `last-one` names every placed cell of its line as a premise. The
//!   line was the same, and so was the instance.
//! - `last-pair` names the cells that hold its hand, so the line lacked
//!   the hand twice then as well, and whatever round `j - 1` put into the
//!   line is the other hand. The line that the instance thinks through,
//!   with the hand in its two cells and the other hand in every other
//!   empty cell, was therefore the same line cell by cell and had the
//!   same flaw.
//! - `cross-pair-count` names the cells that hold its hand and counts the
//!   pairs of `x` between empty cells, and such a pair goes away when
//!   round `j - 1` fills one of its cells, which is no premise. One round
//!   earlier the line held the hand as often and had at least as many
//!   pairs, since more empty cells allow no fewer pairs. With as many
//!   pairs, the count was full then too. The pairs of either round cover
//!   the same number of cells, and round `j` has an empty cell beyond its
//!   pairs, so some cell that is empty in round `j` lay outside the pairs
//!   of round `j - 1`: the technique had an instance there that fills
//!   it. With more pairs, the line had more of them than its quota had
//!   room for. If it lacked the hand once, it had two pairs at least, and
//!   `last-one` found every cell blocked, because the hand in any one
//!   cell leaves a pair with the other hand twice: it filled the line
//!   with the other hand, and round `j - 1` ended in a conflict or with a
//!   broken sign. If it lacked the hand twice or more, it had three
//!   pairs, and that is what a steady board rules out. It lacked the hand
//!   at least once, as an instance needs a pair.
//!
//! The condition is needed. The tests of `reference` hold a board, built
//! by hand, on which two crossing lines have three pairs each and more
//! pairs than room; an assumption there ends in the third round with a
//! chain of two deductions, which a search that stops after two rounds
//! does not find. That board has wrong entries, since a line with more
//! pairs than room has no completion. Whether a board without a mistake
//! can get there inside a what-if is not known: no example was found, and
//! the proof does not need to know. On a board that is not steady the
//! search follows every assumption to its end.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Grid, Hand, Line, MAX_SIZE, Puzzle, Violation, violations};

use super::state::{State, TWO_HANDS};
use super::step::{Action, Contradiction, Implication, Reason};
use super::techniques::{IN_CHAIN, Instance, bits, scan_line};
use crate::{ExactSolver, Solver};

#[cfg(test)]
mod reference;
#[cfg(test)]
mod replay;

/// The largest number of cells of a line.
const MAX_CELLS: usize = MAX_SIZE as usize;

/// A full board of the two-hand game: for every row the cells that hold
/// paper.
type Papers = [u16; MAX_CELLS];

/// A set of cells: for every row the columns of its cells.
type Cells = [u16; MAX_CELLS];

/// A set of pairs of a cell and a hand, kept line by line: for every line
/// of the board, by its index, the positions that are in the set with rock
/// and those that are in it with paper. A pair is kept twice, in the row
/// and in the column of its cell, so that an instance of either line finds
/// its pairs in one word per hand.
#[derive(Debug, Clone, Copy)]
struct Pairs {
    lines: [[u16; 2]; 2 * MAX_CELLS],
}

impl Pairs {
    /// The set without a pair.
    const NONE: Pairs = Pairs {
        lines: [[0; 2]; 2 * MAX_CELLS],
    };

    /// Adds the pair of `cell` and `hand` on a board of size `n`.
    fn insert(&mut self, cell: Cell, hand: Hand, n: u8) {
        let [row, col] = cell.lines();
        self.lines[row.index(n)][hand.index()] |= 1 << cell.col;
        self.lines[col.index(n)][hand.index()] |= 1 << cell.row;
    }

    /// Removes the pair of `cell` and `hand` on a board of size `n`.
    fn remove(&mut self, cell: Cell, hand: Hand, n: u8) {
        let [row, col] = cell.lines();
        self.lines[row.index(n)][hand.index()] &= !(1 << cell.col);
        self.lines[col.index(n)][hand.index()] &= !(1 << cell.row);
    }

    /// The positions of `instance` whose pairs are in the set, for rock
    /// and for paper.
    fn given_by(&self, instance: &Instance, n: u8) -> [u16; 2] {
        let [rock, paper] = instance.places();
        let [with_rock, with_paper] = self.lines[instance.line().index(n)];
        [rock & with_rock, paper & with_paper]
    }
}

/// A deduction of a chain: an instance of the log with the pairs that the
/// chain takes from it.
#[derive(Debug, Clone, Copy)]
struct Taken {
    /// The place of the instance in the log.
    at: usize,
    /// The positions of its line that the chain fills with rock and with
    /// paper for its reason.
    given: [u16; 2],
}

/// How the propagation of an assumption ends when it ends badly.
#[derive(Debug, Clone, Copy)]
struct DeadEnd {
    /// The contradiction with the shortest chain.
    contradiction: Contradiction,
    /// The number of deductions of that chain.
    length: usize,
}

/// A hand that a cell cannot hold, as a what-if shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refutation {
    /// The cell of the assumption.
    pub(crate) cell: Cell,
    /// The hand that leads to a contradiction.
    pub(crate) assumed: Hand,
    /// The length of the chain: the number of deductions that lead from
    /// the assumption to the contradiction.
    pub(crate) length: usize,
}

/// The search for the what-if of a board.
///
/// A search keeps the memory that it works in and a solution of its last
/// board, so one search serves all boards of a puzzle, and best the
/// boards that a solver passes through on its way.
#[derive(Debug)]
pub(crate) struct Search<'a> {
    /// The puzzle of the boards, whose rules decide what a contradiction
    /// is.
    puzzle: &'a Puzzle,
    /// Every instance of the propagation that ran last, by the rounds
    /// and, within a round, in the order of the solver.
    log: Vec<Instance>,
    /// Where the rounds start in the log: the instances of round `r` are
    /// those from `starts[r - 1]` up to `starts[r]`.
    starts: Vec<usize>,
    /// The deductions of the chain of the dead end that the propagation
    /// ran into, in the order in which the chain takes them.
    chain: Vec<Taken>,
    /// The deductions of a chain that is being built.
    building: Vec<Taken>,
    /// The cells at a dead end, for the list of the broken rules.
    cells: Option<Grid>,
    /// A solution of the board that [`Search::shortest`] saw last, if it
    /// had one: for every row the cells that hold paper.
    solution: Option<Papers>,
}

impl<'a> Search<'a> {
    /// A search on boards of `puzzle`.
    pub(crate) fn new(puzzle: &'a Puzzle) -> Search<'a> {
        Search {
            puzzle,
            log: Vec::new(),
            starts: Vec::new(),
            chain: Vec::new(),
            building: Vec::new(),
            cells: None,
            solution: None,
        }
    }

    /// The what-if of `board`: the assumption with the shortest chain, and
    /// of several the first one, the cells in row-major order and rock
    /// before paper. `None` when no assumption leads to a contradiction
    /// with a chain of at most `limit` deductions.
    pub(crate) fn shortest(&mut self, board: &State, limit: usize) -> Option<Refutation> {
        let busy = busy_lines(board);
        let steady = is_steady(board);
        let solution = self.solution_of(board);
        let mut best: Option<Refutation> = None;
        for (view, row) in board.lines().zip(0..usize::from(board.size())) {
            for pos in bits(view.empty()) {
                let cell = view.line().cell(pos);
                // The hand that a solution of the board has in the cell
                // leads to no contradiction: a forced move holds in every
                // solution, so the moves never leave this one.
                let solved = solution.map(|papers| {
                    if papers[row] >> pos & 1 != 0 {
                        Hand::Paper
                    } else {
                        Hand::Rock
                    }
                });
                for (assumed, _) in TWO_HANDS {
                    if solved == Some(assumed) {
                        continue;
                    }
                    // Only a shorter chain replaces the one that was found
                    // first.
                    let bound = best.map_or(limit.saturating_add(1), |best| best.length);
                    if bound == 0 {
                        return best;
                    }
                    // On a steady board a contradiction of a later round
                    // has a chain of at least as many deductions as the
                    // round counts, which is no shorter chain from the
                    // round `bound` on. The first round may end in a chain
                    // without a deduction.
                    let rounds = if steady {
                        (bound - 1).max(1)
                    } else {
                        usize::MAX
                    };
                    let length = self
                        .follow(board, busy, cell, assumed, rounds)
                        .map(|dead_end| dead_end.length);
                    if let Some(length) = length.filter(|&length| length < bound) {
                        best = Some(Refutation {
                            cell,
                            assumed,
                            length,
                        });
                    }
                }
            }
        }
        best
    }

    /// A solution of the puzzle that holds the cells of `board`, or `None`
    /// when there is none.
    ///
    /// The solution of the last board serves again for as long as the
    /// boards agree with it, which the boards of a solver do: every step
    /// puts a hand of every solution on the board.
    fn solution_of(&mut self, board: &State) -> Option<Papers> {
        let rows = || board.lines().take(usize::from(board.size()));
        let agrees = |papers: &Papers| {
            rows().zip(papers).all(|(view, &paper)| {
                view.held(Hand::Paper) & !paper == 0 && view.held(Hand::Rock) & paper == 0
            })
        };
        if !self.solution.as_ref().is_some_and(agrees) {
            self.solution = a_solution(self.puzzle, board);
        }
        self.solution
    }

    /// The reason of the step that `refutation` makes on `board`, where
    /// [`Search::shortest`] found it.
    pub(crate) fn reason(&mut self, board: &State, refutation: &Refutation) -> Reason {
        self.explain(board, refutation.cell, refutation.assumed)
            .expect("the assumption was refuted on this board")
    }

    /// Why the empty cell `cell` of `board` cannot hold `assumed`, or
    /// `None` when the forced moves lead to no contradiction.
    pub(crate) fn explain(&mut self, board: &State, cell: Cell, assumed: Hand) -> Option<Reason> {
        let dead_end = self.follow(board, busy_lines(board), cell, assumed, usize::MAX)?;
        // The log is in the order of the chain: by the rounds, and within
        // a round in the order of the solver.
        self.chain.sort_unstable_by_key(|taken| taken.at);
        let mut chain: Vec<Implication> = Vec::new();
        let mut round = 1;
        for taken in &self.chain {
            while self.starts[round] <= taken.at {
                round += 1;
            }
            let instance = &self.log[taken.at];
            let reason = instance.reason();
            let [rock, paper] = taken.given;
            for pos in bits(rock | paper) {
                let hand = if rock >> pos & 1 != 0 {
                    Hand::Rock
                } else {
                    Hand::Paper
                };
                chain.push(Implication {
                    round: round as u16,
                    action: Action::Place {
                        cell: instance.line().cell(pos),
                        hand,
                    },
                    reason: reason.clone(),
                });
            }
        }
        debug_assert_eq!(self.chain.len(), dead_end.length);
        Some(Reason::WhatIf {
            cell,
            assumed,
            chain,
            contradiction: dead_end.contradiction,
        })
    }

    /// Follows what `assumed` in the empty cell `cell` of `board` forces,
    /// round by round, up to the first round that ends in a contradiction.
    /// Returns `None` when nothing follows any more, or when `rounds`
    /// rounds have passed without a contradiction.
    ///
    /// `busy` holds the lines of the board that have an instance before
    /// anything is assumed. Afterwards the log holds every instance of the
    /// propagation and, at a dead end, the chain of the search its chain.
    fn follow(
        &mut self,
        board: &State,
        busy: u32,
        cell: Cell,
        assumed: Hand,
        rounds: usize,
    ) -> Option<DeadEnd> {
        let n = board.size();
        let every_line = u32::MAX >> (u32::BITS - 2 * u32::from(n));
        let mut state = board.clone();
        state.place(cell, assumed);
        self.log.clear();
        self.starts.clear();
        self.starts.push(0);
        // The cells that the propagation has filled.
        let mut derived: Cells = [0; MAX_CELLS];

        // A line has an instance only if it had one on the board or has
        // changed since: a line that the last round left alone had its
        // instances applied in that round, which would have changed it.
        let mut changed = busy | lines_of(cell, n);
        // Every round but the last fills a cell, so the rounds end long
        // before the limit of the definition.
        let last = 2 * u16::from(n) * u16::from(n);
        let last = u16::try_from(rounds).map_or(last, |rounds| rounds.min(last));
        for round in 1..=last {
            let start = self.log.len();
            // For every row, the cells that the round fills with rock and
            // with paper.
            let mut fresh = [[0u16; 2]; MAX_CELLS];
            for &technique in IN_CHAIN {
                for index in ones(changed) {
                    let view = state.view(Line::from_index(index, n));
                    let log = &mut self.log;
                    let _ = scan_line(technique, &view, 0, &mut |instance| {
                        for (cell, hand) in instance.placements() {
                            fresh[usize::from(cell.row)][hand.index()] |= 1 << cell.col;
                        }
                        log.push(*instance);
                        ControlFlow::Continue(())
                    });
                }
            }
            self.starts.push(self.log.len());

            // The pairs are applied together. A cell with two hands stays
            // empty.
            changed = 0;
            let mut conflict = false;
            for (row, &[rock, paper]) in (0..n).zip(&fresh) {
                conflict |= rock & paper != 0;
                derived[usize::from(row)] |= rock ^ paper;
                for (hand, cols) in [(Hand::Rock, rock & !paper), (Hand::Paper, paper & !rock)] {
                    for col in bits(cols) {
                        let cell = Cell::new(row, col);
                        state.place(cell, hand);
                        changed |= lines_of(cell, n);
                    }
                }
            }

            // A rule breaks in a line that changed. After the first round
            // every line is looked at, for what the board and the
            // assumption break by themselves.
            let suspects = if round == 1 { every_line } else { changed };
            let broken =
                ones(suspects).any(|index| state.view(Line::from_index(index, n)).is_broken());
            if conflict || broken {
                return Some(self.dead_end(&state, &fresh, &derived));
            }
            if self.log.len() == start {
                return None;
            }
        }
        None
    }

    /// The contradiction with the shortest chain among those of the round
    /// that the log ends with, and the first of several: the conflicts
    /// come first, by their cells in row-major order, and then the broken
    /// rules in the order of [`violations`]. The chain of the search is
    /// the chain of that contradiction afterwards.
    ///
    /// `state` is the board after the round, `fresh` holds, for every row,
    /// the cells that the round gives each hand, and `derived` the cells
    /// that the propagation has filled.
    fn dead_end(
        &mut self,
        state: &State,
        fresh: &[[u16; 2]; MAX_CELLS],
        derived: &Cells,
    ) -> DeadEnd {
        let n = state.size();
        let mut best: Option<DeadEnd> = None;
        // The pair of a cell of a broken rule, if the propagation filled
        // the cell.
        let pair_of = |needed: &mut Pairs, cell: Cell| {
            if derived[usize::from(cell.row)] >> cell.col & 1 != 0 {
                let hand = state.get(cell).expect("the propagation filled the cell");
                needed.insert(cell, hand, n);
            }
        };

        for (row, &[rock, paper]) in (0..n).zip(fresh) {
            for col in bits(rock & paper) {
                let cell = Cell::new(row, col);
                // Both hands of the cell have to be explained.
                let mut needed = Pairs::NONE;
                needed.insert(cell, Hand::Rock, n);
                needed.insert(cell, Hand::Paper, n);
                self.keep_shorter(
                    &mut best,
                    Contradiction::Conflict { cell },
                    needed,
                    state,
                    derived,
                );
            }
        }

        let mut cells = self.cells.take().unwrap_or_else(|| Grid::new(n));
        state.write_to(&mut cells);
        for violation in violations(self.puzzle, &cells) {
            let mut needed = Pairs::NONE;
            match violation {
                Violation::Triple { line, start, .. } => {
                    for pos in start..start + 3 {
                        pair_of(&mut needed, line.cell(pos));
                    }
                }
                // Every cell that holds the hand counts, so that a reader
                // of the chain can count them again.
                Violation::Quota { line, hand, .. } => {
                    for pos in bits(state.view(line).held(hand)) {
                        pair_of(&mut needed, line.cell(pos));
                    }
                }
                Violation::Sign { edge } => {
                    pair_of(&mut needed, edge.first());
                    pair_of(&mut needed, edge.second());
                }
            }
            self.keep_shorter(
                &mut best,
                Contradiction::Rule { violation },
                needed,
                state,
                derived,
            );
        }
        self.cells = Some(cells);
        best.expect("the round ends in a conflict or breaks a rule")
    }

    /// Builds the chain of `contradiction`, whose cells have the derived
    /// pairs `needed`, and makes it the chain of the search if it has
    /// fewer deductions than `best`.
    fn keep_shorter(
        &mut self,
        best: &mut Option<DeadEnd>,
        contradiction: Contradiction,
        needed: Pairs,
        state: &State,
        derived: &Cells,
    ) {
        let length = self.build(needed, state, derived);
        if best.is_none_or(|best| length < best.length) {
            *best = Some(DeadEnd {
                contradiction,
                length,
            });
            std::mem::swap(&mut self.chain, &mut self.building);
        }
    }

    /// Builds the chain of a contradiction of the last round of the log
    /// from the pairs that are `needed` for it, and returns the number of
    /// its deductions.
    ///
    /// The rounds are gone through from the last to the first. While a
    /// pair of the round is needed, the instance of the round that gives
    /// the most needed pairs is taken, the first of several; its needed
    /// pairs are settled, and the pairs of its premises that the
    /// propagation filled are needed instead. `state` is the board after
    /// the last round and `derived` holds the cells that the propagation
    /// has filled.
    fn build(&mut self, mut needed: Pairs, state: &State, derived: &Cells) -> usize {
        let n = state.size();
        self.building.clear();
        for round in (1..self.starts.len()).rev() {
            let instances = self.starts[round - 1]..self.starts[round];
            loop {
                // A pair of the round is given by an instance of the
                // round, so the round is done when no instance gives a
                // needed pair.
                let mut most = 0;
                let mut taken = None;
                for at in instances.clone() {
                    let given = needed.given_by(&self.log[at], n);
                    let count = given[0].count_ones() + given[1].count_ones();
                    if count > most {
                        most = count;
                        taken = Some(Taken { at, given });
                    }
                }
                let Some(taken) = taken else {
                    break;
                };
                let instance = &self.log[taken.at];
                let line = instance.line();
                for (hand, _) in TWO_HANDS {
                    for pos in bits(taken.given[hand.index()]) {
                        needed.remove(line.cell(pos), hand, n);
                    }
                }
                for pos in bits(instance.premises()) {
                    let cell = line.cell(pos);
                    if derived[usize::from(cell.row)] >> cell.col & 1 != 0 {
                        let hand = state.get(cell).expect("a premise is a placed cell");
                        needed.insert(cell, hand, n);
                    }
                }
                self.building.push(taken);
            }
        }
        self.building.len()
    }
}

/// One solution of `puzzle` that holds the cells of `board`, or `None`
/// when the board has no solution.
fn a_solution(puzzle: &Puzzle, board: &State) -> Option<Papers> {
    let placed = Puzzle::new(puzzle.rules(), board.to_grid(), puzzle.signs().clone()).ok()?;
    let solution = ExactSolver::new().solve(&placed, 1).pop()?;
    let mut papers = [0; MAX_CELLS];
    for (cell, hand) in solution.iter() {
        if hand == Hand::Paper {
            papers[usize::from(cell.row)] |= 1 << cell.col;
        }
    }
    Some(papers)
}

/// The lines of `board` in which a technique of [`IN_CHAIN`] has an
/// instance, as a set of the indices of the lines.
fn busy_lines(board: &State) -> u32 {
    let mut busy = 0;
    for (index, view) in board.lines().enumerate() {
        let has_instance = IN_CHAIN.iter().any(|&technique| {
            scan_line(technique, &view, 0, &mut |_| ControlFlow::Break(())).is_break()
        });
        busy |= u32::from(has_instance) << index;
    }
    busy
}

/// Whether no line of `board` has three `x` between six different cells,
/// whatever the cells hold.
///
/// On such a board an instance of a round of a what-if rests on a cell that
/// the round before it filled; the [module](self) tells why.
fn is_steady(board: &State) -> bool {
    board.lines().all(|view| {
        // The slots are taken from the first one on, which finds as many
        // separate ones as there are.
        let mut open = view.differ();
        let mut pairs = 0;
        while open != 0 {
            let first = open & open.wrapping_neg();
            pairs += 1;
            open &= !(first | first << 1);
        }
        pairs < 3
    })
}

/// The row and the column of `cell` on a board of size `n`, as a set of
/// the indices of the lines.
fn lines_of(cell: Cell, n: u8) -> u32 {
    let [row, col] = cell.lines();
    1 << row.index(n) | 1 << col.index(n)
}

/// Iterates over the elements of a set of small numbers in ascending
/// order.
fn ones(set: u32) -> impl Iterator<Item = usize> {
    let mut rest = set;
    std::iter::from_fn(move || {
        (rest != 0).then(|| {
            let index = rest.trailing_zeros() as usize;
            rest &= rest - 1;
            index
        })
    })
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Dir, Edge, Sign};

    use super::*;
    use crate::logic::step::{Witness, deductions};

    fn cell(row: u8, col: u8) -> Cell {
        Cell::new(row, col)
    }

    fn right(row: u8, col: u8) -> Edge {
        Edge::new(cell(row, col), Dir::Right)
    }

    fn down(row: u8, col: u8) -> Edge {
        Edge::new(cell(row, col), Dir::Down)
    }

    /// A move of a chain: it puts `hand` into the cell in the given row
    /// and column in the given round, for `reason`.
    fn link(round: u16, row: u8, col: u8, hand: Hand, reason: &Reason) -> Implication {
        Implication {
            round,
            action: Action::Place {
                cell: cell(row, col),
                hand,
            },
            reason: reason.clone(),
        }
    }

    /// The reason of a move that a sign forces from the cell `from`, which
    /// holds `hand`.
    fn sign(edge: Edge, sign: Sign, from: Cell, hand: Hand) -> Reason {
        Reason::Sign {
            edge,
            sign,
            from,
            hand,
        }
    }

    /// The puzzle that `text` draws.
    fn puzzle(text: &str) -> Puzzle {
        text.parse().expect("the text draws a board")
    }

    /// Why the cell in the given row and column of the board that `text`
    /// draws cannot hold `assumed`, and the number of instances that the
    /// propagation keeps before the search ends.
    fn explain(text: &str, row: u8, col: u8, assumed: Hand) -> (Option<Reason>, usize) {
        let puzzle = puzzle(text);
        let state = State::new(&puzzle, puzzle.givens());
        let mut search = Search::new(&puzzle);
        let reason = search.explain(&state, cell(row, col), assumed);
        // The definition, written down plainly, agrees.
        let expected = reference::explain(&puzzle, puzzle.givens(), cell(row, col), assumed);
        assert_eq!(reason, expected);
        (reason, search.log.len())
    }

    /// The what-if of the board that `text` draws among the chains of at
    /// most `limit` deductions.
    fn shortest(text: &str, limit: usize) -> Option<Refutation> {
        let puzzle = puzzle(text);
        let state = State::new(&puzzle, puzzle.givens());
        Search::new(&puzzle).shortest(&state, limit)
    }

    /// A rock in the first cell of the first row makes the second cell a
    /// paper, between two rocks, and a rock, by the sign.
    const CONFLICT: &str = "
        +-----------------+
        | .=. R . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        +-----------------+";

    #[test]
    fn two_moves_that_disagree_on_a_cell_are_a_conflict() {
        let (reason, instances) = explain(CONFLICT, 0, 0, R);
        let sandwich = Reason::Sandwich {
            line: Line::Row(0),
            cells: [cell(0, 0), cell(0, 2)],
            hand: R,
        };
        let expected = Reason::WhatIf {
            cell: cell(0, 0),
            assumed: R,
            chain: vec![
                link(1, 0, 1, P, &sandwich),
                link(1, 0, 1, R, &sign(right(0, 0), Sign::Same, cell(0, 0), R)),
            ],
            contradiction: Contradiction::Conflict { cell: cell(0, 1) },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(instances, 2);
    }

    /// A paper in the last cell of the second row fills the row. Its two
    /// rocks in the middle are copied into the first row by the signs.
    const BELOW_A_ROCK: &str = "
        +-------------+
        | . . . R . . |
        |   = =       |
        | P . . P . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";

    #[test]
    fn three_equal_hands_in_a_row_are_a_contradiction() {
        let (reason, instances) = explain(BELOW_A_ROCK, 1, 5, P);
        let full = Reason::QuotaFull {
            line: Line::Row(1),
            hand: P,
            cells: vec![cell(1, 0), cell(1, 3), cell(1, 5)],
        };
        let expected = Reason::WhatIf {
            cell: cell(1, 5),
            assumed: P,
            chain: vec![
                link(1, 1, 1, R, &full),
                link(1, 1, 2, R, &full),
                link(2, 0, 1, R, &sign(down(0, 1), Sign::Same, cell(1, 1), R)),
                link(2, 0, 2, R, &sign(down(0, 2), Sign::Same, cell(1, 2), R)),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Triple {
                    line: Line::Row(0),
                    start: 1,
                    hand: R,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        // The full row gives both rocks at once: the chain has three
        // deductions for its four cells.
        assert_eq!(length(&reason), 3);
        // The full row and the two signs are three of the four instances.
        // The fourth is the sandwich of the last two papers of the second
        // row, which the three rocks do not rest on.
        assert_eq!(instances, 4);
    }

    #[test]
    fn a_hand_too_many_in_a_line_is_a_contradiction() {
        let (reason, instances) = explain(
            "
            +-------------+
            | R . . R . . |
            |   =     =   |
            | . . P . . P |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
            1,
            0,
            P,
        );
        let full = Reason::QuotaFull {
            line: Line::Row(1),
            hand: P,
            cells: vec![cell(1, 0), cell(1, 2), cell(1, 5)],
        };
        // The chain names every move that fills a cell with one of the
        // four rocks, so that a reader can count them. The second cell of
        // the second row lies between two papers, and a sandwich, the
        // cheaper technique, makes it a rock as well. But the full row
        // gives that cell and the fifth one, and the chain takes one
        // deduction for both. The fourth cell, which the full row fills
        // too, is not needed and not in the chain.
        let expected = Reason::WhatIf {
            cell: cell(1, 0),
            assumed: P,
            chain: vec![
                link(1, 1, 1, R, &full),
                link(1, 1, 4, R, &full),
                link(2, 0, 1, R, &sign(down(0, 1), Sign::Same, cell(1, 1), R)),
                link(2, 0, 4, R, &sign(down(0, 4), Sign::Same, cell(1, 4), R)),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Quota {
                    line: Line::Row(0),
                    hand: R,
                    count: 4,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(length(&reason), 3);
        // Three more instances have nothing to do with the chain: the
        // sandwich, and in the second round the two that the fourth
        // column has for the cells below its two rocks.
        assert_eq!(instances, 6);
    }

    #[test]
    fn two_hands_that_break_a_sign_are_a_contradiction() {
        let (reason, instances) = explain(
            "
            +-------------+
            | . .x. . . . |
            |   = =       |
            | P . . P . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
            1,
            5,
            P,
        );
        let full = Reason::QuotaFull {
            line: Line::Row(1),
            hand: P,
            cells: vec![cell(1, 0), cell(1, 3), cell(1, 5)],
        };
        let expected = Reason::WhatIf {
            cell: cell(1, 5),
            assumed: P,
            chain: vec![
                link(1, 1, 1, R, &full),
                link(1, 1, 2, R, &full),
                link(2, 0, 1, R, &sign(down(0, 1), Sign::Same, cell(1, 1), R)),
                link(2, 0, 2, R, &sign(down(0, 2), Sign::Same, cell(1, 2), R)),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Sign { edge: right(0, 1) },
            },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(length(&reason), 3);
        assert_eq!(instances, 4);
    }

    #[test]
    fn an_assumption_that_forces_nothing_is_not_refuted() {
        assert_eq!(explain(BELOW_A_ROCK, 1, 5, R), (None, 0));
        assert_eq!(explain(BELOW_A_ROCK, 5, 5, P), (None, 0));
    }

    #[test]
    fn an_assumption_whose_moves_run_out_is_not_refuted() {
        // A rock in the second cell of the second row is copied into the
        // first row, where it makes a paper between two rocks, which is
        // copied back and completes the second row. That takes a sign, a
        // sandwich, a sign, and a pair and the full row at once. The first
        // row finds its paper a second time, as the cell that cannot take
        // its last rock, and the second and the third column find two
        // instances each for the cells below their two equal hands. Then
        // nothing follows.
        assert_eq!(explain(BELOW_A_ROCK, 1, 1, R), (None, 10));
    }

    /// The number of deductions in the chain of a what-if.
    fn length(reason: &Option<Reason>) -> usize {
        match reason {
            Some(Reason::WhatIf { chain, .. }) => deductions(chain).count(),
            other => panic!("not a what-if: {other:?}"),
        }
    }

    /// The chain and the contradiction of a what-if.
    fn parts(reason: Option<Reason>) -> (Vec<Implication>, Contradiction) {
        match reason {
            Some(Reason::WhatIf {
                chain,
                contradiction,
                ..
            }) => (chain, contradiction),
            other => panic!("not a what-if: {other:?}"),
        }
    }

    #[test]
    fn a_later_contradiction_with_a_shorter_chain_wins() {
        // The two pairs of papers put rocks into the third and the fourth
        // cell of the third row, whatever is assumed. A rock in its last
        // cell is copied into the fifth cell. The row then holds four
        // rocks in a row. The three in the middle come first among the
        // broken rules and take three deductions; the last three hold the
        // assumed rock and take two.
        let (reason, instances) = explain(
            "
            +-------------+
            | . . P . . . |
            |             |
            | . . P . . . |
            |             |
            | . . . . .=. |
            |             |
            | . . . P . . |
            |             |
            | . . . P . . |
            |             |
            | . . . . . . |
            +-------------+",
            2,
            5,
            R,
        );
        let above = Reason::Pair {
            line: Line::Col(3),
            cells: [cell(3, 3), cell(4, 3)],
            hand: P,
        };
        let expected = Reason::WhatIf {
            cell: cell(2, 5),
            assumed: R,
            chain: vec![
                link(1, 2, 3, R, &above),
                link(1, 2, 4, R, &sign(right(2, 4), Sign::Same, cell(2, 5), R)),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Triple {
                    line: Line::Row(2),
                    start: 3,
                    hand: R,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        // The round has five instances, and two of them make the chain:
        // each of the two columns finds its rocks twice, by the pair and
        // as the cells that cannot take its last paper.
        assert_eq!(instances, 5);
    }

    #[test]
    fn of_two_contradictions_with_equal_chains_the_first_wins() {
        // A rock in the middle is copied to the left, to the right and
        // downwards, and the rock above it asks for a paper below the two.
        // The conflict and the three rocks of the row take two deductions
        // each, and a conflict comes before a broken rule.
        let (reason, _) = explain(
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . R . . . |
            |             |
            | . .=.=. . . |
            |     =       |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
            2,
            2,
            R,
        );
        let (chain, contradiction) = parts(reason);
        assert_eq!(contradiction, Contradiction::Conflict { cell: cell(3, 2) });
        assert_eq!(deductions(&chain).count(), 2);

        // Three rocks in the row and three in the column take two
        // deductions each, and the rows come before the columns.
        let (reason, instances) = explain(
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |     =       |
            | . .=.=. . . |
            |     =       |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
            2,
            2,
            R,
        );
        let (chain, contradiction) = parts(reason);
        let row = Violation::Triple {
            line: Line::Row(2),
            start: 1,
            hand: R,
        };
        assert_eq!(contradiction, Contradiction::Rule { violation: row });
        assert_eq!(deductions(&chain).count(), 2);
        assert_eq!(instances, 4);
    }

    /// Three cells that the signs ask to hold one hand, twice. Neither
    /// hand fits any of the six cells, nor the cell before or behind the
    /// three, and the chain has two deductions every time.
    const TWO_TRIPLES: &str = "
        +-------------+
        | . . . . . . |
        |             |
        | . .=.=. . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | .=.=. . . . |
        |             |
        | . . . . . . |
        +-------------+";

    #[test]
    fn of_two_assumptions_with_equal_chains_the_first_is_refuted() {
        let cells = [
            (1, 0),
            (1, 1),
            (1, 2),
            (1, 3),
            (1, 4),
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
        ];
        for (row, col) in cells {
            for assumed in [R, P] {
                let reason = explain(TWO_TRIPLES, row, col, assumed).0;
                assert_eq!(length(&reason), 2, "{row} {col} {assumed:?}");
            }
        }
        // The first cell in row-major order, and rock before paper.
        let first = Refutation {
            cell: cell(1, 0),
            assumed: R,
            length: 2,
        };
        assert_eq!(shortest(TWO_TRIPLES, 12), Some(first));
        assert_eq!(shortest(TWO_TRIPLES, 2), Some(first));
        // A chain beyond the limit is no what-if.
        assert_eq!(shortest(TWO_TRIPLES, 1), None);
        assert_eq!(shortest(TWO_TRIPLES, 0), None);
    }

    #[test]
    fn a_deduction_counts_once_for_all_its_cells() {
        // A rock before the three cells makes the first two of them
        // papers, as an equal pair next to a rock. The other pair, the
        // second and the third cell, cannot take the last two rocks of
        // the row, because the first pair would break its sign then: two
        // papers as well. That makes three papers in a row in one round.
        let (reason, instances) = explain(TWO_TRIPLES, 1, 0, R);
        let capped = Reason::EqualPairCapped {
            line: Line::Row(1),
            edge: right(1, 1),
            cap: cell(1, 0),
            hand: R,
        };
        let last_pair = Reason::LastPair {
            line: Line::Row(1),
            edge: right(1, 2),
            hand: R,
            cells: vec![cell(1, 0)],
            witness: Witness::Sign { edge: right(1, 1) },
        };
        let expected = Reason::WhatIf {
            cell: cell(1, 0),
            assumed: R,
            chain: vec![
                link(1, 1, 1, P, &capped),
                link(1, 1, 2, P, &capped),
                link(1, 1, 3, P, &last_pair),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Triple {
                    line: Line::Row(1),
                    start: 1,
                    hand: P,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        // Three cells, two deductions: the first pair counts once, and of
        // the second pair the chain needs one cell only.
        assert_eq!(length(&reason), 2);
        // The first pair cannot take the last two rocks either, next to a
        // rock: an instance that gives what the chain has already.
        assert_eq!(instances, 3);
    }

    #[test]
    fn of_two_instances_that_give_as_much_the_first_is_taken() {
        // A rock in the first of the three cells is copied into the
        // second, and two instances make the second and the third cell
        // papers: an equal pair next to a rock, and an equal pair that
        // cannot take the last two rocks of the row, which would be three
        // in a row. Each gives one of the two hands of the conflict. The
        // chain names the one that the solver finds first.
        let (reason, instances) = explain(TWO_TRIPLES, 1, 1, R);
        let capped = Reason::EqualPairCapped {
            line: Line::Row(1),
            edge: right(1, 2),
            cap: cell(1, 1),
            hand: R,
        };
        let expected = Reason::WhatIf {
            cell: cell(1, 1),
            assumed: R,
            chain: vec![
                link(1, 1, 2, R, &sign(right(1, 1), Sign::Same, cell(1, 1), R)),
                link(1, 1, 2, P, &capped),
            ],
            contradiction: Contradiction::Conflict { cell: cell(1, 2) },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(instances, 3);
    }

    #[test]
    fn a_shorter_chain_wins_over_an_earlier_cell() {
        let text = "
            +-------------+
            | . . . R . . |
            |   = =       |
            | P . . P . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . .=.=. . . |
            +-------------+";
        // Four cells in three deductions.
        let (chain, _) = parts(explain(text, 1, 5, P).0);
        assert_eq!((chain.len(), deductions(&chain).count()), (4, 3));
        let shorter = Refutation {
            cell: cell(5, 0),
            assumed: R,
            length: 2,
        };
        assert_eq!(shortest(text, 12), Some(shorter));
        // The longer chain is within the limit as well and still loses.
        assert_eq!(shortest(text, 3), Some(shorter));
        assert_eq!(shortest(text, 2), Some(shorter));
        assert_eq!(shortest(text, 1), None);
    }

    /// Four rocks in a row, which are three rocks in a row twice. A paper
    /// in the first cell of the first row makes the equal pair behind it
    /// rocks, the sign below the fourth cell makes that one a rock, and
    /// the fifth cell holds a rock.
    const FOUR_BEHIND_A_PAPER: &str = "
        +-------------+
        | . .=. . R . |
        |       =     |
        | . . . R . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";

    #[test]
    fn of_two_chains_with_as_many_deductions_the_first_wins_with_more_cells() {
        // The first three rocks take the pair, for two cells, and the
        // sign. The last three take the pair, for one cell, and the sign:
        // two deductions as well, for two cells instead of three. A count
        // of the cells would choose them; the count of the deductions is
        // a tie, and the three rocks that are found first win.
        let (reason, instances) = explain(FOUR_BEHIND_A_PAPER, 0, 0, P);
        let capped = Reason::EqualPairCapped {
            line: Line::Row(0),
            edge: right(0, 1),
            cap: cell(0, 0),
            hand: P,
        };
        let expected = Reason::WhatIf {
            cell: cell(0, 0),
            assumed: P,
            chain: vec![
                link(1, 0, 3, R, &sign(down(0, 3), Sign::Same, cell(1, 3), R)),
                link(1, 0, 1, R, &capped),
                link(1, 0, 2, R, &capped),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Triple {
                    line: Line::Row(0),
                    start: 1,
                    hand: R,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        // The third instance sees that the pair cannot take the last two
        // papers of the row.
        assert_eq!(instances, 3);
    }

    /// Four rocks in a row again. The second cell of the first row takes
    /// its rock from the sign below it, the third from the paper below it
    /// if there is one, and the equal pair before the paper is two rocks.
    const FOUR_BEFORE_A_PAPER: &str = "
        +-------------+
        | . . . .=. P |
        |   = x       |
        | . R . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";

    #[test]
    fn of_two_chains_with_as_many_cells_the_one_with_fewer_deductions_wins() {
        // The first three rocks take three deductions: two signs and the
        // pair, for one cell. The last three take two: one sign and the
        // pair, for both cells. A count of the cells would be a tie, which
        // the first three would win; the count of the deductions is not.
        let (reason, instances) = explain(FOUR_BEFORE_A_PAPER, 1, 2, P);
        let capped = Reason::EqualPairCapped {
            line: Line::Row(0),
            edge: right(0, 3),
            cap: cell(0, 5),
            hand: P,
        };
        let expected = Reason::WhatIf {
            cell: cell(1, 2),
            assumed: P,
            chain: vec![
                link(1, 0, 2, R, &sign(down(0, 2), Sign::Differ, cell(1, 2), P)),
                link(1, 0, 3, R, &capped),
                link(1, 0, 4, R, &capped),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Triple {
                    line: Line::Row(0),
                    start: 2,
                    hand: R,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(instances, 4);
    }

    #[test]
    fn a_last_pair_of_a_chain_rests_on_the_cells_of_its_witness() {
        // A rock in the last cell of the second row is copied into the
        // first row, and it fills the second row, whose second cell
        // becomes a paper. The fifth cell of the first row is a paper
        // whatever is assumed, by the sign below it. Now the first row
        // lacks two rocks, and its equal pair cannot take them: the third
        // to the fifth cell would be papers. So the pair is two papers,
        // while the `x` below its second cell asks for a rock there.
        let (reason, _) = explain(
            "
            +-------------+
            | .=. . . . . |
            |   x     = = |
            | R . . R P . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
            1,
            5,
            R,
        );
        let last_pair = Reason::LastPair {
            line: Line::Row(0),
            edge: right(0, 0),
            hand: R,
            cells: vec![cell(0, 5)],
            witness: Witness::Triple {
                cells: [cell(0, 2), cell(0, 3), cell(0, 4)],
                hand: P,
            },
        };
        let full = Reason::QuotaFull {
            line: Line::Row(1),
            hand: R,
            cells: vec![cell(1, 0), cell(1, 3), cell(1, 5)],
        };
        // The pair rests on the rock of the row and on the paper in the
        // fifth cell, which is one of the three cells of its witness. The
        // sign that gives this paper is in the chain for no other reason:
        // the three papers would stand in a row with the cell empty as
        // well, but a reader is shown the paper and has to find it there.
        let expected = Reason::WhatIf {
            cell: cell(1, 5),
            assumed: R,
            chain: vec![
                link(1, 0, 4, P, &sign(down(0, 4), Sign::Same, cell(1, 4), P)),
                link(1, 0, 5, R, &sign(down(0, 5), Sign::Same, cell(1, 5), R)),
                link(1, 1, 1, P, &full),
                link(2, 0, 1, R, &sign(down(0, 1), Sign::Differ, cell(1, 1), P)),
                link(2, 0, 1, P, &last_pair),
            ],
            contradiction: Contradiction::Conflict { cell: cell(0, 1) },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(length(&reason), 5);
    }

    #[test]
    fn one_deduction_can_be_a_whole_chain() {
        // A paper in the first cell is the third paper of the row, which
        // leaves three rocks for the three cells behind it.
        let (reason, _) = explain(
            "
            +-------------+
            | . . . . P P |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
            0,
            0,
            P,
        );
        let full = Reason::QuotaFull {
            line: Line::Row(0),
            hand: P,
            cells: vec![cell(0, 0), cell(0, 4), cell(0, 5)],
        };
        let expected = Reason::WhatIf {
            cell: cell(0, 0),
            assumed: P,
            chain: vec![
                link(1, 0, 1, R, &full),
                link(1, 0, 2, R, &full),
                link(1, 0, 3, R, &full),
            ],
            contradiction: Contradiction::Rule {
                violation: Violation::Triple {
                    line: Line::Row(0),
                    start: 1,
                    hand: R,
                },
            },
        };
        assert_eq!(reason, Some(expected));
        assert_eq!(length(&reason), 1);
    }

    #[test]
    fn a_board_is_steady_without_three_separate_x_in_a_line() {
        let steady = |text: &str| {
            let puzzle = puzzle(text);
            is_steady(&State::new(&puzzle, puzzle.givens()))
        };
        // Four `x` in a row lie between five cells: two separate pairs.
        assert!(steady(
            "
            +-----------------+
            | .x.x.x.x. . . . |
            |                 |
            | . .x. . .x. . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+"
        ));
        // Three separate pairs in a row, also where cells are placed.
        assert!(!steady(
            "
            +-----------------+
            | . . . . . . . . |
            |                 |
            | .xR .x. . PxR . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+"
        ));
        // Three separate pairs in a column.
        assert!(!steady(
            "
            +-----------------+
            | . . . . . . . . |
            |       x         |
            | . . . . . . . . |
            |       x         |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |       x         |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |       x         |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+"
        ));
    }

    #[test]
    fn a_full_board_has_no_what_if() {
        let text = "
            +---------+
            | R R P P |
            |         |
            | P R P R |
            |         |
            | R P R P |
            |         |
            | P P R R |
            +---------+";
        assert_eq!(shortest(text, usize::MAX), None);
    }
}
