//! The state of a solution of the three-hand game: the placed cells and the
//! marks, with the signs of the puzzle.

use std::rc::Rc;

use guchopa_core::{Cell, Dir, Edge, Grid, Hand, Hands, Line, Puzzle, Sign};

use super::cells::{Cells, MAX_SIZE, Side};
use super::lines::Lines;
use crate::logic::Marks;

/// The largest number of lines of a board.
const MAX_LINES: usize = 2 * MAX_SIZE as usize;

/// A set of cells for every hand, by the index of the hand.
pub(crate) type PerHand = [Cells; 3];

/// The hand that is `steps` further on in the cycle rock, paper, scissors,
/// in which every hand is beaten by the next one.
pub(crate) fn turned(hand: Hand, steps: usize) -> Hand {
    Hand::ALL[(hand.index() + steps) % 3]
}

/// The end of `edge` that is not `cell`.
pub(crate) fn across(edge: Edge, cell: Cell) -> Cell {
    if cell == edge.first() {
        edge.second()
    } else {
        edge.first()
    }
}

/// The side of a cell on which the next cell of `line` lies.
fn along(line: Line) -> Side {
    match line {
        Line::Row(_) => Side::Right,
        Line::Col(_) => Side::Down,
    }
}

/// How many steps a hand turns on its way over an edge with `sign`: with
/// `h` in the first cell, the second one holds `turned(h, steps)`. `None`
/// for `differ`, which leaves two hands. A sign with a number of steps is
/// called a *link*.
fn steps_of(sign: Sign) -> Option<usize> {
    match sign {
        Sign::Same => Some(0),
        Sign::SecondWins => Some(1),
        Sign::FirstWins => Some(2),
        Sign::Differ => None,
    }
}

/// The signs of a puzzle as sets of cells.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SignSets {
    /// For every side and every number of steps, the cells with a link on
    /// that side that turns a hand by as many steps on the way from the
    /// cell to its neighbour.
    links: [[Cells; 3]; 4],
    /// For every side, the cells with a `differ` on that side.
    differ: [Cells; 4],
}

impl SignSets {
    fn new(puzzle: &Puzzle) -> SignSets {
        let mut sets = SignSets {
            links: [[Cells::EMPTY; 3]; 4],
            differ: [Cells::EMPTY; 4],
        };
        for (edge, sign) in puzzle.signs().placed() {
            // The side of each end on which the other one lies.
            let (of_first, of_second) = match edge.dir {
                Dir::Right => (Side::Right, Side::Left),
                Dir::Down => (Side::Down, Side::Up),
            };
            match steps_of(sign) {
                Some(steps) => {
                    sets.links[of_first as usize][steps].insert(edge.first());
                    // The way back undoes the steps.
                    let back = (3 - steps) % 3;
                    sets.links[of_second as usize][back].insert(edge.second());
                }
                None => {
                    sets.differ[of_first as usize].insert(edge.first());
                    sets.differ[of_second as usize].insert(edge.second());
                }
            }
        }
        sets
    }
}

/// What the logic solver knows about a board of the three-hand game: the
/// hand of every placed cell, the marks of the earlier steps, and the
/// signs.
///
/// Everything else that the techniques look at follows from it, which is
/// the business of the [`Table`](super::table::Table). A state is a few
/// hundred bytes, and its copies share the signs, so copying it allocates
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct State {
    n: u8,
    /// How often a full line holds each hand.
    quota: u8,
    /// The placed cells by their hands.
    held: PerHand,
    /// The cells that are not placed.
    empty: Cells,
    /// The marks: for every hand, the cells in which an earlier step has
    /// ruled it out. A mark stays when its cell is placed.
    marked: PerHand,
    /// How often every line holds each hand, in the order of [`Line::all`].
    counts: [[u8; 3]; MAX_LINES],
    /// For every hand, the lines that hold it as often as a full line does
    /// or more often.
    full: [Lines; 3],
    /// For every hand, the lines that need it exactly once more.
    lacking: [Lines; 3],
    /// Whether some line holds a hand more often than a full line does.
    overfull: bool,
    signs: Rc<SignSets>,
}

impl State {
    /// The state of the board of `puzzle` on which the cells of `placed`
    /// are known and the earlier steps have left `marks`. The givens of the
    /// puzzle count only if `placed` holds them.
    ///
    /// # Panics
    ///
    /// Panics if the puzzle is one of the two-hand game, or if `placed` or
    /// `marks` and the puzzle differ in size.
    pub(crate) fn new(puzzle: &Puzzle, placed: &Grid, marks: &Marks) -> State {
        let n = puzzle.size();
        assert_eq!(
            puzzle.rules().hands,
            Hands::Three,
            "the state is one of the three-hand game"
        );
        assert_eq!(placed.size(), n, "the grid and the puzzle differ in size");
        assert_eq!(marks.size(), n, "the marks and the puzzle differ in size");
        let within = u16::MAX >> (u16::BITS - u32::from(n));
        let mut state = State {
            n,
            quota: puzzle.rules().quota(n),
            held: [Cells::EMPTY; 3],
            empty: Cells::of_rows(within) & Cells::of_cols(within),
            marked: [Cells::EMPTY; 3],
            counts: [[0; 3]; MAX_LINES],
            full: [Lines::default(); 3],
            lacking: [Lines::default(); 3],
            overfull: false,
            signs: Rc::new(SignSets::new(puzzle)),
        };
        for (cell, hand) in placed.filled() {
            state.place(cell, hand);
        }
        for (cell, hand) in marks.iter() {
            state.mark(cell, hand);
        }
        state
    }

    /// The size of the board.
    pub(crate) fn size(&self) -> u8 {
        self.n
    }

    /// How often a full line holds each hand.
    pub(crate) fn quota(&self) -> u8 {
        self.quota
    }

    /// Whether every cell is placed.
    pub(crate) fn is_full(&self) -> bool {
        self.empty.is_empty()
    }

    /// The cells that are not placed.
    pub(crate) fn empty(&self) -> Cells {
        self.empty
    }

    /// The cells that hold `hand`.
    pub(crate) fn held(&self, hand: Hand) -> Cells {
        self.held[hand.index()]
    }

    /// The cells in which an earlier step has ruled `hand` out.
    pub(crate) fn marked(&self, hand: Hand) -> Cells {
        self.marked[hand.index()]
    }

    /// How often `line` holds `hand` so far.
    pub(crate) fn count(&self, line: Line, hand: Hand) -> u8 {
        self.counts[line.index(self.n)][hand.index()]
    }

    /// The lines that hold `hand` as often as a full line does, or more
    /// often.
    pub(crate) fn full(&self, hand: Hand) -> Lines {
        self.full[hand.index()]
    }

    /// The lines that need `hand` exactly once more.
    pub(crate) fn lacking(&self, hand: Hand) -> Lines {
        self.lacking[hand.index()]
    }

    /// How many times more `line` needs `hand` to be full. A line that holds
    /// the hand too often needs none.
    pub(crate) fn need(&self, line: Line, hand: Hand) -> u8 {
        self.quota.saturating_sub(self.count(line, hand))
    }

    /// The hand in `cell`, or `None` when the cell is empty.
    pub(crate) fn get(&self, cell: Cell) -> Option<Hand> {
        Hand::ALL
            .into_iter()
            .find(|hand| self.held[hand.index()].contains(cell))
    }

    /// The cells with a link on `side` that turns a hand by `steps` steps
    /// on the way from the cell to its neighbour.
    pub(crate) fn links(&self, side: Side, steps: usize) -> Cells {
        self.signs.links[side as usize][steps]
    }

    /// The cells with a `differ` on `side`.
    pub(crate) fn differ(&self, side: Side) -> Cells {
        self.signs.differ[side as usize]
    }

    /// The sign on `edge`.
    pub(crate) fn sign(&self, edge: Edge) -> Option<Sign> {
        let side = match edge.dir {
            Dir::Right => Side::Right,
            Dir::Down => Side::Down,
        };
        let first = edge.first();
        let mut signs = Sign::ALL.into_iter();
        signs.find(|&sign| self.first_ends(side, sign).contains(first))
    }

    /// The slots of `line` that carry `sign`, each by the position of its
    /// first cell.
    pub(crate) fn slots(&self, line: Line, sign: Sign) -> u16 {
        self.first_ends(along(line), sign).line(line)
    }

    /// The slots of `line` with a link, each by the position of its first
    /// cell: for every number of steps, those whose link turns a hand by as
    /// many steps on the way to the second cell.
    pub(crate) fn link_slots(&self, line: Line) -> [u16; 3] {
        [0, 1, 2].map(|steps| self.links(along(line), steps).line(line))
    }

    /// The first ends of the edges with `sign`: of those that point right,
    /// when `side` is the right one, or of those that point down.
    fn first_ends(&self, side: Side, sign: Sign) -> Cells {
        match steps_of(sign) {
            Some(steps) => self.links(side, steps),
            None => self.differ(side),
        }
    }

    /// The hand that the sign on `edge` forces in the other end when the
    /// end `cell` holds `hand`, or `None` when the edge has no link.
    pub(crate) fn forced(&self, edge: Edge, cell: Cell, hand: Hand) -> Option<Hand> {
        let steps = steps_of(self.sign(edge)?)?;
        let steps = if cell == edge.first() {
            steps
        } else {
            (3 - steps) % 3
        };
        Some(turned(hand, steps))
    }

    /// Whether the placed cells break a rule: three equal hands in a row, a
    /// hand too many in a line, or a broken sign.
    pub(crate) fn breaks_a_rule(&self) -> bool {
        if self.overfull {
            return true;
        }
        let placed = self.held[0] | self.held[1] | self.held[2];
        let mut broken = Cells::EMPTY;
        for side in [Side::Right, Side::Down] {
            // For every hand, the cells whose neighbour on the side holds it.
            let beside = self.held.map(|held| held.beside(side));
            for (held, beside) in self.held.into_iter().zip(beside) {
                let pair = held & beside;
                broken |= pair & pair.beside(side) | pair & self.differ(side);
            }
            let both = placed & (beside[0] | beside[1] | beside[2]);
            for steps in 0..3 {
                let kept = |hand: usize| self.held[hand] & beside[(hand + steps) % 3];
                let kept = kept(0) | kept(1) | kept(2);
                broken |= (self.links(side, steps) & both).without(kept);
            }
        }
        !broken.is_empty()
    }

    /// Puts `hand` into `cell`, which has to be empty.
    pub(crate) fn place(&mut self, cell: Cell, hand: Hand) {
        debug_assert!(cell.is_inside(self.n), "the cell is outside the board");
        debug_assert!(self.empty.contains(cell), "the cell is placed already");
        self.held[hand.index()].insert(cell);
        self.empty.remove(cell);
        let hand = hand.index();
        for line in cell.lines() {
            let count = &mut self.counts[line.index(self.n)][hand];
            *count += 1;
            // The quota is 2 at least, so a line without the hand is in
            // neither of the two sets.
            if *count + 1 == self.quota {
                self.lacking[hand].insert(line);
            } else if *count == self.quota {
                self.lacking[hand].remove(line);
                self.full[hand].insert(line);
            } else if *count > self.quota {
                self.overfull = true;
            }
        }
    }

    /// Rules `hand` out in `cell` for the rest of the solution.
    pub(crate) fn mark(&mut self, cell: Cell, hand: Hand) {
        debug_assert!(cell.is_inside(self.n), "the cell is outside the board");
        self.marked[hand.index()].insert(cell);
    }

    /// The placed cells as a grid.
    pub(crate) fn to_grid(&self) -> Grid {
        let mut grid = Grid::new(self.n);
        for hand in Hand::ALL {
            for cell in self.held(hand).iter() {
                grid.set(cell, Some(hand));
            }
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Signs, Violation, violations};

    use super::*;
    use crate::testing::{Lcg, THREE, scattered};

    #[test]
    fn a_state_holds_the_board_and_its_signs() {
        let mut rng = Lcg(5);
        for n in [6, 9, 12] {
            for _ in 0..20 {
                let puzzle = scattered(&mut rng, n, 40, 60);
                let givens = puzzle.givens();
                let state = State::new(&puzzle, givens, &Marks::new(n));
                assert_eq!((state.size(), state.quota()), (n, n / 3));
                assert_eq!(&state.to_grid(), givens);
                assert_eq!(state.is_full(), givens.is_full());
                for cell in Cell::all(n) {
                    assert_eq!(state.get(cell), givens.get(cell));
                    assert_eq!(state.empty().contains(cell), givens.get(cell).is_none());
                    for hand in Hand::ALL {
                        let holds = givens.get(cell) == Some(hand);
                        assert_eq!(state.held(hand).contains(cell), holds);
                    }
                }
                for line in Line::all(n) {
                    for hand in Hand::ALL {
                        let holding = givens.line(line).filter(|&held| held == Some(hand));
                        let count = holding.count();
                        assert_eq!(usize::from(state.count(line, hand)), count);
                        let quota = usize::from(n / 3);
                        assert_eq!(state.full(hand).contains(line), count >= quota);
                        assert_eq!(state.lacking(hand).contains(line), count + 1 == quota);
                    }
                }
                for edge in Edge::all(n) {
                    assert_eq!(state.sign(edge), puzzle.signs().get(edge), "{edge:?}");
                }
                for line in Line::all(n) {
                    for sign in Sign::ALL {
                        let signs = puzzle.signs().line(line);
                        let expected = signs
                            .enumerate()
                            .filter(|&(_, found)| found == Some(sign))
                            .fold(0, |slots, (slot, _)| slots | 1 << slot);
                        assert_eq!(state.slots(line, sign), expected, "{line:?} {sign}");
                        if let Some(steps) = steps_of(sign) {
                            assert_eq!(state.link_slots(line)[steps], expected);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_link_forces_the_hand_that_its_sign_allows() {
        let edges = [
            Edge::new(Cell::new(2, 3), Dir::Right),
            Edge::new(Cell::new(2, 3), Dir::Down),
        ];
        for edge in edges {
            for sign in Sign::ALL {
                let mut puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
                puzzle.set_sign(edge, Some(sign)).unwrap();
                let state = State::new(&puzzle, &Grid::new(6), &Marks::new(6));
                for hand in Hand::ALL {
                    // The hands that the sign allows at the other end.
                    let after = |other: &Hand| sign.allows(hand, *other, Hands::Three);
                    let before = |other: &Hand| sign.allows(*other, hand, Hands::Three);
                    let after: Vec<Hand> = Hand::ALL.into_iter().filter(after).collect();
                    let before: Vec<Hand> = Hand::ALL.into_iter().filter(before).collect();
                    let forced =
                        [edge.first(), edge.second()].map(|end| state.forced(edge, end, hand));
                    if sign == Sign::Differ {
                        assert_eq!(forced, [None, None]);
                        assert_eq!((after.len(), before.len()), (2, 2));
                    } else {
                        assert_eq!(forced.map(|hand| vec![hand.unwrap()]), [after, before]);
                    }
                }
                // Each end sees the sign on its own side, and no other
                // cell sees one.
                let of_first = Side::ALL[2 * usize::from(edge.dir == Dir::Down) + 1];
                for side in Side::ALL {
                    let mut seen = state.differ(side);
                    for steps in 0..3 {
                        seen |= state.links(side, steps);
                    }
                    let mut expected = Cells::EMPTY;
                    if side == of_first {
                        expected.insert(edge.first());
                    } else if side == of_first.opposite() {
                        expected.insert(edge.second());
                    }
                    assert_eq!(seen, expected, "{sign} {side:?}");
                }
            }
        }
        let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
        let state = State::new(&puzzle, &Grid::new(6), &Marks::new(6));
        assert_eq!(state.forced(edges[0], edges[0].first(), R), None);
    }

    #[test]
    fn a_board_breaks_a_rule_when_the_core_says_so() {
        let mut rng = Lcg(6);
        // The boards that break no rule, and those that break one kind of
        // rule and no other: three in a row, a quota, a sign.
        let mut seen = [0; 4];
        for n in [6, 9, 12] {
            for _ in 0..400 {
                let puzzle = scattered(&mut rng, n, 25, 10);
                let state = State::new(&puzzle, puzzle.givens(), &Marks::new(n));
                let broken = violations(&puzzle, puzzle.givens());
                assert_eq!(state.breaks_a_rule(), !broken.is_empty(), "{puzzle}");
                let kind = |violation: &Violation| match violation {
                    Violation::Triple { .. } => 1,
                    Violation::Quota { .. } => 2,
                    Violation::Sign { .. } => 3,
                };
                let first = broken.first().map_or(0, kind);
                if broken.iter().all(|violation| kind(violation) == first) {
                    seen[first] += 1;
                }
            }
        }
        assert!(seen.iter().all(|&count| count > 10), "{seen:?}");

        // Every sign breaks for the pairs of hands that it does not allow,
        // whichever way it lies.
        for edge in [
            Edge::new(Cell::new(2, 3), Dir::Right),
            Edge::new(Cell::new(3, 5), Dir::Down),
        ] {
            for sign in Sign::ALL {
                for (first, second) in Hand::ALL
                    .into_iter()
                    .flat_map(|a| Hand::ALL.map(|b| (a, b)))
                {
                    let mut puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
                    puzzle.set_sign(edge, Some(sign)).unwrap();
                    let mut state = State::new(&puzzle, &Grid::new(6), &Marks::new(6));
                    state.place(edge.first(), first);
                    assert!(!state.breaks_a_rule());
                    state.place(edge.second(), second);
                    let kept = sign.allows(first, second, Hands::Three);
                    assert_eq!(state.breaks_a_rule(), !kept, "{first} {sign} {second}");
                }
            }
        }
    }

    #[test]
    fn placing_a_cell_changes_the_cell_and_its_two_lines() {
        let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
        let cell = Cell::new(1, 4);
        let mut marks = Marks::new(6);
        marks.insert(cell, R);
        let mut state = State::new(&puzzle, &Grid::new(6), &marks);
        assert!(state.marked(R).contains(cell));
        assert!(state.marked(P).is_empty() && state.marked(S).is_empty());

        state.place(cell, S);
        let mut placed = Grid::new(6);
        placed.set(cell, Some(S));
        assert_eq!(state, State::new(&puzzle, &placed, &marks));
        for line in Line::all(6) {
            let counts = Hand::ALL.map(|hand| state.count(line, hand));
            let through = u8::from(cell.lines().contains(&line));
            assert_eq!(counts, [0, 0, through], "{line:?}");
        }
        // The mark stays where it was. The cell is not empty any more, so
        // nothing reads it.
        assert!(state.marked(R).contains(cell));
        assert!(!state.empty().contains(cell));
    }

    #[test]
    fn a_line_needs_a_hand_until_it_has_its_quota() {
        let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
        let mut state = State::new(&puzzle, &Grid::new(6), &Marks::new(6));
        let row = Line::Row(2);
        // The third rock is one too many, and the row still needs none.
        for (col, need) in [(0, 2), (3, 1), (4, 0), (5, 0)] {
            assert_eq!(state.need(row, R), need);
            state.place(Cell::new(2, col), R);
        }
        assert_eq!(state.need(row, R), 0);
        assert_eq!((state.need(row, P), state.need(row, S)), (2, 2));
        assert_eq!(state.need(Line::Col(3), R), 1);
    }

    #[test]
    fn a_mark_is_added_as_if_it_had_been_there_from_the_start() {
        let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
        let cell = Cell::new(4, 5);
        let mut state = State::new(&puzzle, &Grid::new(6), &Marks::new(6));
        state.mark(cell, S);
        let mut marks = Marks::new(6);
        marks.insert(cell, S);
        assert_eq!(state, State::new(&puzzle, &Grid::new(6), &marks));
        assert!(state.empty().contains(cell));
    }

    #[test]
    #[should_panic(expected = "the grid and the puzzle differ in size")]
    fn a_grid_of_another_size_panics() {
        let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
        State::new(&puzzle, &Grid::new(9), &Marks::new(6));
    }

    #[test]
    #[should_panic(expected = "the marks and the puzzle differ in size")]
    fn marks_of_another_size_panic() {
        let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
        State::new(&puzzle, &Grid::new(6), &Marks::new(9));
    }
}
