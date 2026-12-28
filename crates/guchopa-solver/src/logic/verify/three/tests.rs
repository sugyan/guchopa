//! The reader for the three-hand game is tested with certificates that are
//! written by hand: for every kind one that holds, and copies of it that are
//! wrong in a single detail. Every refusal is checked for its cause.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::{Line, Signs};

use super::*;
use crate::logic::step::Difficulty;
use crate::logic::step::UnitStatus::{Dead, Kept, Refuted};
use crate::logic::three::testing::{
    cell, down, eliminate, excluded, linked, place, quota, right, unit,
};
use crate::logic::verify::{verify_step, verify_step_with_marks};
use crate::testing::THREE;

/// A board with its marks, as a reader gets it.
pub(super) struct Board {
    pub(super) puzzle: Puzzle,
    marks: Marks,
}

/// The board that `text` draws, without the line that names the hands. The
/// givens are the placed cells.
pub(super) fn board(text: &str) -> Board {
    let puzzle: Puzzle = format!("hands=3\n{text}")
        .parse()
        .expect("the text draws a board");
    let marks = Marks::new(puzzle.size());
    Board { puzzle, marks }
}

impl Board {
    fn known(&self) -> Known<'_> {
        Known::new(&self.puzzle, self.puzzle.givens(), &self.marks).unwrap()
    }

    /// Checks that `why` is accepted against `hand` in the cell, with the
    /// given reach.
    #[track_caller]
    fn accept(&self, (row, col): (u8, u8), hand: Hand, why: &Exclusion, reach: usize) {
        let read = self.known().rules_out(cell(row, col), hand, why);
        assert_eq!(read, Ok(reach), "{why:?}");
        assert_eq!(why.reach(), reach);
    }

    /// Checks that `why` is refused against `hand` in the cell for a reason
    /// that contains `cause`.
    #[track_caller]
    fn refuse(&self, (row, col): (u8, u8), hand: Hand, why: &Exclusion, cause: &str) {
        match self.known().rules_out(cell(row, col), hand, why) {
            Ok(_) => panic!("a wrong certificate is accepted: {why:?}; expected: {cause}"),
            Err(error) => assert!(error.contains(cause), "refused for another cause: {error}"),
        }
    }

    /// Reads `reason` with `actions`.
    pub(super) fn read(&self, actions: &[Action], reason: &Reason) -> Result<(), String> {
        verify_reason(self.known(), actions, reason)
    }
}

/// Checks that a reader has refused something for a reason that contains
/// `cause`.
#[track_caller]
pub(super) fn refused(result: Result<(), String>, cause: &str) {
    match result {
        Ok(()) => panic!("a wrong certificate is accepted; expected: {cause}"),
        Err(error) => assert!(error.contains(cause), "refused for another cause: {error}"),
    }
}

#[test]
fn a_mark_is_checked() {
    let mut board = board(
        "+-------------+
         | R . . . . . |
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
         +-------------+",
    );
    board.marks.insert(cell(0, 1), P);
    board.marks.insert(cell(0, 0), P);
    board.accept((0, 1), P, &Exclusion::Noted, 0);
    board.refuse((0, 1), S, &Exclusion::Noted, "no earlier step");
    board.refuse((1, 1), P, &Exclusion::Noted, "no earlier step");
    board.refuse((0, 0), P, &Exclusion::Noted, "(0, 0) is not empty");
    board.refuse((6, 0), P, &Exclusion::Noted, "(6, 0) is not on the board");
}

#[test]
fn a_full_quota_is_checked() {
    let board = board(
        "+-------------+
         | . . R . R S |
         |             |
         | P . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let (row, col) = (Line::Row(0), Line::Col(0));
    board.accept((0, 0), R, &quota(row, &[2, 4]), 0);
    board.accept((0, 3), R, &quota(row, &[2, 4]), 0);
    board.refuse((1, 1), R, &quota(row, &[2, 4]), "(1, 1) does not lie in");
    board.refuse(
        (0, 0),
        R,
        &quota(row, &[2]),
        "in 2 cells, and the reason lists 1",
    );
    board.refuse((0, 0), R, &quota(row, &[4, 2]), "not in the order");
    board.refuse(
        (0, 0),
        R,
        &quota(row, &[2, 4, 5]),
        "holds scissors, not rock",
    );
    board.refuse(
        (0, 0),
        R,
        &quota(row, &[2, 3]),
        "is empty and does not hold rock",
    );
    board.refuse((0, 0), P, &quota(row, &[2, 4]), "holds rock, not paper");
    // One paper is one short.
    board.refuse(
        (0, 0),
        P,
        &quota(col, &[1]),
        "the hand 1 times, and its quota is 2",
    );
    board.refuse(
        (0, 0),
        P,
        &quota(row, &[]),
        "the hand 0 times, and its quota is 2",
    );
    board.refuse(
        (0, 0),
        R,
        &quota(Line::Row(6), &[2, 4]),
        "not a line of the board",
    );
}

#[test]
fn three_in_a_row_are_checked() {
    let board = board(
        "+-------------------+
         | . R R . R . . . . |
         |                   |
         | R . . . . . . . . |
         |                   |
         | R . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         +-------------------+",
    );
    let triple = |a, b| Exclusion::Triple { cells: [a, b] };
    board.accept((0, 0), R, &triple(cell(0, 1), cell(0, 2)), 0);
    board.accept((0, 3), R, &triple(cell(0, 1), cell(0, 2)), 0);
    board.accept((0, 3), R, &triple(cell(0, 2), cell(0, 4)), 0);
    board.accept((0, 0), R, &triple(cell(1, 0), cell(2, 0)), 0);
    board.accept((3, 0), R, &triple(cell(1, 0), cell(2, 0)), 0);
    let no_row = "make no three in a row";
    board.refuse((0, 0), R, &triple(cell(0, 2), cell(0, 1)), no_row);
    board.refuse((0, 3), R, &triple(cell(0, 1), cell(0, 4)), no_row);
    board.refuse((0, 0), R, &triple(cell(0, 1), cell(1, 0)), no_row);
    board.refuse((1, 1), R, &triple(cell(0, 1), cell(1, 0)), no_row);
    board.refuse((4, 0), R, &triple(cell(1, 0), cell(2, 0)), no_row);
    board.refuse((0, 0), R, &triple(cell(0, 1), cell(0, 1)), no_row);
    board.refuse(
        (0, 0),
        P,
        &triple(cell(0, 1), cell(0, 2)),
        "holds rock, not paper",
    );
    board.refuse((0, 5), R, &triple(cell(0, 4), cell(0, 6)), "is empty");
    board.refuse(
        (0, 5),
        R,
        &triple(cell(0, 4), cell(0, 9)),
        "not on the board",
    );
}

#[test]
fn a_differ_is_checked() {
    let board = board(
        "+-------------+
         | .xR=. . . . |
         |     x       |
         | . . . . . . |
         | x           |
         | P . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let differ = |edge| Exclusion::Differ { edge };
    board.accept((0, 0), R, &differ(right(0, 0)), 0);
    board.accept((1, 0), P, &differ(down(1, 0)), 0);
    board.refuse((0, 0), P, &differ(right(0, 0)), "holds rock, not paper");
    board.refuse(
        (0, 2),
        R,
        &differ(right(0, 1)),
        "does not carry the sign differ",
    );
    board.refuse((0, 2), R, &differ(down(0, 2)), "is empty and does not hold");
    board.refuse((0, 2), R, &differ(right(0, 0)), "is not an end of the edge");
    board.refuse(
        (0, 0),
        R,
        &differ(down(5, 0)),
        "the edge is not on the board",
    );
}

#[test]
fn a_pair_without_room_is_checked() {
    let board = board(
        "+-------------+
         | R .=. . . . |
         |   =         |
         | . . .>. S . |
         |             |
         | . . . .=P . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let short = |edge: Edge, line: Line, positions: &[u8]| Exclusion::PairQuota {
        edge,
        line,
        cells: positions.iter().map(|&pos| line.cell(pos)).collect(),
    };
    let (row, edge) = (Line::Row(0), right(0, 1));
    board.accept((0, 1), R, &short(edge, row, &[0]), 1);
    board.accept((0, 2), R, &short(edge, row, &[0]), 1);
    board.refuse(
        (0, 3),
        R,
        &short(edge, row, &[0]),
        "is not an end of the edge",
    );
    board.refuse(
        (0, 1),
        R,
        &short(edge, row, &[]),
        "in 1 cells, and the reason lists 0",
    );
    board.refuse(
        (0, 1),
        P,
        &short(edge, row, &[]),
        "does not lack exactly one of its 2",
    );
    // The pair downwards has nothing to do with the row.
    let other = short(down(0, 1), row, &[0]);
    board.refuse((0, 1), R, &other, "is not the line of the edge");
    let bare = short(down(0, 1), Line::Col(1), &[]);
    board.refuse((0, 1), R, &bare, "does not lack exactly one of its 2");
    // Another sign, and an `=` with a placed end.
    let wins = short(right(1, 2), Line::Row(1), &[4]);
    board.refuse((1, 2), S, &wins, "does not carry the sign same");
    let half = short(right(2, 3), Line::Row(2), &[4]);
    board.refuse((2, 3), P, &half, "(2, 4) is not empty");
}

#[test]
fn a_capped_pair_is_checked() {
    let board = board(
        "+-------------------+
         | . . . R . . . . . |
         |                   |
         | . . P .=. P . . . |
         |                   |
         | . . . R . . . . . |
         |                   |
         | S . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         | =                 |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | S . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         +-------------------+",
    );
    let capped = |edge, cap| Exclusion::PairCapped { edge, cap };
    let edge = right(1, 3);
    for col in [3, 4] {
        board.accept((1, col), P, &capped(edge, cell(1, 2)), 1);
        board.accept((1, col), P, &capped(edge, cell(1, 5)), 1);
    }
    board.accept((4, 0), S, &capped(down(4, 0), cell(3, 0)), 1);
    board.refuse(
        (1, 3),
        R,
        &capped(edge, cell(1, 2)),
        "holds paper, not rock",
    );
    // Next to one of the two, but not in their line.
    board.refuse(
        (1, 3),
        R,
        &capped(edge, cell(0, 3)),
        "(0, 3) is not next to the pair",
    );
    board.refuse(
        (1, 3),
        P,
        &capped(edge, cell(1, 1)),
        "(1, 1) is not next to the pair",
    );
    board.refuse(
        (1, 3),
        P,
        &capped(edge, cell(1, 4)),
        "(1, 4) is not next to the pair",
    );
    board.refuse(
        (4, 0),
        S,
        &capped(down(4, 0), cell(6, 0)),
        "is empty and does not hold",
    );
    // Further behind the pair, as (1, 1) is further before the other one.
    board.refuse(
        (4, 0),
        S,
        &capped(down(4, 0), cell(7, 0)),
        "(7, 0) is not next to the pair",
    );
    board.refuse(
        (1, 3),
        P,
        &capped(right(1, 4), cell(1, 5)),
        "is not an end of the edge",
    );
}

#[test]
fn a_link_is_checked_down_to_what_it_rests_on() {
    // Paper beats rock: over the `<` rock on the left asks for paper on the
    // right, which the third column has twice.
    let board = board(
        "+-------------+
         | .=.<. .x. . |
         |             |
         | . . P . . . |
         |             |
         | . . . . . . |
         |             |
         | . . P . . . |
         |             |
         | . . .=S . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let full = quota(Line::Col(2), &[1, 3]);
    let near = linked(right(0, 1), cell(0, 2), P, full.clone());
    let far = linked(right(0, 0), cell(0, 1), R, near.clone());
    board.accept((0, 1), R, &near, 1);
    board.accept((0, 0), R, &far, 2);
    // From the other end the same sign asks for scissors.
    let back = linked(right(0, 1), cell(0, 1), S, Exclusion::Noted);
    board.refuse((0, 2), R, &back, "scissors in (0, 1): no earlier step");
    let back = linked(right(0, 1), cell(0, 1), P, Exclusion::Noted);
    board.refuse(
        (0, 2),
        R,
        &back,
        "the sign asks for scissors in (0, 1), not paper",
    );

    board.refuse(
        (0, 1),
        P,
        &near,
        "the sign asks for scissors in (0, 2), not paper",
    );
    let astray = linked(right(0, 1), cell(0, 0), P, full.clone());
    board.refuse(
        (0, 1),
        R,
        &astray,
        "(0, 0) is not the other end of the edge",
    );
    let differ = linked(right(0, 3), cell(0, 4), R, Exclusion::Noted);
    board.refuse(
        (0, 3),
        R,
        &differ,
        "the sign differ on the edge (0, 3)-(0, 4) leaves two hands",
    );
    let bare = linked(right(0, 2), cell(0, 3), R, Exclusion::Noted);
    board.refuse((0, 2), R, &bare, "carries no sign");
    let placed = linked(right(4, 2), cell(4, 3), P, Exclusion::Noted);
    board.refuse((4, 2), P, &placed, "(4, 3) is not empty");
    // What is wrong at the end of the path counts.
    let short = quota(Line::Col(2), &[1]);
    let near = linked(right(0, 1), cell(0, 2), P, short);
    let far = linked(right(0, 0), cell(0, 1), R, near);
    board.refuse(
        (0, 0),
        R,
        &far,
        "rock in (0, 1): paper in (0, 2): the line holds paper in 2",
    );
}

#[test]
fn a_sign_is_checked() {
    let board = board(
        "+-------------+
         | R<. .>P . . |
         | x           |
         | . . . . S=. |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let reason = |edge, sign, from, hand| Reason::Sign {
        edge,
        sign,
        from,
        hand,
    };
    let (less, more) = (Sign::SecondWins, Sign::FirstWins);
    let first = reason(right(0, 0), less, cell(0, 0), R);
    assert_eq!(board.read(&[place(0, 1, P)], &first), Ok(()));
    let second = reason(right(0, 2), more, cell(0, 3), P);
    assert_eq!(board.read(&[place(0, 2, S)], &second), Ok(()));
    let same = reason(right(1, 4), Sign::Same, cell(1, 4), S);
    assert_eq!(board.read(&[place(1, 5, S)], &same), Ok(()));

    refused(
        board.read(&[place(0, 1, S)], &first),
        "scissors in (0, 1) does not follow",
    );
    refused(
        board.read(&[place(1, 0, P)], &first),
        "paper in (1, 0) does not follow",
    );
    refused(
        board.read(&[], &first),
        "paper in (0, 1) follows from the reason and is missing",
    );
    let twice = [place(0, 1, P); 2];
    refused(board.read(&twice, &first), "not listed once each");
    let ruled_out = Action::Eliminate {
        cell: cell(0, 1),
        hand: R,
    };
    refused(
        board.read(&[ruled_out], &first),
        "no rock in (0, 1) does not follow",
    );

    let actions = [place(0, 1, P)];
    let wrong = [
        (
            reason(right(0, 0), less, cell(0, 0), P),
            "holds rock, not paper",
        ),
        (
            reason(right(0, 0), more, cell(0, 0), R),
            "does not carry the sign first-wins",
        ),
        (
            reason(right(0, 0), less, cell(0, 1), R),
            "is empty and does not hold",
        ),
        (
            reason(right(0, 0), less, cell(1, 0), R),
            "is not an end of the edge",
        ),
        (
            reason(right(0, 1), less, cell(0, 1), R),
            "does not carry the sign second-wins",
        ),
        (
            reason(right(0, 5), less, cell(0, 5), R),
            "the edge is not on the board",
        ),
    ];
    for (reason, cause) in wrong {
        refused(board.read(&actions, &reason), cause);
    }
    let differ = reason(down(0, 0), Sign::Differ, cell(0, 0), R);
    refused(board.read(&[place(1, 0, P)], &differ), "leaves two hands");
}

/// A board on which the first cell of the first row is left with paper, for
/// a reason of its own and one through a path of one sign or two.
const LAST_HAND: &str = "+-------------+
     | .=. S . . S |
     |   =         |
     | . . . . . . |
     |             |
     | . R . . . . |
     |             |
     | . . . . . . |
     |             |
     | R . . . . . |
     |             |
     | R . . . . . |
     +-------------+";

#[test]
fn a_last_hand_is_checked() {
    let board = board(LAST_HAND);
    let full = quota(Line::Row(0), &[2, 5]);
    let rocks = quota(Line::Col(0), &[4, 5]);
    let rock = |why| excluded(0, 0, R, why);
    let scissors = |why| excluded(0, 0, S, why);
    let reason = |hand, first, second| Reason::LastHand {
        cell: cell(0, 0),
        hand,
        excluded: [first, second],
    };
    let actions = [place(0, 0, P)];
    let right_one = reason(P, rock(rocks.clone()), scissors(full.clone()));
    assert_eq!(board.read(&actions, &right_one), Ok(()));

    refused(board.read(&[place(0, 0, S)], &right_one), "does not follow");
    refused(board.read(&[place(0, 1, P)], &right_one), "does not follow");
    refused(board.read(&[], &right_one), "is missing");
    let wrong = [
        // The two entries exchanged, one of them twice, and one of another
        // cell.
        (
            reason(P, scissors(full.clone()), rock(rocks.clone())),
            "rules out scissors in (0, 0) where rock in (0, 0) is due",
        ),
        (
            reason(P, rock(rocks.clone()), rock(rocks.clone())),
            "rules out rock in (0, 0) where scissors in (0, 0) is due",
        ),
        (
            reason(P, excluded(1, 0, R, rocks.clone()), scissors(full.clone())),
            "rules out rock in (1, 0) where rock in (0, 0) is due",
        ),
        // A certificate that is no mark, and two that fit the other hand.
        (
            reason(P, rock(Exclusion::Noted), scissors(full.clone())),
            "the certificate against rock in (0, 0) fails: no earlier step",
        ),
        (
            reason(P, rock(full.clone()), scissors(rocks.clone())),
            "holds scissors, not rock",
        ),
        // Another hand is not left.
        (
            reason(S, rock(rocks.clone()), scissors(full.clone())),
            "rules out scissors in (0, 0) where paper in (0, 0) is due",
        ),
    ];
    for (reason, cause) in wrong {
        refused(board.read(&actions, &reason), cause);
    }
    let elsewhere = Reason::LastHand {
        cell: cell(0, 2),
        hand: P,
        excluded: [rock(rocks), scissors(full)],
    };
    refused(board.read(&actions, &elsewhere), "(0, 2) is not empty");
}

#[test]
fn the_reach_of_the_certificates_decides_the_technique() {
    let mut board = board(LAST_HAND);
    board.marks.insert(cell(0, 1), R);
    board.marks.insert(cell(1, 1), R);
    let step = |technique, why| Step {
        technique,
        actions: vec![place(0, 0, P)],
        reason: Reason::LastHand {
            cell: cell(0, 0),
            hand: P,
            excluded: [
                excluded(0, 0, R, why),
                excluded(0, 0, S, quota(Line::Row(0), &[2, 5])),
            ],
        },
    };
    let near = linked(right(0, 0), cell(0, 1), R, Exclusion::Noted);
    let far = linked(down(0, 1), cell(1, 1), R, Exclusion::Noted);
    let far = linked(right(0, 0), cell(0, 1), R, far);
    let forms = [
        (Technique::LastHand, quota(Line::Col(0), &[4, 5])),
        (Technique::LinkedLastHand, near),
        (Technique::ChainedLastHand, far),
    ];
    let config = LogicConfig::default();
    let read = |step: &Step, config: &LogicConfig| {
        verify_step_with_marks(
            &board.puzzle,
            board.puzzle.givens(),
            &board.marks,
            step,
            config,
        )
    };
    for (technique, why) in &forms {
        for (named, _) in &forms {
            let step = step(*named, why.clone());
            if named == technique {
                assert_eq!(read(&step, &config), Ok(()));
            } else {
                refused(
                    read(&step, &config),
                    &format!("its reason is one of {technique}"),
                );
            }
        }
        // A solver that stops below the tier of the technique cannot have
        // found the step.
        let step = step(*technique, why.clone());
        for max_tier in Difficulty::ALL {
            let config = LogicConfig { max_tier, ..config };
            if technique.difficulty() <= max_tier {
                assert_eq!(read(&step, &config), Ok(()));
            } else {
                refused(read(&step, &config), "above the tier");
            }
        }
    }
    let sign = step(Technique::Sign, forms[0].1.clone());
    refused(read(&sign, &config), "its reason is one of last-hand");
    // Without the marks the two longer forms rest on nothing.
    let bare = |step: &Step| verify_step(&board.puzzle, board.puzzle.givens(), step, &config);
    assert_eq!(bare(&step(forms[0].0, forms[0].1.clone())), Ok(()));
    refused(
        bare(&step(forms[1].0, forms[1].1.clone())),
        "no earlier step",
    );
    refused(
        bare(&step(forms[2].0, forms[2].1.clone())),
        "no earlier step",
    );
}

#[test]
fn a_last_place_is_checked() {
    // Row 5 needs one rock more, and columns 3 and 4 are full of it.
    let board = board(
        "+-------------+
         | . . R . . . |
         |             |
         | . . R . . . |
         |             |
         | . . . R . . |
         |             |
         | . . . R . . |
         |             |
         | R P . . . S |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let row = Line::Row(4);
    let third = || excluded(4, 2, R, quota(Line::Col(2), &[0, 1]));
    let fourth = || excluded(4, 3, R, quota(Line::Col(3), &[2, 3]));
    let reason = |hand, positions: &[u8], blocked| Reason::LastPlace {
        line: row,
        hand,
        cells: positions.iter().map(|&pos| row.cell(pos)).collect(),
        blocked,
    };
    let actions = [place(4, 4, R)];
    let right_one = reason(R, &[0], vec![third(), fourth()]);
    assert_eq!(board.read(&actions, &right_one), Ok(()));
    refused(board.read(&[place(4, 4, P)], &right_one), "does not follow");
    refused(board.read(&[place(4, 3, R)], &right_one), "does not follow");
    refused(board.read(&[], &right_one), "is missing");

    let mut stranger = third();
    stranger.hand = S;
    let wrong = [
        (
            reason(R, &[0], vec![fourth()]),
            "1 times and has 2 cells left for it, which is not its quota of 2",
        ),
        (reason(R, &[0], vec![fourth(), third()]), "not in the order"),
        (reason(R, &[0], vec![third(), third()]), "not in the order"),
        (
            reason(R, &[], vec![third(), fourth()]),
            "in 1 cells, and the reason lists 0",
        ),
        (
            reason(P, &[1], vec![third(), fourth()]),
            "is about rock, not paper",
        ),
        (
            reason(R, &[0], vec![stranger, fourth()]),
            "is about scissors, not rock",
        ),
        (
            reason(R, &[0], vec![excluded(4, 2, R, Exclusion::Noted), fourth()]),
            "no earlier step",
        ),
        (
            reason(
                R,
                &[0],
                vec![excluded(3, 2, R, quota(Line::Col(2), &[0, 1])), fourth()],
            ),
            "(3, 2) does not lie in",
        ),
        (
            reason(R, &[0], vec![excluded(4, 1, R, quota(row, &[0])), third()]),
            "(4, 1) is not empty",
        ),
    ];
    for (reason, cause) in wrong {
        refused(board.read(&actions, &reason), cause);
    }

    // A line that needs the hand no more, and one where two cells take it.
    let full = Reason::LastPlace {
        line: Line::Col(2),
        hand: R,
        cells: vec![cell(0, 2), cell(1, 2)],
        blocked: vec![],
    };
    refused(board.read(&[], &full), "needs no more of them");
    let two = |blocked| Reason::LastPlace {
        line: Line::Row(4),
        hand: S,
        cells: vec![cell(4, 5)],
        blocked,
    };
    refused(board.read(&[], &two(vec![])), "has 3 cells left for it");
}

#[test]
fn the_actions_of_a_last_place_have_an_order() {
    let mut board = board(
        "+-------------+
         | . . P . P . |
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
         +-------------+",
    );
    board.marks.insert(cell(0, 0), S);
    board.marks.insert(cell(0, 3), S);
    let reason = Reason::LastPlace {
        line: Line::Row(0),
        hand: S,
        cells: vec![],
        blocked: vec![
            excluded(0, 0, S, Exclusion::Noted),
            excluded(0, 3, S, Exclusion::Noted),
        ],
    };
    let (first, second) = (place(0, 1, S), place(0, 5, S));
    assert_eq!(board.read(&[first, second], &reason), Ok(()));
    refused(board.read(&[second, first], &reason), "in their order");
    refused(board.read(&[first], &reason), "scissors in (0, 5) follows");
    refused(
        board.read(&[first, second, second], &reason),
        "listed once each",
    );
}

/// A board on which `line-count` and `hand-fit` have something to say about
/// the scissors of the fourth row, which has none so far: they are in the
/// three tied cells or in the two before them. The last column is full of
/// scissors.
const SCISSORS: &str = "+-------------+
     | . . . . . S |
     |             |
     | . . . . . . |
     |             |
     | . . . . . S |
     |             |
     | .=. .=.<. . |
     |             |
     | . . . . . . |
     |             |
     | . . . . . . |
     +-------------+";

/// The units of that row in a reason about scissors, with the status of the
/// second state of the second unit.
fn units_of_scissors(middle: UnitStatus) -> Vec<Unit> {
    let full = excluded(3, 5, S, quota(Line::Col(5), &[0, 2]));
    vec![
        unit(
            [cell(3, 0), cell(3, 1)],
            [([R, R], 0, Kept), ([P, P], 0, Kept), ([S, S], 2, Kept)],
        ),
        unit(
            [cell(3, 2), cell(3, 3), cell(3, 4)],
            [
                ([R, R, P], 0, Kept),
                ([P, P, S], 1, middle),
                ([S, S, R], 2, Kept),
            ],
        ),
        unit(
            [cell(3, 5)],
            [([R], 0, Kept), ([P], 0, Kept), ([S], 1, Dead(full))],
        ),
    ]
}

/// A change to a reason that makes it wrong, with the cause for which the
/// reader refuses the changed one.
pub(super) type Wrong<'a> = (&'a dyn Fn(&mut Reason), &'a str);

/// Reads a copy of `right` with each of the changes in `wrong`.
#[track_caller]
pub(super) fn refuse_each(board: &Board, actions: &[Action], right: &Reason, wrong: &[Wrong<'_>]) {
    for (spoil, cause) in wrong {
        let mut copy = right.clone();
        spoil(&mut copy);
        assert_ne!(copy, *right, "{cause}");
        refused(board.read(actions, &copy), cause);
    }
}

/// The number, the cells and the units of a reason that counts a hand.
fn counted(reason: &mut Reason) -> (&mut u8, &mut Vec<Cell>, &mut Vec<Unit>) {
    match reason {
        Reason::LineCount {
            need, cells, units, ..
        }
        | Reason::HandFit {
            need, cells, units, ..
        } => (need, cells, units),
        reason => panic!("{reason:?} counts no hand"),
    }
}

#[test]
fn a_line_count_is_checked() {
    // The three tied cells have a rock in every state, which is the last
    // one of the row.
    let board = board(
        "+-------------+
         | R .<.<. . . |
         |             |
         | . . . . P . |
         |             |
         | . . . . . . |
         |             |
         | . . . . P . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let line = Line::Row(0);
    let papers = excluded(0, 4, P, quota(Line::Col(4), &[1, 3]));
    let right_one = Reason::LineCount {
        line,
        hand: R,
        need: 1,
        cells: vec![cell(0, 0)],
        units: vec![
            unit(
                [cell(0, 1), cell(0, 2), cell(0, 3)],
                [
                    ([R, P, S], 1, Kept),
                    ([P, S, R], 1, Kept),
                    ([S, R, P], 1, Kept),
                ],
            ),
            unit(
                [cell(0, 4)],
                [([R], 1, Refuted), ([P], 0, Dead(papers)), ([S], 0, Kept)],
            ),
            unit(
                [cell(0, 5)],
                [([R], 1, Refuted), ([P], 0, Kept), ([S], 0, Kept)],
            ),
        ],
    };
    // One state is left for the first of the two cells and two for the
    // other one.
    let actions = [place(0, 4, S), eliminate(0, 5, R)];
    assert_eq!(board.read(&actions, &right_one), Ok(()));
    refused(
        board.read(&actions[..1], &right_one),
        "no rock in (0, 5) follows from the reason and is missing",
    );
    let more = [actions[0], actions[1], eliminate(0, 5, P)];
    refused(
        board.read(&more, &right_one),
        "no paper in (0, 5) does not follow",
    );
    refused(
        board.read(&[actions[1], actions[0]], &right_one),
        "in their order",
    );

    let status = |unit: usize, state: usize, status: UnitStatus| {
        move |reason: &mut Reason| {
            counted(reason).2[unit].states[state].status = status.clone();
        }
    };
    let dead = |cell, hand| Dead(excluded(0, cell, hand, Exclusion::Noted));
    refuse_each(
        &board,
        &actions,
        &right_one,
        &[
            (
                &|reason| *counted(reason).0 = 2,
                "the line needs rock 1 times more, not 2",
            ),
            (&|reason| *counted(reason).0 = 0, "not 0"),
            (
                &|reason| counted(reason).1.clear(),
                "in 1 cells, and the reason lists 0",
            ),
            // The units are the ones of the line, with what the signs make
            // of them.
            (
                &|reason| {
                    counted(reason).2.pop();
                },
                "the line has 3 units, and the reason lists 2",
            ),
            (
                &|reason| counted(reason).2.swap(1, 2),
                "the cells of the unit 1 are not its cells",
            ),
            (
                &|reason| counted(reason).2[0].states[1].hands = vec![P, S, P],
                "state 1 of the unit 0: the signs ask for PSR, not PSP",
            ),
            (
                &|reason| counted(reason).2[0].states[1].count = 2,
                "state 1 of the unit 0: it holds rock 1 times, not 2",
            ),
            (
                &|reason| counted(reason).2[2].states.swap(1, 2),
                "the signs ask for P, not S",
            ),
            // What the reason says of a state is what the counts say.
            (&status(1, 0, Kept), "state 0 of the unit 1 is refuted"),
            (
                &status(2, 1, Refuted),
                "state 1 of the unit 2 is not refuted",
            ),
            (
                &status(0, 0, Refuted),
                "state 0 of the unit 0 is not refuted",
            ),
            // A dead state has a certificate against one of its own hands.
            (
                &status(1, 1, dead(4, P)),
                "state 1 of the unit 1: the certificate against paper in (0, 4) fails",
            ),
            (
                &status(2, 1, dead(5, P)),
                "the certificate against paper in (0, 5) fails: no earlier step",
            ),
            (
                &status(1, 1, dead(4, R)),
                "it does not put rock into (0, 4)",
            ),
            (
                &status(1, 1, dead(5, P)),
                "it does not put paper into (0, 5)",
            ),
        ],
    );
    // A copy without the certificate is another valid reason, from which
    // less follows.
    let mut less = right_one.clone();
    status(1, 1, Kept)(&mut less);
    let both = [eliminate(0, 4, R), eliminate(0, 5, R)];
    assert_eq!(board.read(&both, &less), Ok(()));
    refused(
        board.read(&actions, &less),
        "scissors in (0, 4) does not follow",
    );

    // The hand is one that the line still needs, and the line has an empty
    // cell.
    let mut other = right_one.clone();
    if let Reason::LineCount { hand, .. } = &mut other {
        *hand = P;
    }
    refused(board.read(&actions, &other), "holds rock, not paper");
    let full = Reason::LineCount {
        line: Line::Col(4),
        hand: P,
        need: 0,
        cells: vec![cell(1, 4), cell(3, 4)],
        units: vec![],
    };
    refused(board.read(&[], &full), "needs no more of them");
}

#[test]
fn a_line_count_from_which_nothing_follows_is_refused() {
    let mut board = board(SCISSORS);
    // The count says nothing about the scissors of the row.
    let reason = |units| Reason::LineCount {
        line: Line::Row(3),
        hand: S,
        need: 2,
        cells: vec![],
        units,
    };
    refused(
        board.read(&[], &reason(units_of_scissors(Kept))),
        "nothing follows from the reason",
    );
    refused(
        board.read(&[], &reason(units_of_scissors(Refuted))),
        "state 1 of the unit 1 is not refuted",
    );
    // Without scissors in the pair and in the first of the three cells the
    // row falls short in every state that is left.
    for hand in [cell(3, 0), cell(3, 2)] {
        board.marks.insert(hand, S);
    }
    let mut units = units_of_scissors(Refuted);
    for (index, first) in [(0, cell(3, 0)), (1, cell(3, 2))] {
        let entry = excluded(3, first.col, S, Exclusion::Noted);
        units[index].states[2].status = Dead(entry);
    }
    for unit in &mut units {
        for state in &mut unit.states[..2] {
            state.status = Refuted;
        }
    }
    refused(
        board.read(&[], &reason(units.clone())),
        "no state is left for the unit 0",
    );
    // Such a unit is not one whose states are all dead.
    board.marks.insert(cell(3, 0), R);
    board.marks.insert(cell(3, 0), P);
    for (state, hand) in [(0, R), (1, P)] {
        units[0].states[state].status = Dead(excluded(3, 0, hand, Exclusion::Noted));
    }
    refused(
        board.read(&[], &reason(units)),
        "every state of the unit 0 is dead",
    );
}

#[test]
fn a_hand_fit_is_checked() {
    let board = board(SCISSORS);
    let pair = vec![cell(3, 0), cell(3, 1)];
    let tied = vec![cell(3, 2), cell(3, 3)];
    let right_one = Reason::HandFit {
        line: Line::Row(3),
        hand: S,
        need: 2,
        cells: vec![],
        units: units_of_scissors(Refuted),
        fits: vec![pair.clone(), tied.clone()],
    };
    let actions = [eliminate(3, 2, P), eliminate(3, 3, P), eliminate(3, 4, S)];
    assert_eq!(board.read(&actions, &right_one), Ok(()));
    refused(
        board.read(&actions[1..], &right_one),
        "no paper in (3, 2) follows",
    );

    fn fits(reason: &mut Reason) -> &mut Vec<Vec<Cell>> {
        match reason {
            Reason::HandFit { fits, .. } => fits,
            reason => panic!("{reason:?} has no fits"),
        }
    }
    refuse_each(
        &board,
        &actions,
        &right_one,
        &[
            (&|reason| *counted(reason).0 = 1, "2 times more, not 1"),
            (
                &|reason| counted(reason).1.push(cell(3, 5)),
                "is empty and does not hold scissors",
            ),
            (
                &|reason| {
                    fits(reason).remove(1);
                },
                "the fit (3, 2) (3, 3) is missing",
            ),
            (
                &|reason| fits(reason).clear(),
                "the fit (3, 0) (3, 1) is missing",
            ),
            (
                &|reason| fits(reason).swap(0, 1),
                "the fits are not the 2 of the line, once each and in their order",
            ),
            (
                &|reason| fits(reason).push(vec![cell(3, 0), cell(3, 4)]),
                "the fits are not the 2 of the line",
            ),
            (
                &|reason| fits(reason)[0].reverse(),
                "the fit (3, 0) (3, 1) is missing",
            ),
            (
                &|reason| counted(reason).2[1].states[1].status = Kept,
                "state 1 of the unit 1 is refuted",
            ),
            (
                &|reason| counted(reason).2[0].states[0].status = Refuted,
                "state 0 of the unit 0 is not refuted",
            ),
        ],
    );
}

#[test]
fn a_fit_with_three_in_a_row_or_none_at_all_is_refused() {
    // The row needs two scissors beside the first one. Its last four cells
    // take none and the two that are left lie next to it.
    let mut board = board(
        "+-------------------+
         | S . . . . . R . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         +-------------------+",
    );
    let single = |col: u8, open: bool| {
        let entry = excluded(0, col, S, Exclusion::Noted);
        let last = if open { Kept } else { Dead(entry) };
        let states = [([R], 0, Kept), ([P], 0, Kept), ([S], 1, last)];
        unit([cell(0, col)], states)
    };
    let reason = |open: [u8; 3], fits| Reason::HandFit {
        line: Line::Row(0),
        hand: S,
        need: 2,
        cells: vec![cell(0, 0)],
        units: [1, 2, 3, 4, 5, 7, 8]
            .map(|col| single(col, open.contains(&col)))
            .to_vec(),
        fits,
    };
    for col in [4, 5, 7, 8] {
        board.marks.insert(cell(0, col), S);
    }
    let pairs = [[1, 2], [1, 3], [2, 3]].map(|cols| cols.map(|col| cell(0, col)).to_vec());
    let [three, first, last] = pairs;
    let fits = vec![first.clone(), last.clone()];
    // Both of the fits hold the third cell.
    let mut right_one = reason([1, 2, 3], fits);
    for state in 0..2 {
        counted(&mut right_one).2[2].states[state].status = Refuted;
    }
    assert_eq!(board.read(&[place(0, 3, S)], &right_one), Ok(()));
    let wrong = reason([1, 2, 3], vec![three, first, last]);
    refused(
        board.read(&[], &wrong),
        "the fits are not the 2 of the line",
    );
    board.marks.insert(cell(0, 3), S);
    refused(
        board.read(&[], &reason([1, 2, 0], vec![])),
        "the line has no fit for scissors",
    );
}

#[test]
fn a_line_fit_is_checked() {
    // The `=` puts scissors into the fifth cell. The pair is rock or paper,
    // and the two cells behind it are the other one of the two.
    let board = board(
        "+-------------+
         | .=. . . .=S |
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
         +-------------+",
    );
    let line = Line::Row(0);
    let short = |col| {
        let why = Exclusion::PairQuota {
            edge: right(0, 0),
            line,
            cells: vec![cell(0, 5)],
        };
        excluded(0, col, S, why)
    };
    let right_one = Reason::LineFit {
        line,
        total: 2,
        completions: vec![vec![R, R, P, P, S, S], vec![P, P, R, R, S, S]],
        excluded: vec![short(0), short(1)],
    };
    let actions = [eliminate(0, 2, S), eliminate(0, 3, S), place(0, 4, S)];
    assert_eq!(board.read(&actions, &right_one), Ok(()));
    refused(
        board.read(&actions[..2], &right_one),
        "scissors in (0, 4) follows from the reason and is missing",
    );
    refused(
        board.read(&[actions[0], actions[1], place(0, 4, R)], &right_one),
        "rock in (0, 4) does not follow",
    );

    /// The total, the completions and the excluded hands.
    fn parts(reason: &mut Reason) -> (&mut u16, &mut Vec<Vec<Hand>>, &mut Vec<Excluded>) {
        match reason {
            Reason::LineFit {
                total,
                completions,
                excluded,
                ..
            } => (total, completions, excluded),
            reason => panic!("{reason:?} has no completions"),
        }
    }
    refuse_each(
        &board,
        &actions,
        &right_one,
        &[
            (&|reason| *parts(reason).0 = 3, "2 completions, not 3"),
            (
                &|reason| {
                    parts(reason).1.pop();
                    *parts(reason).0 = 1;
                },
                "the completion PPRRSS of the line is missing",
            ),
            (
                &|reason| parts(reason).1.swap(0, 1),
                "the completions are not the 2 of the line, once each and in their order",
            ),
            (
                &|reason| parts(reason).1.push(vec![S, S, R, R, P, P]),
                "the completions are not the 2 of the line",
            ),
            (
                &|reason| parts(reason).2.swap(0, 1),
                "not in the order of the cells and the hands",
            ),
            (
                &|reason| {
                    let entry = parts(reason).2[1].clone();
                    parts(reason).2.push(entry);
                },
                "not in the order of the cells and the hands",
            ),
            (
                &|reason| parts(reason).2[0].why = Exclusion::Noted,
                "the certificate against scissors in (0, 0) fails: no earlier step",
            ),
            (
                &|reason| parts(reason).2[0].cell = cell(1, 0),
                "(1, 0) does not lie in",
            ),
        ],
    );
    // One of the two exclusions is enough for the same completions. The
    // cell of the other one would then lose the hand by an action.
    let mut less = right_one.clone();
    parts(&mut less).2.remove(0);
    refused(
        board.read(&actions, &less),
        "no scissors in (0, 0) follows from the reason and is missing",
    );
    let more = [&[eliminate(0, 0, S)], actions.as_slice()].concat();
    assert_eq!(board.read(&more, &less), Ok(()));

    // A line that is full already, one whose completions say nothing new,
    // and one without a completion.
    let board = self::board(
        "+-------------+
         | R R P P S S |
         |             |
         | .=. . . S S |
         |             |
         | R R .=. S P |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let line_fit = |line, completions: Vec<Vec<Hand>>, excluded| Reason::LineFit {
        line,
        total: u16::try_from(completions.len()).unwrap(),
        completions,
        excluded,
    };
    let full = line_fit(Line::Row(0), vec![vec![R, R, P, P, S, S]], vec![]);
    refused(board.read(&[], &full), "nothing follows from the reason");
    let scissors = quota(Line::Row(1), &[4, 5]);
    let listed = [0, 1, 2, 3].map(|col| excluded(1, col, S, scissors.clone()));
    let ways = vec![vec![R, R, P, P, S, S], vec![P, P, R, R, S, S]];
    let known = line_fit(Line::Row(1), ways, listed.to_vec());
    refused(board.read(&[], &known), "nothing follows from the reason");
    let none = line_fit(Line::Row(2), vec![], vec![]);
    refused(board.read(&[], &none), "the line has no completion");
}

#[test]
fn a_solver_has_limits_on_the_lists_of_a_reason() {
    let read = |board: &Board, step: &Step, max_completions, max_fits| {
        let config = LogicConfig {
            max_completions,
            max_long_completions: 0,
            max_fits,
            ..LogicConfig::default()
        };
        verify_step(&board.puzzle, board.puzzle.givens(), step, &config)
    };
    let board = board(SCISSORS);
    let fit = Step {
        technique: Technique::HandFit,
        actions: vec![eliminate(3, 2, P), eliminate(3, 3, P), eliminate(3, 4, S)],
        reason: Reason::HandFit {
            line: Line::Row(3),
            hand: S,
            need: 2,
            cells: vec![],
            units: units_of_scissors(Refuted),
            fits: vec![vec![cell(3, 0), cell(3, 1)], vec![cell(3, 2), cell(3, 3)]],
        },
    };
    assert_eq!(read(&board, &fit, 0, 2), Ok(()));
    refused(
        read(&board, &fit, 9, 1),
        "the reason lists 2 fits, more than the 1 that a step may list",
    );
    let mut named = fit.clone();
    named.technique = Technique::LineCount;
    refused(read(&board, &named, 3, 3), "its reason is one of hand-fit");

    let board = self::board(
        "+-------------+
         | R R . . . S |
         |             |
         | . . P . . . |
         |             |
         | . . P . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
    );
    let row = Line::Row(0);
    let rock = |col| excluded(0, col, R, quota(row, &[0, 1]));
    let line = Step {
        technique: Technique::LineFit,
        actions: vec![place(0, 2, S), place(0, 3, P), place(0, 4, P)],
        reason: Reason::LineFit {
            line: row,
            total: 1,
            completions: vec![vec![R, R, S, P, P, S]],
            excluded: vec![
                rock(2),
                excluded(0, 2, P, quota(Line::Col(2), &[1, 2])),
                rock(3),
                rock(4),
            ],
        },
    };
    assert_eq!(read(&board, &line, 1, 0), Ok(()));
    refused(
        read(&board, &line, 0, 9),
        "the reason lists 1 completions, more than the 0 that a step may list",
    );
    let hard = LogicConfig {
        max_tier: Difficulty::Medium,
        ..LogicConfig::default()
    };
    let capped = verify_step(&board.puzzle, board.puzzle.givens(), &line, &hard);
    refused(capped, "above the tier");
}

#[test]
fn the_number_of_completions_tells_the_technique_of_a_step() {
    // The two scissors stand at the end of the row, and rock and paper in
    // any order before them.
    let board = board(
        "+-------------+
         | . . . . .=S |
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
         +-------------+",
    );
    let six_ways = |technique| Step {
        technique,
        actions: vec![
            eliminate(0, 0, S),
            eliminate(0, 1, S),
            eliminate(0, 2, S),
            eliminate(0, 3, S),
            place(0, 4, S),
        ],
        reason: Reason::LineFit {
            line: Line::Row(0),
            total: 6,
            completions: vec![
                vec![R, R, P, P, S, S],
                vec![R, P, R, P, S, S],
                vec![R, P, P, R, S, S],
                vec![P, R, R, P, S, S],
                vec![P, R, P, R, S, S],
                vec![P, P, R, R, S, S],
            ],
            excluded: vec![],
        },
    };
    let read = |technique, config: LogicConfig| {
        let step = six_ways(technique);
        verify_step(&board.puzzle, board.puzzle.givens(), &step, &config)
    };
    let within = |max_completions, max_long_completions| LogicConfig {
        max_completions,
        max_long_completions,
        ..LogicConfig::default()
    };
    let (short, long) = (Technique::LineFit, Technique::LongLineFit);
    for config in [LogicConfig::default(), within(5, 6), within(0, 255)] {
        assert_eq!(read(long, config), Ok(()));
        refused(read(short, config), "its reason is one of long-line-fit");
    }
    for config in [within(6, 6), within(6, 0), within(255, 255)] {
        assert_eq!(read(short, config), Ok(()));
        refused(read(long, config), "its reason is one of line-fit");
    }
    // The larger limit is the one that counts, whichever it is.
    for (config, most) in [(within(3, 5), 5), (within(5, 3), 5), (within(0, 0), 0)] {
        for technique in [short, long] {
            let too_long =
                format!("the reason lists 6 completions, more than the {most} that a step");
            refused(read(technique, config), &too_long);
        }
    }
    let hard = LogicConfig {
        max_tier: Difficulty::Hard,
        ..LogicConfig::default()
    };
    refused(
        read(long, hard),
        "the technique long-line-fit is expert, above the tier hard of the solver",
    );
}

#[test]
fn a_board_of_another_size_is_refused() {
    let puzzle = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).unwrap();
    let (small, large) = (Grid::new(6), Grid::new(9));
    assert!(Known::new(&puzzle, &small, &Marks::new(6)).is_ok());
    for (placed, marks) in [(&large, Marks::new(6)), (&small, Marks::new(9))] {
        let error = Known::new(&puzzle, placed, &marks).map(|_| ()).unwrap_err();
        assert!(error.contains("differ in size"), "{error}");
    }
}
