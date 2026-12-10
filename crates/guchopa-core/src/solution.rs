//! Solutions: full boards that keep every rule.

use std::fmt;

use crate::check::{Violation, line_violations};
use crate::geom::{Cell, Edge, Line, Place};
use crate::grid::{Grid, Signs};
use crate::hand::Hand;
use crate::puzzle::Puzzle;
use crate::rules::{Rules, RulesError};
use crate::sign::Sign;

/// A full board that keeps every rule of its game.
///
/// A solution is always valid: the rules allow its size, every cell holds a
/// hand in play, no line holds three equal hands in a row and every line
/// holds every hand exactly as often as the quota says. It does not belong
/// to a puzzle; [`Solution::satisfies`] tells whether it solves one.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Solution {
    rules: Rules,
    n: u8,
    /// The hands in row-major order.
    cells: Vec<Hand>,
}

impl Solution {
    /// Checks that `cells` is a full board that keeps every rule and turns
    /// it into a solution.
    ///
    /// # Errors
    ///
    /// The checks run in this order and the first failure is returned:
    ///
    /// 1. [`SolutionError::Rules`] when the rules do not allow the size of
    ///    `cells`;
    /// 2. [`SolutionError::EmptyCell`] for the first empty cell in row-major
    ///    order;
    /// 3. [`SolutionError::HandNotInPlay`] for the first hand, in row-major
    ///    order, that is not in play;
    /// 4. [`SolutionError::Violation`] for the first broken rule in the
    ///    order of [`violations`](crate::violations).
    pub fn new(rules: Rules, cells: &Grid) -> Result<Solution, SolutionError> {
        let n = cells.size();
        rules.check_size(n)?;
        let mut hands = Vec::with_capacity(Cell::count(n));
        for (cell, hand) in cells.iter() {
            hands.push(hand.ok_or(SolutionError::EmptyCell { cell })?);
        }
        let stranger = cells
            .filled()
            .find(|&(_, hand)| !rules.hands.contains(hand));
        if let Some((cell, hand)) = stranger {
            return Err(SolutionError::HandNotInPlay { cell, hand });
        }
        let mut found = Vec::new();
        line_violations(rules, cells, &mut found);
        match found.first() {
            Some(&violation) => Err(SolutionError::Violation(violation)),
            None => Ok(Solution {
                rules,
                n,
                cells: hands,
            }),
        }
    }

    /// The rules that the board keeps.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The number of rows, which is also the number of columns.
    pub fn size(&self) -> u8 {
        self.n
    }

    /// The hand in `cell`.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn get(&self, cell: Cell) -> Hand {
        self.cells[cell.index(self.n)]
    }

    /// The most informative sign that holds on `edge`, as [`Sign::exact`]
    /// defines it. This is the sign to print on the edge as a clue.
    ///
    /// # Panics
    ///
    /// Panics if the edge is not on the board.
    pub fn sign(&self, edge: Edge) -> Sign {
        assert!(edge.is_inside(self.n), "the edge is outside the board");
        Sign::exact(
            self.get(edge.first()),
            self.get(edge.second()),
            self.rules.hands,
        )
    }

    /// The most informative sign on every edge of the board, as
    /// [`Solution::sign`] gives it.
    pub fn signs(&self) -> Signs {
        let mut signs = Signs::new(self.n);
        for edge in Edge::all(self.n) {
            signs.set(edge, Some(self.sign(edge)));
        }
        signs
    }

    /// Iterates over all cells in row-major order, with their hands.
    pub fn iter(
        &self,
    ) -> impl DoubleEndedIterator<Item = (Cell, Hand)> + ExactSizeIterator + Clone {
        Cell::all(self.n).zip(self.cells.iter().copied())
    }

    /// Iterates over the hands in the cells of `line`, in the order of their
    /// positions.
    ///
    /// # Panics
    ///
    /// Panics if the line is not on the board.
    pub fn line(
        &self,
        line: Line,
    ) -> impl DoubleEndedIterator<Item = Hand> + ExactSizeIterator + Clone {
        assert!(line.is_inside(self.n), "the line is outside the board");
        let n = usize::from(self.n);
        let (start, step) = match line {
            Line::Row(row) => (usize::from(row) * n, 1),
            Line::Col(col) => (usize::from(col), n),
        };
        (0..n).map(move |pos| self.cells[start + pos * step])
    }

    /// The board as a grid in which every cell is filled.
    pub fn to_grid(&self) -> Grid {
        let mut grid = Grid::new(self.n);
        for (cell, hand) in self.iter() {
            grid.set(cell, Some(hand));
        }
        grid
    }

    /// Whether this board solves `puzzle`: both follow the same rules on a
    /// board of the same size, every given of the puzzle is the hand in its
    /// cell, and every sign of the puzzle holds.
    pub fn satisfies(&self, puzzle: &Puzzle) -> bool {
        let hands = self.rules.hands;
        self.rules == puzzle.rules()
            && self.n == puzzle.size()
            && puzzle
                .givens()
                .filled()
                .all(|(cell, hand)| self.get(cell) == hand)
            && puzzle.signs().placed().all(|(edge, sign)| {
                sign.allows(self.get(edge.first()), self.get(edge.second()), hands)
            })
    }
}

/// Formats the board as a list of its rows, each row a string with the
/// letter of one hand per cell.
impl fmt::Debug for Solution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows: Vec<String> = (0..self.n)
            .map(|row| self.line(Line::Row(row)).map(Hand::letter).collect())
            .collect();
        f.debug_struct("Solution")
            .field("rules", &self.rules)
            .field("rows", &rows)
            .finish()
    }
}

/// The reason why a grid is not a solution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SolutionError {
    /// The rules do not allow the size of the board.
    Rules(RulesError),
    /// A cell is empty.
    EmptyCell {
        /// The empty cell.
        cell: Cell,
    },
    /// A cell holds a hand that is not in play, such as scissors in the
    /// two-hand game.
    HandNotInPlay {
        /// The cell that holds the hand.
        cell: Cell,
        /// The hand that is not in play.
        hand: Hand,
    },
    /// The board breaks a rule.
    Violation(Violation),
}

impl fmt::Display for SolutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            SolutionError::Rules(error) => error.fmt(f),
            SolutionError::EmptyCell { cell } => {
                write!(f, "the cell at {} is empty", Place(cell))
            }
            SolutionError::HandNotInPlay { cell, hand } => {
                write!(f, "{hand} at {} is not in play", Place(cell))
            }
            SolutionError::Violation(violation) => violation.fmt(f),
        }
    }
}

impl std::error::Error for SolutionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SolutionError::Rules(error) => Some(error),
            _ => None,
        }
    }
}

impl From<RulesError> for SolutionError {
    fn from(error: RulesError) -> SolutionError {
        SolutionError::Rules(error)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::check::is_solved;
    use crate::geom::Dir;
    use crate::hand::Hands;
    use crate::testing::{SMALL_SOLUTION, THREE_HANDS_SOLUTION, grid, stripes};
    use Hand::{Paper as P, Rock as R, Scissors as S};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    fn right(row: u8, col: u8) -> Edge {
        Edge::new(Cell::new(row, col), Dir::Right)
    }

    fn down(row: u8, col: u8) -> Edge {
        Edge::new(Cell::new(row, col), Dir::Down)
    }

    fn solution(rules: Rules, rows: &[&str]) -> Solution {
        Solution::new(rules, &grid(rows)).unwrap()
    }

    fn puzzle(rules: Rules, n: u8, givens: &[(Cell, Hand)], signs: &[(Edge, Sign)]) -> Puzzle {
        let mut puzzle = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
        for &(cell, hand) in givens {
            puzzle.set_given(cell, Some(hand)).unwrap();
        }
        for &(edge, sign) in signs {
            puzzle.set_sign(edge, Some(sign)).unwrap();
        }
        puzzle
    }

    /// The puzzle of size 4 that `testing::SMALL` draws; its one solution is
    /// `SMALL_SOLUTION`.
    fn small_puzzle() -> Puzzle {
        puzzle(
            TWO,
            4,
            &[(Cell::new(1, 1), R), (Cell::new(3, 0), P)],
            &[
                (right(0, 0), Sign::Same),
                (right(1, 0), Sign::Differ),
                (down(2, 3), Sign::Differ),
            ],
        )
    }

    #[test]
    fn accepts_the_striped_boards_of_every_size() {
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let cells = stripes(rules, n);
                let solution = Solution::new(rules, &cells).unwrap();
                assert_eq!(solution.rules(), rules);
                assert_eq!(solution.size(), n);
                assert_eq!(solution.to_grid(), cells);
            }
        }
    }

    #[test]
    fn rejects_a_size_that_the_rules_do_not_allow() {
        for (rules, n) in [(TWO, 0), (TWO, 5), (TWO, 18), (THREE, 3), (THREE, 8)] {
            // The size is checked first, so the empty cells do not matter.
            let result = Solution::new(rules, &Grid::new(n));
            let expected = RulesError::UnsupportedSize { rules, size: n };
            assert_eq!(result, Err(SolutionError::Rules(expected)));
        }
        // A board that is valid in one game has the wrong size for the other.
        let result = Solution::new(THREE, &stripes(TWO, 4));
        assert!(matches!(result, Err(SolutionError::Rules(_))));
    }

    #[test]
    fn rejects_an_empty_cell() {
        let result = Solution::new(TWO, &grid(&["RRPP", "PR.R", "RPRP", ".PRR"]));
        let cell = Cell::new(1, 2);
        assert_eq!(result, Err(SolutionError::EmptyCell { cell }));

        let result = Solution::new(TWO, &Grid::new(4));
        let cell = Cell::new(0, 0);
        assert_eq!(result, Err(SolutionError::EmptyCell { cell }));
    }

    #[test]
    fn rejects_a_hand_that_is_not_in_play() {
        let result = Solution::new(TWO, &grid(&["RRPP", "PRPR", "RPSP", "PPRS"]));
        let expected = SolutionError::HandNotInPlay {
            cell: Cell::new(2, 2),
            hand: S,
        };
        assert_eq!(result, Err(expected));
    }

    #[test]
    fn rejects_three_equal_hands_in_a_row() {
        let rows = ["RRRPPP", "PPRRPR", "RPPRRP", "PRRPPR", "RPPRPR", "PRPPRR"];
        let result = Solution::new(TWO, &grid(&rows));
        let expected = Violation::Triple {
            line: Line::Row(0),
            start: 0,
            hand: R,
        };
        assert_eq!(result, Err(SolutionError::Violation(expected)));
    }

    #[test]
    fn rejects_a_line_that_misses_the_quota() {
        // No hand occurs three times in a row, but the first row holds three
        // rocks and the second three papers.
        let result = Solution::new(TWO, &grid(&["RRPR", "PPRP", "RRPP", "PPRR"]));
        let expected = Violation::Quota {
            line: Line::Row(0),
            hand: R,
            count: 3,
        };
        assert_eq!(result, Err(SolutionError::Violation(expected)));

        // A board of the two-hand game misses the quota of scissors, which
        // shows as too many of the other hands.
        let result = Solution::new(THREE, &stripes(TWO, 6));
        let expected = Violation::Quota {
            line: Line::Row(0),
            hand: R,
            count: 3,
        };
        assert_eq!(result, Err(SolutionError::Violation(expected)));
    }

    #[test]
    fn reports_the_first_failure_in_the_documented_order() {
        // An empty cell comes before a hand that is not in play.
        let result = Solution::new(TWO, &grid(&["SRRR", "PRPR", "RPRP", "PPR."]));
        let cell = Cell::new(3, 3);
        assert_eq!(result, Err(SolutionError::EmptyCell { cell }));

        // A hand that is not in play comes before a broken rule.
        let result = Solution::new(TWO, &grid(&["RRRR", "PRPR", "RPRP", "PPRS"]));
        let expected = SolutionError::HandNotInPlay {
            cell: Cell::new(3, 3),
            hand: S,
        };
        assert_eq!(result, Err(expected));
    }

    #[test]
    fn gives_access_to_the_hands() {
        let solution = solution(TWO, &SMALL_SOLUTION);
        assert_eq!(solution.get(Cell::new(0, 0)), R);
        assert_eq!(solution.get(Cell::new(0, 3)), P);
        assert_eq!(solution.get(Cell::new(3, 0)), P);
        assert_eq!(solution.get(Cell::new(3, 3)), R);

        let row: Vec<Hand> = solution.line(Line::Row(1)).collect();
        assert_eq!(row, [P, R, P, R]);
        let col: Vec<Hand> = solution.line(Line::Col(3)).collect();
        assert_eq!(col, [P, R, P, R]);
        let reversed: Vec<Hand> = solution.line(Line::Row(3)).rev().collect();
        assert_eq!(reversed, [R, R, P, P]);

        assert_eq!(solution.iter().len(), 16);
        for (cell, hand) in solution.iter() {
            assert_eq!(hand, solution.get(cell));
            assert_eq!(solution.to_grid().get(cell), Some(hand));
        }
        for line in Line::all(4) {
            let expected: Vec<Hand> = line.cells(4).map(|cell| solution.get(cell)).collect();
            assert_eq!(solution.line(line).collect::<Vec<_>>(), expected);
        }
        assert_eq!(Solution::new(TWO, &solution.to_grid()), Ok(solution));
    }

    #[test]
    fn names_the_sign_on_every_edge() {
        let two = solution(TWO, &SMALL_SOLUTION);
        assert_eq!(two.sign(right(0, 0)), Sign::Same);
        assert_eq!(two.sign(right(0, 1)), Sign::Differ);
        assert_eq!(two.sign(down(0, 0)), Sign::Differ);
        assert_eq!(two.sign(down(0, 1)), Sign::Same);

        // Paper beats rock, scissors beat paper, rock beats scissors.
        let three = solution(THREE, &THREE_HANDS_SOLUTION);
        assert_eq!(three.sign(right(0, 0)), Sign::SecondWins);
        assert_eq!(three.sign(right(0, 2)), Sign::Same);
        assert_eq!(three.sign(right(0, 3)), Sign::SecondWins);
        assert_eq!(three.sign(right(4, 2)), Sign::FirstWins);
        assert_eq!(three.sign(right(5, 0)), Sign::FirstWins);
        assert_eq!(three.sign(down(0, 0)), Sign::SecondWins);
        assert_eq!(three.sign(down(1, 0)), Sign::Same);
        assert_eq!(three.sign(down(2, 3)), Sign::FirstWins);
        assert_eq!(three.sign(down(4, 0)), Sign::SecondWins);

        for solution in [two, three] {
            let hands = solution.rules().hands;
            for edge in Edge::all(solution.size()) {
                let sign = solution.sign(edge);
                let (first, second) = (solution.get(edge.first()), solution.get(edge.second()));
                assert_eq!(sign, Sign::exact(first, second, hands));
                assert!(sign.allows(first, second, hands));
            }
        }
    }

    #[test]
    fn lists_the_signs_of_all_edges() {
        let two = solution(TWO, &SMALL_SOLUTION);
        let signs = two.signs();
        let row = |row| signs.line(Line::Row(row)).collect::<Vec<_>>();
        let col = |col| signs.line(Line::Col(col)).collect::<Vec<_>>();
        let (same, differ) = (Some(Sign::Same), Some(Sign::Differ));
        assert_eq!(row(0), [same, differ, same]);
        assert_eq!(row(1), [differ, differ, differ]);
        assert_eq!(row(3), [same, differ, same]);
        assert_eq!(col(0), [differ, differ, differ]);
        assert_eq!(col(1), [same, differ, same]);

        let three = solution(THREE, &THREE_HANDS_SOLUTION);
        let mut boards = vec![two, three];
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                boards.push(Solution::new(rules, &stripes(rules, n)).unwrap());
            }
        }
        for solution in boards {
            let n = solution.size();
            let signs = solution.signs();
            assert_eq!(signs.size(), n);
            assert_eq!(signs.count(), Edge::count(n));
            for edge in Edge::all(n) {
                assert_eq!(signs.get(edge), Some(solution.sign(edge)), "{edge:?}");
            }
            // The win signs are the ones that say the most with three hands.
            let wins = signs
                .placed()
                .filter(|(_, sign)| matches!(sign, Sign::FirstWins | Sign::SecondWins));
            match solution.rules().hands {
                Hands::Two => assert_eq!(wins.count(), 0),
                Hands::Three => assert!(signs.placed().all(|(_, sign)| sign != Sign::Differ)),
            }
        }
    }

    #[test]
    fn satisfies_a_puzzle_whose_clues_it_keeps() {
        let solution = solution(TWO, &SMALL_SOLUTION);
        assert!(solution.satisfies(&small_puzzle()));
        assert!(solution.satisfies(&puzzle(TWO, 4, &[], &[])));

        // Every clue that can be read off the board holds.
        let givens: Vec<(Cell, Hand)> = solution.iter().collect();
        let signs: Vec<(Edge, Sign)> = Edge::all(4)
            .map(|edge| (edge, solution.sign(edge)))
            .collect();
        assert!(solution.satisfies(&puzzle(TWO, 4, &givens, &signs)));
    }

    #[test]
    fn does_not_satisfy_a_puzzle_with_another_given() {
        let solution = solution(TWO, &SMALL_SOLUTION);
        let other = puzzle(TWO, 4, &[(Cell::new(1, 1), R), (Cell::new(2, 3), R)], &[]);
        assert!(!solution.satisfies(&other));
    }

    #[test]
    fn does_not_satisfy_a_puzzle_with_a_broken_sign() {
        let solution = solution(TWO, &SMALL_SOLUTION);
        for (edge, sign) in [
            (right(0, 0), Sign::Differ),
            (right(3, 1), Sign::Same),
            (down(0, 0), Sign::Same),
            (down(2, 1), Sign::Differ),
        ] {
            let other = puzzle(TWO, 4, &[], &[(edge, sign)]);
            assert!(!solution.satisfies(&other), "{edge:?} {sign}");
        }
    }

    #[test]
    fn does_not_satisfy_a_puzzle_of_another_size_or_game() {
        let solution = Solution::new(TWO, &stripes(TWO, 6)).unwrap();
        assert!(solution.satisfies(&puzzle(TWO, 6, &[], &[])));
        assert!(!solution.satisfies(&puzzle(TWO, 4, &[], &[])));
        assert!(!solution.satisfies(&puzzle(TWO, 8, &[], &[])));
        assert!(!solution.satisfies(&puzzle(THREE, 6, &[], &[])));
    }

    #[test]
    fn win_signs_and_ties_with_three_hands() {
        let solution = solution(THREE, &THREE_HANDS_SOLUTION);
        let givens = [
            (Cell::new(2, 3), S),
            (Cell::new(3, 5), S),
            (Cell::new(4, 1), R),
        ];
        let signs = [
            (right(0, 2), Sign::Same),
            (down(0, 2), Sign::SecondWins),
            (down(2, 3), Sign::FirstWins),
            (right(5, 0), Sign::FirstWins),
            (right(1, 0), Sign::Differ),
        ];
        assert!(solution.satisfies(&puzzle(THREE, 6, &givens, &signs)));

        for (edge, sign) in [
            (right(0, 2), Sign::Differ),
            (down(0, 2), Sign::FirstWins),
            (down(2, 3), Sign::Same),
            (right(5, 0), Sign::SecondWins),
        ] {
            let other = puzzle(THREE, 6, &givens, &[(edge, sign)]);
            assert!(!solution.satisfies(&other), "{edge:?} {sign}");
        }
    }

    #[test]
    fn agrees_with_is_solved_on_every_board_of_size_4() {
        let puzzle = small_puzzle();
        let mut cells = Grid::new(4);
        let mut valid = 0;
        let mut solved = Vec::new();
        for code in 0..1u32 << 16 {
            for (bit, cell) in Cell::all(4).enumerate() {
                cells.set(cell, Hand::from_index(((code >> bit) & 1) as usize));
            }
            let solution = Solution::new(TWO, &cells);
            valid += usize::from(solution.is_ok());
            let satisfied = solution.is_ok_and(|solution| solution.satisfies(&puzzle));
            assert_eq!(satisfied, is_solved(&puzzle, &cells), "{cells:?}");
            if satisfied {
                solved.push(cells.clone());
            }
        }
        // 90 boards keep the rules, and exactly one of them solves the puzzle.
        assert_eq!(valid, 90);
        assert_eq!(solved, [grid(&SMALL_SOLUTION)]);
    }

    #[test]
    fn size_16_reaches_the_far_corner() {
        let solution = Solution::new(TWO, &stripes(TWO, 16)).unwrap();
        assert_eq!(solution.iter().len(), 256);
        assert_eq!(solution.get(Cell::new(15, 15)), R);
        assert_eq!(solution.get(Cell::new(15, 14)), P);
        assert_eq!(solution.get(Cell::new(14, 15)), P);
        assert_eq!(solution.sign(right(15, 14)), Sign::Differ);
        assert_eq!(solution.sign(down(14, 15)), Sign::Differ);
        assert_eq!(solution.line(Line::Col(15)).next_back(), Some(R));

        let last = puzzle(
            TWO,
            16,
            &[(Cell::new(15, 15), R)],
            &[(down(14, 15), Sign::Differ)],
        );
        assert!(solution.satisfies(&last));
        let wrong = puzzle(TWO, 16, &[(Cell::new(15, 15), P)], &[]);
        assert!(!solution.satisfies(&wrong));
        let wrong = puzzle(TWO, 16, &[], &[(right(15, 14), Sign::Same)]);
        assert!(!solution.satisfies(&wrong));
    }

    #[test]
    fn debug_shows_the_rows() {
        let solution = solution(TWO, &SMALL_SOLUTION);
        assert_eq!(
            format!("{solution:?}"),
            r#"Solution { rules: Rules { hands: Two }, rows: ["RRPP", "PRPR", "RPRP", "PPRR"] }"#
        );
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn get_rejects_a_cell_beyond_the_board() {
        solution(TWO, &SMALL_SOLUTION).get(Cell::new(0, 4));
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn sign_rejects_an_edge_that_leaves_the_board() {
        solution(TWO, &SMALL_SOLUTION).sign(down(3, 0));
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn line_rejects_a_line_beyond_the_board() {
        let solution = solution(TWO, &SMALL_SOLUTION);
        let _ = solution.line(Line::Row(4));
    }

    #[test]
    fn error_messages() {
        let size = SolutionError::from(RulesError::UnsupportedSize {
            rules: TWO,
            size: 5,
        });
        assert_eq!(
            size.to_string(),
            "board size 5 is not supported with 2 hands \
             (supported sizes: 4, 6, 8, 10, 12, 14, 16)"
        );
        assert!(size.source().is_some());

        let empty = SolutionError::EmptyCell {
            cell: Cell::new(0, 3),
        };
        assert_eq!(empty.to_string(), "the cell at row 1, column 4 is empty");
        assert!(empty.source().is_none());

        let hand = SolutionError::HandNotInPlay {
            cell: Cell::new(2, 1),
            hand: S,
        };
        assert_eq!(
            hand.to_string(),
            "scissors at row 3, column 2 is not in play"
        );

        let violation = Violation::Quota {
            line: Line::Row(0),
            hand: R,
            count: 3,
        };
        assert_eq!(
            SolutionError::Violation(violation).to_string(),
            violation.to_string()
        );
    }
}
