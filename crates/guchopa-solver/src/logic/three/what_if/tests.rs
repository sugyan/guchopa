//! The search on boards that show one point of the definition each. The
//! comparison with the whole definition is in the tests of `logic::verify`,
//! and the examples of the crate have the steps of a what-if for every kind
//! of contradiction.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::Violation;

use super::*;
use crate::logic::Marks;
use crate::logic::step::{Exclusion, chain_length};
use crate::logic::three::testing::{cell, down, excluded, linked, place, quota, right};

/// A board with the marks of earlier steps.
struct Drawn {
    puzzle: Puzzle,
    marks: Marks,
}

/// The board that `text` draws, without the line that names the hands, with
/// the hands of `marked` ruled out by earlier steps.
fn drawn(text: &str, marked: &[(Cell, Hand)]) -> Drawn {
    let puzzle: Puzzle = format!("hands=3\n{text}")
        .parse()
        .expect("the text draws a board");
    let mut marks = Marks::new(puzzle.size());
    for &(cell, hand) in marked {
        marks.insert(cell, hand);
    }
    Drawn { puzzle, marks }
}

impl Drawn {
    fn sheet(&self) -> Sheet {
        Sheet::new(&self.puzzle, self.puzzle.givens(), &self.marks)
    }

    /// The what-if of the board with a length of at most `limit`, as the cell,
    /// the hand and the length.
    fn shortest(&self, limit: usize) -> Option<(Cell, Hand, usize)> {
        let found = Search::new(&self.puzzle).shortest(&mut self.sheet(), limit);
        found.map(|found| (found.cell, found.assumed, found.length))
    }

    /// The chain and the contradiction to which `hand` in the given row and
    /// column leads.
    fn explain(&self, row: u8, col: u8, hand: Hand) -> Option<(Vec<Implication>, Contradiction)> {
        let reason = Search::new(&self.puzzle).explain(&self.sheet(), cell(row, col), hand)?;
        let Reason::WhatIf {
            cell: at,
            assumed,
            chain,
            contradiction,
        } = reason
        else {
            panic!("the reason of a what-if: {reason:?}");
        };
        assert_eq!((at, assumed), (cell(row, col), hand));
        Some((chain, contradiction))
    }

    /// The length of the what-if of that hand and the last round of its
    /// chain.
    fn measure(&self, row: u8, col: u8, hand: Hand) -> Option<(usize, u16)> {
        let (chain, contradiction) = self.explain(row, col, hand)?;
        let last = chain.last().map_or(0, |link| link.round);
        Some((chain_length(&chain, &contradiction), last))
    }
}

#[test]
fn a_limit_leaves_out_what_is_longer() {
    // Two hands for one cell take two deductions at least, a cell without a
    // hand none, but it counts as one itself.
    let conflict = drawn(
        "+-------------+
         | .>. . . P . |
         |       v     |
         | .=. . . .<. |
         |     v   v   |
         | . R . S . . |
         |       v     |
         | S=S P P R=R |
         |             |
         | . R . . . . |
         | v           |
         | . . .<. . . |
         +-------------+",
        &[],
    );
    assert_eq!(conflict.shortest(usize::MAX), Some((cell(1, 0), S, 2)));
    assert_eq!(conflict.shortest(2), Some((cell(1, 0), S, 2)));
    assert_eq!(conflict.shortest(1), None);
    assert_eq!(conflict.shortest(0), None);
    assert_eq!(conflict.measure(1, 0, S), Some((2, 1)));

    let no_hand = drawn(
        "+-------------+
         | . . .>. .>. |
         | ^           |
         | . . . .=. . |
         |             |
         | . . . .>.<. |
         |   v         |
         | P . . . . . |
         |           ^ |
         | .=. . R=R . |
         |   v         |
         | . . P .>. . |
         +-------------+",
        &[],
    );
    assert_eq!(no_hand.shortest(usize::MAX), Some((cell(5, 0), P, 1)));
    assert_eq!(no_hand.shortest(1), Some((cell(5, 0), P, 1)));
    assert_eq!(no_hand.shortest(0), None);
    assert_eq!(no_hand.measure(5, 0, P), Some((1, 0)));
}

#[test]
fn a_deduction_counts_once_for_all_its_cells() {
    // Scissors in the third cell of the fifth row leave the last row with
    // two places for its scissors, and a sign lies between the two.
    let board = drawn(
        "+-------------+
         | .>. . . . . |
         |   v     v   |
         | . .=. .=. . |
         |   v v     v |
         | . . . . . . |
         |         =   |
         | . P<S . . . |
         |   ^         |
         | . S . . . . |
         |           = |
         | P>R . .<. . |
         +-------------+",
        &[],
    );
    assert_eq!(board.shortest(usize::MAX), Some((cell(4, 2), S, 1)));
    let (chain, contradiction) = board.explain(4, 2, S).unwrap();
    let row = Line::Row(5);
    let above = linked(down(4, 5), cell(4, 5), S, quota(Line::Row(4), &[1, 2]));
    let reason = Reason::LastPlace {
        line: row,
        hand: S,
        cells: vec![],
        blocked: vec![
            excluded(5, 2, S, quota(Line::Col(2), &[3, 4])),
            excluded(5, 5, S, above),
        ],
    };
    let expected = [3, 4].map(|col| Implication {
        round: 1,
        action: place(5, col, S),
        reason: reason.clone(),
    });
    assert_eq!(chain, expected);
    let violation = Violation::Sign { edge: right(5, 3) };
    assert_eq!(contradiction, Contradiction::Rule { violation });
    assert_eq!(chain_length(&chain, &contradiction), 1);
}

#[test]
fn a_cell_that_takes_all_three_hands_needs_the_two_lowest() {
    // Scissors in the second row lead to a cell of the fifth row that takes
    // rock, paper and scissors in one round. Rock and paper make a chain of
    // six deductions, paper and scissors one of seven, which is more than
    // the what-if of the next cell has.
    let board = drawn(
        "+-------------+
         | P<S R=R>S P |
         | ^       ^   |
         | S . . . R . |
         |       ^ ^   |
         | R<P . . P . |
         |           ^ |
         | . . . . . . |
         |     ^ ^     |
         | .>. .=. . . |
         | ^           |
         | . .>. .<. . |
         +-------------+",
        &[
            (cell(1, 2), S),
            (cell(3, 0), S),
            (cell(3, 2), R),
            (cell(4, 1), S),
            (cell(4, 4), S),
            (cell(5, 3), S),
        ],
    );
    let full = cell(4, 3);
    let mut search = Search::new(&board.puzzle);
    let reason = search.explain(&board.sheet(), cell(1, 1), S);
    assert!(reason.is_some());
    let last = search.rounds.last().unwrap();
    assert!(last.derived.iter().all(|cells| cells.contains(full)));

    let (chain, contradiction) = board.explain(1, 1, S).unwrap();
    assert_eq!(contradiction, Contradiction::Conflict { cell: full });
    let given = chain.iter().filter(|link| link.action.cell() == full);
    let given: Vec<Hand> = given.map(|link| link.action.hand()).collect();
    assert_eq!(given, [R, P]);
    assert_eq!(board.measure(1, 1, S), Some((6, 3)));
    assert_eq!(board.measure(1, 2, R), Some((6, 3)));
    assert_eq!(board.shortest(usize::MAX), Some((cell(1, 1), S, 6)));
}

#[test]
fn a_cell_that_takes_several_hands_is_not_one_without_a_hand() {
    // Rock in the third row leads to a cell of the first row that takes two
    // hands in the third round. It stays empty, and the round leaves it no
    // hand. That would make a what-if of length 4, but the contradiction of
    // the cell is that it takes two hands, and the shortest chain of this
    // assumption belongs to a line of the same round.
    let board = drawn(
        "+-------------+
         | . S .=. . S |
         |       ^ v   |
         | . . . . .<. |
         | v         v |
         | . R . . P . |
         |             |
         | . . . . . . |
         |             |
         | S R . . . R |
         | ^   v       |
         | R<P . . . . |
         +-------------+",
        &[
            (cell(0, 0), S),
            (cell(0, 2), S),
            (cell(0, 4), S),
            (cell(2, 0), R),
            (cell(3, 0), S),
            (cell(3, 4), P),
            (cell(3, 5), R),
            (cell(5, 3), R),
            (cell(5, 5), R),
        ],
    );
    let disputed = cell(0, 4);
    let mut search = Search::new(&board.puzzle);
    let reason = search.explain(&board.sheet(), cell(2, 2), R);
    assert!(reason.is_some());
    let last = search.rounds.last().unwrap();
    let hands = last.derived.iter().filter(|cells| cells.contains(disputed));
    assert_eq!(hands.count(), 2);
    assert!(without_a_hand(&last.table).contains(disputed));

    let (chain, contradiction) = board.explain(2, 2, R).unwrap();
    let Contradiction::NoPlace { line, hand, .. } = contradiction else {
        panic!("a line without enough places: {contradiction:?}");
    };
    assert_eq!((line, hand), (Line::Row(0), P));
    assert_eq!(chain_length(&chain, &contradiction), 5);
    assert_eq!(board.shortest(usize::MAX), Some((cell(5, 4), R, 4)));
}

#[test]
fn a_hand_too_many_needs_every_cell_that_holds_it() {
    // Paper in the fifth row leads to four rocks in the second row, three of
    // them side by side. Three rocks are one too many already and take eight
    // deductions, but whoever counts the rocks of the row finds four. So the
    // three in a row, which take ten, are the contradiction.
    let board = drawn(
        "+-------------+
         | . . P . . . |
         |   v     ^   |
         | . .<. . . . |
         |       =   ^ |
         | . . . . .>. |
         |       v     |
         | R . . . P . |
         | =           |
         | R . . . . . |
         |     =     ^ |
         | .<. . . .>. |
         +-------------+",
        &[(cell(1, 3), P), (cell(4, 5), R), (cell(5, 3), S)],
    );
    let row = Line::Row(1);
    let mut search = Search::new(&board.puzzle);
    let reason = search.explain(&board.sheet(), cell(4, 4), P);
    assert!(reason.is_some());
    let last = search.rounds.last().unwrap();
    let rocks = cells(row, last.state.held(R).line(row));
    assert_eq!(rocks.len(), 4);

    let (chain, contradiction) = board.explain(4, 4, P).unwrap();
    let violation = Violation::Triple {
        line: row,
        start: 3,
        hand: R,
    };
    assert_eq!(contradiction, Contradiction::Rule { violation });
    assert_eq!(chain_length(&chain, &contradiction), 10);
    assert_eq!(board.shortest(usize::MAX), Some((cell(4, 4), P, 10)));
}

#[test]
fn an_assumption_that_breaks_a_rule_by_itself_has_the_length_0() {
    // The sign between two scissors of the first row has one placed end, so
    // the solver would take a `sign` here and ask for no what-if.
    let board = drawn(
        "+-------------+
         | . S=. .=. . |
         |             |
         | .<. .>. R P |
         | =     ^     |
         | . . . . .>. |
         |     ^       |
         | . . . . . . |
         |           ^ |
         | . . .=.>.=. |
         |             |
         | . . . . S . |
         +-------------+",
        &[],
    );
    // The first assumptions: one that shows nothing, one that ends in the
    // second round, one of length 1, and the one that breaks the sign.
    assert_eq!(board.explain(0, 0, R), None);
    assert_eq!(board.measure(0, 0, P), Some((5, 2)));
    assert_eq!(board.measure(0, 0, S), Some((1, 1)));
    let (chain, contradiction) = board.explain(0, 2, R).unwrap();
    assert_eq!(chain, []);
    let violation = Violation::Sign { edge: right(0, 1) };
    assert_eq!(contradiction, Contradiction::Rule { violation });
    for limit in [0, 4, usize::MAX] {
        assert_eq!(board.shortest(limit), Some((cell(0, 2), R, 0)));
    }
}

#[test]
fn a_hand_that_the_table_excludes_is_no_assumption() {
    // Rock in the first cell of the first row would break the column, but
    // the table excludes it. The board needs no what-if to know.
    let board = drawn(
        "+-------------+
         | . . . . . . |
         |             |
         | R . . . . . |
         |             |
         | . . . . . . |
         |             |
         | R . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[],
    );
    assert_eq!(board.measure(0, 0, R), Some((0, 0)));
    assert_eq!(board.shortest(usize::MAX), None);
}

/// A board of a solution in progress. Three hands are ruled out, and two of
/// these eliminations make the what-if of the board shorter.
const MARKED: &str = "+-------------+
     | .<. .>. .<. |
     |   ^         |
     | P . .=.>. . |
     | v           |
     | R . . .>. . |
     |       v     |
     | . . . . . . |
     |         ^ ^ |
     | S . . . . . |
     | =       = v |
     | S . P=P . . |
     +-------------+";

#[test]
fn the_marks_of_the_board_stay_in_force_in_every_round() {
    let bare = drawn(MARKED, &[]);
    assert_eq!(bare.measure(0, 4, R), Some((9, 3)));
    assert_eq!(bare.shortest(usize::MAX), Some((cell(1, 5), S, 6)));
    let marks = [(cell(1, 5), S), (cell(4, 4), P), (cell(4, 5), S)];
    let board = drawn(MARKED, &marks);
    assert_eq!(board.shortest(usize::MAX), Some((cell(0, 4), R, 4)));
    let (chain, contradiction) = board.explain(0, 4, R).unwrap();
    let noted = Reason::LastPlace {
        line: Line::Col(5),
        hand: S,
        cells: vec![],
        blocked: vec![
            excluded(1, 5, S, Exclusion::Noted),
            excluded(4, 5, S, Exclusion::Noted),
        ],
    };
    let last = Implication {
        round: 2,
        action: place(3, 5, S),
        reason: noted,
    };
    assert_eq!(chain.last(), Some(&last));
    let violation = Violation::Sign { edge: down(3, 5) };
    assert_eq!(contradiction, Contradiction::Rule { violation });
}

#[test]
fn a_mark_against_the_solution_takes_the_shortcut_away() {
    // The board with one more mark, against the hand that the solution has
    // in a cell. The hands of the solution are then followed like all
    // others, and one of them leads to a contradiction.
    let solved = ExactSolver::new().solve(&drawn(MARKED, &[]).puzzle, 2);
    let [solution] = &solved[..] else {
        panic!("the board has one solution");
    };
    let (at, held) = (cell(0, 1), solution.get(cell(0, 1)));
    let board = drawn(MARKED, &[(at, held)]);
    let mut search = Search::new(&board.puzzle);
    let sheet = board.sheet();
    assert_eq!(search.solution_of(&sheet.state), None);
    let refuted = Cell::all(6).filter(|&cell| {
        board.puzzle.givens().get(cell).is_none()
            && search.explain(&sheet, cell, solution.get(cell)).is_some()
    });
    assert!(refuted.count() > 0);
    // Without the mark the search knows the solution.
    let bare = drawn(MARKED, &[]);
    let known = search.solution_of(&bare.sheet().state).unwrap();
    for (cell, hand) in solution.iter() {
        assert!(known[hand.index()].contains(cell));
    }
}

#[test]
fn a_full_board_has_no_what_if() {
    let board = drawn(
        "+-------------+
         | R R P P S S |
         |             |
         | P P S S R R |
         |             |
         | S S R R P P |
         |             |
         | R R P P S S |
         |             |
         | P P S S R R |
         |             |
         | S S R R P P |
         +-------------+",
        &[],
    );
    assert_eq!(board.shortest(usize::MAX), None);
}
