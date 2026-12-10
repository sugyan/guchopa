//! The exact solver: propagation over the line tables and a search.

use std::cell::RefCell;
use std::fmt;

use guchopa_core::{Cell, Grid, Hand, HandSet, Line, MAX_SIZE, Puzzle, Solution};

use crate::Solver;
use crate::patterns::{LineTable, and_assign, count, intersects};

/// The largest number of lines of a board: its rows and its columns.
const MAX_LINES: usize = 2 * MAX_SIZE as usize;

/// The number of live patterns of a line that was never revised. No table
/// is this long, so the first revision always sees a change.
const UNREVISED: usize = usize::MAX;

/// Up to this many live patterns, the hands that a line still allows in its
/// cells are collected from the patterns themselves; above it, every
/// candidate is looked up in the table instead.
const FEW_PATTERNS: usize = 8;

/// A solver that finds every solution of a puzzle, for both games and every
/// board size.
///
/// # Method
///
/// Every rule of the game lives inside one line, so the solver keeps, next
/// to the candidate hands of every cell, the set of the patterns of the
/// [`LineTable`] that each row and column can still become. *Revising* a
/// line drops the patterns that use a hand its cells no longer allow, and
/// then drops from its cells every hand that no remaining pattern uses.
/// Lines are revised until nothing changes. The board is then consistent
/// line by line: every candidate of every cell occurs in a live pattern of
/// its row and of its column.
///
/// When undecided cells remain, the search branches on one of them: it
/// tries each candidate hand of the cell in turn, in ascending order unless
/// the caller decides otherwise, and propagates after each. It chooses the
/// cell whose row and column are the tightest and have failed most often.
/// The *weight* of a line counts how often it ran out of patterns during
/// this search, and the cell with the smallest value of
///
/// ```text
/// live patterns of its row * live patterns of its column
/// ------------------------------------------------------
///     1 + weight of its row + weight of its column
/// ```
///
/// wins, the first one in row-major order if several are equal. A board
/// without undecided cells is a solution. Counting the failures draws the
/// search to the part of the board where the contradictions come from,
/// which keeps the proof that a puzzle has no second solution short.
///
/// The search is deterministic: the same puzzle gives the same solutions in
/// the same order on every platform. The order follows from the choice of
/// the branch cell, so a change to that choice changes the order, and with
/// it the first solutions of a puzzle that has several.
///
/// # Cost
///
/// The line tables are built once per game and board size and shared by
/// every solver of the process. A solver keeps the memory of its searches
/// and uses it again, so a call allocates next to nothing once a puzzle of
/// the same size has been solved; build one solver and keep it when many
/// puzzles are checked. The search keeps its own stack and does not recurse.
///
/// A search has no limit on its effort and cannot be stopped from outside,
/// other than by the number of solutions that it is asked for. A check of a
/// puzzle with few clues on one of the largest boards can take many times
/// as long as the usual one.
///
/// ```
/// use guchopa_core::Puzzle;
/// use guchopa_solver::{ExactSolver, Solver, Uniqueness};
///
/// let puzzle: Puzzle = "
///     +---------+
///     | .=. . . |
///     |         |
///     | .xR . . |
///     |         |
///     | . . . . |
///     |       x |
///     | P . . . |
///     +---------+"
///     .parse()
///     .expect("the text is a puzzle");
/// let solver = ExactSolver::new();
/// let Uniqueness::Unique(solution) = solver.uniqueness(&puzzle) else {
///     panic!("the puzzle has one solution");
/// };
/// assert!(solution.satisfies(&puzzle));
/// assert_eq!(solver.solve(&puzzle, 2), [solution]);
/// assert_eq!(solver.count(&puzzle, usize::MAX), 1);
/// ```
#[derive(Default)]
pub struct ExactSolver {
    /// The memory of the last search. A search takes it out and puts it
    /// back, so that a solver that is called from within its own callback
    /// simply starts with fresh memory.
    workspace: RefCell<Workspace>,
}

impl ExactSolver {
    /// A solver. It owns no puzzle and serves any number of calls.
    pub fn new() -> ExactSolver {
        ExactSolver::default()
    }

    /// The number of solutions of `puzzle`, counted up to `limit`: the
    /// search stops as soon as it has found `limit` solutions.
    ///
    /// `count(puzzle, 2) == 1` is the cheapest test for a puzzle with
    /// exactly one solution.
    pub fn count(&self, puzzle: &Puzzle, limit: usize) -> usize {
        let mut found = 0;
        if limit > 0 {
            self.search(
                puzzle,
                |_| 0,
                |_| {
                    found += 1;
                    found < limit
                },
            );
        }
        found
    }

    /// Whether `puzzle` has no solution, exactly one, or more than one. The
    /// search stops at the second solution.
    pub fn uniqueness(&self, puzzle: &Puzzle) -> Uniqueness {
        let mut verdict = Uniqueness::NoSolution;
        self.search(
            puzzle,
            |_| 0,
            |cells| {
                if matches!(verdict, Uniqueness::NoSolution) {
                    verdict = Uniqueness::Unique(solution(puzzle, cells));
                    true
                } else {
                    verdict = Uniqueness::Multiple;
                    false
                }
            },
        );
        verdict
    }

    /// Finds up to `limit` solutions of `puzzle` like [`Solver::solve`], but
    /// lets the caller decide which hand each branch of the search tries
    /// first.
    ///
    /// At every branch the search calls `first` with the number of hands
    /// that the branch cell can still take, which is 2 or 3. The hands are
    /// numbered from zero in ascending order, and `first` returns the number
    /// of the hand to try first; the others follow in ascending order,
    /// starting over at the lowest hand after the highest. `|_| 0` gives the
    /// order of [`Solver::solve`].
    ///
    /// The order of the branches changes the order in which the solutions
    /// are found, never the set of all solutions. A caller that draws the
    /// answers of `first` from a random number generator gets a randomised
    /// solution with a limit of 1; the solver itself stays deterministic,
    /// because the same answers give the same result.
    ///
    /// A board that is drawn this way is random, but the boards are far from
    /// equally likely. Every solution can come up, yet only the hand of a
    /// branch is random and not its cell, and the search turns back from a
    /// dead end. With fair choices on the board without clues, the likeliest
    /// of the 90 boards of the two-hand game at 4x4 comes up more than
    /// thirty times as often as the least likely one, and at 6x6 some boards
    /// are more than twenty times as frequent as the average. A caller that
    /// needs evenly distributed boards has to mix the result further or to
    /// draw them in another way.
    ///
    /// Which board a sequence of answers leads to depends on the cell that
    /// every branch chooses, as the type describes it. For a caller that
    /// turns a seed into a board this way, that rule is part of what a seed
    /// stands for: a change to it gives the same seed another board. The
    /// tests of the crate pin the first boards of a few searches to make
    /// such a change visible.
    ///
    /// # Panics
    ///
    /// Panics if `first` returns a number that is not below its argument.
    pub fn solve_with<F>(&self, puzzle: &Puzzle, limit: usize, first: F) -> Vec<Solution>
    where
        F: FnMut(usize) -> usize,
    {
        let mut solutions = Vec::new();
        if limit > 0 {
            self.search(puzzle, first, |cells| {
                solutions.push(solution(puzzle, cells));
                solutions.len() < limit
            });
        }
        solutions
    }

    /// Runs a search with the memory of this solver and keeps the memory
    /// for the next one.
    fn search<F, V>(&self, puzzle: &Puzzle, first: F, visit: V)
    where
        F: FnMut(usize) -> usize,
        V: FnMut(&[HandSet]) -> bool,
    {
        let mut workspace = self.workspace.take();
        Search::new(puzzle, &mut workspace.frames).run(puzzle, first, visit);
        self.workspace.replace(workspace);
    }
}

impl Solver for ExactSolver {
    fn solve(&self, puzzle: &Puzzle, limit: usize) -> Vec<Solution> {
        self.solve_with(puzzle, limit, |_| 0)
    }
}

/// Writes the name of the type; a solver has no state worth showing.
impl fmt::Debug for ExactSolver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExactSolver").finish_non_exhaustive()
    }
}

/// How many solutions a puzzle has, as far as it matters for a puzzle that
/// is meant to have one. [`ExactSolver::uniqueness`] returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uniqueness {
    /// The puzzle contradicts itself: no board solves it.
    NoSolution,
    /// The puzzle has exactly this solution.
    Unique(Solution),
    /// The puzzle has at least two solutions.
    Multiple,
}

impl Uniqueness {
    /// Whether the puzzle has exactly one solution.
    pub fn is_unique(&self) -> bool {
        matches!(self, Uniqueness::Unique(_))
    }

    /// The solution of a puzzle that has exactly one, and `None` otherwise.
    pub fn into_solution(self) -> Option<Solution> {
        match self {
            Uniqueness::Unique(solution) => Some(solution),
            Uniqueness::NoSolution | Uniqueness::Multiple => None,
        }
    }
}

/// The memory that a solver keeps between its searches.
#[derive(Default)]
struct Workspace {
    /// The stack of the search. Frames are added when a search goes deeper
    /// than any before it and are never removed.
    frames: Vec<Frame>,
}

/// One level of the search: a board and the branch that is tried on it.
struct Frame {
    /// The candidates of every cell, in row-major order.
    cells: Vec<HandSet>,
    /// For every line in the order of [`Line::all`], the set of its live
    /// patterns, each in as many words as the table says.
    alive: Vec<u64>,
    /// The number of live patterns of every line.
    live: Vec<usize>,
    /// The index of the cell that the search branches on.
    cell: usize,
    /// The hands to try in that cell, in order.
    order: [Hand; 3],
    /// How many entries of `order` are in use.
    len: usize,
    /// How many of them were tried already.
    next: usize,
}

impl Frame {
    fn new() -> Frame {
        Frame {
            cells: Vec::new(),
            alive: Vec::new(),
            live: Vec::new(),
            cell: 0,
            order: [Hand::Rock; 3],
            len: 0,
            next: 0,
        }
    }
}

/// A search for the solutions of one puzzle.
struct Search<'a> {
    table: &'static LineTable,
    /// The size of the board.
    n: usize,
    /// The number of words of the set of live patterns of one line.
    words: usize,
    frames: &'a mut Vec<Frame>,
    /// For every line, the positions of the cells that lost candidates since
    /// the line was last revised: bit `p` stands for position `p`.
    dirty: [u16; MAX_LINES],
    /// The lines that wait for a revision: bit `l` stands for the line with
    /// index `l`. These are the lines with a non-zero entry in `dirty`.
    queue: u32,
    /// For every line, how often it ran out of patterns in this search.
    weight: [u32; MAX_LINES],
}

impl<'a> Search<'a> {
    fn new(puzzle: &Puzzle, frames: &'a mut Vec<Frame>) -> Search<'a> {
        let table = LineTable::get(puzzle.rules(), puzzle.size())
            .expect("the rules of a puzzle allow its size");
        Search {
            table,
            n: usize::from(puzzle.size()),
            words: table.words(),
            frames,
            dirty: [0; MAX_LINES],
            queue: 0,
            weight: [0; MAX_LINES],
        }
    }

    /// Visits the solutions of `puzzle` until `visit` returns `false` or no
    /// solution is left. `first` chooses the hand that a branch tries first.
    fn run<F, V>(&mut self, puzzle: &Puzzle, mut first: F, mut visit: V)
    where
        F: FnMut(usize) -> usize,
        V: FnMut(&[HandSet]) -> bool,
    {
        self.start(puzzle);
        if !self.propagate(0) {
            return;
        }
        let mut depth = 0;
        loop {
            // The frame at `depth` holds a consistent board that was not
            // looked at yet.
            match self.branch_cell(depth) {
                Some(cell) => {
                    let frame = &mut self.frames[depth];
                    let candidates = frame.cells[cell];
                    let len = candidates.len();
                    let start = first(len);
                    assert!(
                        start < len,
                        "the hand to try first is not among the candidates"
                    );
                    for (place, hand) in candidates.iter().enumerate() {
                        frame.order[(place + len - start) % len] = hand;
                    }
                    frame.cell = cell;
                    frame.len = len;
                    frame.next = 0;
                }
                None => {
                    if !visit(&self.frames[depth].cells) {
                        return;
                    }
                    // A solution has no branches.
                    self.frames[depth].len = 0;
                    self.frames[depth].next = 0;
                }
            }
            // Moves on to the next board: the next hand of the deepest
            // branch that has one left.
            loop {
                let frame = &mut self.frames[depth];
                if frame.next == frame.len {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                    continue;
                }
                let (cell, hand) = (frame.cell, frame.order[frame.next]);
                frame.next += 1;
                // The last hand of a branch needs no way back, so it is
                // tried on the board of the branch itself.
                let target = if frame.next == frame.len {
                    depth
                } else {
                    self.copy_up(depth);
                    depth + 1
                };
                self.assign(target, cell, hand);
                if self.propagate(target) {
                    depth = target;
                    break;
                }
            }
        }
    }

    /// Sets up the first frame from the clues of `puzzle` and queues every
    /// line.
    fn start(&mut self, puzzle: &Puzzle) {
        let (table, n, words) = (self.table, self.n, self.words);
        if self.frames.is_empty() {
            self.frames.push(Frame::new());
        }
        let frame = &mut self.frames[0];
        let any = HandSet::full(puzzle.rules().hands);
        frame.cells.clear();
        frame.cells.extend(
            puzzle
                .givens()
                .iter()
                .map(|(_, hand)| hand.map_or(any, HandSet::only)),
        );
        frame.alive.clear();
        frame.alive.resize(2 * n * words, 0);
        let lines = Line::all(puzzle.size()).zip(frame.alive.chunks_exact_mut(words));
        for (line, alive) in lines {
            table.fill(alive);
            for (pos, sign) in puzzle.signs().line(line).enumerate() {
                if let Some(sign) = sign {
                    and_assign(alive, table.sign_set(pos, sign));
                }
            }
        }
        frame.live.clear();
        frame.live.resize(2 * n, UNREVISED);
        // Every line looks at all of its cells once, which brings in the
        // givens.
        self.dirty[..2 * n].fill(u16::MAX >> (u16::BITS as usize - n));
        self.queue = u32::MAX >> (u32::BITS as usize - 2 * n);
    }

    /// Copies the board of the frame at `depth` to the frame above it.
    fn copy_up(&mut self, depth: usize) {
        if self.frames.len() == depth + 1 {
            self.frames.push(Frame::new());
        }
        let (lower, upper) = self.frames.split_at_mut(depth + 1);
        let (from, to) = (&lower[depth], &mut upper[0]);
        to.cells.clone_from(&from.cells);
        to.alive.clone_from(&from.alive);
        to.live.clone_from(&from.live);
    }

    /// Puts `hand` into the cell with index `cell` on the board of the frame
    /// at `depth` and queues the two lines of the cell.
    fn assign(&mut self, depth: usize, cell: usize, hand: Hand) {
        self.frames[depth].cells[cell] = HandSet::only(hand);
        let (row, col) = (cell / self.n, cell % self.n);
        self.dirty[row] |= 1 << col;
        self.dirty[self.n + col] |= 1 << row;
        self.queue |= 1 << row | 1 << (self.n + col);
    }

    /// Revises the queued lines of the frame at `depth` until none is left.
    /// Returns `false` when a line runs out of patterns, which means that
    /// the board has no solution.
    fn propagate(&mut self, depth: usize) -> bool {
        while self.queue != 0 {
            let line = self.queue.trailing_zeros() as usize;
            self.queue &= self.queue - 1;
            if !self.revise(depth, line) {
                self.weight[line] = self.weight[line].saturating_add(1);
                self.dirty = [0; MAX_LINES];
                self.queue = 0;
                return false;
            }
        }
        true
    }

    /// Revises one line of the frame at `depth`: drops the patterns that its
    /// changed cells no longer allow, then drops from its cells the hands
    /// that no live pattern has there, and queues the crossing line of every
    /// cell that lost a hand. Returns `false` when no pattern is left.
    fn revise(&mut self, depth: usize, line: usize) -> bool {
        let (table, n, words) = (self.table, self.n, self.words);
        let frame = &mut self.frames[depth];
        let alive = &mut frame.alive[line * words..][..words];
        let mut changed = std::mem::take(&mut self.dirty[line]);
        while changed != 0 {
            let pos = changed.trailing_zeros() as usize;
            changed &= changed - 1;
            table.restrict(alive, pos, frame.cells[cell_at(n, line, pos)]);
        }
        let live = count(alive);
        if live == 0 {
            return false;
        }
        // The set only ever shrinks, so an equal count means an equal set,
        // and the cells already hold what this set allows.
        if live == frame.live[line] {
            return true;
        }
        frame.live[line] = live;
        let seen = (live <= FEW_PATTERNS).then(|| table.occurring(alive));
        for pos in 0..n {
            let cell = cell_at(n, line, pos);
            let candidates = frame.cells[cell];
            if candidates.len() == 1 {
                continue;
            }
            let mut kept = candidates;
            for hand in candidates {
                let supported = match seen {
                    Some(seen) => seen[hand.index()] >> pos & 1 != 0,
                    None => intersects(alive, table.cell_set(pos, hand)),
                };
                if !supported {
                    kept.remove(hand);
                }
            }
            if kept != candidates {
                frame.cells[cell] = kept;
                let (cross, at) = crossing(n, line, pos);
                self.dirty[cross] |= 1 << at;
                self.queue |= 1 << cross;
            }
        }
        true
    }

    /// The cell to branch on in the frame at `depth`: the undecided cell
    /// with the smallest product of the live patterns of its row and of its
    /// column, divided by one more than the weights of the two lines. The
    /// first such cell in row-major order wins a tie. `None` means that
    /// every cell is decided, so the board is a solution.
    fn branch_cell(&self, depth: usize) -> Option<usize> {
        let frame = &self.frames[depth];
        // The product and the divisor of the best cell so far, and the cell.
        let mut best: Option<(u64, u64, usize)> = None;
        for (cell, candidates) in frame.cells.iter().enumerate() {
            if candidates.len() == 1 {
                continue;
            }
            let (row, col) = (cell / self.n, self.n + cell % self.n);
            // A table has fewer than 2^15 patterns and a weight is below
            // 2^32, so the products below stay far inside 64 bits.
            let product = frame.live[row] as u64 * frame.live[col] as u64;
            let divisor = 1 + u64::from(self.weight[row]) + u64::from(self.weight[col]);
            // Fractions are compared exactly, without a division.
            let better = best.is_none_or(|(least, by, _)| product * by < least * divisor);
            if better {
                best = Some((product, divisor, cell));
            }
        }
        best.map(|(_, _, cell)| cell)
    }
}

/// The index of the cell at position `pos` of the line with index `line` on
/// a board of size `n`.
fn cell_at(n: usize, line: usize, pos: usize) -> usize {
    if line < n {
        line * n + pos
    } else {
        pos * n + (line - n)
    }
}

/// The index of the line that crosses the line with index `line` at
/// position `pos`, and the position of the shared cell in that line.
fn crossing(n: usize, line: usize, pos: usize) -> (usize, usize) {
    if line < n {
        (n + pos, line)
    } else {
        (pos, line - n)
    }
}

/// The solution that a decided board stands for.
fn solution(puzzle: &Puzzle, cells: &[HandSet]) -> Solution {
    let mut grid = Grid::new(puzzle.size());
    for (cell, candidates) in Cell::all(puzzle.size()).zip(cells) {
        grid.set(cell, candidates.single());
    }
    Solution::new(puzzle.rules(), &grid).expect("every line of the board is a valid line")
}

#[cfg(test)]
mod tests {
    use guchopa_core::{Edge, Hands, Rules, Signs};

    use super::*;
    use crate::testing::Lcg;

    /// A puzzle with at least one solution: a random full board of which
    /// about a quarter of the hands and of the signs are kept.
    fn sparse_puzzle(rng: &mut Lcg, rules: Rules, n: u8) -> Puzzle {
        let blank = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
        let board = ExactSolver::new()
            .solve_with(&blank, 1, |hands| rng.below(hands))
            .pop()
            .unwrap();
        let mut puzzle = Puzzle::from_solution(&board);
        for cell in Cell::all(n) {
            if rng.below(4) != 0 {
                puzzle.remove_given(cell);
            }
        }
        for edge in Edge::all(n) {
            if rng.below(4) != 0 {
                puzzle.remove_sign(edge);
            }
        }
        puzzle
    }

    #[test]
    fn propagation_leaves_the_hands_that_both_lines_of_a_cell_allow() {
        let mut rng = Lcg(9);
        let sizes = [
            (Hands::Two, 6),
            (Hands::Two, 10),
            (Hands::Three, 6),
            (Hands::Three, 9),
        ];
        let mut few = 0;
        let mut several = 0;
        for (hands, n) in sizes {
            let mut decided_by_propagation = 0;
            for _ in 0..20 {
                let puzzle = sparse_puzzle(&mut rng, Rules { hands }, n);
                let mut frames = Vec::new();
                let mut search = Search::new(&puzzle, &mut frames);
                search.start(&puzzle);
                assert!(search.propagate(0), "{puzzle}");
                assert_eq!(search.queue, 0);
                assert_eq!(search.dirty, [0; MAX_LINES]);

                // Every line agrees with the table: its live patterns are
                // those that fit the candidates and the signs, and every
                // candidate occurs in one of them.
                let table = search.table;
                let frame = &search.frames[0];
                for line in Line::all(n) {
                    let index = line.index(n);
                    let cells = line.cells(n).map(|cell| frame.cells[cell.index(n)]);
                    let fitting = table.matching(cells.clone(), puzzle.signs().line(line));
                    assert_eq!(frame.live[index], fitting.len(), "{line:?} of\n{puzzle}");
                    let alive = &frame.alive[index * search.words..][..search.words];
                    assert_eq!(count(alive), fitting.len());
                    for (pos, candidates) in (0..n).zip(cells) {
                        assert_eq!(candidates, fitting.candidates(pos), "{line:?} of\n{puzzle}");
                    }
                    if fitting.len() <= FEW_PATTERNS {
                        few += 1;
                    } else {
                        several += 1;
                    }
                }
                let decided = frame.cells.iter().filter(|set| set.len() == 1).count();
                decided_by_propagation += decided - puzzle.givens().count();
            }
            // The puzzles leave work for the propagation.
            assert!(decided_by_propagation > 0);
        }
        // Both ways to collect the hands of a line were needed.
        assert!(few > 0 && several > 0);
    }

    #[test]
    fn the_cells_of_a_line_and_its_crossings_follow_the_core_geometry() {
        for n in [4, 9, 16] {
            let size = usize::from(n);
            for line in Line::all(n) {
                let index = line.index(n);
                for pos in 0..n {
                    let cell = line.cell(pos);
                    assert_eq!(cell_at(size, index, usize::from(pos)), cell.index(n));
                    let [row, col] = cell.lines();
                    let cross = if line == row { col } else { row };
                    let at = cross.position(cell).unwrap();
                    assert_eq!(
                        crossing(size, index, usize::from(pos)),
                        (cross.index(n), usize::from(at))
                    );
                }
            }
        }
    }

    #[test]
    fn a_solver_keeps_the_memory_of_its_searches() {
        let solver = ExactSolver::new();
        let puzzle = Puzzle::new(
            guchopa_core::Rules {
                hands: guchopa_core::Hands::Two,
            },
            Grid::new(6),
            guchopa_core::Signs::new(6),
        )
        .unwrap();
        assert!(solver.workspace.borrow().frames.is_empty());
        assert_eq!(solver.count(&puzzle, 100), 100);
        let frames = solver.workspace.borrow().frames.len();
        assert!(frames > 1);
        assert_eq!(solver.count(&puzzle, 100), 100);
        assert_eq!(solver.workspace.borrow().frames.len(), frames);
    }

    #[test]
    fn the_debug_output_names_the_solver() {
        assert_eq!(format!("{:?}", ExactSolver::new()), "ExactSolver { .. }");
    }
}
