//! The reader is tested with certificates that are written by hand: for
//! every kind of reason one that holds, and copies of it that are wrong in a
//! single detail. A reader who accepted everything would be worthless, so
//! every refusal is checked for its cause.

use guchopa_core::{Cell, Dir, Edge, Grid, Hand, Line, Puzzle, Sign, Violation};

use super::*;
use crate::logic::step::{Blocked, CappedPair, Difficulty};

use Hand::{Paper as P, Rock as R};

/// A board without rules to break yet: the lines of the box of the text
/// format from the top, without the frame. A line that is left out or empty
/// holds no hand and no sign. The placed cells are the givens.
pub(super) fn board(lines: &[&str]) -> (Puzzle, Grid) {
    let n = lines[0].len().div_ceil(2);
    let mut text = format!("+{}+\n", "-".repeat(2 * n + 1));
    for index in 0..2 * n - 1 {
        let blank = if index % 2 == 0 {
            vec!["."; n].join(" ")
        } else {
            " ".repeat(2 * n - 1)
        };
        let line = match lines.get(index) {
            Some(line) if !line.is_empty() => line,
            _ => blank.as_str(),
        };
        assert_eq!(line.len(), 2 * n - 1, "line {index} of the board");
        text.push_str(&format!("| {line} |\n"));
    }
    text.push_str(&format!("+{}+", "-".repeat(2 * n + 1)));
    let puzzle: Puzzle = text.parse().expect("the text is a puzzle");
    let placed = puzzle.givens().clone();
    (puzzle, placed)
}

pub(super) fn cell(row: u8, col: u8) -> Cell {
    Cell::new(row, col)
}

pub(super) fn right(row: u8, col: u8) -> Edge {
    Edge::new(cell(row, col), Dir::Right)
}

pub(super) fn down(row: u8, col: u8) -> Edge {
    Edge::new(cell(row, col), Dir::Down)
}

pub(super) fn put(row: u8, col: u8, hand: Hand) -> Action {
    Action::Place {
        cell: cell(row, col),
        hand,
    }
}

fn link(round: u16, action: Action, reason: Reason) -> Implication {
    Implication {
        round,
        action,
        reason,
    }
}

fn triple(row: u8, col: u8, hand: Hand) -> Witness {
    Witness::Triple {
        cells: [cell(row, col), cell(row, col + 1), cell(row, col + 2)],
        hand,
    }
}

fn blocked(row: u8, col: u8, witness: Witness) -> Blocked {
    Blocked {
        cell: cell(row, col),
        witness,
    }
}

#[track_caller]
pub(super) fn accept(result: Result<(), String>) {
    if let Err(error) = result {
        panic!("a certificate that holds is refused: {error}");
    }
}

#[track_caller]
pub(super) fn refuse(result: Result<(), String>, cause: &str) {
    match result {
        Ok(()) => panic!("a certificate that is wrong is accepted; expected: {cause}"),
        Err(error) => assert!(error.contains(cause), "refused for another cause: {error}"),
    }
}

const ROW: Line = Line::Row(0);

#[test]
fn a_pair_is_checked() {
    let (puzzle, placed) = board(&[". R R . . ."]);
    let pair = |line, first, second, hand| Reason::Pair {
        line,
        cells: [first, second],
        hand,
    };
    let reason = pair(ROW, cell(0, 1), cell(0, 2), R);
    let actions = [put(0, 0, P), put(0, 3, P)];
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &reason));

    // The reason is wrong in one detail.
    refuse(
        check(&actions, &pair(ROW, cell(0, 1), cell(0, 2), P)),
        "(0, 1) holds rock, not paper",
    );
    refuse(
        check(&actions, &pair(ROW, cell(0, 2), cell(0, 3), R)),
        "(0, 3) is empty",
    );
    refuse(
        check(&actions, &pair(ROW, cell(0, 1), cell(0, 3), R)),
        "not neighbours",
    );
    refuse(
        check(&actions, &pair(ROW, cell(0, 2), cell(0, 1), R)),
        "not neighbours",
    );
    refuse(
        check(&actions, &pair(Line::Row(1), cell(0, 1), cell(0, 2), R)),
        "does not lie in",
    );
    refuse(
        check(&actions, &pair(Line::Col(1), cell(0, 1), cell(0, 2), R)),
        "(0, 2) does not lie in",
    );
    refuse(
        check(&actions, &pair(Line::Row(6), cell(6, 1), cell(6, 2), R)),
        "not a line of the board",
    );
    refuse(
        check(&actions, &pair(ROW, cell(0, 1), cell(0, 2), Hand::Scissors)),
        "scissors",
    );

    // The actions are wrong in one detail.
    refuse(
        check(&actions[..1], &reason),
        "(0, 3) follows from the reason and is missing",
    );
    refuse(
        check(&actions[1..], &reason),
        "(0, 0) follows from the reason and is missing",
    );
    refuse(check(&[], &reason), "is missing");
    refuse(
        check(&[put(0, 0, P), put(0, 3, P), put(0, 4, P)], &reason),
        "paper in (0, 4) does not follow",
    );
    refuse(
        check(&[put(0, 0, R), put(0, 3, P)], &reason),
        "rock in (0, 0) does not follow",
    );
    refuse(
        check(&[put(0, 3, P), put(0, 0, P)], &reason),
        "not in the order",
    );
    refuse(
        check(&[put(0, 0, P), put(0, 0, P), put(0, 3, P)], &reason),
        "two actions fill the cell (0, 0)",
    );
    refuse(
        check(&[put(0, 0, P), put(0, 3, P), put(0, 1, P)], &reason),
        "(0, 1), which is not empty",
    );
    let eliminate = Action::Eliminate {
        cell: cell(0, 0),
        hand: R,
    };
    refuse(check(&[eliminate, put(0, 3, P)], &reason), "always fills");
}

#[test]
fn a_pair_fills_only_the_empty_neighbours_that_exist() {
    // A neighbour that is placed already is not filled again.
    let (puzzle, placed) = board(&["P R R . . ."]);
    let reason = Reason::Pair {
        line: ROW,
        cells: [cell(0, 1), cell(0, 2)],
        hand: R,
    };
    accept(verify_reason(&puzzle, &placed, &[put(0, 3, P)], &reason));
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 0, P), put(0, 3, P)], &reason),
        "(0, 0), which is not empty",
    );

    // With both neighbours placed, nothing follows and there is no step.
    let (puzzle, placed) = board(&["P R R P . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &[], &reason),
        "no action follows",
    );

    // A pair at the start of a line has one neighbour.
    let (puzzle, placed) = board(&["R R . . . ."]);
    let reason = Reason::Pair {
        line: ROW,
        cells: [cell(0, 0), cell(0, 1)],
        hand: R,
    };
    accept(verify_reason(&puzzle, &placed, &[put(0, 2, P)], &reason));

    // A pair in a column.
    let (puzzle, placed) = board(&[". . . .", "", "P . . .", "", "P . . ."]);
    let reason = Reason::Pair {
        line: Line::Col(0),
        cells: [cell(1, 0), cell(2, 0)],
        hand: P,
    };
    let actions = [put(0, 0, R), put(3, 0, R)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 0, R), put(3, 0, P)], &reason),
        "paper in (3, 0) does not follow",
    );
}

#[test]
fn a_sandwich_is_checked() {
    let (puzzle, placed) = board(&[". R . R . ."]);
    let sandwich = |first, second, hand| Reason::Sandwich {
        line: ROW,
        cells: [first, second],
        hand,
    };
    let reason = sandwich(cell(0, 1), cell(0, 3), R);
    let actions = [put(0, 2, P)];
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &reason));

    refuse(
        check(&actions, &sandwich(cell(0, 1), cell(0, 3), P)),
        "(0, 1) holds rock, not paper",
    );
    refuse(
        check(&actions, &sandwich(cell(0, 1), cell(0, 2), R)),
        "exactly one cell between",
    );
    refuse(
        check(&actions, &sandwich(cell(0, 1), cell(0, 4), R)),
        "exactly one cell between",
    );
    refuse(
        check(&actions, &sandwich(cell(0, 3), cell(0, 5), R)),
        "(0, 5) is empty",
    );
    refuse(check(&[put(0, 2, R)], &reason), "does not follow");
    refuse(check(&[], &reason), "is missing");
    refuse(
        check(&[put(0, 2, P), put(0, 4, P)], &reason),
        "paper in (0, 4) does not follow",
    );

    // The cell in the middle is not empty.
    let (puzzle, placed) = board(&[". R P R . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 2) is not empty",
    );
    // One of the two cells holds the other hand.
    let (puzzle, placed) = board(&[". R . P . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 3) holds paper, not rock",
    );
}

#[test]
fn a_sign_is_checked() {
    let (puzzle, placed) = board(&["R=. . .xP ."]);
    let sign = |edge, sign, from, hand| Reason::Sign {
        edge,
        sign,
        from,
        hand,
    };
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let same = sign(right(0, 0), Sign::Same, cell(0, 0), R);
    accept(check(&[put(0, 1, R)], &same));
    // The placed end may be the second one.
    let differ = sign(right(0, 3), Sign::Differ, cell(0, 4), P);
    accept(check(&[put(0, 3, R)], &differ));

    refuse(
        check(
            &[put(0, 1, R)],
            &sign(right(0, 0), Sign::Differ, cell(0, 0), R),
        ),
        "does not carry the sign differ",
    );
    refuse(
        check(
            &[put(0, 1, P)],
            &sign(right(0, 0), Sign::Differ, cell(0, 0), R),
        ),
        "does not carry the sign differ",
    );
    refuse(
        check(
            &[put(0, 1, R)],
            &sign(right(0, 0), Sign::FirstWins, cell(0, 0), R),
        ),
        "does not carry the sign first-wins",
    );
    refuse(
        check(
            &[put(0, 2, R)],
            &sign(right(0, 1), Sign::Same, cell(0, 1), R),
        ),
        "(0, 1)-(0, 2) does not carry",
    );
    refuse(
        check(
            &[put(0, 1, R)],
            &sign(right(0, 0), Sign::Same, cell(0, 2), R),
        ),
        "(0, 2) is not an end",
    );
    refuse(
        check(
            &[put(0, 1, R)],
            &sign(right(0, 0), Sign::Same, cell(0, 0), P),
        ),
        "(0, 0) holds rock, not paper",
    );
    refuse(
        check(
            &[put(0, 0, R)],
            &sign(right(0, 0), Sign::Same, cell(0, 1), R),
        ),
        "(0, 1) is empty",
    );
    refuse(
        check(
            &[put(0, 1, R)],
            &sign(right(0, 5), Sign::Same, cell(0, 5), R),
        ),
        "not on the board",
    );
    refuse(check(&[put(0, 1, P)], &same), "does not follow");
    refuse(check(&[put(0, 3, P)], &differ), "does not follow");
    refuse(
        check(&[put(0, 1, R), put(0, 2, R)], &same),
        "does not follow",
    );
    refuse(check(&[], &same), "is missing");

    // Both ends are placed: nothing is left to conclude.
    let (puzzle, placed) = board(&["R=R . . . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 1, R)], &same),
        "(0, 1) is not empty",
    );

    // A sign between two rows.
    let (puzzle, placed) = board(&[". . . .", "x      ", "P . . ."]);
    let reason = sign(down(0, 0), Sign::Differ, cell(1, 0), P);
    accept(verify_reason(&puzzle, &placed, &[put(0, 0, R)], &reason));
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 0, P)], &reason),
        "does not follow",
    );
}

#[test]
fn a_full_quota_is_checked() {
    let (puzzle, placed) = board(&["R . R . R ."]);
    let full = |hand, cells: &[Cell]| Reason::QuotaFull {
        line: ROW,
        hand,
        cells: cells.to_vec(),
    };
    let reason = full(R, &[cell(0, 0), cell(0, 2), cell(0, 4)]);
    let actions = [put(0, 1, P), put(0, 3, P), put(0, 5, P)];
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &reason));

    refuse(
        check(&actions, &full(R, &[cell(0, 0), cell(0, 2)])),
        "holds rock in 3 cells, and the reason lists 2",
    );
    refuse(
        check(&actions, &full(R, &[cell(0, 2), cell(0, 0), cell(0, 4)])),
        "not in the order",
    );
    refuse(
        check(&actions, &full(R, &[cell(0, 0), cell(0, 2), cell(0, 2)])),
        "not in the order",
    );
    refuse(
        check(&actions, &full(R, &[cell(0, 0), cell(0, 1), cell(0, 2)])),
        "(0, 1) is empty",
    );
    refuse(
        check(&actions, &full(P, &[cell(0, 0), cell(0, 2), cell(0, 4)])),
        "(0, 0) holds rock, not paper",
    );
    refuse(
        check(&actions, &full(R, &[cell(0, 0), cell(0, 2), cell(1, 4)])),
        "(1, 4) does not lie in",
    );
    refuse(
        check(&actions[..2], &reason),
        "(0, 5) follows from the reason and is missing",
    );
    refuse(
        check(&[put(0, 1, P), put(0, 3, R), put(0, 5, P)], &reason),
        "rock in (0, 3) does not follow",
    );
    refuse(
        check(
            &[put(0, 1, P), put(0, 3, P), put(0, 5, P), put(1, 0, P)],
            &reason,
        ),
        "paper in (1, 0) does not follow",
    );

    // The line is one short of its quota.
    let (puzzle, placed) = board(&["R . R . . ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 1, P)],
            &full(R, &[cell(0, 0), cell(0, 2)]),
        ),
        "its quota is 3",
    );
    // A cell that holds the other hand is not filled again.
    let (puzzle, placed) = board(&["R P R . R ."]);
    accept(verify_reason(&puzzle, &placed, &actions[1..], &reason));
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 1), which is not empty",
    );
    // A full line leaves nothing to do.
    let (puzzle, placed) = board(&["R P R P R P"]);
    refuse(
        verify_reason(&puzzle, &placed, &[], &reason),
        "no action follows",
    );
}

#[test]
fn a_capped_equal_pair_is_checked() {
    let capped = |edge, cap, hand| Reason::EqualPairCapped {
        line: ROW,
        edge,
        cap,
        hand,
    };
    let actions = [put(0, 1, P), put(0, 2, P)];
    let before = capped(right(0, 1), cell(0, 0), R);
    let behind = capped(right(0, 1), cell(0, 3), R);

    let (puzzle, placed) = board(&["R .=. . . ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &before));
    refuse(check(&actions, &behind), "(0, 3) is empty");
    refuse(
        check(&actions, &capped(right(0, 1), cell(0, 0), P)),
        "(0, 0) holds rock, not paper",
    );
    refuse(
        check(&actions, &capped(right(0, 1), cell(0, 4), R)),
        "the cap (0, 4) is not next to the pair",
    );
    refuse(
        check(&actions, &capped(right(0, 1), cell(0, 1), R)),
        "the cap (0, 1) is not next to the pair",
    );
    refuse(
        check(&actions, &capped(right(0, 2), cell(0, 0), R)),
        "(0, 2)-(0, 3) does not carry the sign same",
    );
    refuse(
        check(&actions, &capped(down(0, 1), cell(0, 0), R)),
        "(0, 1)-(1, 1) does not lie in",
    );
    refuse(check(&actions[..1], &before), "is missing");
    refuse(
        check(&[put(0, 1, P), put(0, 2, R)], &before),
        "does not follow",
    );
    refuse(
        check(&[put(0, 1, P), put(0, 2, P), put(0, 3, P)], &before),
        "does not follow",
    );

    // The cap may be the cell behind the pair.
    let (puzzle, placed) = board(&[". .=. R . ."]);
    accept(verify_reason(&puzzle, &placed, &actions, &behind));
    refuse(
        verify_reason(&puzzle, &placed, &actions, &before),
        "(0, 0) is empty",
    );
    // When both neighbours hold the hand, the reason names the first one.
    let (puzzle, placed) = board(&["R .=. R . ."]);
    accept(verify_reason(&puzzle, &placed, &actions, &before));
    refuse(
        verify_reason(&puzzle, &placed, &actions, &behind),
        "the cap is not the first",
    );
    // Neighbours with different hands cap the pair each in its own way.
    let (puzzle, placed) = board(&["P .=. R . ."]);
    accept(verify_reason(&puzzle, &placed, &actions, &behind));
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 1, R), put(0, 2, R)],
        &capped(right(0, 1), cell(0, 0), P),
    ));
    // The sign is another one, or missing.
    let (puzzle, placed) = board(&["R .x. . . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &before),
        "does not carry the sign same",
    );
    let (puzzle, placed) = board(&["R . . . . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &before),
        "does not carry the sign same",
    );
    // An end of the pair is placed.
    let (puzzle, placed) = board(&["R P=. . . ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions[1..], &before),
        "(0, 1) is not empty",
    );
}

#[test]
fn an_equal_pair_in_a_line_that_lacks_one_is_checked() {
    let quota = |edge, hand, cells: &[Cell]| Reason::EqualPairQuota {
        line: ROW,
        edge,
        hand,
        cells: cells.to_vec(),
    };
    let reason = quota(right(0, 2), R, &[cell(0, 0), cell(0, 4)]);
    let actions = [put(0, 2, P), put(0, 3, P)];

    let (puzzle, placed) = board(&["R . .=. R ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &reason));
    refuse(
        check(&actions, &quota(right(0, 2), R, &[cell(0, 0)])),
        "holds rock in 2 cells, and the reason lists 1",
    );
    refuse(
        check(&actions, &quota(right(0, 2), R, &[cell(0, 4), cell(0, 0)])),
        "not in the order",
    );
    refuse(
        check(&actions, &quota(right(0, 2), P, &[cell(0, 0), cell(0, 4)])),
        "(0, 0) holds rock, not paper",
    );
    refuse(
        check(&actions, &quota(right(0, 2), P, &[])),
        "does not lack exactly one",
    );
    refuse(
        check(&actions, &quota(right(0, 1), R, &[cell(0, 0), cell(0, 4)])),
        "(0, 1)-(0, 2) does not carry the sign same",
    );
    refuse(check(&actions[1..], &reason), "is missing");
    refuse(
        check(&[put(0, 2, R), put(0, 3, R)], &reason),
        "does not follow",
    );
    refuse(
        check(&[put(0, 1, P), put(0, 2, P), put(0, 3, P)], &reason),
        "paper in (0, 1) does not follow",
    );

    // The line lacks two, or none.
    let (puzzle, placed) = board(&["R . .=. . ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &quota(right(0, 2), R, &[cell(0, 0)]),
        ),
        "does not lack exactly one",
    );
    let (puzzle, placed) = board(&["R . .=. R R"]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &quota(right(0, 2), R, &[cell(0, 0), cell(0, 4), cell(0, 5)]),
        ),
        "does not lack exactly one",
    );
    // The sign is an `x`, or an end is placed.
    let (puzzle, placed) = board(&["R . .x. R ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "does not carry the sign same",
    );
    let (puzzle, placed) = board(&["R . P=. R ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions[1..], &reason),
        "(0, 2) is not empty",
    );
}

#[test]
fn counted_cross_pairs_are_checked() {
    let cross = |pairs: &[Edge], hand, cells: &[Cell]| Reason::CrossPairCount {
        line: ROW,
        pairs: pairs.to_vec(),
        hand,
        cells: cells.to_vec(),
    };
    let reason = cross(&[right(0, 1), right(0, 3)], R, &[cell(0, 0)]);
    let actions = [put(0, 5, P)];

    let (puzzle, placed) = board(&["R .x. .x. ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &reason));
    refuse(
        check(&actions, &cross(&[right(0, 1)], R, &[cell(0, 0)])),
        "1 placed cells and 1 pairs do not add up to the quota of 3",
    );
    refuse(
        check(&actions, &cross(&[right(0, 1), right(0, 3)], P, &[])),
        "0 placed cells and 2 pairs do not add up",
    );
    refuse(
        check(
            &actions,
            &cross(&[right(0, 3), right(0, 1)], R, &[cell(0, 0)]),
        ),
        "not in the order",
    );
    refuse(
        check(&actions, &cross(&[right(0, 1), right(0, 3)], R, &[])),
        "holds rock in 1 cells, and the reason lists 0",
    );
    refuse(
        check(
            &actions,
            &cross(&[right(0, 1), right(0, 4)], R, &[cell(0, 0)]),
        ),
        "(0, 4)-(0, 5) does not carry the sign differ",
    );
    refuse(
        check(
            &actions,
            &cross(&[right(0, 1), down(0, 3)], R, &[cell(0, 0)]),
        ),
        "does not lie in",
    );
    refuse(check(&[], &reason), "is missing");
    refuse(check(&[put(0, 5, R)], &reason), "does not follow");
    // A cell of a pair is not decided.
    refuse(
        check(&[put(0, 1, P), put(0, 5, P)], &reason),
        "paper in (0, 1) does not follow",
    );

    // A sign of a pair is an `=`, or an end of a pair is placed.
    let (puzzle, placed) = board(&["R .=. .x. ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 1)-(0, 2) does not carry the sign differ",
    );
    let (puzzle, placed) = board(&["R Px. .x. ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 1) is not empty",
    );
}

#[test]
fn the_cross_pairs_of_a_step_are_the_ones_of_the_walk() {
    let (puzzle, placed) = board(&["R .x.x. . R"]);
    let cross = |pairs: &[Edge]| Reason::CrossPairCount {
        line: ROW,
        pairs: pairs.to_vec(),
        hand: R,
        cells: vec![cell(0, 0), cell(0, 5)],
    };
    // The walk takes the first of the two signs.
    let walked = [put(0, 3, P), put(0, 4, P)];
    accept(verify_reason(
        &puzzle,
        &placed,
        &walked,
        &cross(&[right(0, 1)]),
    ));
    // The second sign proves its own actions, but it is not the choice of
    // the walk.
    let other = [put(0, 1, P), put(0, 4, P)];
    refuse(
        verify_reason(&puzzle, &placed, &other, &cross(&[right(0, 2)])),
        "not the ones that the walk along the line picks",
    );
    // Both signs share a cell.
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &walked,
            &cross(&[right(0, 1), right(0, 2)]),
        ),
        "(0, 2) belongs to two",
    );
    // In a chain, where the board shows fewer cells than the solver saw,
    // any pairs that prove the move will do.
    assert_eq!(
        conclusions(&puzzle, &placed, &cross(&[right(0, 2)]), Reading::Link),
        Ok(other.to_vec())
    );
    assert_eq!(
        conclusions(&puzzle, &placed, &cross(&[right(0, 1)]), Reading::Link),
        Ok(walked.to_vec())
    );
}

#[test]
fn counted_cross_pairs_need_a_pair() {
    // The row holds its three rocks. Paper in the other cells follows, but
    // from the full quota alone: that is the reason `quota-full`.
    let (puzzle, placed) = board(&["R . R .x. R"]);
    let held = vec![cell(0, 0), cell(0, 2), cell(0, 5)];
    let actions = [put(0, 1, P), put(0, 3, P), put(0, 4, P)];
    let full = Reason::QuotaFull {
        line: ROW,
        hand: R,
        cells: held.clone(),
    };
    accept(verify_reason(&puzzle, &placed, &actions, &full));
    let empty = Reason::CrossPairCount {
        line: ROW,
        pairs: vec![],
        hand: R,
        cells: held,
    };
    refuse(
        verify_reason(&puzzle, &placed, &actions, &empty),
        "the reason counts no pair",
    );
    // A move of a chain needs the pair as well.
    for reading in [Reading::Step, Reading::Link] {
        let read = conclusions(&puzzle, &placed, &empty, reading);
        assert!(
            read.as_ref()
                .is_err_and(|cause| cause.contains("the reason counts no pair")),
            "{read:?}"
        );
    }
}

#[test]
fn a_last_one_is_checked() {
    let last = |hand, cells: &[Cell], blocked: &[Blocked], free: &[Cell]| Reason::LastOne {
        line: ROW,
        hand,
        cells: cells.to_vec(),
        blocked: blocked.to_vec(),
        free: free.to_vec(),
    };
    // Rock in (0, 1) makes three rocks, and three papers behind them.
    let (puzzle, placed) = board(&["R . R . . ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let held = [cell(0, 0), cell(0, 2)];
    let free = [cell(0, 3), cell(0, 4), cell(0, 5)];
    let reason = last(R, &held, &[blocked(0, 1, triple(0, 0, R))], &free);
    let actions = [put(0, 1, P)];
    accept(check(&actions, &reason));

    // A witness that is broken, but not the first flaw.
    refuse(
        check(
            &actions,
            &last(R, &held, &[blocked(0, 1, triple(0, 3, P))], &free),
        ),
        "witness of the cell (0, 1) is not the first flaw",
    );
    // Witnesses that are not broken.
    refuse(
        check(
            &actions,
            &last(R, &held, &[blocked(0, 1, triple(0, 1, R))], &free),
        ),
        "(0, 1) is not blocked: the three cells from (0, 1) on would not all hold rock",
    );
    refuse(
        check(
            &actions,
            &last(R, &held, &[blocked(0, 1, triple(0, 0, P))], &free),
        ),
        "(0, 1) is not blocked",
    );
    let sign = Witness::Sign { edge: right(0, 0) };
    refuse(
        check(&actions, &last(R, &held, &[blocked(0, 1, sign)], &free)),
        "(0, 1) is not blocked: the edge (0, 0)-(0, 1) carries no sign",
    );
    let apart = Witness::Triple {
        cells: [cell(0, 0), cell(0, 1), cell(0, 3)],
        hand: R,
    };
    refuse(
        check(&actions, &last(R, &held, &[blocked(0, 1, apart)], &free)),
        "not consecutive",
    );
    // A free cell that is listed as blocked, and the blocked cell as free.
    let both = [
        blocked(0, 1, triple(0, 0, R)),
        blocked(0, 3, triple(0, 1, R)),
    ];
    refuse(
        check(&actions, &last(R, &held, &both, &free[1..])),
        "(0, 3) is not blocked",
    );
    let all = [cell(0, 1), cell(0, 3), cell(0, 4), cell(0, 5)];
    refuse(
        check(&actions, &last(R, &held, &[], &all)),
        "(0, 1) is listed as free, but rock there breaks a rule",
    );
    // The lists do not cover the empty cells, or overlap, or name others.
    refuse(
        check(
            &actions,
            &last(R, &held, &[blocked(0, 1, triple(0, 0, R))], &free[..2]),
        ),
        "(0, 5) is neither blocked nor free",
    );
    refuse(
        check(&actions, &last(R, &held, &[], &free)),
        "(0, 1) is neither blocked nor free",
    );
    refuse(
        check(
            &actions,
            &last(
                R,
                &held,
                &[blocked(0, 1, triple(0, 0, R))],
                &[cell(0, 1), cell(0, 3), cell(0, 4), cell(0, 5)],
            ),
        ),
        "(0, 1) is listed as blocked and as free",
    );
    refuse(
        check(
            &actions,
            &last(
                R,
                &held,
                &[blocked(0, 1, triple(0, 0, R))],
                &[cell(0, 2), cell(0, 3), cell(0, 4), cell(0, 5)],
            ),
        ),
        "(0, 2) is not empty",
    );
    refuse(
        check(
            &actions,
            &last(
                R,
                &held,
                &[blocked(0, 1, triple(0, 0, R))],
                &[cell(0, 4), cell(0, 3), cell(0, 5)],
            ),
        ),
        "free cells are not in the order",
    );
    // The count is wrong.
    refuse(
        check(
            &actions,
            &last(R, &held[..1], &[blocked(0, 1, triple(0, 0, R))], &free),
        ),
        "holds rock in 2 cells, and the reason lists 1",
    );
    refuse(
        check(
            &actions,
            &last(P, &[], &[blocked(0, 1, triple(0, 0, R))], &free),
        ),
        "does not lack exactly one",
    );
    // The actions are wrong: with three free cells, none of them is filled.
    refuse(check(&[], &reason), "is missing");
    refuse(check(&[put(0, 1, R)], &reason), "does not follow");
    refuse(
        check(&[put(0, 1, P), put(0, 3, R)], &reason),
        "rock in (0, 3) does not follow",
    );
}

#[test]
fn a_last_one_with_a_single_free_cell_fills_it() {
    let last = |blocked: &[Blocked], free: &[Cell]| Reason::LastOne {
        line: ROW,
        hand: R,
        cells: vec![cell(0, 0), cell(0, 5)],
        blocked: blocked.to_vec(),
        free: free.to_vec(),
    };
    // Rock in (0, 2) breaks the `=`; rock in (0, 3) is the only way.
    let (puzzle, placed) = board(&["R P=. . P R"]);
    let sign = Witness::Sign { edge: right(0, 1) };
    let reason = last(&[blocked(0, 2, sign)], &[cell(0, 3)]);
    let actions = [put(0, 2, P), put(0, 3, R)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    refuse(
        verify_reason(&puzzle, &placed, &actions[..1], &reason),
        "rock in (0, 3) follows from the reason and is missing",
    );
    refuse(
        verify_reason(&puzzle, &placed, &actions[1..], &reason),
        "paper in (0, 2) follows from the reason and is missing",
    );
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 3, R), put(0, 2, P)], &reason),
        "not in the order",
    );
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 2, P), put(0, 3, P)], &reason),
        "paper in (0, 3) does not follow",
    );
    let kept = Witness::Sign { edge: right(0, 2) };
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &last(&[blocked(0, 2, kept)], &[cell(0, 3)]),
        ),
        "carries no sign",
    );

    // The free cell comes first: the actions follow the positions.
    let (puzzle, placed) = board(&["R P . .=P R"]);
    let sign = Witness::Sign { edge: right(0, 3) };
    let reason = last(&[blocked(0, 3, sign)], &[cell(0, 2)]);
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 2, R), put(0, 3, P)],
        &reason,
    ));
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 3, P), put(0, 2, R)], &reason),
        "not in the order",
    );
    // The sign of the witness holds for rock in the other cell.
    let reason = last(&[blocked(0, 2, sign)], &[cell(0, 3)]);
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 2, P), put(0, 3, R)], &reason),
        "(0, 2) is not blocked: the sign on the edge (0, 3)-(0, 4) would be kept",
    );

    // A line with one empty cell is no case for this technique.
    let (puzzle, placed) = board(&["R P P . P R"]);
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 3, R)], &last(&[], &[cell(0, 3)])),
        "fewer than two empty cells",
    );
}

#[test]
fn the_witness_of_a_last_one_is_the_first_flaw() {
    let last = |blocked: &[Blocked], free: &[Cell]| Reason::LastOne {
        line: ROW,
        hand: R,
        cells: vec![cell(0, 0), cell(0, 2)],
        blocked: blocked.to_vec(),
        free: free.to_vec(),
    };
    // Rock in (0, 1) makes three rocks, three papers and breaks the `x`;
    // rock in (0, 3) breaks the `x` alone.
    let (puzzle, placed) = board(&["R . R . .x."]);
    let cross = Witness::Sign { edge: right(0, 4) };
    let free = [cell(0, 4), cell(0, 5)];
    let actions = [put(0, 1, P), put(0, 3, P)];
    let reason = last(
        &[blocked(0, 1, triple(0, 0, R)), blocked(0, 3, cross)],
        &free,
    );
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    // Three equal hands come before a broken sign, and the earlier three
    // before the later.
    let reason = last(&[blocked(0, 1, cross), blocked(0, 3, cross)], &free);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "witness of the cell (0, 1) is not the first flaw",
    );
    let reason = last(
        &[blocked(0, 1, triple(0, 3, P)), blocked(0, 3, cross)],
        &free,
    );
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "witness of the cell (0, 1) is not the first flaw",
    );
    let reason = last(
        &[blocked(0, 3, cross), blocked(0, 1, triple(0, 0, R))],
        &free,
    );
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "blocked cells are not in the order",
    );
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions[..1],
            &last(
                &[blocked(0, 1, triple(0, 0, R)), blocked(0, 3, cross)],
                &free,
            ),
        ),
        "paper in (0, 3) follows from the reason and is missing",
    );
}

#[test]
fn a_last_one_may_block_every_cell() {
    // Inside a what-if a line may be lost already: no cell can take the
    // last rock. All of them get paper then, and a rule breaks.
    let (puzzle, placed) = board(&["R .=. P R P"]);
    let sign = Witness::Sign { edge: right(0, 1) };
    let reason = Reason::LastOne {
        line: ROW,
        hand: R,
        cells: vec![cell(0, 0), cell(0, 4)],
        blocked: vec![blocked(0, 1, sign), blocked(0, 2, sign)],
        free: Vec::new(),
    };
    let actions = [put(0, 1, P), put(0, 2, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    refuse(
        verify_reason(&puzzle, &placed, &actions[..1], &reason),
        "is missing",
    );
}

#[test]
fn a_last_pair_is_checked() {
    let last = |edge, hand, cells: &[Cell], witness| Reason::LastPair {
        line: ROW,
        edge,
        hand,
        cells: cells.to_vec(),
        witness,
    };
    // With rock in both ends of the `=` the row is R R P P P R.
    let (puzzle, placed) = board(&[".=. . . P R"]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let reason = last(right(0, 0), R, &[cell(0, 5)], triple(0, 2, P));
    let actions = [put(0, 0, P), put(0, 1, P)];
    accept(check(&actions, &reason));

    // The cells that hold the hand: one less, one more, one too many.
    refuse(
        check(&actions, &last(right(0, 0), R, &[], triple(0, 2, P))),
        "holds rock in 1 cells, and the reason lists 0",
    );
    refuse(
        check(
            &actions,
            &last(right(0, 0), R, &[cell(0, 4), cell(0, 5)], triple(0, 2, P)),
        ),
        "the cell (0, 4) holds paper, not rock",
    );
    refuse(
        check(
            &actions,
            &last(right(0, 0), R, &[cell(0, 3), cell(0, 5)], triple(0, 2, P)),
        ),
        "the cell (0, 3) is empty and does not hold rock",
    );
    // The other hand: with paper in both ends the row is P P R R P R, and
    // nothing is wrong with it.
    refuse(
        check(
            &[put(0, 0, R), put(0, 1, R)],
            &last(right(0, 0), P, &[cell(0, 4)], triple(0, 2, P)),
        ),
        "the pair is not ruled out: the three cells from (0, 2) on would not all hold paper",
    );
    // The edge: without a sign, in another line, with a placed end.
    refuse(
        check(
            &[put(0, 1, P), put(0, 2, P)],
            &last(right(0, 1), R, &[cell(0, 5)], triple(0, 2, P)),
        ),
        "(0, 1)-(0, 2) does not carry the sign same",
    );
    refuse(
        check(
            &actions,
            &last(down(0, 0), R, &[cell(0, 5)], triple(0, 2, P)),
        ),
        "does not lie in",
    );
    // The witness: three cells that do not hold one hand, another hand,
    // a sign that is kept.
    refuse(
        check(
            &actions,
            &last(right(0, 0), R, &[cell(0, 5)], triple(0, 1, P)),
        ),
        "the pair is not ruled out: the three cells from (0, 1) on would not all hold paper",
    );
    refuse(
        check(
            &actions,
            &last(right(0, 0), R, &[cell(0, 5)], triple(0, 2, R)),
        ),
        "the three cells from (0, 2) on would not all hold rock",
    );
    let kept = Witness::Sign { edge: right(0, 0) };
    refuse(
        check(&actions, &last(right(0, 0), R, &[cell(0, 5)], kept)),
        "the pair is not ruled out: the sign on the edge (0, 0)-(0, 1) would be kept",
    );
    // The actions.
    refuse(check(&[put(0, 0, P)], &reason), "is missing");
    refuse(
        check(&[put(0, 0, R), put(0, 1, R)], &reason),
        "does not follow",
    );
    refuse(
        check(&[put(0, 0, P), put(0, 1, P), put(0, 2, P)], &reason),
        "paper in (0, 2) does not follow",
    );
    refuse(
        check(&[put(0, 1, P), put(0, 0, P)], &reason),
        "not in the order",
    );

    // The row lacks one rock, or three.
    let (puzzle, placed) = board(&[".=. . . R R"]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &last(right(0, 0), R, &[cell(0, 4), cell(0, 5)], triple(0, 2, P)),
        ),
        "holds rock 2 times and does not lack exactly two of its 3",
    );
    let (puzzle, placed) = board(&[".=. . . P P"]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &last(right(0, 0), R, &[], triple(0, 2, P)),
        ),
        "holds rock 0 times and does not lack exactly two of its 3",
    );
    // An end of the pair is placed, or its sign is an `x`.
    let (puzzle, placed) = board(&["P=. . . P R"]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 0) is not empty",
    );
    let (puzzle, placed) = board(&[".x. . . P R"]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "(0, 0)-(0, 1) does not carry the sign same",
    );

    // A pair that can take the hand: the row would be P P R P R R, and no
    // witness will do.
    let (puzzle, placed) = board(&[".=. . P . ."]);
    for witness in [
        triple(0, 0, P),
        triple(0, 3, R),
        Witness::Sign { edge: right(0, 0) },
    ] {
        refuse(
            verify_reason(
                &puzzle,
                &placed,
                &[put(0, 0, R), put(0, 1, R)],
                &last(right(0, 0), P, &[cell(0, 3)], witness),
            ),
            "the pair is not ruled out",
        );
    }
}

#[test]
fn the_witness_of_a_last_pair_is_the_first_flaw() {
    let last = |edge, witness| Reason::LastPair {
        line: ROW,
        edge,
        hand: R,
        cells: vec![cell(0, 3)],
        witness,
    };
    // With rock in both ends the row is R R P R P P, which breaks the `x`
    // between its last two cells and nothing else.
    let (puzzle, placed) = board(&[".=. . R .x."]);
    let actions = [put(0, 0, P), put(0, 1, P)];
    let broken = Witness::Sign { edge: right(0, 4) };
    accept(verify_reason(
        &puzzle,
        &placed,
        &actions,
        &last(right(0, 0), broken),
    ));

    // Three equal hands come before a broken sign, and the first three
    // before the second: the row would be R R P P P P R R, and its first
    // flaw are the cells from the third on, not those from the fourth on
    // and not the sign.
    let (puzzle, placed) = board(&[".=. P . .x. R R"]);
    let reason = |witness| Reason::LastPair {
        line: ROW,
        edge: right(0, 0),
        hand: R,
        cells: vec![cell(0, 6), cell(0, 7)],
        witness,
    };
    let check = |witness| verify_reason(&puzzle, &placed, &actions, &reason(witness));
    accept(check(triple(0, 2, P)));
    refuse(
        check(triple(0, 3, P)),
        "the witness is not the first flaw of the completion",
    );
    refuse(
        check(broken),
        "the witness is not the first flaw of the completion",
    );

    // Three of the hand itself: the pair beside a cell that holds it.
    let (puzzle, placed) = board(&[".=. R . . P"]);
    let beside = Reason::LastPair {
        line: ROW,
        edge: right(0, 0),
        hand: R,
        cells: vec![cell(0, 2)],
        witness: triple(0, 0, R),
    };
    accept(verify_reason(&puzzle, &placed, &actions, &beside));
    // The three papers behind them are a flaw too, the second one.
    let behind = Reason::LastPair {
        line: ROW,
        edge: right(0, 0),
        hand: R,
        cells: vec![cell(0, 2)],
        witness: triple(0, 3, P),
    };
    refuse(
        verify_reason(&puzzle, &placed, &actions, &behind),
        "the witness is not the first flaw of the completion",
    );
}

#[test]
fn a_last_pair_may_fill_the_last_empty_cells() {
    // The two ends are the only empty cells. With rock in both the row is
    // R R R P P P. The row cannot be completed at all, since it holds its
    // three papers already; the certificate holds all the same.
    let (puzzle, placed) = board(&[".=. R P P P"]);
    let reason = Reason::LastPair {
        line: ROW,
        edge: right(0, 0),
        hand: R,
        cells: vec![cell(0, 2)],
        witness: triple(0, 0, R),
    };
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 0, P), put(0, 1, P)],
        &reason,
    ));
}

/// A reason of the kind `group-count` in the first row.
fn groups(
    hand: Hand,
    cells: &[Cell],
    pairs: &[Edge],
    capped: &[(u8, u8)],
    triples: &[u8],
) -> Reason {
    Reason::GroupCount {
        line: ROW,
        hand,
        cells: cells.to_vec(),
        pairs: pairs.to_vec(),
        capped: capped
            .iter()
            .map(|&(first, cap)| CappedPair {
                cells: [cell(0, first), cell(0, first + 1)],
                cap: cell(0, cap),
            })
            .collect(),
        triples: triples
            .iter()
            .map(|&first| [cell(0, first), cell(0, first + 1), cell(0, first + 2)])
            .collect(),
    }
}

#[test]
fn counted_groups_are_checked() {
    // The pair of the `x` holds one paper and the three cells behind the
    // second paper at least one, which makes four with the two papers.
    let (puzzle, placed) = board(&["P .x. P . . . ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let held = [cell(0, 0), cell(0, 3)];
    let reason = groups(P, &held, &[right(0, 1)], &[], &[4]);
    let actions = [put(0, 7, R)];
    accept(check(&actions, &reason));

    // The cells that hold the hand.
    refuse(
        check(
            &actions,
            &groups(P, &[cell(0, 0)], &[right(0, 1)], &[], &[4]),
        ),
        "holds paper in 2 cells, and the reason lists 1",
    );
    refuse(
        check(
            &actions,
            &groups(
                P,
                &[cell(0, 0), cell(0, 3), cell(0, 7)],
                &[right(0, 1)],
                &[],
                &[4],
            ),
        ),
        "the cell (0, 7) is empty and does not hold paper",
    );
    refuse(
        check(
            &actions,
            &groups(P, &[cell(0, 3), cell(0, 0)], &[right(0, 1)], &[], &[4]),
        ),
        "not in the order",
    );
    // The count: a group less, and the other hand.
    refuse(
        check(&actions, &groups(P, &held, &[], &[], &[4])),
        "2 placed cells and 1 groups do not add up to the quota of 4",
    );
    refuse(
        check(&[put(0, 7, P)], &groups(R, &[], &[right(0, 1)], &[], &[4])),
        "0 placed cells and 2 groups do not add up to the quota of 4",
    );
    // The pair of an `x`: no sign, and another line.
    refuse(
        check(&actions, &groups(P, &held, &[right(0, 5)], &[], &[])),
        "(0, 5)-(0, 6) does not carry the sign differ",
    );
    refuse(
        check(&actions, &groups(P, &held, &[down(0, 1)], &[], &[4])),
        "does not lie in",
    );
    // The three cells: one of them placed, not in a row, two runs that
    // share cells, and runs in the wrong order.
    refuse(
        check(&actions, &groups(P, &held, &[right(0, 1)], &[], &[3])),
        "the cell (0, 3) is not empty",
    );
    let gap = Reason::GroupCount {
        line: ROW,
        hand: P,
        cells: held.to_vec(),
        pairs: vec![right(0, 1)],
        capped: vec![],
        triples: vec![[cell(0, 4), cell(0, 6), cell(0, 7)]],
    };
    refuse(
        check(&actions, &gap),
        "the three cells of the triple from (0, 4) on are not consecutive",
    );
    refuse(
        check(&actions, &groups(P, &held, &[right(0, 1)], &[], &[4, 5])),
        "the cell (0, 5) belongs to two of the groups",
    );
    // The actions.
    refuse(check(&[], &reason), "is missing");
    refuse(check(&[put(0, 7, P)], &reason), "does not follow");
    refuse(
        check(&[put(0, 4, R), put(0, 7, R)], &reason),
        "rock in (0, 4) does not follow",
    );

    // Pairs of `x` alone are counted by another technique.
    let (puzzle, placed) = board(&["P .x. P .x. . ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 6, R), put(0, 7, R)],
            &groups(P, &held, &[right(0, 1), right(0, 4)], &[], &[]),
        ),
        "the reason names no capped pair and no triple",
    );
    // A run of three and the pair of an `x` share a cell, and two runs
    // are listed in the wrong order.
    let (puzzle, placed) = board(&["P .x. . . P . ."]);
    let held = [cell(0, 0), cell(0, 5)];
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &groups(P, &held, &[right(0, 1)], &[], &[2]),
        ),
        "the cell (0, 2) belongs to two of the groups",
    );
    let (puzzle, placed) = board(&[". . . P . . . P P ."]);
    let held = [cell(0, 3), cell(0, 7), cell(0, 8)];
    let actions = [put(0, 9, R)];
    accept(verify_reason(
        &puzzle,
        &placed,
        &actions,
        &groups(P, &held, &[], &[], &[0, 4]),
    ));
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &groups(P, &held, &[], &[], &[4, 0]),
        ),
        "the triples are not in the order of their positions",
    );
}

#[test]
fn the_capped_pairs_of_a_count_are_checked() {
    // Two rocks in the cells before the rock in the middle would make
    // three in a row, and so would two behind it.
    let (puzzle, placed) = board(&["P . . R . . P ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let held = [cell(0, 0), cell(0, 6)];
    let reason = groups(P, &held, &[], &[(1, 3), (4, 3)], &[]);
    let actions = [put(0, 7, R)];
    accept(check(&actions, &reason));

    // The cap: a cell with the hand itself, a cell of the pair, a cell
    // that is not next to the pair, an empty cell.
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3), (4, 6)], &[])),
        "the cell (0, 6) holds paper, not rock",
    );
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 0), (4, 3)], &[])),
        "the cell (0, 0) holds paper, not rock",
    );
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3), (4, 5)], &[])),
        "the cap (0, 5) does not make three in a row with its pair",
    );
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3), (4, 0)], &[])),
        "the cap (0, 0) does not make three in a row with its pair",
    );
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3), (5, 7)], &[])),
        "the cell (0, 6) is not empty",
    );
    // The two cells: one of them placed, not in the order of the line, shared
    // by two pairs, and pairs in the wrong order.
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3), (2, 4)], &[])),
        "the cell (0, 3) is not empty",
    );
    let apart = Reason::GroupCount {
        line: ROW,
        hand: P,
        cells: held.to_vec(),
        pairs: vec![],
        capped: vec![
            CappedPair {
                cells: [cell(0, 1), cell(0, 2)],
                cap: cell(0, 3),
            },
            CappedPair {
                cells: [cell(0, 5), cell(0, 4)],
                cap: cell(0, 3),
            },
        ],
        triples: vec![],
    };
    refuse(
        check(&actions, &apart),
        "the cells (0, 5) and (0, 4) of a capped pair are not in order",
    );
    refuse(
        check(&actions, &groups(P, &held, &[], &[(4, 3), (1, 3)], &[])),
        "the capped pairs are not in the order of their positions",
    );
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3), (1, 3)], &[])),
        "the capped pairs are not in the order of their positions",
    );
    // A pair less does not fill the quota.
    refuse(
        check(&actions, &groups(P, &held, &[], &[(1, 3)], &[])),
        "2 placed cells and 1 groups do not add up to the quota of 4",
    );

    // The cap on the far side of its pair holds the right hand, but it is
    // no neighbour.
    let (puzzle, placed) = board(&["R . . P . . P ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &groups(P, &[cell(0, 3), cell(0, 6)], &[], &[(1, 0), (4, 0)], &[]),
        ),
        "the cap (0, 0) does not make three in a row with its pair",
    );
    // An empty cell is no cap.
    let (puzzle, placed) = board(&["P . . . . . P ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &groups(P, &held, &[], &[(1, 3), (4, 3)], &[]),
        ),
        "the cell (0, 3) is empty and does not hold rock",
    );
}

#[test]
fn a_pair_around_its_cap_is_checked() {
    let with = |cells: [u8; 2], cap: u8| Reason::GroupCount {
        line: ROW,
        hand: P,
        cells: vec![cell(0, 3), cell(0, 7)],
        pairs: vec![right(0, 0)],
        capped: vec![CappedPair {
            cells: cells.map(|col| cell(0, col)),
            cap: cell(0, cap),
        }],
        triples: vec![],
    };
    // Rocks on both sides of the rock would make three in a row.
    let (puzzle, placed) = board(&[".x. . P . R . P"]);
    let actions = [put(0, 2, R)];
    let check = |reason: &Reason| verify_reason(&puzzle, &placed, &actions, reason);
    accept(check(&with([4, 6], 5)));

    // The cap: a cell beside the two, one of the two, and a cell that is a
    // neighbour of neither.
    for cap in [3, 7, 4, 6, 1] {
        let cause = format!("the cap (0, {cap}) does not make three in a row with its pair");
        refuse(check(&with([4, 6], cap)), &cause);
    }
    // The two cells: in the wrong order, the same cell twice, and further apart
    // than a cap.
    for [first, second] in [[6, 4], [4, 4], [2, 6]] {
        let cause = format!(
            "the cells (0, {first}) and (0, {second}) of a capped pair are not in order with at \
             most one cell between them"
        );
        refuse(check(&with([first, second], 5)), &cause);
    }
    // One of the two cells is placed.
    refuse(check(&with([5, 7], 6)), "the cell (0, 5) is not empty");
    refuse(check(&with([2, 3], 4)), "the cell (0, 3) is not empty");

    // The cell between the two holds the hand itself, or nothing.
    for (row, cause) in [
        (".x. . P . P . P", "the cell (0, 5) holds paper, not rock"),
        (
            ".x. . P . . . P",
            "the cell (0, 5) is empty and does not hold rock",
        ),
    ] {
        let (puzzle, placed) = board(&[row]);
        let mut reason = with([4, 6], 5);
        if let Reason::GroupCount { cells, .. } = &mut reason {
            cells.retain(|cell| placed.get(*cell) == Some(P));
            if placed.get(cell(0, 5)) == Some(P) {
                cells.insert(1, cell(0, 5));
            }
        }
        refuse(verify_reason(&puzzle, &placed, &actions, &reason), cause);
    }
    // It shares a cell with another group.
    let (puzzle, placed) = board(&["P . . R . . P ."]);
    let shared = Reason::GroupCount {
        line: ROW,
        hand: P,
        cells: vec![cell(0, 0), cell(0, 6)],
        pairs: vec![],
        capped: vec![
            CappedPair {
                cells: [cell(0, 1), cell(0, 2)],
                cap: cell(0, 3),
            },
            CappedPair {
                cells: [cell(0, 2), cell(0, 4)],
                cap: cell(0, 3),
            },
        ],
        triples: vec![],
    };
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 5, R), put(0, 7, R)], &shared),
        "the cell (0, 2) belongs to two of the groups",
    );
}

#[test]
fn the_groups_of_a_count_need_not_be_the_ones_of_the_solver() {
    // The solver takes the three cells behind the second paper and fills
    // the last cell. The three cells at the end of the row prove just as
    // well that the cell before them holds rock.
    let (puzzle, placed) = board(&["P .x. P . . . ."]);
    let held = [cell(0, 0), cell(0, 3)];
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 7, R)],
        &groups(P, &held, &[right(0, 1)], &[], &[4]),
    ));
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 4, R)],
        &groups(P, &held, &[right(0, 1)], &[], &[5]),
    ));

    // The solver caps a pair between two rocks by the rock before it. The
    // rock behind it is a cap as well.
    let (puzzle, placed) = board(&["R . . R P . P P"]);
    let held = [cell(0, 4), cell(0, 6), cell(0, 7)];
    for capped in [[(1, 0)], [(1, 3)]] {
        accept(verify_reason(
            &puzzle,
            &placed,
            &[put(0, 5, R)],
            &groups(P, &held, &[], &capped, &[]),
        ));
    }

    // The two cells around a rock prove as well as the two behind it that
    // another cell of the row holds rock.
    let (puzzle, placed) = board(&[".x. . R . . P P"]);
    let held = [cell(0, 6), cell(0, 7)];
    let pairs = [right(0, 0)];
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 2, R)],
        &groups(P, &held, &pairs, &[(4, 3)], &[]),
    ));
    let around = Reason::GroupCount {
        line: ROW,
        hand: P,
        cells: held.to_vec(),
        pairs: pairs.to_vec(),
        capped: vec![CappedPair {
            cells: [cell(0, 2), cell(0, 4)],
            cap: cell(0, 3),
        }],
        triples: vec![],
    };
    accept(verify_reason(&puzzle, &placed, &[put(0, 5, R)], &around));

    // The two ends of an `x` beside a rock would make three rocks in a row
    // with it, like a capped pair. The solver names them as the pair of the
    // `x`, which says more, and with no other group its step is a
    // `cross-pair-count`.
    let (puzzle, placed) = board(&["P .x. R P . P ."]);
    let held = [cell(0, 0), cell(0, 4), cell(0, 6)];
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 5, R), put(0, 7, R)],
        &groups(P, &held, &[], &[(1, 3)], &[]),
    ));
}

#[test]
fn a_balanced_block_is_checked() {
    let balanced = |blocks: &[Edge], pairs: &[Edge], hand, cells: &[Cell]| Reason::BalancedBlock {
        line: ROW,
        blocks: blocks.to_vec(),
        pairs: pairs.to_vec(),
        hand,
        cells: cells.to_vec(),
    };
    let (puzzle, placed) = board(&[". .=. . R ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let reason = balanced(&[right(0, 1)], &[], R, &[cell(0, 4)]);
    let actions = [put(0, 5, P)];
    accept(check(&actions, &reason));

    refuse(
        check(&actions, &balanced(&[right(0, 1)], &[], R, &[])),
        "holds rock in 1 cells, and the reason lists 0",
    );
    refuse(
        check(&actions, &balanced(&[right(0, 1)], &[], P, &[])),
        "0 placed cells, 1 blocks and 0 pairs do not add up to the quota of 3",
    );
    refuse(
        check(&actions, &balanced(&[], &[], R, &[cell(0, 4)])),
        "names no block",
    );
    refuse(
        check(&actions, &balanced(&[right(0, 2)], &[], R, &[cell(0, 4)])),
        "(0, 2)-(0, 3) does not carry the sign same",
    );
    refuse(
        check(
            &actions,
            &balanced(&[right(0, 1)], &[right(0, 2)], R, &[cell(0, 4)]),
        ),
        "(0, 2)-(0, 3) does not carry the sign differ",
    );
    refuse(check(&[], &reason), "is missing");
    refuse(check(&[put(0, 5, R)], &reason), "does not follow");
    refuse(
        check(&[put(0, 0, P), put(0, 5, P)], &reason),
        "paper in (0, 0) does not follow",
    );

    // A neighbour of the pair is placed, or the pair starts the line.
    let (puzzle, placed) = board(&[". .=. R R ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &balanced(&[right(0, 1)], &[], R, &[cell(0, 3), cell(0, 4)]),
        ),
        "(0, 3) is not empty",
    );
    let (puzzle, placed) = board(&[".=. . . R ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &balanced(&[right(0, 0)], &[], R, &[cell(0, 4)]),
        ),
        "has no neighbour on one side",
    );
    let (puzzle, placed) = board(&["R . . . .=."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 1, P)],
            &balanced(&[right(0, 4)], &[], R, &[cell(0, 0)]),
        ),
        "has no neighbour on one side",
    );
    // A block need not start the line.
    let (puzzle, placed) = board(&["R . . .=. ."]);
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 1, P)],
        &balanced(&[right(0, 3)], &[], R, &[cell(0, 0)]),
    ));
    // The sign is an `x`.
    let (puzzle, placed) = board(&[". .x. . R ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "does not carry the sign same",
    );
    // Without a block the reason is one of another technique.
    let (puzzle, placed) = board(&["R .x. .x. ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &balanced(&[], &[right(0, 1), right(0, 3)], R, &[cell(0, 0)]),
        ),
        "names no block",
    );
}

#[test]
fn the_blocks_of_a_step_are_the_ones_of_the_walk() {
    let balanced = |blocks: &[Edge], pairs: &[Edge], cells: &[Cell]| Reason::BalancedBlock {
        line: ROW,
        blocks: blocks.to_vec(),
        pairs: pairs.to_vec(),
        hand: R,
        cells: cells.to_vec(),
    };
    // A block and a pair behind it.
    let (puzzle, placed) = board(&[". .=. . .x. R ."]);
    let reason = balanced(&[right(0, 1)], &[right(0, 4)], &[cell(0, 6)]);
    accept(verify_reason(&puzzle, &placed, &[put(0, 7, P)], &reason));
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 7, P)],
            &balanced(&[right(0, 1)], &[], &[cell(0, 6)]),
        ),
        "1 placed cells, 1 blocks and 0 pairs do not add up to the quota of 4",
    );

    // A pair that shares a cell with the block.
    let (puzzle, placed) = board(&[". .=. .x. . R ."]);
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 5, P), put(0, 7, P)],
            &balanced(&[right(0, 1)], &[right(0, 3)], &[cell(0, 6)]),
        ),
        "(0, 3) belongs to two",
    );

    // Two blocks that share cells: the walk takes the first.
    let (puzzle, placed) = board(&[". .=.=. . R"]);
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 4, P)],
        &balanced(&[right(0, 1)], &[], &[cell(0, 5)]),
    ));
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 0, P)],
            &balanced(&[right(0, 2)], &[], &[cell(0, 5)]),
        ),
        "not the ones that the walk along the line picks",
    );
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 4, P)],
            &balanced(&[right(0, 1), right(0, 2)], &[], &[cell(0, 5)]),
        ),
        "belongs to two",
    );

    // The walk prefers a block to a pair that starts at the same cell.
    let (puzzle, placed) = board(&[".x.=. . . P R R"]);
    accept(verify_reason(
        &puzzle,
        &placed,
        &[put(0, 4, P)],
        &balanced(&[right(0, 1)], &[], &[cell(0, 6), cell(0, 7)]),
    ));
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &[put(0, 4, P)],
            &balanced(&[right(0, 1)], &[right(0, 0)], &[cell(0, 6), cell(0, 7)]),
        ),
        "(0, 0) belongs to two",
    );
}

#[test]
fn a_line_enumeration_is_checked() {
    let listed = |total, completions: &[[Hand; 6]]| Reason::LineEnumeration {
        line: ROW,
        total,
        completions: completions.iter().map(|hands| hands.to_vec()).collect(),
    };
    let first = [R, R, P, R, P, P];
    let second = [R, R, P, P, R, P];
    let (puzzle, placed) = board(&["R R . . . ."]);
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    let reason = listed(2, &[first, second]);
    let actions = [put(0, 2, P), put(0, 5, P)];
    accept(check(&actions, &reason));

    refuse(
        check(&actions, &listed(1, &[first])),
        "the completion RRPPRP of the line is missing",
    );
    refuse(
        check(&actions, &listed(1, &[second])),
        "the completion RRPRPP of the line is missing",
    );
    // Three papers in a row, a broken quota and another placed cell.
    refuse(
        check(&actions, &listed(3, &[first, second, [R, R, P, P, P, R]])),
        "RRPPPR is not a completion",
    );
    refuse(
        check(&actions, &listed(3, &[first, second, [R, R, P, R, P, R]])),
        "RRPRPR is not a completion",
    );
    refuse(
        check(&actions, &listed(3, &[first, second, [R, P, R, P, R, P]])),
        "RPRPRP is not a completion",
    );
    refuse(
        check(&actions, &listed(2, &[second, first])),
        "not in lexicographic order",
    );
    refuse(
        check(&actions, &listed(3, &[first, first, second])),
        "not in lexicographic order",
    );
    refuse(
        check(&actions, &listed(3, &[first, second])),
        "has 2 completions, not 3",
    );
    let short = Reason::LineEnumeration {
        line: ROW,
        total: 2,
        completions: vec![first.to_vec(), second[..5].to_vec()],
    };
    refuse(check(&actions, &short), "RRPPR is not a completion");
    refuse(
        check(&actions[..1], &reason),
        "(0, 5) follows from the reason and is missing",
    );
    refuse(
        check(&[put(0, 2, P), put(0, 3, R), put(0, 5, P)], &reason),
        "rock in (0, 3) does not follow",
    );
    refuse(
        check(&[put(0, 2, R), put(0, 5, P)], &reason),
        "rock in (0, 2) does not follow",
    );

    // A sign inside the line counts.
    let (puzzle, placed) = board(&["R R . . .=."]);
    let all = [put(0, 2, P), put(0, 3, R), put(0, 4, P), put(0, 5, P)];
    accept(verify_reason(&puzzle, &placed, &all, &listed(1, &[first])));
    refuse(
        verify_reason(&puzzle, &placed, &actions, &listed(2, &[first, second])),
        "RRPPRP is not a completion",
    );
    // A line that cannot be completed proves nothing.
    let (puzzle, placed) = board(&["R R . .=. ."]);
    refuse(
        verify_reason(&puzzle, &placed, &actions, &listed(0, &[])),
        "the line has no completion",
    );
}

#[test]
fn the_completions_are_tried_out_in_lexicographic_order() {
    let (puzzle, placed) = board(&[". . . ."]);
    let view = View::read(&puzzle, &placed, ROW).unwrap();
    let all: Vec<String> = view
        .completions()
        .iter()
        .map(|hands| letters(hands))
        .collect();
    assert_eq!(all, ["RRPP", "RPRP", "RPPR", "PRRP", "PRPR", "PPRR"]);
    let (puzzle, placed) = board(&[". . . . . ."]);
    let view = View::read(&puzzle, &placed, Line::Col(3)).unwrap();
    assert_eq!(view.completions().len(), 14);
    let (puzzle, placed) = board(&[". . . . . . . ."]);
    let view = View::read(&puzzle, &placed, ROW).unwrap();
    assert_eq!(view.completions().len(), 34);
    // Signs and placed cells narrow the list.
    let (puzzle, placed) = board(&[".x. . P"]);
    let view = View::read(&puzzle, &placed, ROW).unwrap();
    let all: Vec<String> = view
        .completions()
        .iter()
        .map(|hands| letters(hands))
        .collect();
    assert_eq!(all, ["RPRP", "PRRP"]);
}

/// A board on which rock in (0, 0) makes a pair that forces paper into
/// (0, 2), under which two papers wait.
fn pair_into_triple() -> (Puzzle, Grid, Reason) {
    let (puzzle, placed) = board(&[". R . . . .", "", "R . P . . .", "", ". . P . . ."]);
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: R,
        chain: vec![link(
            1,
            put(0, 2, P),
            Reason::Pair {
                line: ROW,
                cells: [cell(0, 0), cell(0, 1)],
                hand: R,
            },
        )],
        contradiction: Contradiction::Rule {
            violation: Violation::Triple {
                line: Line::Col(2),
                start: 0,
                hand: P,
            },
        },
    };
    (puzzle, placed, reason)
}

/// Replaces parts of a what-if.
fn what_if(
    reason: &Reason,
    change: impl FnOnce(&mut Cell, &mut Hand, &mut Vec<Implication>, &mut Contradiction),
) -> Reason {
    let mut reason = reason.clone();
    let Reason::WhatIf {
        cell,
        assumed,
        chain,
        contradiction,
    } = &mut reason
    else {
        panic!("the reason is no what-if");
    };
    change(cell, assumed, chain, contradiction);
    reason
}

#[test]
fn a_what_if_that_breaks_a_rule_is_checked() {
    let (puzzle, placed, reason) = pair_into_triple();
    let actions = [put(0, 0, P)];
    let check =
        |actions: &[Action], reason: &Reason| verify_reason(&puzzle, &placed, actions, reason);
    accept(check(&actions, &reason));

    // The action is the other hand in the assumed cell and nothing else.
    refuse(
        check(&[put(0, 0, R)], &reason),
        "rock in (0, 0) does not follow",
    );
    refuse(check(&[], &reason), "is missing");
    refuse(
        check(&[put(0, 0, P), put(0, 2, P)], &reason),
        "paper in (0, 2) does not follow",
    );

    // The assumption.
    refuse(
        check(
            &actions,
            &what_if(&reason, |cell, _, _, _| *cell = Cell::new(0, 1)),
        ),
        "the assumed cell (0, 1) is not empty",
    );
    refuse(
        check(
            &actions,
            &what_if(&reason, |cell, _, _, _| *cell = Cell::new(6, 0)),
        ),
        "not on the board",
    );
    refuse(
        check(
            &[put(0, 0, R)],
            &what_if(&reason, |_, assumed, _, _| *assumed = P),
        ),
        "round 1, paper in (0, 2): the cell (0, 0) holds paper, not rock",
    );

    // The contradiction is not there.
    let elsewhere = |violation| {
        what_if(&reason, |_, _, _, contradiction| {
            *contradiction = Contradiction::Rule { violation }
        })
    };
    for violation in [
        Violation::Triple {
            line: Line::Col(2),
            start: 1,
            hand: P,
        },
        Violation::Triple {
            line: Line::Col(2),
            start: 0,
            hand: R,
        },
        Violation::Quota {
            line: Line::Col(2),
            hand: P,
            count: 3,
        },
        Violation::Sign { edge: right(0, 1) },
    ] {
        refuse(
            check(&actions, &elsewhere(violation)),
            "does not end in the stated break of a rule",
        );
    }
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, _, contradiction| {
                *contradiction = Contradiction::Conflict { cell: cell(0, 2) }
            }),
        ),
        "no two moves of the last round disagree on the cell (0, 2)",
    );
    refuse(
        check(&actions, &what_if(&reason, |_, _, chain, _| chain.clear())),
        "does not end in the stated break of a rule",
    );

    // A move of the chain is wrong.
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, chain, _| chain[0].round = 0),
        ),
        "rounds of a chain start at 1",
    );
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, chain, _| chain[0].action = put(0, 2, R)),
        ),
        "round 1, rock in (0, 2): the move does not follow from its reason",
    );
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, chain, _| chain[0].action = put(0, 3, P)),
        ),
        "round 1, paper in (0, 3): the move does not follow from its reason",
    );
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, chain, _| {
                chain[0].action = Action::Eliminate {
                    cell: cell(0, 2),
                    hand: R,
                }
            }),
        ),
        "always fills a cell",
    );
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, chain, _| {
                chain[0].reason = Reason::Pair {
                    line: ROW,
                    cells: [cell(0, 1), cell(0, 2)],
                    hand: R,
                }
            }),
        ),
        "round 1, paper in (0, 2): the cell (0, 2) is empty",
    );

    // A move that the contradiction does not rest on: rock in (0, 0) also
    // makes a pair in the first column.
    let aside = link(
        1,
        put(3, 0, P),
        Reason::Pair {
            line: Line::Col(0),
            cells: [cell(0, 0), cell(2, 0)],
            hand: R,
        },
    );
    refuse(
        check(
            &actions,
            &what_if(&reason, |_, _, chain, _| chain.push(aside.clone())),
        ),
        "not neighbours",
    );
    let (puzzle, placed) = board(&[". R . . . .", "", "R . P . . .", "", ". . P . . ."]);
    let aside = link(
        1,
        put(2, 0, P),
        Reason::Pair {
            line: Line::Col(0),
            cells: [cell(0, 0), cell(1, 0)],
            hand: R,
        },
    );
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &what_if(&reason, |_, _, chain, _| chain.push(aside)),
        ),
        "the contradiction does not rest on the move paper in (2, 0) of round 1",
    );
}

#[test]
fn a_chain_holds_no_technique_beyond_the_ninth() {
    let (puzzle, placed, reason) = pair_into_triple();
    let actions = [put(0, 0, P)];
    let inner = [
        Reason::BalancedBlock {
            line: ROW,
            blocks: vec![right(0, 3)],
            pairs: Vec::new(),
            hand: R,
            cells: vec![cell(0, 0), cell(0, 1)],
        },
        Reason::LineEnumeration {
            line: ROW,
            total: 2,
            completions: vec![vec![R, R, P, R, P, P], vec![R, R, P, P, R, P]],
        },
        Reason::GroupCount {
            line: ROW,
            hand: R,
            cells: vec![cell(0, 0), cell(0, 1)],
            pairs: Vec::new(),
            capped: Vec::new(),
            triples: vec![[cell(0, 3), cell(0, 4), cell(0, 5)]],
        },
        reason.clone(),
    ];
    for (inner, cause) in inner.into_iter().zip([
        "a chain has no move of the technique balanced-block",
        "a chain has no move of the technique line-enumeration",
        "a chain has no move of the technique group-count",
        "a chain has no what-if inside",
    ]) {
        let nested = what_if(&reason, |_, _, chain, _| chain[0].reason = inner);
        refuse(verify_reason(&puzzle, &placed, &actions, &nested), cause);
    }
}

/// A board on which rock in (0, 0) goes right and down through two `=` and
/// then meets itself in (1, 1): the sandwich in the second row wants paper
/// there, the `=` under (0, 1) wants rock.
fn two_ways_into_one_cell() -> (Puzzle, Grid, Reason) {
    let (puzzle, placed) = board(&[".=. . .", "= =    ", ". . R ."]);
    let from_start = |edge| Reason::Sign {
        edge,
        sign: Sign::Same,
        from: cell(0, 0),
        hand: R,
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: R,
        chain: vec![
            link(1, put(0, 1, R), from_start(right(0, 0))),
            link(1, put(1, 0, R), from_start(down(0, 0))),
            link(
                2,
                put(1, 1, P),
                Reason::Sandwich {
                    line: Line::Row(1),
                    cells: [cell(1, 0), cell(1, 2)],
                    hand: R,
                },
            ),
            link(
                2,
                put(1, 1, R),
                Reason::Sign {
                    edge: down(0, 1),
                    sign: Sign::Same,
                    from: cell(0, 1),
                    hand: R,
                },
            ),
        ],
        contradiction: Contradiction::Conflict { cell: cell(1, 1) },
    };
    (puzzle, placed, reason)
}

#[test]
fn a_what_if_that_ends_in_a_conflict_is_checked() {
    let (puzzle, placed, reason) = two_ways_into_one_cell();
    let actions = [put(0, 0, P)];
    let check = |reason: &Reason| verify_reason(&puzzle, &placed, &actions, reason);
    accept(check(&reason));

    // The conflict is somewhere else, or one of its sides is missing.
    refuse(
        check(&what_if(&reason, |_, _, _, contradiction| {
            *contradiction = Contradiction::Conflict { cell: cell(0, 1) }
        })),
        "no two moves of the last round disagree on the cell (0, 1)",
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain.pop();
        })),
        "no two moves of the last round disagree on the cell (1, 1)",
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain.remove(2);
        })),
        "no two moves of the last round disagree on the cell (1, 1)",
    );
    // A broken rule is stated, but the disputed cell stays empty.
    refuse(
        check(&what_if(&reason, |_, _, _, contradiction| {
            *contradiction = Contradiction::Rule {
                violation: Violation::Quota {
                    line: Line::Row(1),
                    hand: R,
                    count: 3,
                },
            }
        })),
        "does not end in the stated break of a rule",
    );

    // A premise is missing: the move that fills it is left out.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain.remove(0);
        })),
        "round 2, rock in (1, 1): the cell (0, 1) is empty",
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain.remove(1);
        })),
        "round 2, paper in (1, 1): the cell (1, 0) is empty",
    );
    // A move is stated one round early, before its premise is there.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| chain[2].round = 1)),
        "round 1, paper in (1, 1): the cell (1, 0) is empty",
    );
    // A side of the conflict is stated one round late: the other side
    // has broken a rule by then.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain.swap(2, 3);
            chain[3].round = 3;
        })),
        "a rule is broken before round 3, where the chain goes on",
    );
    // A move fills a cell that an earlier round has filled.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            let again = link(2, chain[0].action, chain[0].reason.clone());
            chain.insert(3, again);
        })),
        "round 2, rock in (0, 1): the cell (0, 1) is not empty",
    );
    // A move with the wrong hand, and a reason with the wrong sign.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain[1].action = put(1, 0, P)
        })),
        "round 1, paper in (1, 0): the move does not follow from its reason",
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            if let Reason::Sign { sign, .. } = &mut chain[0].reason {
                *sign = Sign::Differ;
            }
        })),
        "round 1, rock in (0, 1): the edge (0, 0)-(0, 1) does not carry the sign differ",
    );
}

#[test]
fn the_moves_of_a_chain_are_in_the_order_of_the_solver() {
    let (puzzle, placed, reason) = two_ways_into_one_cell();
    let actions = [put(0, 0, P)];
    let check = |reason: &Reason| verify_reason(&puzzle, &placed, &actions, reason);

    // Rows come before columns, and a sandwich before a sign.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| chain.swap(0, 1))),
        "round 1, rock in (0, 1): the move is not in the order",
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| chain.swap(2, 3))),
        "round 2, paper in (1, 1): the move is not in the order",
    );
    // The rounds ascend.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain[0].round = 2;
            chain[1].round = 1;
        })),
        "not sorted by its rounds",
    );
    // The same move twice, from the same reason and from another one.
    refuse(
        check(&what_if(&reason, |_, _, chain, _| {
            chain.insert(1, chain[0].clone());
        })),
        "round 1, rock in (0, 1): the move is not in the order",
    );
    let again = link(
        2,
        put(1, 1, P),
        Reason::QuotaFull {
            line: Line::Row(1),
            hand: R,
            cells: vec![cell(1, 0), cell(1, 2)],
        },
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| chain.push(again))),
        "round 2 has the move paper in (1, 1) twice",
    );
}

#[test]
fn only_the_last_round_of_a_chain_may_hold_a_conflict() {
    let (puzzle, placed, reason) = two_ways_into_one_cell();
    let actions = [put(0, 0, P)];
    // The two rocks of the first row force paper behind them. One round
    // after the conflict, the move is a round too many.
    let pair = Reason::Pair {
        line: ROW,
        cells: [cell(0, 0), cell(0, 1)],
        hand: R,
    };
    let late = what_if(&reason, |_, _, chain, _| {
        chain.push(link(3, put(0, 2, P), pair.clone()));
    });
    refuse(
        verify_reason(&puzzle, &placed, &actions, &late),
        "two moves of round 2 disagree on the cell (1, 1), and the chain goes on",
    );
    // In the round of the conflict it is a move that nothing rests on.
    let aside = what_if(&reason, |_, _, chain, _| {
        chain.insert(2, link(2, put(0, 2, P), pair.clone()));
    });
    refuse(
        verify_reason(&puzzle, &placed, &actions, &aside),
        "the contradiction does not rest on the move paper in (0, 2) of round 2",
    );
}

#[test]
fn a_what_if_that_overfills_a_line_is_checked() {
    // Rock in (0, 1) goes down through the `=` and is the third rock of the
    // second row.
    let (puzzle, placed) = board(&[". . . .", "  =    ", "R . . R"]);
    let quota = |hand, count| Contradiction::Rule {
        violation: Violation::Quota {
            line: Line::Row(1),
            hand,
            count,
        },
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 1),
        assumed: R,
        chain: vec![link(
            1,
            put(1, 1, R),
            Reason::Sign {
                edge: down(0, 1),
                sign: Sign::Same,
                from: cell(0, 1),
                hand: R,
            },
        )],
        contradiction: quota(R, 3),
    };
    let actions = [put(0, 1, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    for wrong in [quota(R, 2), quota(R, 4), quota(P, 3)] {
        refuse(
            verify_reason(
                &puzzle,
                &placed,
                &actions,
                &what_if(&reason, |_, _, _, contradiction| *contradiction = wrong),
            ),
            "does not end in the stated break of a rule",
        );
    }

    // When the assumed hand fills a line too far at once, the chain may be
    // empty. The reader cannot tell whether the moves of the first round
    // add to that line, so it lets a chain of one round pass as well.
    let (puzzle, placed) = board(&["R . . R", "  =    ", "R . . R"]);
    let direct = Contradiction::Rule {
        violation: Violation::Quota {
            line: ROW,
            hand: R,
            count: 3,
        },
    };
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    accept(verify_reason(
        &puzzle,
        &placed,
        &actions,
        &what_if(&reason, |_, _, chain, contradiction| {
            chain.clear();
            *contradiction = direct;
        }),
    ));
}

#[test]
fn a_chain_on_a_board_that_the_assumption_alone_breaks_has_one_round() {
    // The first row holds its four papers, and the fifth one is assumed in
    // (0, 0). The sign under (0, 1) brings a sixth, and the contradiction
    // counts all of them.
    let (puzzle, placed) = board(&[". . . P P . P P", "  =            ", ". P . . . . . ."]);
    let copy = |round| {
        link(
            round,
            put(0, 1, P),
            Reason::Sign {
                edge: down(0, 1),
                sign: Sign::Same,
                from: cell(1, 1),
                hand: P,
            },
        )
    };
    let quota = |count| Contradiction::Rule {
        violation: Violation::Quota {
            line: ROW,
            hand: P,
            count,
        },
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: P,
        chain: vec![copy(1)],
        contradiction: quota(6),
    };
    let actions = [put(0, 0, R)];
    let check = |reason: &Reason| verify_reason(&puzzle, &placed, &actions, reason);
    accept(check(&reason));
    // Without the move, the row holds five papers.
    let direct = what_if(&reason, |_, _, chain, contradiction| {
        chain.clear();
        *contradiction = quota(5);
    });
    accept(check(&direct));
    refuse(
        check(&what_if(&reason, |_, _, _, contradiction| {
            *contradiction = quota(5)
        })),
        "does not end in the stated break of a rule",
    );
    refuse(
        check(&what_if(&reason, |_, _, chain, _| chain.clear())),
        "does not end in the stated break of a rule",
    );

    // The solver looks at the board after the first round, so the chain
    // cannot go on from there.
    let late = what_if(&reason, |_, _, chain, _| chain[0] = copy(2));
    refuse(check(&late), "a rule is broken before round 2");
    let longer = what_if(&reason, |_, _, chain, _| {
        chain.push(link(
            2,
            put(0, 2, R),
            Reason::Pair {
                line: ROW,
                cells: [cell(0, 0), cell(0, 1)],
                hand: P,
            },
        ));
    });
    refuse(check(&longer), "a rule is broken before round 2");

    // Three equal hands with the assumed one are a contradiction that
    // needs no move, so there is no chain to them.
    let (puzzle, placed) = board(&[". P P . . . . .", "  =            ", ". P . . . . . ."]);
    let triple = Contradiction::Rule {
        violation: Violation::Triple {
            line: ROW,
            start: 0,
            hand: P,
        },
    };
    let pair = link(
        1,
        put(0, 3, R),
        Reason::Pair {
            line: ROW,
            cells: [cell(0, 1), cell(0, 2)],
            hand: P,
        },
    );
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: P,
        chain: vec![pair],
        contradiction: triple,
    };
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "a rule is broken before round 1",
    );
    accept(verify_reason(
        &puzzle,
        &placed,
        &actions,
        &what_if(&reason, |_, _, chain, _| chain.clear()),
    ));
}

#[test]
fn a_what_if_that_breaks_a_sign_is_checked() {
    // Two rocks in a row force paper behind them, against the `=`.
    let (puzzle, placed) = board(&[".=.=. ."]);
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: R,
        chain: vec![
            link(
                1,
                put(0, 1, R),
                Reason::Sign {
                    edge: right(0, 0),
                    sign: Sign::Same,
                    from: cell(0, 0),
                    hand: R,
                },
            ),
            link(
                2,
                put(0, 2, P),
                Reason::Pair {
                    line: ROW,
                    cells: [cell(0, 0), cell(0, 1)],
                    hand: R,
                },
            ),
        ],
        contradiction: Contradiction::Rule {
            violation: Violation::Sign { edge: right(0, 1) },
        },
    };
    let actions = [put(0, 0, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &what_if(&reason, |_, _, _, contradiction| {
                *contradiction = Contradiction::Rule {
                    violation: Violation::Sign { edge: right(0, 0) },
                }
            }),
        ),
        "does not end in the stated break of a rule",
    );
}

#[test]
fn a_move_of_a_chain_may_leave_other_actions_of_its_reason_out() {
    // Rock in (0, 1) makes a pair that forces paper on both sides. The
    // contradiction rests on one of the two cells only.
    let (puzzle, placed) = board(&[". . R . . .", "", ". . . P . .", "", ". . . P . ."]);
    let pair = Reason::Pair {
        line: ROW,
        cells: [cell(0, 1), cell(0, 2)],
        hand: R,
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 1),
        assumed: R,
        chain: vec![link(1, put(0, 3, P), pair.clone())],
        contradiction: Contradiction::Rule {
            violation: Violation::Triple {
                line: Line::Col(3),
                start: 0,
                hand: P,
            },
        },
    };
    let actions = [put(0, 1, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    // Both actions of the instance, in the order of their positions; the
    // first of them is not needed.
    let both = what_if(&reason, |_, _, chain, _| {
        chain.insert(0, link(1, put(0, 0, P), pair.clone()));
    });
    refuse(
        verify_reason(&puzzle, &placed, &actions, &both),
        "the contradiction does not rest on the move paper in (0, 0) of round 1",
    );
    // As the reason of a step, the pair needs both of its actions.
    let mut with_rock = placed.clone();
    with_rock.set(cell(0, 1), Some(R));
    refuse(
        verify_reason(&puzzle, &with_rock, &[put(0, 3, P)], &pair),
        "paper in (0, 0) follows from the reason and is missing",
    );
}

#[test]
fn a_last_one_in_a_chain_rests_on_every_placed_cell_of_its_line() {
    // Rock in (0, 1) puts paper under it through the `x`. The second row,
    // which lacks one rock, then cannot take it in (1, 4): three papers
    // would stand in front. Paper in (1, 4) is the third in its column.
    let (puzzle, placed) = board(&[
        ". . . . . .",
        "  x        ",
        "R . . . . R",
        "           ",
        ". . . . P .",
        "           ",
        ". . . . P .",
    ]);
    let last = Reason::LastOne {
        line: Line::Row(1),
        hand: R,
        cells: vec![cell(1, 0), cell(1, 5)],
        blocked: vec![blocked(1, 4, triple(1, 1, P))],
        free: vec![cell(1, 2), cell(1, 3)],
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 1),
        assumed: R,
        chain: vec![
            link(
                1,
                put(1, 1, P),
                Reason::Sign {
                    edge: down(0, 1),
                    sign: Sign::Differ,
                    from: cell(0, 1),
                    hand: R,
                },
            ),
            link(2, put(1, 4, P), last.clone()),
        ],
        contradiction: Contradiction::Rule {
            violation: Violation::Triple {
                line: Line::Col(4),
                start: 1,
                hand: P,
            },
        },
    };
    let actions = [put(0, 1, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));

    // Without the paper in (1, 1) the line looks different: the reason
    // does not hold a round earlier.
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &what_if(&reason, |_, _, chain, _| chain[1].round = 1),
        ),
        "round 1, paper in (1, 4): the empty cell (1, 1) is neither blocked nor free",
    );
    refuse(
        verify_reason(
            &puzzle,
            &placed,
            &actions,
            &what_if(&reason, |_, _, chain, _| {
                chain.remove(0);
            }),
        ),
        "round 2, paper in (1, 4): the empty cell (1, 1) is neither blocked nor free",
    );

    // The paper in (1, 0) is a premise although no witness names it: every
    // placed cell of the line counts, because the list of the free cells
    // depends on all of them.
    let (puzzle, placed) = board(&[
        ". . . . . .",
        "x          ",
        ". R . .=. R",
        "           ",
        ". . . P . .",
        "           ",
        ". . . P . .",
    ]);
    let equal = Witness::Sign { edge: right(1, 3) };
    let last = Reason::LastOne {
        line: Line::Row(1),
        hand: R,
        cells: vec![cell(1, 1), cell(1, 5)],
        blocked: vec![blocked(1, 3, equal), blocked(1, 4, equal)],
        free: vec![cell(1, 2)],
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: R,
        chain: vec![
            link(
                1,
                put(1, 0, P),
                Reason::Sign {
                    edge: down(0, 0),
                    sign: Sign::Differ,
                    from: cell(0, 0),
                    hand: R,
                },
            ),
            link(2, put(1, 3, P), last),
        ],
        contradiction: Contradiction::Rule {
            violation: Violation::Triple {
                line: Line::Col(3),
                start: 1,
                hand: P,
            },
        },
    };
    let actions = [put(0, 0, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    let without = what_if(&reason, |_, _, chain, _| {
        chain.remove(0);
        chain[0].round = 1;
    });
    refuse(
        verify_reason(&puzzle, &placed, &actions, &without),
        "round 1, paper in (1, 3): the empty cell (1, 0) is neither blocked nor free",
    );
}

/// A board on which rock in (1, 5) is copied into (0, 5) and fills the
/// second row with rocks, whose empty cells take paper. The first row
/// then lacks two rocks, and its `=` cannot take them: (0, 2) to (0, 4)
/// would be papers, the last of which the `=` under it has put there. So
/// (0, 1) is paper, and rock as well, by the `x` over the paper of (1, 1).
fn last_pair_into_conflict() -> (Puzzle, Grid, Reason) {
    let (puzzle, placed) = board(&[".=. . . . .", "  x     = =", "R . . R P ."]);
    let copy = |col, hand| Reason::Sign {
        edge: down(0, col),
        sign: Sign::Same,
        from: cell(1, col),
        hand,
    };
    let full = Reason::QuotaFull {
        line: Line::Row(1),
        hand: R,
        cells: vec![cell(1, 0), cell(1, 3), cell(1, 5)],
    };
    let cross = Reason::Sign {
        edge: down(0, 1),
        sign: Sign::Differ,
        from: cell(1, 1),
        hand: P,
    };
    let last_pair = Reason::LastPair {
        line: ROW,
        edge: right(0, 0),
        hand: R,
        cells: vec![cell(0, 5)],
        witness: triple(0, 2, P),
    };
    let reason = Reason::WhatIf {
        cell: cell(1, 5),
        assumed: R,
        chain: vec![
            link(1, put(0, 4, P), copy(4, P)),
            link(1, put(0, 5, R), copy(5, R)),
            link(1, put(1, 1, P), full.clone()),
            link(1, put(1, 2, P), full),
            link(2, put(0, 1, R), cross),
            link(2, put(0, 0, P), last_pair.clone()),
            link(2, put(0, 1, P), last_pair),
        ],
        contradiction: Contradiction::Conflict { cell: cell(0, 1) },
    };
    (puzzle, placed, reason)
}

#[test]
fn a_last_pair_in_a_chain_rests_on_the_placed_cells_of_its_witness() {
    let (puzzle, placed, reason) = last_pair_into_conflict();
    let actions = [put(1, 5, P)];
    let check = |reason: &Reason| verify_reason(&puzzle, &placed, &actions, reason);
    // The chain of the solver leaves out what the conflict does not rest
    // on: the paper of (1, 2) and the paper of (0, 0).
    refuse(
        check(&reason),
        "the contradiction does not rest on the move paper in (1, 2) of round 1",
    );
    let reason = what_if(&reason, |_, _, chain, _| {
        chain.remove(5);
        chain.remove(3);
    });
    accept(check(&reason));
    // The paper of (0, 4) is in the chain for the witness alone: the last
    // pair relies on the placed cells among the three that it shows.
    // Without that paper the three cells would be papers all the same,
    // so the shorter chain is a proof as well, though not the one that
    // shows a reader every hand that the reason names.
    let without = what_if(&reason, |_, _, chain, _| {
        chain.remove(0);
    });
    accept(check(&without));
    // The witness has to be the first flaw of the line with the rocks.
    let wrong = what_if(&reason, |_, _, chain, _| {
        let Reason::LastPair { witness, .. } = &mut chain[4].reason else {
            panic!("the last move is the one of the last pair");
        };
        *witness = triple(0, 1, P);
    });
    refuse(check(&wrong), "round 2, paper in (0, 1)");
    // The rock that the row holds has to be there when the pair is read.
    let early = what_if(&reason, |_, _, chain, _| chain[4].round = 1);
    refuse(check(&early), "not sorted by its rounds");
    let early = what_if(&reason, |_, _, chain, _| {
        let last = chain.remove(4);
        chain.insert(3, Implication { round: 1, ..last });
    });
    refuse(
        check(&early),
        "round 1, paper in (0, 1): the cell (0, 5) is empty and does not hold rock",
    );
}

#[test]
fn the_length_of_a_chain_is_the_number_of_its_deductions() {
    // The chain of the last pair with all that its reasons give: seven
    // moves in five deductions, since the full row and the last pair fill
    // two cells each. The reader of a reason refuses the two moves that
    // the conflict does not rest on, so the step is checked without them:
    // five moves, five deductions.
    let (puzzle, placed, reason) = last_pair_into_conflict();
    let needed = what_if(&reason, |_, _, chain, _| {
        chain.remove(5);
        chain.remove(3);
    });
    let step = |technique, reason: &Reason| Step {
        technique,
        actions: vec![put(1, 5, P)],
        reason: reason.clone(),
    };
    let limits = |short_chain, long_chain| LogicConfig {
        short_chain,
        long_chain,
        ..LogicConfig::default()
    };
    let (short, long) = (Technique::WhatIfShort, Technique::WhatIfLong);
    accept(verify_step(
        &puzzle,
        &placed,
        &step(long, &needed),
        &limits(4, Some(12)),
    ));
    accept(verify_step(
        &puzzle,
        &placed,
        &step(short, &needed),
        &limits(5, Some(12)),
    ));
    refuse(
        verify_step(&puzzle, &placed, &step(long, &needed), &limits(4, Some(4))),
        "the chain has 5 deductions, more than the 4",
    );
    // Without a limit it may have any length.
    accept(verify_step(
        &puzzle,
        &placed,
        &step(long, &needed),
        &limits(4, None),
    ));
    refuse(
        verify_step(&puzzle, &placed, &step(short, &needed), &limits(4, None)),
        "its reason is one of what-if-long",
    );

    // Three rocks in a row behind a paper: the `=` next to the paper gives
    // two of them in one deduction, and the `=` under (0, 3) the third.
    // Three moves, two deductions.
    let (puzzle, placed) = board(&[". .=. . R .", "      =    ", ". . . R . ."]);
    let capped = Reason::EqualPairCapped {
        line: ROW,
        edge: right(0, 1),
        cap: cell(0, 0),
        hand: P,
    };
    let copy = Reason::Sign {
        edge: down(0, 3),
        sign: Sign::Same,
        from: cell(1, 3),
        hand: R,
    };
    let reason = Reason::WhatIf {
        cell: cell(0, 0),
        assumed: P,
        chain: vec![
            link(1, put(0, 3, R), copy),
            link(1, put(0, 1, R), capped.clone()),
            link(1, put(0, 2, R), capped),
        ],
        contradiction: Contradiction::Rule {
            violation: Violation::Triple {
                line: ROW,
                start: 1,
                hand: R,
            },
        },
    };
    let step = |technique| Step {
        technique,
        actions: vec![put(0, 0, R)],
        reason: reason.clone(),
    };
    accept(verify_step(
        &puzzle,
        &placed,
        &step(short),
        &limits(2, Some(12)),
    ));
    refuse(
        verify_step(&puzzle, &placed, &step(long), &limits(2, Some(12))),
        "its reason is one of what-if-short",
    );
    accept(verify_step(
        &puzzle,
        &placed,
        &step(long),
        &limits(1, Some(2)),
    ));
    for technique in [short, long] {
        refuse(
            verify_step(&puzzle, &placed, &step(technique), &limits(1, Some(1))),
            "the chain has 2 deductions, more than the 1",
        );
    }
    // The moves of a deduction stand together: with the sign between the
    // two rocks of the pair the chain is out of order.
    let apart = what_if(&reason, |_, _, chain, _| chain.swap(0, 1));
    refuse(
        verify_reason(&puzzle, &placed, &[put(0, 0, R)], &apart),
        "round 1, rock in (0, 3): the move is not in the order",
    );
}

#[test]
fn a_step_names_the_technique_of_its_reason_and_keeps_the_configuration() {
    let config = LogicConfig::default();
    let (puzzle, placed) = board(&[". R R . . ."]);
    let step = Step {
        technique: Technique::Pair,
        actions: vec![put(0, 0, P), put(0, 3, P)],
        reason: Reason::Pair {
            line: ROW,
            cells: [cell(0, 1), cell(0, 2)],
            hand: R,
        },
    };
    accept(verify_step(&puzzle, &placed, &step, &config));
    for technique in Technique::LADDER {
        if technique != Technique::Pair {
            let renamed = Step {
                technique,
                ..step.clone()
            };
            refuse(
                verify_step(&puzzle, &placed, &renamed, &config),
                "its reason is one of pair",
            );
        }
    }
    let incomplete = Step {
        actions: vec![put(0, 0, P)],
        ..step
    };
    refuse(
        verify_step(&puzzle, &placed, &incomplete, &config),
        "is missing",
    );

    // The length of a chain decides between the two kinds of what-if.
    let (puzzle, placed, reason) = two_ways_into_one_cell();
    let what_if = |technique| Step {
        technique,
        actions: vec![put(0, 0, P)],
        reason: reason.clone(),
    };
    let limits = |short_chain, long_chain| LogicConfig {
        short_chain,
        long_chain,
        ..config
    };
    let (short, long) = (Technique::WhatIfShort, Technique::WhatIfLong);
    accept(verify_step(
        &puzzle,
        &placed,
        &what_if(short),
        &limits(4, Some(12)),
    ));
    refuse(
        verify_step(&puzzle, &placed, &what_if(long), &limits(4, Some(12))),
        "its reason is one of what-if-short",
    );
    accept(verify_step(
        &puzzle,
        &placed,
        &what_if(long),
        &limits(3, Some(4)),
    ));
    refuse(
        verify_step(&puzzle, &placed, &what_if(short), &limits(3, Some(4))),
        "its reason is one of what-if-long",
    );
    for technique in [short, long] {
        refuse(
            verify_step(&puzzle, &placed, &what_if(technique), &limits(2, Some(3))),
            "the chain has 4 deductions, more than the 3",
        );
    }
    // A solver that stops below the tier of a technique does not use it.
    let up_to = |max_tier| LogicConfig { max_tier, ..config };
    accept(verify_step(
        &puzzle,
        &placed,
        &what_if(short),
        &up_to(Difficulty::Master),
    ));
    refuse(
        verify_step(
            &puzzle,
            &placed,
            &what_if(short),
            &up_to(Difficulty::Expert),
        ),
        "the technique what-if-short is master, above the tier expert",
    );

    // A line with more completions than a step may list.
    let (puzzle, placed) = board(&["R R . . . ."]);
    let step = Step {
        technique: Technique::LineEnumeration,
        actions: vec![put(0, 2, P), put(0, 5, P)],
        reason: Reason::LineEnumeration {
            line: ROW,
            total: 2,
            completions: vec![vec![R, R, P, R, P, P], vec![R, R, P, P, R, P]],
        },
    };
    accept(verify_step(&puzzle, &placed, &step, &config));
    let one = LogicConfig {
        max_completions: 1,
        ..config
    };
    refuse(
        verify_step(&puzzle, &placed, &step, &one),
        "lists 2 completions, more than the 1",
    );
    refuse(
        verify_step(&puzzle, &placed, &step, &up_to(Difficulty::Medium)),
        "the technique line-enumeration is hard, above the tier medium",
    );

    // A `last-pair` is medium and a `group-count` is hard.
    let (puzzle, placed) = board(&[".=. . . P R"]);
    let step = Step {
        technique: Technique::LastPair,
        actions: vec![put(0, 0, P), put(0, 1, P)],
        reason: Reason::LastPair {
            line: ROW,
            edge: right(0, 0),
            hand: R,
            cells: vec![cell(0, 5)],
            witness: triple(0, 2, P),
        },
    };
    accept(verify_step(
        &puzzle,
        &placed,
        &step,
        &up_to(Difficulty::Medium),
    ));
    refuse(
        verify_step(&puzzle, &placed, &step, &up_to(Difficulty::Easy)),
        "the technique last-pair is medium, above the tier easy",
    );
    let renamed = Step {
        technique: Technique::LastOne,
        ..step
    };
    refuse(
        verify_step(&puzzle, &placed, &renamed, &config),
        "its reason is one of last-pair",
    );
    let (puzzle, placed) = board(&["P .x. P . . . ."]);
    let step = Step {
        technique: Technique::GroupCount,
        actions: vec![put(0, 7, R)],
        reason: groups(P, &[cell(0, 0), cell(0, 3)], &[right(0, 1)], &[], &[4]),
    };
    accept(verify_step(
        &puzzle,
        &placed,
        &step,
        &up_to(Difficulty::Hard),
    ));
    refuse(
        verify_step(&puzzle, &placed, &step, &up_to(Difficulty::Medium)),
        "the technique group-count is hard, above the tier medium",
    );
    let renamed = Step {
        technique: Technique::CrossPairCount,
        ..step
    };
    refuse(
        verify_step(&puzzle, &placed, &renamed, &config),
        "its reason is one of group-count",
    );
}

#[test]
fn the_reader_refuses_what_it_does_not_know() {
    let (puzzle, placed) = board(&[". R R . . ."]);
    let reason = Reason::Pair {
        line: ROW,
        cells: [cell(0, 1), cell(0, 2)],
        hand: R,
    };
    let actions = [put(0, 0, P), put(0, 3, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    refuse(
        verify_reason(&puzzle, &Grid::new(4), &actions, &reason),
        "differ in size",
    );
    let three: Puzzle = "hands=3\n+-------------+\n| . R R . . . |\n|             |\n\
                         | . . . . . . |\n|             |\n| . . . . . . |\n|             |\n\
                         | . . . . . . |\n|             |\n| . . . . . . |\n|             |\n\
                         | . . . . . . |\n+-------------+"
        .parse()
        .unwrap();
    refuse(
        verify_reason(&three, three.givens(), &actions, &reason),
        "no reason of the three-hand game",
    );
    let reason = Reason::LastPlace {
        line: ROW,
        hand: P,
        cells: vec![],
        blocked: vec![],
    };
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "one of the three-hand game",
    );
}
