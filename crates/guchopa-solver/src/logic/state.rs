//! The working state of the logic solver: the placed cells, line by line.

use guchopa_core::{Cell, Grid, Hand, Line, MAX_SIZE, Puzzle, Sign};

/// The largest number of lines of a board: its rows and its columns.
const MAX_LINES: usize = 2 * MAX_SIZE as usize;

/// The hands of the two-hand game, each with the other one. A technique
/// that reasons about "a hand A and the other hand B" tries the two pairs in
/// this order: rock as A first.
pub(crate) const TWO_HANDS: [(Hand, Hand); 2] =
    [(Hand::Rock, Hand::Paper), (Hand::Paper, Hand::Rock)];

/// The other hand of the two-hand game.
pub(crate) fn other(hand: Hand) -> Hand {
    if hand == Hand::Rock {
        Hand::Paper
    } else {
        Hand::Rock
    }
}

/// One row or column of a board, as the techniques see it.
///
/// A view is a handful of bit sets, so that a technique can test its premise
/// with a few operations and without a loop over the cells. In a set of
/// *positions*, bit `p` stands for the cell at position `p` of the line. In
/// a set of *slots*, bit `p` stands for the edge between the cells at `p`
/// and `p + 1`. No set has a bit beyond the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LineView {
    line: Line,
    n: u8,
    /// The positions that hold rock and the positions that hold paper.
    held: [u16; 2],
    /// The slots that carry `=`.
    same: u16,
    /// The slots that carry `x`.
    differ: u16,
}

impl LineView {
    /// The line that the view shows.
    pub(crate) fn line(&self) -> Line {
        self.line
    }

    /// The number of cells of the line.
    pub(crate) fn size(&self) -> u8 {
        self.n
    }

    /// How often the line holds each hand when it is complete.
    pub(crate) fn quota(&self) -> u32 {
        u32::from(self.n / 2)
    }

    /// The positions of all cells of the line.
    pub(crate) fn all(&self) -> u16 {
        u16::MAX >> (u16::BITS - u32::from(self.n))
    }

    /// The positions that hold `hand`.
    pub(crate) fn held(&self, hand: Hand) -> u16 {
        self.held[two_hand_index(hand)]
    }

    /// How often the line holds `hand` so far.
    pub(crate) fn count(&self, hand: Hand) -> u32 {
        self.held(hand).count_ones()
    }

    /// The positions of the placed cells.
    pub(crate) fn placed(&self) -> u16 {
        self.held[0] | self.held[1]
    }

    /// The positions of the empty cells.
    pub(crate) fn empty(&self) -> u16 {
        self.all() & !self.placed()
    }

    /// The hand at position `pos`, or `None` when the cell is empty.
    pub(crate) fn hand(&self, pos: u8) -> Option<Hand> {
        TWO_HANDS
            .into_iter()
            .map(|(hand, _)| hand)
            .find(|&hand| self.held(hand) >> pos & 1 != 0)
    }

    /// The slots that carry `=`.
    pub(crate) fn same(&self) -> u16 {
        self.same
    }

    /// The slots that carry `x`.
    pub(crate) fn differ(&self) -> u16 {
        self.differ
    }

    /// Whether the placed cells of the line break a rule: three equal
    /// hands in a row, a hand more often than the quota allows, or a sign
    /// between two placed cells whose hands do not fit it.
    ///
    /// This is the quick form of the question that
    /// [`guchopa_core::violations`] answers in full, for one line.
    pub(crate) fn is_broken(&self) -> bool {
        let [rock, paper] = self.held;
        let triple = |held: u16| held & (held >> 1) & (held >> 2) != 0;
        // The slots with two placed ends, and those of them whose ends
        // hold different hands.
        let both = self.placed() & (self.placed() >> 1);
        let unequal = (rock ^ (rock >> 1)) & both;
        triple(rock)
            || triple(paper)
            || rock.count_ones() > self.quota()
            || paper.count_ones() > self.quota()
            || self.same & unequal != 0
            || self.differ & both & !unequal != 0
    }

    /// The view of a line with the given cells and signs, which are listed
    /// in the order of their positions.
    #[cfg(test)]
    pub(crate) fn from_parts(
        line: Line,
        cells: &[Option<Hand>],
        signs: &[Option<Sign>],
    ) -> LineView {
        assert_eq!(signs.len() + 1, cells.len());
        let mut view = LineView {
            line,
            n: u8::try_from(cells.len()).unwrap(),
            held: [0; 2],
            same: 0,
            differ: 0,
        };
        for (pos, hand) in cells.iter().enumerate() {
            if let Some(hand) = hand {
                view.held[two_hand_index(*hand)] |= 1 << pos;
            }
        }
        for (pos, sign) in signs.iter().enumerate() {
            match sign {
                Some(Sign::Same) => view.same |= 1 << pos,
                Some(Sign::Differ) => view.differ |= 1 << pos,
                Some(Sign::FirstWins | Sign::SecondWins) => panic!("a sign of three hands"),
                None => {}
            }
        }
        view
    }
}

/// What the logic solver knows about a board of the two-hand game: the hand
/// of every placed cell, and the signs.
///
/// The state stores every line as the bit sets of its [`LineView`], rows and
/// columns alike, so a cell is stored twice. It is a few hundred bytes
/// without a pointer: copying it is cheap, placing a cell sets two bits, and
/// handing out the view of a line copies five small numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct State {
    n: u8,
    /// For every line, in the order of [`Line::all`], the positions that
    /// hold rock and the positions that hold paper.
    held: [[u16; 2]; MAX_LINES],
    /// For every line, the slots that carry `=`.
    same: [u16; MAX_LINES],
    /// For every line, the slots that carry `x`.
    differ: [u16; MAX_LINES],
}

impl State {
    /// The state of the board of `puzzle` on which the cells of `placed`
    /// are known. The givens of the puzzle count only if `placed` holds
    /// them.
    ///
    /// The puzzle is one of the two-hand game.
    ///
    /// # Panics
    ///
    /// Panics if `placed` and the puzzle differ in size, or if `placed`
    /// holds scissors.
    pub(crate) fn new(puzzle: &Puzzle, placed: &Grid) -> State {
        let n = puzzle.size();
        assert_eq!(placed.size(), n, "the grid and the puzzle differ in size");
        let mut state = State {
            n,
            held: [[0; 2]; MAX_LINES],
            same: [0; MAX_LINES],
            differ: [0; MAX_LINES],
        };
        for line in Line::all(n) {
            let index = line.index(n);
            for (pos, sign) in puzzle.signs().line(line).enumerate() {
                match sign {
                    Some(Sign::Same) => state.same[index] |= 1 << pos,
                    Some(Sign::Differ) => state.differ[index] |= 1 << pos,
                    // The two-hand game has no other signs.
                    Some(Sign::FirstWins | Sign::SecondWins) | None => {}
                }
            }
        }
        for (cell, hand) in placed.filled() {
            state.place(cell, hand);
        }
        state
    }

    /// The size of the board.
    pub(crate) fn size(&self) -> u8 {
        self.n
    }

    /// Whether every cell is placed.
    pub(crate) fn is_full(&self) -> bool {
        let rows = &self.held[..usize::from(self.n)];
        rows.iter()
            .all(|held| (held[0] | held[1]).count_ones() == u32::from(self.n))
    }

    /// The number of empty cells.
    pub(crate) fn empty_cells(&self) -> u32 {
        let rows = &self.held[..usize::from(self.n)];
        let placed: u32 = rows
            .iter()
            .map(|held| (held[0] | held[1]).count_ones())
            .sum();
        u32::from(self.n) * u32::from(self.n) - placed
    }

    /// The hand in `cell`, or `None` when the cell is empty.
    pub(crate) fn get(&self, cell: Cell) -> Option<Hand> {
        self.view(Line::Row(cell.row)).hand(cell.col)
    }

    /// Puts `hand` into `cell`, which has to be empty.
    ///
    /// # Panics
    ///
    /// Panics if the hand is scissors.
    pub(crate) fn place(&mut self, cell: Cell, hand: Hand) {
        debug_assert!(cell.is_inside(self.n), "the cell is outside the board");
        debug_assert_eq!(self.get(cell), None, "the cell is placed already");
        let hand = two_hand_index(hand);
        let (row, col) = (usize::from(cell.row), usize::from(cell.col));
        self.held[row][hand] |= 1 << col;
        self.held[usize::from(self.n) + col][hand] |= 1 << row;
    }

    /// The view of `line`.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub(crate) fn view(&self, line: Line) -> LineView {
        let index = line.index(self.n);
        LineView {
            line,
            n: self.n,
            held: self.held[index],
            same: self.same[index],
            differ: self.differ[index],
        }
    }

    /// Iterates over the views of all lines: the rows from top to bottom,
    /// then the columns from left to right.
    pub(crate) fn lines(&self) -> impl Iterator<Item = LineView> + '_ {
        Line::all(self.n).map(|line| self.view(line))
    }

    /// The placed cells as a grid.
    pub(crate) fn to_grid(&self) -> Grid {
        let mut grid = Grid::new(self.n);
        self.write_to(&mut grid);
        grid
    }

    /// Makes `grid` hold the placed cells and nothing else.
    ///
    /// # Panics
    ///
    /// Panics if the grid and the board differ in size.
    pub(crate) fn write_to(&self, grid: &mut Grid) {
        assert_eq!(grid.size(), self.n, "the grid and the board differ in size");
        for cell in Cell::all(self.n) {
            grid.set(cell, self.get(cell));
        }
    }
}

/// The place of a hand of the two-hand game in the pairs of bit sets.
///
/// # Panics
///
/// Panics if the hand is scissors.
fn two_hand_index(hand: Hand) -> usize {
    assert!(
        hand != Hand::Scissors,
        "scissors are not a hand of the two-hand game"
    );
    hand.index()
}

#[cfg(test)]
mod tests {
    use guchopa_core::{Edge, Hands, Rules, Signs, Violation, violations};

    use super::*;
    use crate::testing::Lcg;

    const TWO: Rules = Rules { hands: Hands::Two };

    /// A puzzle of size `n` with a hand in about half of its cells and a
    /// sign on about half of its edges. The clues usually contradict each
    /// other, which a state does not mind.
    fn scattered(rng: &mut Lcg, n: u8) -> Puzzle {
        let mut puzzle = Puzzle::new(TWO, Grid::new(n), Signs::new(n)).unwrap();
        for cell in Cell::all(n) {
            if rng.below(2) == 0 {
                let hand = [Hand::Rock, Hand::Paper][rng.below(2)];
                puzzle.set_given(cell, Some(hand)).unwrap();
            }
        }
        for edge in Edge::all(n) {
            if rng.below(2) == 0 {
                let sign = [Sign::Same, Sign::Differ][rng.below(2)];
                puzzle.set_sign(edge, Some(sign)).unwrap();
            }
        }
        puzzle
    }

    /// The positions of the items of a line that `wanted` selects.
    fn positions<T>(items: impl Iterator<Item = T>, wanted: impl Fn(T) -> bool) -> u16 {
        let mut set = 0;
        for (pos, item) in items.enumerate() {
            if wanted(item) {
                set |= 1 << pos;
            }
        }
        set
    }

    #[test]
    fn a_state_shows_every_line_as_the_grid_and_the_signs_have_it() {
        let mut rng = Lcg(6);
        let (mut sound_lines, mut broken_lines) = (0, 0);
        for &n in TWO.sizes() {
            for _ in 0..10 {
                let puzzle = scattered(&mut rng, n);
                let (cells, signs) = (puzzle.givens(), puzzle.signs());
                let state = State::new(&puzzle, cells);
                let views: Vec<LineView> = state.lines().collect();
                assert_eq!(views.len(), Line::count(n));
                for (line, view) in Line::all(n).zip(views) {
                    assert_eq!(view, state.view(line));
                    assert_eq!(view.line(), line);
                    assert_eq!(view.size(), n);
                    assert_eq!(view.quota(), u32::from(n) / 2);
                    assert_eq!(view.all(), positions(cells.line(line), |_| true));
                    let (rock, paper) = (Some(Hand::Rock), Some(Hand::Paper));
                    let held =
                        [rock, paper].map(|hand| positions(cells.line(line), |at| at == hand));
                    assert_eq!(view.held(Hand::Rock), held[0]);
                    assert_eq!(view.held(Hand::Paper), held[1]);
                    assert_eq!(view.count(Hand::Rock), held[0].count_ones());
                    assert_eq!(view.count(Hand::Paper), held[1].count_ones());
                    assert_eq!(view.placed(), held[0] | held[1]);
                    assert_eq!(view.empty(), positions(cells.line(line), |at| at.is_none()));
                    for (pos, hand) in (0..n).zip(cells.line(line)) {
                        assert_eq!(view.hand(pos), hand);
                    }
                    let same = positions(signs.line(line), |sign| sign == Some(Sign::Same));
                    let differ = positions(signs.line(line), |sign| sign == Some(Sign::Differ));
                    assert_eq!((view.same(), view.differ()), (same, differ));
                    // A line is broken when a rule break lies in it.
                    let breaks = violations(&puzzle, cells);
                    let in_line = breaks.iter().any(|&violation| match violation {
                        Violation::Triple { line: at, .. } => at == line,
                        Violation::Quota { line: at, .. } => at == line,
                        Violation::Sign { edge } => edge.line() == line,
                    });
                    assert_eq!(view.is_broken(), in_line, "{line:?}\n{puzzle}");
                    broken_lines += usize::from(in_line);
                    sound_lines += usize::from(!in_line);
                    // The view of the same cells and signs, built directly.
                    let cells: Vec<Option<Hand>> = cells.line(line).collect();
                    let signs: Vec<Option<Sign>> = signs.line(line).collect();
                    assert_eq!(view, LineView::from_parts(line, &cells, &signs));
                }
                for cell in Cell::all(n) {
                    assert_eq!(state.get(cell), cells.get(cell));
                }
                assert_eq!(&state.to_grid(), cells);
                let mut written = puzzle.givens().clone();
                State::new(&puzzle, &Grid::new(n)).write_to(&mut written);
                assert_eq!(written, Grid::new(n));
                state.write_to(&mut written);
                assert_eq!(&written, cells);
                assert_eq!(state.size(), n);
                assert!(!state.is_full());
            }
        }
        assert!(sound_lines > 100 && broken_lines > 100);
    }

    #[test]
    fn the_givens_count_only_as_far_as_they_are_placed() {
        let mut rng = Lcg(7);
        let puzzle = scattered(&mut rng, 6);
        let state = State::new(&puzzle, &Grid::new(6));
        assert_eq!(state.to_grid(), Grid::new(6));
        for view in state.lines() {
            assert_eq!(view.placed(), 0);
            assert_eq!(view.empty(), 0b11_1111);
        }
        // The signs are those of the puzzle all the same.
        let signs = puzzle.signs().line(Line::Row(0));
        let same = positions(signs, |sign| sign == Some(Sign::Same));
        assert_eq!(state.view(Line::Row(0)).same(), same);
    }

    #[test]
    fn placing_a_cell_changes_its_row_and_its_column() {
        let mut rng = Lcg(8);
        for n in [4, 10, 16] {
            let puzzle = scattered(&mut rng, n);
            let mut state = State::new(&puzzle, puzzle.givens());
            let mut cells = puzzle.givens().clone();
            let empty: Vec<Cell> = Cell::all(n)
                .filter(|&cell| cells.get(cell).is_none())
                .collect();
            for (turn, cell) in empty.into_iter().enumerate() {
                let before = state.clone();
                let hand = [Hand::Rock, Hand::Paper][turn % 2];
                state.place(cell, hand);
                cells.set(cell, Some(hand));
                assert_eq!(state.get(cell), Some(hand));
                assert_eq!(state.to_grid(), cells);
                assert_eq!(state, State::new(&puzzle, &cells));
                for line in Line::all(n) {
                    let touched = line.position(cell).is_some();
                    assert_eq!(state.view(line) != before.view(line), touched);
                }
                // The copy that was taken before did not change.
                assert_eq!(before.get(cell), None);
                assert_eq!(state.is_full(), cells.is_full());
                let empty = usize::from(n) * usize::from(n) - cells.count();
                assert_eq!(state.empty_cells() as usize, empty);
            }
            assert!(state.is_full());
            assert_eq!(state.empty_cells(), 0);
        }
    }

    #[test]
    fn the_largest_board_uses_every_bit() {
        let puzzle = Puzzle::new(TWO, Grid::new(16), Signs::new(16)).unwrap();
        let mut cells = Grid::new(16);
        cells.set(Cell::new(15, 15), Some(Hand::Paper));
        cells.set(Cell::new(0, 15), Some(Hand::Rock));
        let state = State::new(&puzzle, &cells);
        let column = state.view(Line::Col(15));
        assert_eq!(column.all(), u16::MAX);
        assert_eq!(column.held(Hand::Rock), 1);
        assert_eq!(column.held(Hand::Paper), 1 << 15);
        assert_eq!(column.empty(), 0x7ffe);
        assert_eq!(state.view(Line::Row(15)).held(Hand::Paper), 1 << 15);
        assert_eq!(state.view(Line::Row(15)).hand(15), Some(Hand::Paper));
    }

    #[test]
    fn the_two_hands_are_each_the_other_of_the_other() {
        assert_eq!(other(Hand::Rock), Hand::Paper);
        assert_eq!(other(Hand::Paper), Hand::Rock);
        for (hand, rest) in TWO_HANDS {
            assert_eq!(other(hand), rest);
        }
        assert_eq!(TWO_HANDS[0].0, Hand::Rock);
    }

    #[test]
    #[should_panic(expected = "the grid and the puzzle differ in size")]
    fn a_state_rejects_a_grid_of_another_size() {
        let puzzle = Puzzle::new(TWO, Grid::new(6), Signs::new(6)).unwrap();
        State::new(&puzzle, &Grid::new(4));
    }

    #[test]
    #[should_panic(expected = "scissors are not a hand of the two-hand game")]
    fn a_state_rejects_scissors() {
        let puzzle = Puzzle::new(TWO, Grid::new(6), Signs::new(6)).unwrap();
        let mut cells = Grid::new(6);
        cells.set(Cell::new(2, 3), Some(Hand::Scissors));
        State::new(&puzzle, &cells);
    }
}
