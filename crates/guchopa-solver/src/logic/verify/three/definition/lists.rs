//! The instances of whole boards of the three-hand game, each list written
//! out by hand from the rules of the techniques alone, in the order of the
//! driver. The solver and the definition both have to give exactly that
//! list, reasons included.

use guchopa_core::{Cell, Hand, Line, Puzzle};

use crate::logic::verify::instances_with_marks;
use crate::logic::{Action, LogicConfig, LogicSolver, Marks, Reason, Step};

/// One instance on one line of text, with rows and columns counted from 1:
/// the technique, the line and the hand that it is about, as far as it has
/// them, and what it does: `r2c3=P` puts paper into a cell and `r2c3!P`
/// rules it out there.
fn told(step: &Step) -> String {
    let (line, hand) = match &step.reason {
        Reason::Sign { edge, hand, .. } => (Some(edge.line()), Some(*hand)),
        Reason::LastPlace { line, hand, .. }
        | Reason::LineCount { line, hand, .. }
        | Reason::HandFit { line, hand, .. } => (Some(*line), Some(*hand)),
        Reason::LineFit { line, .. } => (Some(*line), None),
        Reason::LastHand { .. } => (None, None),
        reason => panic!("no instance has this reason: {reason:?}"),
    };
    let mut text = step.technique.to_string();
    text += &match line {
        Some(Line::Row(row)) => format!(" row {}", usize::from(row) + 1),
        Some(Line::Col(col)) => format!(" column {}", usize::from(col) + 1),
        None => String::new(),
    };
    text += &hand.map_or(String::new(), |hand| format!(" {hand}"));
    text.push(':');
    for action in &step.actions {
        let (cell, letter) = (action.cell(), action.hand().letter());
        let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
        let relation = match action {
            Action::Place { .. } => '=',
            Action::Eliminate { .. } => '!',
        };
        text += &format!(" r{row}c{col}{relation}{letter}");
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
    //
    // With these two cells known, the counts go on. Row 5 has its second
    // rock in r5c6, which leaves scissors for r5c1 and SP for the pair
    // r5c4>r5c5; the two scissors that it needs say the same. Row 6 has its
    // second paper in r6c6, so r6c2 and r6c3 have none, and column 3 is full
    // of scissors. In column 4 the pair r4c4^r5c4 is RP or PS: a paper either
    // way, which is the last one, and only PS has the second of the two
    // scissors that the column needs. In column 6 r5c6 and r6c6 have a rock
    // and a paper, so r1c6 is no rock and has to be the other paper.
    //
    // No list of places says more than these counts. The lines that can be
    // completed in one way are row 5 and columns 4 and 6. Row 6 and column 2
    // have two ways each. Columns 1 and 3 and rows 3 and 4 have three or two
    // as well, but these leave every cell all that it had.
    let expected = [
        "last-place row 5 scissors: r5c1=S r5c4=S",
        "last-place column 2 scissors: r6c2=S",
        "last-place column 4 scissors: r1c4=S r5c4=S",
        "linked-last-hand: r5c6=R",
        "linked-last-hand: r6c6=P",
        "linked-last-place column 6 paper: r1c6=P r6c6=P",
        "line-count row 5 rock: r5c1=S r5c4=S r5c5=P",
        "line-count row 5 scissors: r5c1=S r5c4=S r5c5=P",
        "line-count row 6 paper: r6c2!P r6c3=R",
        "line-count column 2 scissors: r6c2=S",
        "line-count column 4 paper: r1c4!P r3c4=R",
        "line-count column 4 scissors: r1c4=S r4c4=P r5c4=S",
        "line-count column 6 rock: r1c6=P",
        "line-count column 6 paper: r1c6=P",
        "hand-fit row 5 rock: r5c1=S r5c4=S r5c5=P",
        "hand-fit row 5 scissors: r5c1=S r5c4=S r5c5=P",
        "hand-fit row 6 paper: r6c2!P r6c3=R",
        "hand-fit column 2 scissors: r6c2=S",
        "hand-fit column 4 paper: r1c4!P r3c4=R",
        "hand-fit column 4 scissors: r1c4=S r4c4=P r5c4=S",
        "hand-fit column 6 rock: r1c6=P",
        "hand-fit column 6 paper: r1c6=P",
        "line-fit row 5: r5c1=S r5c4=S r5c5=P r5c6=R",
        "line-fit row 6: r6c2!P r6c3=R r6c6=P",
        "line-fit column 2: r6c2=S",
        "line-fit column 4: r1c4=S r3c4=R r4c4=P r5c4=S",
        "line-fit column 6: r1c6=P r5c6=R r6c6=P",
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
    //
    // The pair has both papers of row 2, so r2c2 and r2c6 have none, and
    // r2c2 cannot be rock either: r3c2 would be a third paper of its row. In
    // row 6 r6c1 is the last scissors and r6c3 a paper, so r6c2 is the other
    // paper. Column 1 is full of paper and needs its last scissors for r6c1,
    // so its first two cells are rock. In column 2 the pair r2c2^r3c2 is PS
    // or SR and the pair r5c2/r6c2 SP or RS: one scissors each, which are
    // the two of the column. In column 3 r2c3 and r6c3 are the two papers.
    //
    // The two scissors of column 2 have four places to be, one in every
    // half of either pair. That is one too many to list, so the column has a
    // `line-count` and no `hand-fit`.
    //
    // Its first and its fourth cell take what the two pairs leave: two rocks
    // under PS and SP, two papers under SR and RS, and a rock and a paper in
    // either order in the other two cases, six ways in all. In column 4 r2c4
    // is the paper of the pair, and r3c4 is no paper in its row. r5c4 is no
    // scissors, as column 5 is full of the rock that would beat it. With rock
    // in r5c4 the column can be PPSSRR or SPSPRR, and with paper RPSSPR,
    // SPRSPR or SPSRPR. The five have the paper of the pair in common and
    // nothing else.
    let expected = [
        "sign column 1 scissors: r6c1=S",
        "last-hand: r6c1=S",
        "last-hand: r6c3=P",
        "last-place row 6 paper: r6c2=P r6c3=P",
        "last-place column 1 rock: r1c1=R r2c1=R",
        "linked-last-hand: r2c3=P",
        "linked-last-hand: r2c4=P",
        "linked-last-place column 3 rock: r4c3=R r5c3=R",
        "line-count row 2 paper: r2c2=S r2c6!P",
        "line-count row 6 paper: r6c2=P",
        "line-count row 6 scissors: r6c2=P",
        "line-count column 1 rock: r1c1=R r2c1=R",
        "line-count column 1 scissors: r1c1=R r2c1=R",
        "line-count column 2 scissors: r1c2!S r4c2!S",
        "line-count column 3 rock: r4c3=R r5c3=R",
        "line-count column 3 paper: r4c3=R r5c3=R",
        "hand-fit row 2 paper: r2c2=S r2c6!P",
        "hand-fit row 6 paper: r6c2=P",
        "hand-fit row 6 scissors: r6c2=P",
        "hand-fit column 1 rock: r1c1=R r2c1=R",
        "hand-fit column 1 scissors: r1c1=R r2c1=R",
        "hand-fit column 3 rock: r4c3=R r5c3=R",
        "hand-fit column 3 paper: r4c3=R r5c3=R",
        "line-fit row 2: r2c2=S r2c3=P r2c4=P r2c6!P",
        "line-fit row 6: r6c1=S r6c2=P r6c3=P",
        "line-fit column 1: r1c1=R r2c1=R r6c1=S",
        "line-fit column 3: r2c3=P r4c3=R r5c3=R r6c3=P",
        "long-line-fit column 2: r1c2!S r4c2!S",
        "long-line-fit column 4: r2c4=P",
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
    // The counts and the one way to complete the row say the same.
    let expected = [
        "linked-last-hand: r1c3=S",
        "linked-last-hand: r1c4=S",
        "linked-last-place row 1 rock: r1c1=R",
        "line-count row 1 rock: r1c1=R",
        "line-count row 1 scissors: r1c1=R",
        "hand-fit row 1 rock: r1c1=R",
        "hand-fit row 1 scissors: r1c1=R",
        "line-fit row 1: r1c1=R r1c3=S r1c4=S",
    ];
    assert_eq!(listed(board, &[]), expected);
    // Once an earlier step has ruled scissors out in the first cell, what
    // it holds is plain, and so are the two places for the scissors. A unit
    // with a single state left is nothing to count any more.
    let expected = [
        "last-hand: r1c1=R",
        "last-place row 1 scissors: r1c3=S r1c4=S",
        "linked-last-hand: r1c3=S",
        "linked-last-hand: r1c4=S",
        "linked-last-place row 1 rock: r1c1=R",
        "line-fit row 1: r1c1=R r1c3=S r1c4=S",
    ];
    let marked = [(Cell::new(0, 0), Hand::Scissors)];
    assert_eq!(listed(board, &marked), expected);
}

#[test]
fn a_longer_path_comes_before_the_look_at_a_whole_line() {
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
    //
    // So row 4 has its two rocks and row 5 its second scissors, and their
    // other cells have none. The three cells that are left in rows 4, 5 and
    // 6 hold two of one hand and one of the other in any order: three ways
    // each, which agree on what is known. In column 4 one of each hand is
    // left for the three cells above: six ways, which agree on that as well.
    let expected = [
        "chained-last-hand: r4c4=R",
        "chained-last-hand: r4c5=R",
        "chained-last-hand: r5c4=S",
        "chained-last-hand: r6c4=P",
        "line-count row 4 rock: r4c1!R r4c3!R r4c6!R",
        "line-count row 5 scissors: r5c3!S r5c5!S r5c6!S",
        "hand-fit row 4 rock: r4c1!R r4c3!R r4c6!R",
        "hand-fit row 5 scissors: r5c3!S r5c5!S r5c6!S",
        "line-fit row 4: r4c1!R r4c3!R r4c4=R r4c5=R r4c6!R",
        "line-fit row 5: r5c3!S r5c4=S r5c5!S r5c6!S",
        "line-fit row 6: r6c4=P",
        "long-line-fit column 4: r4c4=R r5c4=S r6c4=P",
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_places_of_a_hand_can_say_what_its_count_does_not() {
    let found = listed(
        "+-------------+
         | . .>. . P S |
         |       v   v |
         | . . P . S>P |
         |             |
         | . R S . . S |
         |             |
         | . P .>. . . |
         |             |
         | .=. .=.<. . |
         |             |
         | . . . P . . |
         +-------------+",
        &[],
    );
    // Row 5 needs two scissors, and its last cell takes none under column 6.
    // The pair holds two or none, and the three cells behind it, which are
    // RRP, PPS or SSR, none, one or two. With one the row would need another
    // one, which the pair cannot give, but one is between the least and the
    // most of the count. The list of the places shows it: both scissors are
    // in the pair, or both are in r5c3 and r5c4.
    //
    // The row has two completions, SSRRPP and PPSSRR, which also keep rock
    // out of the pair.
    let expected = [
        "hand-fit row 5 scissors: r5c3!P r5c4!P r5c5!S",
        "line-fit row 5: r5c1!R r5c2!R r5c3!P r5c4!P r5c5!S",
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_completions_of_a_line_can_be_all_that_helps() {
    let found = listed(
        "+-------------+
         | P=P S<R R S |
         |       v   v |
         | . . P S<R P |
         |   =         |
         | S . . . . . |
         |     v       |
         | P . . . . S |
         |             |
         | . . . . . . |
         |   v         |
         | . . . .=. R |
         +-------------+",
        &[],
    );
    // The pair r2c2=r3c2 is no paper, since row 2 is full of it. If it is
    // rock, the last three cells hold two scissors and a paper, and if it is
    // scissors, two rocks and a paper. As r5c2 beats r6c2, they are SSP or
    // RPR.
    let expected = ["line-fit column 2: r4c2!P r5c2!R r6c2!S"];
    assert_eq!(found, expected);
}
