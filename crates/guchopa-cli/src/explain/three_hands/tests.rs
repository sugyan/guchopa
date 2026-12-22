//! The words for every kind of reason of the three-hand game.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::{Cell, Line};
use guchopa_solver::logic::{Contradiction, Excluded, Exclusion, Technique};

use super::*;
use crate::explain::step_line;
use crate::explain::testing::{empty, place, told_of};

#[test]
fn the_reasons_of_the_three_hand_game_are_told_in_short() {
    let board = format!("hands=3\n{}", empty(6));
    let noted = |row, col, hand| Excluded {
        cell: Cell::new(row, col),
        hand,
        why: Exclusion::Noted,
    };
    let step = Step {
        technique: Technique::LastHand,
        actions: vec![place(0, 3, S)],
        reason: Reason::LastHand {
            cell: Cell::new(0, 3),
            hand: S,
            excluded: [noted(0, 3, R), noted(0, 3, P)],
        },
    };
    assert_eq!(
        told_of(&board, step),
        [
            "last-hand (easy)",
            "Row 1, column 4 can hold neither rock nor paper.",
            "So row 1, column 4 is scissors.",
        ]
    );
    let last_place = |actions: Vec<Action>, blocked| Step {
        technique: Technique::LinkedLastPlace,
        actions,
        reason: Reason::LastPlace {
            line: Line::Col(1),
            hand: S,
            cells: vec![],
            blocked,
        },
    };
    assert_eq!(
        told_of(
            &board,
            last_place(vec![place(4, 1, S), place(5, 1, S)], vec![noted(0, 1, S)])
        ),
        [
            "linked-last-place (medium)",
            "In column 2, scissors has to go into 2 more cells, and only 2 of the empty \
             cells can hold it.",
            "So in column 2, rows 5 and 6 are scissors.",
        ]
    );
    assert_eq!(
        told_of(&board, last_place(vec![place(4, 1, S)], vec![]))[1],
        "In column 2, scissors has to go into 1 more cell, and only 1 of the empty cells \
         can hold it."
    );

    let ruled_out = |row, col, hand| Action::Eliminate {
        cell: Cell::new(row, col),
        hand,
    };
    let row = Line::Row(4);
    let count = Step {
        technique: Technique::LineCount,
        actions: vec![ruled_out(4, 2, P)],
        reason: Reason::LineCount {
            line: row,
            hand: P,
            need: 1,
            cells: vec![],
            units: vec![],
        },
    };
    assert_eq!(
        told_of(&board, count),
        [
            "line-count (hard)",
            "In row 5, paper has to go into exactly 1 more cell. Some of the ways to fill \
             the empty cells, with those that signs tie together filled as one, would put \
             it into more cells than that or into fewer.",
            "So row 5, column 3 is not paper.",
        ]
    );
    let cells = |cols: [u8; 2]| cols.map(|col| Cell::new(4, col)).to_vec();
    let fit = Step {
        technique: Technique::HandFit,
        actions: vec![
            ruled_out(4, 2, P),
            ruled_out(4, 3, P),
            ruled_out(4, 4, S),
            place(4, 5, S),
        ],
        reason: Reason::HandFit {
            line: row,
            hand: S,
            need: 2,
            cells: vec![],
            units: vec![],
            fits: vec![cells([0, 1]), cells([2, 3])],
        },
    };
    assert_eq!(
        told_of(&board, fit),
        [
            "hand-fit (hard)",
            "In row 5, scissors has to go into exactly 2 more cells, and only this choice \
             is left for it: columns 1 and 2, or columns 3 and 4.",
            "So in row 5, columns 3 and 4 are not paper and column 5 is not scissors and \
             column 6 is scissors.",
        ]
    );
    let line = Step {
        technique: Technique::LineFit,
        actions: vec![place(4, 0, R)],
        reason: Reason::LineFit {
            line: row,
            total: 2,
            completions: vec![vec![R, R, P, P, S, S], vec![R, P, P, S, S, R]],
            excluded: vec![],
        },
    };
    assert_eq!(
        told_of(&board, line)[1],
        "Row 5 can only be completed like this: R R P P S S, or R P P S S R."
    );
}

#[test]
fn a_what_if_of_the_three_hand_game_is_told_in_short() {
    let board = format!("hands=3\n{}", empty(6));
    let noted = |row, col, hand| Excluded {
        cell: Cell::new(row, col),
        hand,
        why: Exclusion::Noted,
    };
    let assumed = Action::Eliminate {
        cell: Cell::new(5, 0),
        hand: P,
    };
    let step = Step {
        technique: Technique::WhatIfShort,
        actions: vec![assumed],
        reason: Reason::WhatIf {
            cell: assumed.cell(),
            assumed: assumed.hand(),
            chain: vec![],
            contradiction: Contradiction::NoHand {
                cell: Cell::new(4, 1),
                excluded: [R, P, S].map(|hand| noted(4, 1, hand)),
            },
        },
    };
    assert_eq!(
        step_line(3, &step),
        "  3  what-if-short     r6c1!P  (chain of 1)"
    );
    assert_eq!(
        told_of(&board, step),
        [
            "what-if-short (expert), a chain of 1 deduction",
            "Row 6, column 1 cannot hold paper, as trying it out shows.",
            "So row 6, column 1 is not paper.",
        ]
    );
}
