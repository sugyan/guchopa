//! The reader for the three-hand game is tested with certificates that are
//! written by hand: for every kind one that holds, and copies of it that are
//! wrong in a single detail. Every refusal is checked for its cause.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::{Line, Signs};

use super::*;
use crate::logic::step::Difficulty;
use crate::logic::three::testing::{cell, down, excluded, linked, place, quota, right};
use crate::logic::verify::{verify_step, verify_step_with_marks};
use crate::testing::THREE;

/// A board with its marks, as a reader gets it.
struct Board {
    puzzle: Puzzle,
    marks: Marks,
}

/// The board that `text` draws, without the line that names the hands. The
/// givens are the placed cells.
fn board(text: &str) -> Board {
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
    fn read(&self, actions: &[Action], reason: &Reason) -> Result<(), String> {
        verify_reason(self.known(), actions, reason)
    }
}

#[track_caller]
fn refused(result: Result<(), String>, cause: &str) {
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
         | . . . . . . . . . |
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
