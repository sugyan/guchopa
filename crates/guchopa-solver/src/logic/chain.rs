//! What-if: a hand is tried in an empty cell, and the moves that it forces
//! are followed until two of them contradict each other or a rule breaks.
//!
//! The search is defined step by step, so that everyone who follows the
//! definition finds the same chains:
//!
//! 1. The *assumptions* are tried in a fixed order: the empty cells in
//!    row-major order, and in each cell rock before paper.
//! 2. The board with the assumed hand is followed in *rounds*. A round
//!    takes the board as the round before left it and collects every move
//!    that a technique of [`IN_CHAIN`] forces there, from every instance
//!    and not only from the first, in the order of the solver: by
//!    technique, by line with the rows first, in the order of the scan, and
//!    the cells of one instance by their positions. A move that an earlier
//!    instance of the round forces as well is dropped. Each move that is
//!    kept becomes a [`Link`] of the log, and all of them are applied
//!    together.
//! 3. A round ends in a *contradiction* when two of its links put different
//!    hands into one cell, which then stays empty, or when the placed cells
//!    break a rule. The contradictions of a round have an order too: the
//!    conflicts by their cells in row-major order, then the broken rules as
//!    [`guchopa_core::violations`] lists them.
//! 4. A round without a contradiction and without a link ends the search
//!    for this assumption: nothing follows from it.
//! 5. The *chain* of a contradiction is what a reader has to follow to see
//!    it: the links that fill the cells of the contradiction, the links
//!    that fill the premises of those links, and so on back to the
//!    assumption. The cells of a conflict are its one cell with both links,
//!    those of three equal hands are the three, those of a broken sign are
//!    its two ends, and those of a quota are all cells of the line that
//!    hold the hand. The first round with a contradiction decides: the
//!    chain of the assumption is the shortest chain of that round, and the
//!    first of them in the order of the contradictions.
//! 6. The what-if of a board is the assumption with the shortest chain,
//!    and the first of them in the order of the assumptions.
//!
//! A chain never uses a what-if itself, nor a technique that looks at a
//! whole line.

use std::ops::ControlFlow;

use guchopa_core::{Cell, Grid, Hand, Line, MAX_SIZE, Puzzle, Violation, violations};

use super::state::{State, TWO_HANDS};
use super::step::{Action, Contradiction, Implication, Reason};
use super::techniques::{IN_CHAIN, Instance, bits, scan_line};

#[cfg(test)]
mod reference;
#[cfg(test)]
mod replay;

/// The largest number of cells of a line.
const MAX_CELLS: usize = MAX_SIZE as usize;

/// The number of words of a set of links. A cell is filled once, or twice
/// in the round that ends the search, so a log has at most two links per
/// cell.
const MARK_WORDS: usize = (2 * MAX_CELLS * MAX_CELLS).div_ceil(u64::BITS as usize);

/// A set of links, by their places in the log.
type Marks = [u64; MARK_WORDS];

/// The entry of a cell that no link has filled.
const UNFILLED: u16 = u16::MAX;

/// One forced move of a propagation.
#[derive(Debug, Clone, Copy)]
struct Link {
    /// The instance that forces the move, as the round found it.
    instance: Instance,
    /// The cell that the move fills.
    cell: Cell,
    /// The hand that the move puts there.
    hand: Hand,
    /// The round of the move, starting at 1.
    round: u16,
}

/// How the propagation of an assumption ends when it ends badly.
#[derive(Debug, Clone, Copy)]
struct DeadEnd {
    /// The contradiction with the shortest chain.
    contradiction: Contradiction,
    /// The links of that chain.
    chain: Marks,
    /// The number of those links.
    length: usize,
}

/// A hand that a cell cannot hold, as a what-if shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refutation {
    /// The cell of the assumption.
    pub(crate) cell: Cell,
    /// The hand that leads to a contradiction.
    pub(crate) assumed: Hand,
    /// The length of the chain: the number of forced moves that lead from
    /// the assumption to the contradiction.
    pub(crate) length: usize,
}

/// The search for the what-if of a board.
///
/// A search keeps the memory that it works in, so one search serves all
/// boards of a puzzle.
#[derive(Debug)]
pub(crate) struct Search<'a> {
    /// The puzzle of the boards, whose rules decide what a contradiction
    /// is.
    puzzle: &'a Puzzle,
    /// The links of the propagation that ran last, by their rounds and,
    /// within a round, in the order of the solver.
    log: Vec<Link>,
    /// For every cell, the place in the log of the link that filled it, or
    /// [`UNFILLED`].
    filled_by: Vec<u16>,
    /// The links whose premises are still to be followed back.
    pending: Vec<u16>,
    /// The cells at a dead end, for the list of the broken rules.
    cells: Option<Grid>,
}

impl<'a> Search<'a> {
    /// A search on boards of `puzzle`.
    pub(crate) fn new(puzzle: &'a Puzzle) -> Search<'a> {
        Search {
            puzzle,
            log: Vec::new(),
            filled_by: Vec::new(),
            pending: Vec::new(),
            cells: None,
        }
    }

    /// The what-if of `board`: the assumption with the shortest chain, and
    /// of several the first one, the cells in row-major order and rock
    /// before paper. `None` when no assumption leads to a contradiction
    /// with a chain of at most `limit` links.
    pub(crate) fn shortest(&mut self, board: &State, limit: usize) -> Option<Refutation> {
        let busy = busy_lines(board);
        let mut best: Option<Refutation> = None;
        for view in board.lines().take(usize::from(board.size())) {
            for pos in bits(view.empty()) {
                let cell = view.line().cell(pos);
                for (assumed, _) in TWO_HANDS {
                    // Only a shorter chain replaces the one that was found
                    // first.
                    let bound = best.map_or(limit.saturating_add(1), |best| best.length);
                    if bound == 0 {
                        return best;
                    }
                    let length = self
                        .follow(board, busy, cell, assumed)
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

    /// The reason of the step that `refutation` makes on `board`, where
    /// [`Search::shortest`] found it.
    pub(crate) fn reason(&mut self, board: &State, refutation: &Refutation) -> Reason {
        self.explain(board, refutation.cell, refutation.assumed)
            .expect("the assumption was refuted on this board")
    }

    /// Why the empty cell `cell` of `board` cannot hold `assumed`, or
    /// `None` when the forced moves lead to no contradiction.
    fn explain(&mut self, board: &State, cell: Cell, assumed: Hand) -> Option<Reason> {
        let dead_end = self.follow(board, busy_lines(board), cell, assumed)?;
        let chain: Vec<Implication> = self
            .log
            .iter()
            .enumerate()
            .filter(|&(at, _)| is_marked(&dead_end.chain, at))
            .map(|(_, link)| Implication {
                round: link.round,
                action: Action::Place {
                    cell: link.cell,
                    hand: link.hand,
                },
                reason: link.instance.reason(),
            })
            .collect();
        debug_assert_eq!(chain.len(), dead_end.length);
        Some(Reason::WhatIf {
            cell,
            assumed,
            chain,
            contradiction: dead_end.contradiction,
        })
    }

    /// Follows the moves that `assumed` in the empty cell `cell` of
    /// `board` forces, round by round, up to the first round that ends in
    /// a contradiction. Returns `None` when the moves run out first.
    ///
    /// `busy` holds the lines of the board that have an instance before
    /// anything is assumed. Afterwards the log holds every link of the
    /// propagation.
    fn follow(&mut self, board: &State, busy: u32, cell: Cell, assumed: Hand) -> Option<DeadEnd> {
        let n = board.size();
        let every_line = u32::MAX >> (u32::BITS - 2 * u32::from(n));
        let mut state = board.clone();
        state.place(cell, assumed);
        self.log.clear();
        self.filled_by.clear();
        self.filled_by.resize(Cell::count(n), UNFILLED);

        // A line has an instance only if it had one on the board or has
        // changed since: a line that the last round left alone had its
        // instances applied in that round, which would have changed it.
        let mut changed = busy | lines_of(cell, n);
        // Every round but the last fills a cell, so the rounds end long
        // before this limit.
        let rounds = 2 * u16::from(n) * u16::from(n);
        for round in 1..=rounds {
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
                            let taken = &mut fresh[usize::from(cell.row)][hand.index()];
                            if *taken >> cell.col & 1 == 0 {
                                *taken |= 1 << cell.col;
                                log.push(Link {
                                    instance: *instance,
                                    cell,
                                    hand,
                                    round,
                                });
                            }
                        }
                        ControlFlow::Continue(())
                    });
                }
            }

            // The moves are applied together. A cell with two hands stays
            // empty.
            changed = 0;
            let mut conflict = false;
            for at in start..self.log.len() {
                let Link { cell, hand, .. } = self.log[at];
                let [rock, paper] = fresh[usize::from(cell.row)];
                if (rock & paper) >> cell.col & 1 != 0 {
                    conflict = true;
                } else {
                    state.place(cell, hand);
                    self.filled_by[cell.index(n)] = at as u16;
                    changed |= lines_of(cell, n);
                }
            }

            // A rule breaks in a line that changed. After the first round
            // every line is looked at, for what the board and the
            // assumption break by themselves.
            let suspects = if round == 1 { every_line } else { changed };
            let broken =
                ones(suspects).any(|index| state.view(Line::from_index(index, n)).is_broken());
            if conflict || broken {
                return Some(self.dead_end(&state, start, &fresh));
            }
            if self.log.len() == start {
                return None;
            }
        }
        None
    }

    /// The contradiction with the shortest chain among those of the round
    /// whose links start at `start` in the log, and the first of several:
    /// the conflicts come first, by their cells in row-major order, and
    /// then the broken rules in the order of [`violations`].
    ///
    /// `state` is the board after the round and `fresh` holds, for every
    /// row, the cells that the round fills with each hand.
    fn dead_end(&mut self, state: &State, start: usize, fresh: &[[u16; 2]; MAX_CELLS]) -> DeadEnd {
        let n = state.size();
        let mut best: Option<DeadEnd> = None;
        let mut keep_shorter = |contradiction, (chain, length): (Marks, usize)| {
            if best.is_none_or(|best| length < best.length) {
                best = Some(DeadEnd {
                    contradiction,
                    chain,
                    length,
                });
            }
        };

        for row in 0..n {
            let [rock, paper] = fresh[usize::from(row)];
            for col in bits(rock & paper) {
                let cell = Cell::new(row, col);
                // Both links that fill the cell belong to the chain.
                self.pending.clear();
                for at in start..self.log.len() {
                    if self.log[at].cell == cell {
                        self.pending.push(at as u16);
                    }
                }
                keep_shorter(Contradiction::Conflict { cell }, self.slice(n));
            }
        }

        let cells = self.cells.get_or_insert_with(|| Grid::new(n));
        state.write_to(cells);
        for violation in violations(self.puzzle, cells) {
            self.pending.clear();
            match violation {
                Violation::Triple { line, start, .. } => {
                    for pos in start..start + 3 {
                        self.await_cell(line.cell(pos), n);
                    }
                }
                // Every cell that holds the hand counts, so that a reader
                // of the chain can count them again.
                Violation::Quota { line, hand, .. } => {
                    for pos in bits(state.view(line).held(hand)) {
                        self.await_cell(line.cell(pos), n);
                    }
                }
                Violation::Sign { edge } => {
                    self.await_cell(edge.first(), n);
                    self.await_cell(edge.second(), n);
                }
            }
            keep_shorter(Contradiction::Rule { violation }, self.slice(n));
        }
        best.expect("the round ends in a conflict or breaks a rule")
    }

    /// Adds the link that filled `cell`, if one did, to the links whose
    /// premises are to be followed back.
    fn await_cell(&mut self, cell: Cell, n: u8) {
        let link = self.filled_by[cell.index(n)];
        if link != UNFILLED {
            self.pending.push(link);
        }
    }

    /// The pending links together with every link that they rest on: the
    /// links that filled their premises, the links that filled the
    /// premises of those, and so on. Returns the set and its size.
    ///
    /// The cells that were placed before the propagation, the assumed one
    /// among them, have no link and do not count.
    fn slice(&mut self, n: u8) -> (Marks, usize) {
        let mut chain = [0; MARK_WORDS];
        let mut length = 0;
        while let Some(at) = self.pending.pop() {
            let at = usize::from(at);
            if is_marked(&chain, at) {
                continue;
            }
            chain[at / u64::BITS as usize] |= 1 << (at % u64::BITS as usize);
            length += 1;
            let instance = &self.log[at].instance;
            let line = instance.line();
            for pos in bits(instance.premises()) {
                let link = self.filled_by[line.cell(pos).index(n)];
                if link != UNFILLED {
                    self.pending.push(link);
                }
            }
        }
        (chain, length)
    }
}

/// Whether the set `marks` holds the link at the place `at` of the log.
fn is_marked(marks: &Marks, at: usize) -> bool {
    marks[at / u64::BITS as usize] >> (at % u64::BITS as usize) & 1 != 0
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

    fn cell(row: u8, col: u8) -> Cell {
        Cell::new(row, col)
    }

    fn right(row: u8, col: u8) -> Edge {
        Edge::new(cell(row, col), Dir::Right)
    }

    fn down(row: u8, col: u8) -> Edge {
        Edge::new(cell(row, col), Dir::Down)
    }

    /// A link of a chain: the move that puts `hand` into the cell in the
    /// given row and column in the given round, for `reason`.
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
    /// draws cannot hold `assumed`, and the number of moves that the
    /// assumption forces before the search ends.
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
    /// most `limit` moves.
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
        let (reason, moves) = explain(CONFLICT, 0, 0, R);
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
        assert_eq!(moves, 2);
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
        let (reason, moves) = explain(BELOW_A_ROCK, 1, 5, P);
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
        // The rock between the last two papers of the second row is a
        // move as well, but the three rocks do not rest on it.
        assert_eq!(moves, 5);
    }

    #[test]
    fn a_hand_too_many_in_a_line_is_a_contradiction() {
        let (reason, moves) = explain(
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
        let sandwich = Reason::Sandwich {
            line: Line::Row(1),
            cells: [cell(1, 0), cell(1, 2)],
            hand: P,
        };
        let full = Reason::QuotaFull {
            line: Line::Row(1),
            hand: P,
            cells: vec![cell(1, 0), cell(1, 2), cell(1, 5)],
        };
        // The chain names every move that fills a cell with one of the
        // four rocks, so that a reader can count them.
        let expected = Reason::WhatIf {
            cell: cell(1, 0),
            assumed: P,
            chain: vec![
                link(1, 1, 1, R, &sandwich),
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
        // Three more moves have nothing to do with the first row: the rock
        // in the fourth cell of the second row, and the two papers that
        // it forces in its column.
        assert_eq!(moves, 7);
    }

    #[test]
    fn two_hands_that_break_a_sign_are_a_contradiction() {
        let (reason, moves) = explain(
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
        assert_eq!(moves, 5);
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
        // copied back and completes the second row. The columns of these
        // cells add a few moves, and then nothing follows.
        assert_eq!(explain(BELOW_A_ROCK, 1, 1, R), (None, 9));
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
        // broken rules and take three moves; the last three hold the
        // assumed rock and take two.
        let (reason, moves) = explain(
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
        // The round forces five moves, and two of them make the chain.
        assert_eq!(moves, 5);
    }

    #[test]
    fn of_two_contradictions_with_equal_chains_the_first_wins() {
        // A rock in the middle is copied to the left, to the right and
        // downwards, and the rock above it asks for a paper below the two.
        // The conflict and the three rocks of the row take two moves each,
        // and a conflict comes before a broken rule.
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
        assert_eq!(chain.len(), 2);

        // Three rocks in the row and three in the column take two moves
        // each, and the rows come before the columns.
        let (reason, moves) = explain(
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
        assert_eq!(chain.len(), 2);
        assert_eq!(moves, 4);
    }

    /// Three cells that the signs ask to hold one hand, twice. Neither
    /// hand fits any of the six cells, and the chain has two moves every
    /// time.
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
        for (row, col) in [(1, 1), (1, 2), (1, 3), (4, 0), (4, 1), (4, 2)] {
            for assumed in [R, P] {
                let (chain, _) = parts(explain(TWO_TRIPLES, row, col, assumed).0);
                assert_eq!(chain.len(), 2, "{row} {col} {assumed:?}");
            }
        }
        // The first cell in row-major order, and rock before paper.
        let first = Refutation {
            cell: cell(1, 1),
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
        let (chain, _) = parts(explain(text, 1, 5, P).0);
        assert_eq!(chain.len(), 4);
        let shorter = Refutation {
            cell: cell(5, 1),
            assumed: R,
            length: 2,
        };
        assert_eq!(shortest(text, 12), Some(shorter));
        // The longer chain is within the limit as well and still loses.
        assert_eq!(shortest(text, 4), Some(shorter));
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
