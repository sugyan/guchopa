//! What-if with three hands: a hand is tried in an empty cell, and what it
//! forces is followed until something is impossible. The cell then loses the
//! hand.
//!
//! The search is defined step by step, so that everyone who follows the
//! definition finds the same chains:
//!
//! 1. The *assumptions* are the candidates of the empty cells at the level
//!    [`Level::Full`]: the cells in row-major order, and in each cell rock
//!    before paper before scissors.
//! 2. *Round 0* is the board with the assumed hand. Every later round takes
//!    the board as the round before left it and keeps every instance that a
//!    technique of [`IN_CHAIN`] has there, in the driver order. These are
//!    `sign` and the forms of `last-hand` and `last-place` that look through
//!    one sign at most. An instance gives one or more *pairs* of a cell and a
//!    hand. The pairs of a round are applied together and are *derived* in
//!    that round; a cell that takes two or three hands stays empty. The marks
//!    of the board stay in force, and nothing else is carried from round to
//!    round: the exclusion table is made anew on the board of every round.
//! 3. At the end of every round, round 0 included, the *contradictions* are
//!    listed in this order: the cells that take several hands, in row-major
//!    order; the broken rules, as [`guchopa_core::violations`] lists them;
//!    the other empty cells in which all three hands are excluded, in
//!    row-major order; and the lines, and in each line the hands, that have
//!    fewer placed and free cells than a full line has of the hand. The last
//!    two kinds go by the exclusions of the level [`Level::Near`].
//! 4. A round without an instance ends the search for this assumption, which
//!    then shows nothing. The contradictions of the round before come first.
//! 5. The *chain* of a contradiction is what a reader has to follow to see
//!    it. It is made of *deductions*, each of which is one instance of one
//!    round with the pairs that the chain takes from it, and it is built from
//!    the contradiction backwards. Needed at first are the pairs that the
//!    contradiction rests on, as far as the propagation derived them: for a
//!    cell with several hands its two lowest hands, for three in a row the
//!    three cells, for a broken sign its ends, for a hand too many every cell
//!    of the line with the hand, for a cell without a hand the placed cells
//!    that its three certificates name, and for a line without enough places
//!    every placed cell of the line and the placed cells that the
//!    certificates of its blocked cells name. Then the rounds are gone
//!    through from the last to the first. While a pair of the round is
//!    needed, the instance of the round that gives the most needed pairs is
//!    taken, and of several the first. Its needed pairs are settled, and the
//!    derived pairs of its *premises* are needed in their place. The premises
//!    are placed cells: the placed end of a `sign`; for a `last-hand` the
//!    cells that its two certificates name; and for a `last-place` every
//!    placed cell of the line and the cells that the certificates of its
//!    blocked cells name.
//! 6. The *length* is the number of the deductions, and one more for a cell
//!    without a hand and for a line without enough places, because a reader
//!    still has to see that nothing is left. An exclusion counts nothing: it
//!    is written out where it is used.
//! 7. The first round with a contradiction decides: the chain of the
//!    assumption is the shortest one of that round, and of several the one of
//!    the first contradiction.
//! 8. The what-if of a board is the assumption with the shortest one, and of
//!    several the first. The step rules the assumed hand out.
//!
//! A pair belongs to one round, because a cell is empty until the round that
//! gives it a hand, and that round either fills it or ends the propagation.
//! So does a premise, which was placed before the round of its instance: the
//! walk backwards never comes back to a round that it has left. A round
//! without a contradiction fills at least one cell, so the rounds come to an
//! end.
//!
//! The definition speaks of boards that break no rule before anything is
//! assumed. On any other board every assumption ends in round 0, with a chain
//! that need not have anything to do with it.
//!
//! A hint can ask for the what-if of one assumption that is none of point 1,
//! a hand that the table excludes through a sign: [`Search::refutation`],
//! which the [look of last resort](super::hint#the-look-of-last-resort) uses.
//! Points 2 to 7 hold for it as they stand. The solver never asks for one.
//!
//! # What the search leaves out
//!
//! [`Search::shortest`] finds the what-if of the definition with less work.
//! Each of the shortcuts needs an argument, and each argument is about the
//! definition above. A change to a technique of [`IN_CHAIN`], to its premises
//! or to the length has to keep all of them true. The tests of the definition
//! in [`verify`](crate::logic::verify) hold the search to it.
//!
//! ## Assumptions that agree with a solution
//!
//! The exact solver finds a solution of the board. If it has none of the
//! hands that the marks rule out, an assumption that agrees with it is
//! skipped, because it leads to no contradiction. Every exclusion and every
//! instance of a technique is sound: what it says holds in every solution
//! that agrees with the placed cells and with the marks. By induction over
//! the rounds every pair is one of that solution. So no cell takes two hands,
//! no rule is broken, no empty cell loses the hand that the solution has
//! there, and every line can take a hand as often as the solution has it
//! there. The solution only saves work: whether and why another hand fails is
//! still found by the techniques alone.
//!
//! ## What-ifs that are no shorter
//!
//! The what-if of a board is the first of the shortest ones, so an assumption
//! matters only if it leads to a shorter one than the best so far. A chain
//! that has as many deductions is given up while it is built.
//!
//! ## Rounds that come too late
//!
//! A broken rule at the end of round `r` has a chain of at least `r`
//! deductions, and the other contradictions have a length of at least
//! `r + 1`. So where only a length below `b` matters, no round after round
//! `b - 1` is made, and at the end of that round only a broken rule is looked
//! for, which needs no exclusion table.
//!
//! To see this, take a contradiction at the end of a round `r` of 1 or more.
//! It rests on a pair of round `r`: otherwise everything that it rests on was
//! there one round earlier, and so was the contradiction itself, which would
//! have ended the propagation. For a cell that takes several hands this is
//! plain, and for a broken rule as well. A certificate that names no cell of
//! round `r` was valid before that round, since the cells that it asks to be
//! empty are empty after the round, and the other cells that it asks for are
//! the ones that it names. A cell without a hand therefore had none one round
//! earlier, and a line without enough places, whose placed cells were all
//! there, had no more places.
//!
//! In the same way an instance of a round `j` of 2 or more has a premise of
//! round `j - 1`. Suppose that it has none, and look at the board that round
//! `j - 1` started from. For a `sign` the placed end was there and the other
//! end was empty: it had the same instance. For a `last-hand` both
//! certificates were valid there, so the cell had one candidate, and an
//! instance that filled it, or none, which would have been a contradiction.
//! For a `last-place` the placed cells of the line were the same and its
//! blocked cells were blocked, so the line had as many free cells as it
//! needs, and an instance that filled them, or fewer, which would have been a
//! contradiction. In each case round `j - 1` gives a hand to a cell that is
//! empty when round `j` starts. So it gave the cell several and was the last
//! one, against the assumption that there is a round `j`.
//!
//! The chain therefore takes a deduction of round `r`, and with every
//! deduction of a round `j` of 2 or more one of round `j - 1`: at least one
//! for every round. A cell that takes several hands needs two deductions of
//! the last round, since an instance gives a cell one hand, and the last two
//! kinds of contradictions count one more.
//!
//! None of this asks what kind of a hand is assumed, so it holds for an
//! assumption that is no candidate as well.
//!
//! ## Hands that break a rule by themselves
//!
//! On a board that breaks no rule and has no link with one placed end, no
//! assumption breaks a rule by itself: the hand is a candidate, so it is not
//! one too many in a line, not the third in a row and not across a `differ`
//! from the same hand, and the cells across its links are empty. The solver
//! asks for a what-if only on such boards, because `sign` comes first
//! everywhere else. Every length is 1 or more there, so nothing is looked for
//! after a what-if of length 1, and round 0 is not checked for a broken rule.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Hand, Line, Puzzle, Violation, violations};

use super::Sheet;
use super::cells::Cells;
use super::lines::Lines;
use super::state::{PerHand, State};
use super::table::{Level, Table};
use super::techniques::{IN_CHAIN, Instance, Limits, scan};
use crate::logic::step::{Action, Contradiction, Excluded, Implication, Reason, Technique};
use crate::logic::techniques::{bits, cells};
use crate::{ExactSolver, Solver};

/// A hand that a cell cannot hold, as a what-if shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refutation {
    /// The cell of the assumption.
    pub(crate) cell: Cell,
    /// The hand that leads to a contradiction.
    pub(crate) assumed: Hand,
    /// The length of the what-if.
    pub(crate) length: usize,
}

impl Refutation {
    /// What follows for the cell.
    pub(crate) fn action(&self) -> Action {
        Action::Eliminate {
            cell: self.cell,
            hand: self.assumed,
        }
    }
}

/// A round of the propagation of an assumption, at its end.
#[derive(Debug)]
struct Round {
    /// The board.
    state: State,
    /// The exclusion table of that board, made for the level
    /// [`Level::Near`] unless the round is the last one that matters.
    table: Table,
    /// For every hand, the cells that the round gives it. A cell that takes
    /// several hands is in several of the sets.
    derived: PerHand,
    /// Where the instances of the round end in the log. They start where
    /// those of the round before end, and round 0 has none.
    end: usize,
}

/// A contradiction, in short.
#[derive(Debug, Clone, Copy)]
enum Clash {
    /// The cell takes these two hands, and maybe the third as well.
    Conflict { cell: Cell, hands: [Hand; 2] },
    /// The placed cells break a rule.
    Rule { violation: Violation },
    /// The cell cannot hold any hand.
    NoHand { cell: Cell },
    /// The line has too few places for the hand.
    NoPlace { line: Line, hand: Hand },
}

impl Clash {
    /// What the contradiction adds to the number of deductions.
    fn length(&self) -> usize {
        match self {
            Clash::Conflict { .. } | Clash::Rule { .. } => 0,
            Clash::NoHand { .. } | Clash::NoPlace { .. } => 1,
        }
    }
}

/// How the propagation of an assumption ends when it ends badly.
#[derive(Debug, Clone, Copy)]
struct DeadEnd {
    /// The contradiction with the shortest chain.
    clash: Clash,
    /// The length of the what-if with that chain.
    length: usize,
}

/// A deduction of a chain: an instance of the log with the pairs that the
/// chain takes from it.
#[derive(Debug, Clone, Copy)]
struct Taken {
    /// The place of the instance in the log.
    at: usize,
    /// For every hand, the positions of the line of the instance that the
    /// chain fills with it for this reason.
    given: [u16; 3],
}

impl Taken {
    /// The moves of the deduction, whose instance is one of `line`, by the
    /// positions of their cells.
    fn moves(&self, line: Line) -> impl Iterator<Item = Action> {
        let Taken { given, .. } = *self;
        bits(given[0] | given[1] | given[2]).map(move |pos| {
            let takes = |hand: &Hand| given[hand.index()] >> pos & 1 != 0;
            let hand = Hand::ALL.into_iter().find(takes);
            Action::Place {
                cell: line.cell(pos),
                hand: hand.expect("the position is one of a hand"),
            }
        })
    }
}

/// The search for the what-if of a board.
///
/// A search keeps the memory that it works in and a solution of its last
/// board, so one search serves all boards that a solver passes through on its
/// way.
#[derive(Debug)]
pub(crate) struct Search<'a> {
    /// The puzzle of the boards.
    puzzle: &'a Puzzle,
    /// The rounds of the propagation that ran last, from round 0 on.
    rounds: Vec<Round>,
    /// Every instance of these rounds, by the rounds and, within a round, in
    /// the driver order.
    log: Vec<Instance>,
    /// The contradictions of the last round in their order.
    clashes: Vec<Clash>,
    /// The deductions of the chain of the dead end that the propagation ran
    /// into, in the order in which the chain takes them.
    chain: Vec<Taken>,
    /// The deductions of a chain that is being built.
    building: Vec<Taken>,
    /// A solution of the board that [`Search::shortest`] saw last, if it
    /// found one that agrees with the marks.
    solution: Option<PerHand>,
}

impl<'a> Search<'a> {
    /// A search on boards of `puzzle`.
    pub(crate) fn new(puzzle: &'a Puzzle) -> Search<'a> {
        Search {
            puzzle,
            rounds: Vec::new(),
            log: Vec::new(),
            clashes: Vec::new(),
            chain: Vec::new(),
            building: Vec::new(),
            solution: None,
        }
    }

    /// The what-if of the board of `sheet`: the shortest one, and of several
    /// that of the first assumption. `None` when no assumption leads to a
    /// contradiction with a length of at most `limit`.
    pub(crate) fn shortest(&mut self, sheet: &mut Sheet, limit: usize) -> Option<Refutation> {
        let calm = is_calm(sheet);
        let Sheet { state, table } = sheet;
        table.raise(state, Level::Full);
        let excluded = table.excluded(Level::Full);
        let solution = self.solution_of(state);
        let mut best: Option<Refutation> = None;
        // Only what is shorter than this matters.
        let mut bound = limit.saturating_add(1);
        for cell in state.empty().iter() {
            for assumed in Hand::ALL {
                if bound <= usize::from(calm) {
                    return best;
                }
                let holds = |cells: &PerHand| cells[assumed.index()].contains(cell);
                if holds(excluded) || solution.as_ref().is_some_and(holds) {
                    continue;
                }
                if let Some(DeadEnd { length, .. }) = self.follow(state, cell, assumed, bound, calm)
                {
                    bound = length;
                    best = Some(Refutation {
                        cell,
                        assumed,
                        length,
                    });
                }
            }
        }
        best
    }

    /// The cells of every hand in a solution of the puzzle that has the
    /// placed cells of the board and none of its marks, or `None` when the
    /// exact solver finds no solution or one that has a mark.
    ///
    /// The solution of the last board serves again for as long as the boards
    /// agree with it, which those of a solver do: a step says nothing that is
    /// wrong in a solution.
    fn solution_of(&mut self, state: &State) -> Option<PerHand> {
        let agrees = |solution: &PerHand| {
            Hand::ALL.into_iter().all(|hand| {
                let there = solution[hand.index()];
                let marked = state.marked(hand) & state.empty() & there;
                state.held(hand).without(there).is_empty() && marked.is_empty()
            })
        };
        if !self.solution.as_ref().is_some_and(agrees) {
            self.solution = a_solution(self.puzzle, state).filter(agrees);
        }
        self.solution
    }

    /// The what-if that rules `assumed` out in the empty cell `cell` of the
    /// board of `sheet`, or `None` when the assumption leads to no
    /// contradiction with a length of at most `limit`.
    ///
    /// The hand need not be a candidate of the cell, so this also shows by a
    /// what-if what the exclusion table has already.
    pub(crate) fn refutation(
        &mut self,
        sheet: &Sheet,
        cell: Cell,
        assumed: Hand,
        limit: usize,
    ) -> Option<Refutation> {
        let bound = limit.saturating_add(1);
        let end = self.follow(&sheet.state, cell, assumed, bound, false)?;
        Some(Refutation {
            cell,
            assumed,
            length: end.length,
        })
    }

    /// The reason of the step that `refutation` makes on the board of
    /// `sheet`, where the search found it.
    pub(crate) fn reason(&mut self, sheet: &Sheet, refutation: &Refutation) -> Reason {
        self.explain(sheet, refutation.cell, refutation.assumed)
            .expect("the assumption was refuted on this board")
    }

    /// Why the empty cell `cell` of the board of `sheet` cannot hold
    /// `assumed`, or `None` when the assumption leads to no contradiction.
    pub(crate) fn explain(&mut self, sheet: &Sheet, cell: Cell, assumed: Hand) -> Option<Reason> {
        let end = self.follow(&sheet.state, cell, assumed, usize::MAX, false)?;
        // The log is in the order of the chain: by the rounds, and within a
        // round in the driver order.
        self.chain.sort_unstable_by_key(|taken| taken.at);
        let mut chain: Vec<Implication> = Vec::new();
        let mut round = 1;
        for taken in &self.chain {
            while self.rounds[round].end <= taken.at {
                round += 1;
            }
            let before = &self.rounds[round - 1];
            let instance = &self.log[taken.at];
            let reason = instance.reason(&before.state, &before.table);
            let moves = taken.moves(instance.line());
            chain.extend(moves.map(|action| Implication {
                round: round as u16,
                action,
                reason: reason.clone(),
            }));
        }
        let last = self.rounds.last().expect("round 0 has ended");
        Some(Reason::WhatIf {
            cell,
            assumed,
            chain,
            contradiction: last.written(&end.clash),
        })
    }

    /// Follows what `assumed` in the empty cell `cell` of the board of
    /// `state` forces, round by round, up to the first one that ends in a
    /// contradiction. Returns `None` when there is none, or none with a length
    /// below `bound`.
    ///
    /// With `calm`, the caller knows that the assumption breaks no rule by
    /// itself. Afterwards the rounds and the log are those of the propagation
    /// and, at a dead end, the chain of the search is its chain.
    fn follow(
        &mut self,
        state: &State,
        cell: Cell,
        assumed: Hand,
        bound: usize,
        calm: bool,
    ) -> Option<DeadEnd> {
        self.rounds.clear();
        self.log.clear();
        let mut state = state.clone();
        state.place(cell, assumed);
        let mut derived = PerHand::default();
        let mut disputed = Cells::EMPTY;
        for round in 0..bound {
            // After the last round only a broken rule is short enough.
            let is_last = round + 1 == bound;
            let broken = (round > 0 || !calm) && state.breaks_a_rule();
            let mut table = Table::default();
            let mut missing = false;
            if !is_last {
                table.raise(&state, Level::Near);
                let short = table.places(&state, Level::Near).short;
                missing = !without_a_hand(&table).is_empty() || short != [Lines::default(); 3];
            }
            self.rounds.push(Round {
                state,
                table,
                derived,
                end: self.log.len(),
            });
            if broken || !is_last && (missing || !disputed.is_empty()) {
                return self.dead_end(broken, disputed, bound);
            }
            if is_last {
                break;
            }

            let before = self.rounds.last_mut().expect("the round was just added");
            derived = before.derive(&mut self.log);
            if derived == PerHand::default() {
                break;
            }
            // The pairs are applied together. A cell with several hands
            // stays empty.
            let [rock, paper, scissors] = derived;
            disputed = rock & paper | rock & scissors | paper & scissors;
            state = before.state.clone();
            for hand in Hand::ALL {
                for cell in derived[hand.index()].without(disputed).iter() {
                    state.place(cell, hand);
                }
            }
        }
        None
    }

    /// The contradiction with the shortest chain among those at the end of
    /// the last round, and the first of several, if that makes a length below
    /// `bound`. The chain of the search is the chain of that contradiction
    /// afterwards.
    ///
    /// `broken` tells whether the board breaks a rule, and the cells of
    /// `disputed` take several hands.
    fn dead_end(&mut self, broken: bool, disputed: Cells, bound: usize) -> Option<DeadEnd> {
        self.clashes.clear();
        let round = self.rounds.len() - 1;
        let last = &mut self.rounds[round];
        let is_last = round + 1 == bound;
        if !is_last {
            self.clashes.extend(disputed.iter().map(|cell| {
                let takes = |hand: &Hand| last.derived[hand.index()].contains(cell);
                let mut hands = Hand::ALL.into_iter().filter(takes);
                let hands = [hands.next(), hands.next()];
                let hands = hands.map(|hand| hand.expect("the cell takes several hands"));
                Clash::Conflict { cell, hands }
            }));
        }
        if broken {
            let broken = violations(self.puzzle, &last.state.to_grid());
            let rules = broken.into_iter();
            self.clashes
                .extend(rules.map(|violation| Clash::Rule { violation }));
        }
        if !is_last {
            let cells = without_a_hand(&last.table).without(disputed);
            self.clashes
                .extend(cells.iter().map(|cell| Clash::NoHand { cell }));
            let [rock, paper, scissors] = last.table.places(&last.state, Level::Near).short;
            for line in (rock | paper | scissors).iter() {
                for (hand, short) in Hand::ALL.into_iter().zip([rock, paper, scissors]) {
                    if short.contains(line) {
                        self.clashes.push(Clash::NoPlace { line, hand });
                    }
                }
            }
        }

        let mut best: Option<DeadEnd> = None;
        for index in 0..self.clashes.len() {
            let clash = self.clashes[index];
            let bound = best.map_or(bound, |best| best.length);
            let Some(deductions) = bound.checked_sub(clash.length()) else {
                continue;
            };
            let needed = self.needed(&clash);
            if self.build(needed, deductions) {
                best = Some(DeadEnd {
                    clash,
                    length: self.building.len() + clash.length(),
                });
                std::mem::swap(&mut self.chain, &mut self.building);
            }
        }
        best
    }

    /// The pairs that a contradiction at the end of the last round rests on,
    /// as far as the propagation derived them.
    fn needed(&self, clash: &Clash) -> PerHand {
        let round = self.rounds.len() - 1;
        let Round { state, table, .. } = &self.rounds[round];
        let mut rests_on = Cells::EMPTY;
        match *clash {
            Clash::Conflict { cell, hands } => {
                let mut needed = PerHand::default();
                for hand in hands {
                    needed[hand.index()].insert(cell);
                }
                return needed;
            }
            Clash::Rule { violation } => match violation {
                Violation::Triple { line, start, .. } => {
                    rests_on = Cells::at(line, 0b111 << start);
                }
                // Every cell that holds the hand counts, so that a reader of
                // the chain can count them again.
                Violation::Quota { line, hand, .. } => {
                    rests_on = state.held(hand) & Cells::of_line(line);
                }
                Violation::Sign { edge } => {
                    rests_on.insert(edge.first());
                    rests_on.insert(edge.second());
                }
            },
            Clash::NoHand { cell } => {
                for hand in Hand::ALL {
                    rests_on |= table.named(state, cell, hand);
                }
            }
            Clash::NoPlace { line, hand } => {
                let blocked = table.excluded(Level::Near)[hand.index()] & Cells::of_line(line);
                rests_on = Cells::of_line(line);
                for cell in blocked.iter() {
                    rests_on |= table.named(state, cell, hand);
                }
            }
        }
        self.derived_among(round, rests_on)
    }

    /// The pairs that the propagation has derived up to the end of `round`
    /// for the placed cells among `cells`.
    fn derived_among(&self, round: usize, cells: Cells) -> PerHand {
        let (start, end) = (&self.rounds[0].state, &self.rounds[round].state);
        Hand::ALL.map(|hand| (cells & end.held(hand)).without(start.held(hand)))
    }

    /// Builds the chain of a contradiction at the end of the last round from
    /// the pairs that are `needed` for it, and returns whether it has fewer
    /// than `bound` deductions. The building is given up as soon as it has
    /// not.
    fn build(&mut self, mut needed: PerHand, bound: usize) -> bool {
        self.building.clear();
        for round in (1..self.rounds.len()).rev() {
            let instances = self.rounds[round - 1].end..self.rounds[round].end;
            let derived = self.rounds[round].derived;
            let is_needed = |needed: &PerHand| {
                let mut pairs = needed.iter().zip(&derived);
                pairs.any(|(&needed, &derived)| !(needed & derived).is_empty())
            };
            while is_needed(&needed) {
                if self.building.len() + 1 >= bound {
                    return false;
                }
                let mut most = 0;
                let mut taken = None;
                for at in instances.clone() {
                    let given = self.log[at].given_of(&needed);
                    let count: u32 = given.iter().map(|positions| positions.count_ones()).sum();
                    if count > most {
                        most = count;
                        taken = Some(Taken { at, given });
                    }
                }
                let taken = taken.expect("an instance of the round gives the pair");
                let instance = &self.log[taken.at];
                let before = &self.rounds[round - 1];
                let premises = instance.premises(&before.state, &before.table);
                let premises = self.derived_among(round - 1, premises);
                for hand in 0..3 {
                    let settled = Cells::at(instance.line(), taken.given[hand]);
                    needed[hand] = needed[hand].without(settled) | premises[hand];
                }
                self.building.push(taken);
            }
        }
        self.building.len() < bound
    }
}

impl Round {
    /// Appends every instance that the board has to `log`, in the driver
    /// order, and returns what they give: for every hand its cells.
    fn derive(&mut self, log: &mut Vec<Instance>) -> PerHand {
        // The techniques of a chain list neither completions nor fits.
        let limits = Limits {
            completions: 0,
            long_completions: 0,
            fits: 0,
        };
        let mut given = PerHand::default();
        for technique in IN_CHAIN {
            let (state, table) = (&self.state, &mut self.table);
            let _ = scan(technique, state, table, limits, &mut |instance| {
                for (given, filled) in given.iter_mut().zip(instance.filled()) {
                    *given |= filled;
                }
                log.push(*instance);
                ControlFlow::Continue(())
            });
        }
        given
    }

    /// The contradiction `clash` at the end of the round as a reason names
    /// it, with its certificates.
    fn written(&self, clash: &Clash) -> Contradiction {
        let entry = |cell, hand| -> Excluded { self.table.entry(&self.state, cell, hand) };
        match *clash {
            Clash::Conflict { cell, .. } => Contradiction::Conflict { cell },
            Clash::Rule { violation } => Contradiction::Rule { violation },
            Clash::NoHand { cell } => Contradiction::NoHand {
                cell,
                excluded: Hand::ALL.map(|hand| entry(cell, hand)),
            },
            Clash::NoPlace { line, hand } => {
                let blocked = self.table.excluded(Level::Near)[hand.index()].line(line);
                let blocked = bits(blocked).map(|pos| entry(line.cell(pos), hand));
                Contradiction::NoPlace {
                    line,
                    hand,
                    cells: cells(line, self.state.held(hand).line(line)),
                    blocked: blocked.collect(),
                }
            }
        }
    }
}

/// The empty cells in which `table`, which is made for the level
/// [`Level::Near`], excludes all three hands there.
fn without_a_hand(table: &Table) -> Cells {
    let [rock, paper, scissors] = *table.excluded(Level::Near);
    rock & paper & scissors
}

/// Whether the board of `sheet` breaks no rule and has no instance of
/// `sign`. No assumption breaks a rule by itself there; the [module](self)
/// tells why.
fn is_calm(sheet: &mut Sheet) -> bool {
    let Sheet { state, table } = sheet;
    let limits = Limits {
        completions: 0,
        long_completions: 0,
        fits: 0,
    };
    let sign = scan(Technique::Sign, state, table, limits, &mut |_| {
        ControlFlow::Break(())
    });
    sign.is_continue() && !state.breaks_a_rule()
}

/// The cells of every hand in one solution of `puzzle` that has the placed
/// cells of `state`, or `None` when there is none.
fn a_solution(puzzle: &Puzzle, state: &State) -> Option<PerHand> {
    let placed = Puzzle::new(puzzle.rules(), state.to_grid(), puzzle.signs().clone()).ok()?;
    let solution = ExactSolver::new().solve(&placed, 1).pop()?;
    let mut cells = PerHand::default();
    for (cell, hand) in solution.iter() {
        cells[hand.index()].insert(cell);
    }
    Some(cells)
}

#[cfg(test)]
mod tests;
