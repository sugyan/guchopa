//! Puzzles: a rule set, the given hands and the signs.

use std::fmt;

use crate::geom::{Cell, Edge, Ends, Place};
use crate::grid::{Grid, Signs};
use crate::hand::Hand;
use crate::rules::{Rules, RulesError};
use crate::sign::Sign;
use crate::solution::Solution;

/// A puzzle: the rules, the hands that are given and the signs on the edges.
///
/// A puzzle is always well formed: the rules allow the size of its board,
/// the givens and the signs describe boards of that size, every given is a
/// hand in play and every sign exists in the game. Whether it can be solved,
/// and in how many ways, is a question for a solver; a well-formed puzzle
/// may contradict itself.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Puzzle {
    rules: Rules,
    givens: Grid,
    signs: Signs,
}

impl Puzzle {
    /// Builds a puzzle from its parts.
    ///
    /// # Errors
    ///
    /// The checks run in this order and the first failure is returned:
    ///
    /// 1. [`PuzzleError::Rules`] when the rules do not allow the size of
    ///    `givens`;
    /// 2. [`PuzzleError::SizeMismatch`] when `signs` has another size than
    ///    `givens`;
    /// 3. [`PuzzleError::HandNotInPlay`] for the first given, in row-major
    ///    order, that is not in play;
    /// 4. [`PuzzleError::SignNotInPlay`] for the first sign, in edge order,
    ///    that does not exist in the game.
    pub fn new(rules: Rules, givens: Grid, signs: Signs) -> Result<Puzzle, PuzzleError> {
        rules.check_size(givens.size())?;
        if signs.size() != givens.size() {
            return Err(PuzzleError::SizeMismatch {
                givens: givens.size(),
                signs: signs.size(),
            });
        }
        for (cell, hand) in givens.filled() {
            check_hand(rules, cell, hand)?;
        }
        for (edge, sign) in signs.placed() {
            check_sign(rules, edge, sign)?;
        }
        Ok(Puzzle {
            rules,
            givens,
            signs,
        })
    }

    /// The puzzle that gives `solution` away: every cell is a given, and
    /// every edge carries its most informative sign, the one that
    /// [`Solution::sign`] names.
    ///
    /// A generator starts here and removes clues for as long as the solution
    /// stays the only one.
    pub fn from_solution(solution: &Solution) -> Puzzle {
        // A solution has a size that its rules allow and holds hands in play
        // only, and the signs it names exist in its game.
        Puzzle {
            rules: solution.rules(),
            givens: solution.to_grid(),
            signs: solution.signs(),
        }
    }

    /// The rules of the puzzle.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The number of rows, which is also the number of columns, of the
    /// board.
    pub fn size(&self) -> u8 {
        self.givens.size()
    }

    /// The hands that are given.
    pub fn givens(&self) -> &Grid {
        &self.givens
    }

    /// The signs on the edges.
    pub fn signs(&self) -> &Signs {
        &self.signs
    }

    /// Gives `hand` in `cell`, or removes the given with `None`.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleError::HandNotInPlay`] and leaves the puzzle as it
    /// was when the hand is not in play.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn set_given(&mut self, cell: Cell, hand: Option<Hand>) -> Result<(), PuzzleError> {
        assert!(cell.is_inside(self.size()), "the cell is outside the board");
        if let Some(hand) = hand {
            check_hand(self.rules, cell, hand)?;
        }
        self.givens.set(cell, hand);
        Ok(())
    }

    /// Puts `sign` on `edge`, or removes the sign with `None`.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleError::SignNotInPlay`] and leaves the puzzle as it
    /// was when the sign does not exist in the game.
    ///
    /// # Panics
    ///
    /// Panics if the edge is not on the board.
    pub fn set_sign(&mut self, edge: Edge, sign: Option<Sign>) -> Result<(), PuzzleError> {
        assert!(edge.is_inside(self.size()), "the edge is outside the board");
        if let Some(sign) = sign {
            check_sign(self.rules, edge, sign)?;
        }
        self.signs.set(edge, sign);
        Ok(())
    }

    /// Takes the given out of `cell` and returns it, or `None` when the
    /// cell holds no given.
    ///
    /// # Panics
    ///
    /// Panics if the cell is not on the board.
    pub fn remove_given(&mut self, cell: Cell) -> Option<Hand> {
        assert!(cell.is_inside(self.size()), "the cell is outside the board");
        let hand = self.givens.get(cell);
        self.givens.set(cell, None);
        hand
    }

    /// Takes the sign off `edge` and returns it, or `None` when the edge
    /// carries no sign.
    ///
    /// # Panics
    ///
    /// Panics if the edge is not on the board.
    pub fn remove_sign(&mut self, edge: Edge) -> Option<Sign> {
        assert!(edge.is_inside(self.size()), "the edge is outside the board");
        let sign = self.signs.get(edge);
        self.signs.set(edge, None);
        sign
    }
}

fn check_hand(rules: Rules, cell: Cell, hand: Hand) -> Result<(), PuzzleError> {
    if rules.hands.contains(hand) {
        Ok(())
    } else {
        Err(PuzzleError::HandNotInPlay { cell, hand })
    }
}

fn check_sign(rules: Rules, edge: Edge, sign: Sign) -> Result<(), PuzzleError> {
    if sign.valid_for(rules.hands) {
        Ok(())
    } else {
        Err(PuzzleError::SignNotInPlay { edge, sign })
    }
}

/// The reason why the parts of a puzzle do not fit together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PuzzleError {
    /// The rules do not allow the size of the board.
    Rules(RulesError),
    /// The givens and the signs describe boards of different sizes.
    SizeMismatch {
        /// The size of the grid of givens.
        givens: u8,
        /// The size of the board that the signs were made for.
        signs: u8,
    },
    /// A given is a hand that is not in play, such as scissors in the
    /// two-hand game.
    HandNotInPlay {
        /// The cell of the given.
        cell: Cell,
        /// The hand that is not in play.
        hand: Hand,
    },
    /// A sign does not exist in the game, such as a win sign in the two-hand
    /// game.
    SignNotInPlay {
        /// The edge that carries the sign.
        edge: Edge,
        /// The sign that does not exist in the game.
        sign: Sign,
    },
}

impl fmt::Display for PuzzleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            PuzzleError::Rules(error) => error.fmt(f),
            PuzzleError::SizeMismatch { givens, signs } => write!(
                f,
                "the givens are for a board of size {givens} but the signs for one of size {signs}"
            ),
            PuzzleError::HandNotInPlay { cell, hand } => {
                write!(f, "{hand} at {} is not in play", Place(cell))
            }
            PuzzleError::SignNotInPlay { edge, sign } => write!(
                f,
                "the {sign} sign between {} does not exist in this game",
                Ends(edge)
            ),
        }
    }
}

impl std::error::Error for PuzzleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PuzzleError::Rules(error) => Some(error),
            _ => None,
        }
    }
}

impl From<RulesError> for PuzzleError {
    fn from(error: RulesError) -> PuzzleError {
        PuzzleError::Rules(error)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::check::is_solved;
    use crate::geom::Dir;
    use crate::hand::Hands;
    use crate::testing::{SMALL_SOLUTION, THREE_HANDS_SOLUTION, TWO_HANDS_SOLUTION, grid, stripes};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    fn empty(rules: Rules, n: u8) -> Result<Puzzle, PuzzleError> {
        Puzzle::new(rules, Grid::new(n), Signs::new(n))
    }

    #[test]
    fn accepts_every_size_the_rules_allow() {
        for rules in [TWO, THREE] {
            for n in 0..=u8::MAX {
                let result = empty(rules, n);
                if rules.sizes().contains(&n) {
                    let puzzle = result.unwrap();
                    assert_eq!(puzzle.rules(), rules);
                    assert_eq!(puzzle.size(), n);
                    assert_eq!(puzzle.givens(), &Grid::new(n));
                    assert_eq!(puzzle.signs(), &Signs::new(n));
                } else {
                    let expected = RulesError::UnsupportedSize { rules, size: n };
                    assert_eq!(result, Err(PuzzleError::Rules(expected)));
                }
            }
        }
    }

    #[test]
    fn keeps_its_parts() {
        let mut givens = Grid::new(6);
        givens.set(Cell::new(0, 2), Some(Hand::Rock));
        givens.set(Cell::new(5, 5), Some(Hand::Paper));
        let mut signs = Signs::new(6);
        signs.set(Edge::new(Cell::new(2, 2), Dir::Right), Some(Sign::Differ));
        signs.set(Edge::new(Cell::new(4, 5), Dir::Down), Some(Sign::Same));
        let puzzle = Puzzle::new(TWO, givens.clone(), signs.clone()).unwrap();
        assert_eq!(puzzle.rules(), TWO);
        assert_eq!(puzzle.size(), 6);
        assert_eq!(puzzle.givens(), &givens);
        assert_eq!(puzzle.signs(), &signs);
    }

    #[test]
    fn rejects_givens_and_signs_of_different_sizes() {
        let result = Puzzle::new(TWO, Grid::new(6), Signs::new(4));
        let expected = PuzzleError::SizeMismatch {
            givens: 6,
            signs: 4,
        };
        assert_eq!(result, Err(expected));
    }

    #[test]
    fn checks_the_size_before_the_agreement_of_the_parts() {
        let result = Puzzle::new(TWO, Grid::new(5), Signs::new(4));
        let expected = RulesError::UnsupportedSize {
            rules: TWO,
            size: 5,
        };
        assert_eq!(result, Err(PuzzleError::Rules(expected)));
    }

    #[test]
    fn rejects_scissors_with_two_hands() {
        let mut givens = Grid::new(4);
        givens.set(Cell::new(0, 0), Some(Hand::Rock));
        givens.set(Cell::new(2, 1), Some(Hand::Scissors));
        givens.set(Cell::new(3, 3), Some(Hand::Scissors));
        let result = Puzzle::new(TWO, givens, Signs::new(4));
        let expected = PuzzleError::HandNotInPlay {
            cell: Cell::new(2, 1),
            hand: Hand::Scissors,
        };
        assert_eq!(result, Err(expected));
    }

    #[test]
    fn rejects_win_signs_with_two_hands() {
        for sign in [Sign::FirstWins, Sign::SecondWins] {
            let edge = Edge::new(Cell::new(1, 2), Dir::Down);
            let mut signs = Signs::new(4);
            signs.set(Edge::new(Cell::new(0, 0), Dir::Right), Some(Sign::Same));
            signs.set(Edge::new(Cell::new(3, 2), Dir::Right), Some(Sign::Differ));
            signs.set(edge, Some(sign));
            let result = Puzzle::new(TWO, Grid::new(4), signs);
            assert_eq!(result, Err(PuzzleError::SignNotInPlay { edge, sign }));
        }
    }

    #[test]
    fn reports_a_bad_given_before_a_bad_sign() {
        let mut givens = Grid::new(4);
        givens.set(Cell::new(3, 3), Some(Hand::Scissors));
        let mut signs = Signs::new(4);
        signs.set(
            Edge::new(Cell::new(0, 0), Dir::Right),
            Some(Sign::FirstWins),
        );
        let result = Puzzle::new(TWO, givens, signs);
        let expected = PuzzleError::HandNotInPlay {
            cell: Cell::new(3, 3),
            hand: Hand::Scissors,
        };
        assert_eq!(result, Err(expected));
    }

    #[test]
    fn accepts_every_hand_and_sign_with_three_hands() {
        let mut givens = Grid::new(6);
        for (cell, hand) in Cell::all(6).zip(Hand::ALL.into_iter().cycle()) {
            givens.set(cell, Some(hand));
        }
        let mut signs = Signs::new(6);
        for (edge, sign) in Edge::all(6).zip(Sign::ALL.into_iter().cycle()) {
            signs.set(edge, Some(sign));
        }
        let puzzle = Puzzle::new(THREE, givens, signs).unwrap();
        assert_eq!(puzzle.givens().count(), 36);
        assert_eq!(puzzle.signs().count(), 60);
    }

    #[test]
    fn set_given_checks_the_hand() {
        let mut puzzle = empty(TWO, 4).unwrap();
        let cell = Cell::new(1, 3);
        assert_eq!(puzzle.set_given(cell, Some(Hand::Paper)), Ok(()));
        assert_eq!(puzzle.givens().get(cell), Some(Hand::Paper));

        let before = puzzle.clone();
        let error = PuzzleError::HandNotInPlay {
            cell,
            hand: Hand::Scissors,
        };
        assert_eq!(puzzle.set_given(cell, Some(Hand::Scissors)), Err(error));
        assert_eq!(puzzle, before);

        assert_eq!(puzzle.set_given(cell, None), Ok(()));
        assert_eq!(puzzle, empty(TWO, 4).unwrap());

        let mut puzzle = empty(THREE, 6).unwrap();
        assert_eq!(puzzle.set_given(cell, Some(Hand::Scissors)), Ok(()));
        assert_eq!(puzzle.givens().get(cell), Some(Hand::Scissors));
    }

    #[test]
    fn set_sign_checks_the_sign() {
        let mut puzzle = empty(TWO, 4).unwrap();
        let edge = Edge::new(Cell::new(2, 3), Dir::Down);
        assert_eq!(puzzle.set_sign(edge, Some(Sign::Differ)), Ok(()));
        assert_eq!(puzzle.signs().get(edge), Some(Sign::Differ));

        let before = puzzle.clone();
        for sign in [Sign::FirstWins, Sign::SecondWins] {
            let error = PuzzleError::SignNotInPlay { edge, sign };
            assert_eq!(puzzle.set_sign(edge, Some(sign)), Err(error));
            assert_eq!(puzzle, before);
        }

        assert_eq!(puzzle.set_sign(edge, None), Ok(()));
        assert_eq!(puzzle, empty(TWO, 4).unwrap());

        let mut puzzle = empty(THREE, 6).unwrap();
        for sign in Sign::ALL {
            assert_eq!(puzzle.set_sign(edge, Some(sign)), Ok(()));
            assert_eq!(puzzle.signs().get(edge), Some(sign));
        }
    }

    #[test]
    fn from_solution_gives_every_hand_and_every_sign() {
        let solution = Solution::new(TWO, &grid(&SMALL_SOLUTION)).unwrap();
        let puzzle = Puzzle::from_solution(&solution);
        let drawing = "\
+---------+
| R=RxP=P |
| x = = x |
| PxRxPxR |
| x x x x |
| RxPxRxP |
| x = = x |
| P=PxR=R |
+---------+";
        assert_eq!(puzzle.to_string(), drawing);

        let solution = Solution::new(THREE, &grid(&THREE_HANDS_SOLUTION)).unwrap();
        let puzzle = Puzzle::from_solution(&solution);
        let drawing = puzzle.to_string();
        let rows: Vec<&str> = drawing.lines().collect();
        assert_eq!(rows[0], "hands=3");
        // Paper beats rock, scissors beat paper, rock beats scissors.
        assert_eq!(rows[2], "| R<P<S=S<R<P |");
        assert_eq!(rows[3], "| ^ ^ ^ v v v |");
        assert_eq!(rows[4], "| P<S<R<P<S<R |");
        assert_eq!(rows[5], "| = v v ^ ^ = |");
        assert_eq!(rows[12], "| R>S>P>R>S>P |");
    }

    #[test]
    fn from_solution_is_a_puzzle_that_its_solution_solves() {
        let mut solutions = vec![
            Solution::new(TWO, &grid(&SMALL_SOLUTION)).unwrap(),
            Solution::new(TWO, &grid(&TWO_HANDS_SOLUTION)).unwrap(),
            Solution::new(THREE, &grid(&THREE_HANDS_SOLUTION)).unwrap(),
        ];
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                solutions.push(Solution::new(rules, &stripes(rules, n)).unwrap());
            }
        }
        for solution in solutions {
            let n = solution.size();
            let puzzle = Puzzle::from_solution(&solution);
            assert_eq!(puzzle.rules(), solution.rules());
            assert_eq!(puzzle.size(), n);
            assert_eq!(puzzle.givens(), &solution.to_grid());
            assert_eq!(puzzle.givens().count(), Cell::count(n));
            assert_eq!(puzzle.signs().count(), Edge::count(n));
            assert!(solution.satisfies(&puzzle));
            assert!(is_solved(&puzzle, puzzle.givens()));
            // The checked constructor accepts the parts and builds the same.
            let checked = Puzzle::new(
                puzzle.rules(),
                puzzle.givens().clone(),
                puzzle.signs().clone(),
            );
            assert_eq!(checked.as_ref(), Ok(&puzzle));
            assert_eq!(puzzle.to_string().parse(), Ok(puzzle));
        }
    }

    #[test]
    fn remove_given_returns_the_hand_that_was_given() {
        let solution = Solution::new(THREE, &grid(&THREE_HANDS_SOLUTION)).unwrap();
        let mut puzzle = Puzzle::from_solution(&solution);
        let signs = puzzle.signs().clone();
        let cell = Cell::new(2, 3);
        assert_eq!(puzzle.remove_given(cell), Some(Hand::Scissors));
        assert_eq!(puzzle.givens().get(cell), None);
        assert_eq!(puzzle.givens().count(), 35);
        assert_eq!(puzzle.signs(), &signs);
        assert!(solution.satisfies(&puzzle));
        // Nothing is left to remove.
        let before = puzzle.clone();
        assert_eq!(puzzle.remove_given(cell), None);
        assert_eq!(puzzle, before);

        for (cell, hand) in solution.iter() {
            let expected = (cell != Cell::new(2, 3)).then_some(hand);
            assert_eq!(puzzle.remove_given(cell), expected, "{cell:?}");
        }
        assert_eq!(puzzle.givens(), &Grid::new(6));
        assert_eq!(puzzle.signs(), &signs);
    }

    #[test]
    fn remove_sign_returns_the_sign_that_was_placed() {
        let solution = Solution::new(THREE, &grid(&THREE_HANDS_SOLUTION)).unwrap();
        let mut puzzle = Puzzle::from_solution(&solution);
        let givens = puzzle.givens().clone();
        let edge = Edge::new(Cell::new(5, 0), Dir::Right);
        assert_eq!(puzzle.remove_sign(edge), Some(Sign::FirstWins));
        assert_eq!(puzzle.signs().get(edge), None);
        assert_eq!(puzzle.signs().count(), 59);
        assert_eq!(puzzle.givens(), &givens);
        assert!(solution.satisfies(&puzzle));
        // Nothing is left to remove.
        let before = puzzle.clone();
        assert_eq!(puzzle.remove_sign(edge), None);
        assert_eq!(puzzle, before);

        for other in Edge::all(6) {
            let expected = (other != edge).then(|| solution.sign(other));
            assert_eq!(puzzle.remove_sign(other), expected, "{other:?}");
        }
        assert_eq!(puzzle.signs(), &Signs::new(6));
        assert_eq!(puzzle.givens(), &givens);
    }

    #[test]
    fn removing_every_clue_leaves_the_empty_puzzle() {
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let solution = Solution::new(rules, &stripes(rules, n)).unwrap();
                let mut puzzle = Puzzle::from_solution(&solution);
                // From the far corner, to reach the ends of the storage first.
                for cell in Cell::all(n).rev() {
                    assert_eq!(puzzle.remove_given(cell), Some(solution.get(cell)));
                }
                for edge in Edge::all(n).rev() {
                    assert_eq!(puzzle.remove_sign(edge), Some(solution.sign(edge)));
                }
                assert_eq!(puzzle, empty(rules, n).unwrap());
            }
        }
    }

    #[test]
    fn a_removed_clue_can_be_put_back() {
        let solution = Solution::new(TWO, &grid(&SMALL_SOLUTION)).unwrap();
        let full = Puzzle::from_solution(&solution);
        let mut puzzle = full.clone();
        let cell = Cell::new(3, 3);
        let edge = Edge::new(Cell::new(2, 3), Dir::Down);
        let hand = puzzle.remove_given(cell);
        let sign = puzzle.remove_sign(edge);
        assert_eq!((hand, sign), (Some(Hand::Rock), Some(Sign::Differ)));
        assert_ne!(puzzle, full);
        puzzle.set_given(cell, hand).unwrap();
        puzzle.set_sign(edge, sign).unwrap();
        assert_eq!(puzzle, full);
    }

    #[test]
    fn size_16_keeps_clues_in_the_last_cell_and_on_the_last_edge() {
        let mut puzzle = empty(TWO, 16).unwrap();
        let cell = Cell::new(15, 15);
        let edge = Edge::new(Cell::new(14, 15), Dir::Down);
        puzzle.set_given(cell, Some(Hand::Paper)).unwrap();
        puzzle.set_sign(edge, Some(Sign::Same)).unwrap();
        assert_eq!(puzzle.size(), 16);
        assert_eq!(puzzle.givens().get(cell), Some(Hand::Paper));
        assert_eq!(puzzle.givens().count(), 1);
        assert_eq!(puzzle.signs().get(edge), Some(Sign::Same));
        assert_eq!(puzzle.signs().count(), 1);
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn set_given_rejects_a_cell_beyond_the_board() {
        let mut puzzle = empty(TWO, 4).unwrap();
        let _ = puzzle.set_given(Cell::new(4, 0), Some(Hand::Rock));
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn set_given_checks_the_cell_before_the_hand() {
        let mut puzzle = empty(TWO, 4).unwrap();
        let _ = puzzle.set_given(Cell::new(0, 4), Some(Hand::Scissors));
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn set_sign_rejects_an_edge_that_leaves_the_board() {
        let mut puzzle = empty(TWO, 4).unwrap();
        let _ = puzzle.set_sign(Edge::new(Cell::new(0, 3), Dir::Right), Some(Sign::Same));
    }

    #[test]
    #[should_panic(expected = "the cell is outside the board")]
    fn remove_given_rejects_a_cell_beyond_the_board() {
        let mut puzzle = empty(TWO, 4).unwrap();
        puzzle.remove_given(Cell::new(0, 4));
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn remove_sign_rejects_an_edge_that_leaves_the_board() {
        let mut puzzle = empty(TWO, 4).unwrap();
        puzzle.remove_sign(Edge::new(Cell::new(3, 3), Dir::Down));
    }

    #[test]
    #[should_panic(expected = "the edge is outside the board")]
    fn set_sign_checks_the_edge_before_the_sign() {
        let mut puzzle = empty(TWO, 4).unwrap();
        let edge = Edge::new(Cell::new(3, 0), Dir::Down);
        let _ = puzzle.set_sign(edge, Some(Sign::FirstWins));
    }

    #[test]
    fn error_messages() {
        let size = PuzzleError::from(RulesError::UnsupportedSize {
            rules: THREE,
            size: 7,
        });
        assert_eq!(
            size.to_string(),
            "board size 7 is not supported with 3 hands (supported sizes: 6, 9, 12)"
        );
        assert!(size.source().is_some());

        let mismatch = PuzzleError::SizeMismatch {
            givens: 6,
            signs: 4,
        };
        assert_eq!(
            mismatch.to_string(),
            "the givens are for a board of size 6 but the signs for one of size 4"
        );
        assert!(mismatch.source().is_none());

        let hand = PuzzleError::HandNotInPlay {
            cell: Cell::new(2, 1),
            hand: Hand::Scissors,
        };
        assert_eq!(
            hand.to_string(),
            "scissors at row 3, column 2 is not in play"
        );

        let sign = PuzzleError::SignNotInPlay {
            edge: Edge::new(Cell::new(1, 2), Dir::Down),
            sign: Sign::FirstWins,
        };
        assert_eq!(
            sign.to_string(),
            "the first-wins sign between row 2, column 3 and row 3, column 3 \
             does not exist in this game"
        );

        // A value that was built by hand may name an edge beyond every board.
        let sign = PuzzleError::SignNotInPlay {
            edge: Edge::new(Cell::new(0, 255), Dir::Right),
            sign: Sign::SecondWins,
        };
        assert_eq!(
            sign.to_string(),
            "the second-wins sign between row 1, column 256 and row 1, column 257 \
             does not exist in this game"
        );
    }
}
