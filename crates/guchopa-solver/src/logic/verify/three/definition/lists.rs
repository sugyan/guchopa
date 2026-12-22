//! The instances of whole boards of the three-hand game, each list written
//! out by hand from the rules of the techniques alone, in the order of the
//! driver. The solver and the definition both have to give exactly that
//! list, reasons included.

use guchopa_core::{Cell, Hand, Line, Puzzle};

use crate::logic::verify::instances_with_marks;
use crate::logic::{LogicConfig, LogicSolver, Marks, Reason, Step};

/// One instance on one line of text, with rows and columns counted from 1:
/// the technique, the line and the hand that it is about, which a
/// `last-hand` does not have, and the cells with the hands that go into
/// them.
fn told(step: &Step) -> String {
    let about = match &step.reason {
        Reason::Sign { edge, hand, .. } => Some((edge.line(), *hand)),
        Reason::LastPlace { line, hand, .. } => Some((*line, *hand)),
        Reason::LastHand { .. } => None,
        reason => panic!("no instance has this reason: {reason:?}"),
    };
    let mut text = step.technique.to_string();
    if let Some((line, hand)) = about {
        text += &match line {
            Line::Row(row) => format!(" row {} {hand}", usize::from(row) + 1),
            Line::Col(col) => format!(" column {} {hand}", usize::from(col) + 1),
        };
    }
    text.push(':');
    for action in &step.actions {
        let (cell, letter) = (action.cell(), action.hand().letter());
        let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
        text += &format!(" r{row}c{col}={letter}");
    }
    text
}

/// Every instance on the board that `text` draws, without the line that
/// names the hands, with the hands of `marked` ruled out by earlier steps.
///
/// # Panics
///
/// Panics if the solver and the definition give different lists.
fn listed(text: &str, marked: &[(Cell, Hand)]) -> Vec<String> {
    let puzzle: Puzzle = format!("hands=3\n{text}")
        .parse()
        .expect("the text draws a board");
    let placed = puzzle.givens();
    let mut marks = Marks::new(puzzle.size());
    for &(cell, hand) in marked {
        marks.insert(cell, hand);
    }
    let solver = LogicSolver::default();
    let scanned = solver.instances_with_marks(&puzzle, placed, &marks);
    let scanned = scanned.expect("the solver knows the game");
    let defined = instances_with_marks(&puzzle, placed, &marks, &LogicConfig::default());
    assert_eq!(scanned, defined, "{puzzle}");
    let first = solver.next_step_with_marks(&puzzle, placed, &marks);
    assert_eq!(first, Ok(scanned.first().cloned()));
    scanned.iter().map(told).collect()
}

#[test]
fn one_instance_fills_every_place_that_a_hand_has_left() {
    let found = listed(
        "+-------------+
         | . S . . . . |
         |             |
         | P=P<S R S R |
         | =           |
         | P . S . . S |
         | ^         = |
         | S . . .=. S |
         |       ^     |
         | . R P .>. . |
         |           ^ |
         | . . . P<S . |
         +-------------+",
        &[],
    );
    // Row 5 holds no scissors yet. Columns 5 and 6 are full of them, so
    // the two cells that are left take both. In column 2 the only place for
    // the second scissors is row 6: row 3 and row 4 are full of them. In
    // column 4 rows 3 and 4 are blocked as well.
    //
    // The `^` ties r5c6 and r6c6 together, and the lower one wins. Neither
    // is scissors. Paper in the upper cell would ask for scissors below it,
    // so that cell is rock, and rock in the lower one for scissors above
    // it, so that one is paper. As r5c6 cannot be paper, column 6 has two
    // places left for it, r1c6 and r6c6.
    let expected = [
        "last-place row 5 scissors: r5c1=S r5c4=S",
        "last-place column 2 scissors: r6c2=S",
        "last-place column 4 scissors: r1c4=S r5c4=S",
        "linked-last-hand: r5c6=R",
        "linked-last-hand: r6c6=P",
        "linked-last-place column 6 paper: r1c6=P r6c6=P",
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_cell_can_be_an_instance_of_two_techniques_at_once() {
    let found = listed(
        "+-------------+
         | . . S . . . |
         |             |
         | . . .=. R . |
         |   ^     ^   |
         | P . S . P . |
         |         ^   |
         | P . . . S<R |
         | ^           |
         | S . . .<. . |
         | = v         |
         | . . . R=R>S |
         +-------------+",
        &[],
    );
    // The `=` puts scissors into r6c1. The cell is also left with nothing
    // else, since its row holds two rocks and its column two papers, and
    // r6c3 is left with paper, since its column holds two scissors. Row 6
    // needs two papers, which cannot be in r6c1, and column 1 two rocks,
    // which cannot be there either.
    //
    // The pair r2c3=r2c4 has no room for two rocks beside the one of its
    // row. r2c3 is no scissors under column 3, and so r2c4 is none: both are
    // paper. Row 6 is full of rock, which leaves it two places in column 3.
    let expected = [
        "sign column 1 scissors: r6c1=S",
        "last-hand: r6c1=S",
        "last-hand: r6c3=P",
        "last-place row 6 paper: r6c2=P r6c3=P",
        "last-place column 1 rock: r1c1=R r2c1=R",
        "linked-last-hand: r2c3=P",
        "linked-last-hand: r2c4=P",
        "linked-last-place column 3 rock: r4c3=R r5c3=R",
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_mark_adds_instances_to_a_board() {
    let board = "+-------------+
         | . R .=. P P |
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
         +-------------+";
    // The row needs one rock and two scissors. The pair cannot be rock, as
    // that would be three of them, and the row is full of paper. So the
    // pair is scissors, and the first cell is the only place for the rock.
    let expected = [
        "linked-last-hand: r1c3=S",
        "linked-last-hand: r1c4=S",
        "linked-last-place row 1 rock: r1c1=R",
    ];
    assert_eq!(listed(board, &[]), expected);
    // Once an earlier step has ruled scissors out in the first cell, what
    // it holds is plain, and so are the two places for the scissors.
    let expected = [
        "last-hand: r1c1=R",
        "last-place row 1 scissors: r1c3=S r1c4=S",
        "linked-last-hand: r1c3=S",
        "linked-last-hand: r1c4=S",
        "linked-last-place row 1 rock: r1c1=R",
    ];
    let marked = [(Cell::new(0, 0), Hand::Scissors)];
    assert_eq!(listed(board, &marked), expected);
}

#[test]
fn a_longer_path_comes_after_everything_else() {
    let found = listed(
        "+-------------+
         | . R . . . . |
         |   v     ^ ^ |
         | . S .>. . . |
         |             |
         | . S>P .<. . |
         |             |
         | . P . .=. . |
         |     v v     |
         | S>P . . . . |
         |   v   v     |
         | R=R . . . . |
         +-------------+",
        &[],
    );
    // The last row is full of rock. That runs up from r6c4 over the two `v`:
    // r5c4 cannot be paper, and r4c4 cannot be scissors, nor its partner
    // r4c5. The pair has no room for two papers either, so both are rock.
    // r5c4 has rock ruled out by the pair above it, two looks away, and is
    // scissors; r6c4 below it cannot be scissors, for the rock that this
    // would ask for above it, and is paper.
    let expected = [
        "chained-last-hand: r4c4=R",
        "chained-last-hand: r4c5=R",
        "chained-last-hand: r5c4=S",
        "chained-last-hand: r6c4=P",
    ];
    assert_eq!(found, expected);
}
