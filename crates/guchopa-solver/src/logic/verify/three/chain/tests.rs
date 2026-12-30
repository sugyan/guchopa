//! What-ifs that are written by hand: one that holds for every kind of
//! contradiction, and copies of it that are wrong in a single detail.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::{Edge, Sign, Violation};

use super::*;
use crate::logic::LogicConfig;
use crate::logic::step::{Excluded, Exclusion, Step, Technique};
use crate::logic::three::testing::{cell, down, eliminate, excluded, linked, place, quota, right};
use crate::logic::verify::three::tests::{Board, board, refuse_each, refused};
use crate::logic::verify::verify_step;

/// The move of round `round` that puts `hand` into the cell in the given
/// row and column.
fn link(round: u16, (row, col): (u8, u8), hand: Hand, reason: &Reason) -> Implication {
    Implication {
        round,
        action: place(row, col, hand),
        reason: reason.clone(),
    }
}

/// The reason of a move that a sign forces from the cell `from`, which
/// holds `hand`.
fn sign(edge: Edge, sign: Sign, from: Cell, hand: Hand) -> Reason {
    Reason::Sign {
        edge,
        sign,
        from,
        hand,
    }
}

/// The chain and the contradiction of a what-if.
fn parts(reason: &mut Reason) -> (&mut Vec<Implication>, &mut Contradiction) {
    match reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => (chain, contradiction),
        reason => panic!("{reason:?} is no what-if"),
    }
}

/// The board and the what-if of a scissors in the first cell of the second
/// row: the cell next to it takes scissors from the sign and paper from its
/// column, in which the first cell cannot hold paper then.
fn conflict() -> (Board, Reason) {
    let board = board(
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
    );
    let scissors = quota(Line::Col(0), &[1, 3]);
    let papers = Reason::LastPlace {
        line: Line::Col(1),
        hand: P,
        cells: vec![],
        blocked: vec![excluded(
            0,
            1,
            P,
            linked(right(0, 0), cell(0, 0), S, scissors),
        )],
    };
    let same = sign(right(1, 0), Sign::Same, cell(1, 0), S);
    let reason = Reason::WhatIf {
        cell: cell(1, 0),
        assumed: S,
        chain: vec![link(1, (1, 1), S, &same), link(1, (1, 1), P, &papers)],
        contradiction: Contradiction::Conflict { cell: cell(1, 1) },
    };
    (board, reason)
}

#[test]
fn two_hands_for_a_cell_are_checked() {
    let (board, reason) = conflict();
    let actions = [eliminate(1, 0, S)];
    assert_eq!(board.read(&actions, &reason), Ok(()));
    refused(
        board.read(&[eliminate(1, 0, R)], &reason),
        "no rock in (1, 0) does not follow",
    );
    refused(board.read(&[], &reason), "no scissors in (1, 0) follows");
    refused(
        board.read(&[place(1, 0, S)], &reason),
        "scissors in (1, 0) does not follow",
    );
    let more = [actions[0], eliminate(1, 1, S)];
    refused(board.read(&more, &reason), "no scissors in (1, 1) does not");

    let two = "does not put two hands into (1, 1)";
    refuse_each(
        &board,
        &actions,
        &reason,
        &[
            (
                &|reason| {
                    if let Reason::WhatIf { assumed, .. } = reason {
                        *assumed = R;
                    }
                },
                "the cell (1, 0) holds rock, not scissors",
            ),
            (
                &|reason| {
                    if let Reason::WhatIf { cell, .. } = reason {
                        *cell = super::Cell::new(3, 0);
                    }
                },
                "the cell (3, 0) is not empty",
            ),
            (
                &|reason| {
                    parts(reason).0.remove(0);
                },
                two,
            ),
            (
                &|reason| {
                    parts(reason).0.pop();
                },
                two,
            ),
            (&|reason| parts(reason).0.clear(), two),
            (
                &|reason| *parts(reason).1 = Contradiction::Conflict { cell: cell(0, 1) },
                "does not put two hands into (0, 1)",
            ),
            (
                &|reason| {
                    let edge = right(1, 0);
                    *parts(reason).1 = Contradiction::Rule {
                        violation: Violation::Sign { edge },
                    };
                },
                "puts two hands into (1, 1), and the contradiction is another one",
            ),
            // The rounds and the order inside a round.
            (
                &|reason| parts(reason).0.swap(0, 1),
                "a move of round 1: it is not in the order",
            ),
            (
                &|reason| {
                    let twice = parts(reason).0[0].clone();
                    parts(reason).0.insert(0, twice);
                },
                "a move of round 1: it is not in the order",
            ),
            (
                &|reason| parts(reason).0[0].round = 0,
                "round 0 follows on round 0: the rounds start at 1",
            ),
            (
                &|reason| parts(reason).0[0].round = 2,
                "round 1 follows on round 2",
            ),
            (
                &|reason| {
                    let last = parts(reason).0[1].clone();
                    parts(reason).0.push(Implication { round: 2, ..last });
                },
                "the cell (1, 1) takes two hands, and the chain goes on",
            ),
            // What a move is and what it follows from.
            (
                &|reason| parts(reason).0[1].action = eliminate(1, 1, P),
                "it fills no cell",
            ),
            (
                &|reason| parts(reason).0[1].action = place(1, 1, R),
                "a move of round 1: rock in (1, 1) does not follow from its reason",
            ),
            (
                &|reason| parts(reason).0[1].action = place(0, 1, P),
                "paper in (0, 1) does not follow from its reason",
            ),
            (
                &|reason| {
                    let inner = reason.clone();
                    parts(reason).0[1].reason = inner;
                },
                "a chain has no move for such a reason",
            ),
        ],
    );
}

#[test]
fn a_cell_takes_two_hands_and_each_of_them_once() {
    // Three signs lead to the cell between them, and the hand in the first
    // cell of the row is the assumed one.
    let read = |beside: Hand, below: Hand| {
        let (beside_letter, below_letter) = (beside.letter(), below.letter());
        let board = self::board(&format!(
            "+-------------+
             | .=.={beside_letter} . . . |
             |   =         |
             | . {below_letter} . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             |             |
             | . . . . . . |
             +-------------+"
        ));
        let same = |edge, from, hand| sign(edge, Sign::Same, from, hand);
        let reason = Reason::WhatIf {
            cell: cell(0, 0),
            assumed: R,
            chain: vec![
                link(1, (0, 1), R, &same(right(0, 0), cell(0, 0), R)),
                link(1, (0, 1), beside, &same(right(0, 1), cell(0, 2), beside)),
                link(1, (0, 1), below, &same(down(0, 1), cell(1, 1), below)),
            ],
            contradiction: Contradiction::Conflict { cell: cell(0, 1) },
        };
        board.read(&[eliminate(0, 0, R)], &reason)
    };
    refused(read(P, S), "round 1 puts three hands into (0, 1)");
    refused(read(R, P), "round 1 puts rock into (0, 1) twice");
    refused(read(P, P), "round 1 puts paper into (0, 1) twice");
}

#[test]
fn a_broken_rule_is_checked() {
    // A rock in the last cell of the fourth row fills the row, so the
    // third column has one place left for a rock in the fifth row, which
    // gets another one from the sign.
    let board = board(
        "+-------------+
         | S . P>R<P . |
         |             |
         | P . P R>S . |
         |             |
         | .<. . . . . |
         |       =     |
         | R P .>. . . |
         | =         = |
         | R P . . . . |
         |             |
         | . R>S . . . |
         +-------------+",
    );
    let rocks = quota(Line::Row(3), &[0, 5]);
    let column = Reason::LastPlace {
        line: Line::Col(2),
        hand: R,
        cells: vec![],
        blocked: vec![excluded(3, 2, R, rocks)],
    };
    let same = sign(down(3, 5), Sign::Same, cell(3, 5), R);
    let too_many = |count| Contradiction::Rule {
        violation: Violation::Quota {
            line: Line::Row(4),
            hand: R,
            count,
        },
    };
    let reason = Reason::WhatIf {
        cell: cell(3, 5),
        assumed: R,
        chain: vec![link(1, (4, 5), R, &same), link(1, (4, 2), R, &column)],
        contradiction: too_many(3),
    };
    let actions = [eliminate(3, 5, R)];
    assert_eq!(board.read(&actions, &reason), Ok(()));
    // The reason of the second move gives a rock to a cell that the chain
    // does not need as well, and a chain may name such a move.
    let mut more = reason.clone();
    parts(&mut more).0.push(link(1, (2, 2), R, &column));
    refused(board.read(&actions, &more), "it is not in the order");
    parts(&mut more).0.swap(1, 2);
    assert_eq!(board.read(&actions, &more), Ok(()));

    let gone = "the chain does not end in the stated break of a rule";
    refuse_each(
        &board,
        &actions,
        &reason,
        &[
            (&|reason| *parts(reason).1 = too_many(2), gone),
            (&|reason| *parts(reason).1 = too_many(4), gone),
            (
                &|reason| {
                    parts(reason).0.pop();
                },
                gone,
            ),
            (
                &|reason| {
                    *parts(reason).1 = Contradiction::Rule {
                        violation: Violation::Sign { edge: down(3, 5) },
                    };
                },
                gone,
            ),
            (
                &|reason| *parts(reason).1 = Contradiction::Conflict { cell: cell(4, 5) },
                "does not put two hands into (4, 5)",
            ),
            (
                &|reason| {
                    if let Reason::LastPlace { blocked, .. } = &mut parts(reason).0[1].reason {
                        blocked.clear();
                    }
                },
                "a move of round 1: the line holds rock 0 times and has 3 cells left for it",
            ),
        ],
    );
}

#[test]
fn a_cell_without_a_hand_is_checked() {
    // The assumed paper is the second one of its column and of its row.
    let board = board(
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
    );
    let rocks = quota(Line::Row(4), &[3, 4]);
    let papers = quota(Line::Col(0), &[3, 5]);
    let below = |why| linked(down(4, 1), cell(5, 1), P, why);
    let row = quota(Line::Row(5), &[0, 2]);
    let reason = Reason::WhatIf {
        cell: cell(5, 0),
        assumed: P,
        chain: vec![],
        contradiction: Contradiction::NoHand {
            cell: cell(4, 1),
            excluded: [
                excluded(4, 1, R, rocks.clone()),
                excluded(4, 1, P, linked(right(4, 0), cell(4, 0), P, papers.clone())),
                excluded(4, 1, S, below(row.clone())),
            ],
        },
    };
    let actions = [eliminate(5, 0, P)];
    assert_eq!(board.read(&actions, &reason), Ok(()));

    fn entries(reason: &mut Reason) -> &mut [Excluded; 3] {
        match parts(reason).1 {
            Contradiction::NoHand { excluded, .. } => excluded,
            other => panic!("{other:?} leaves no cell without a hand"),
        }
    }
    // Its neighbour has no hand left either, but that takes a look through
    // two signs.
    let far = Contradiction::NoHand {
        cell: cell(4, 0),
        excluded: [
            excluded(4, 0, R, rocks),
            excluded(4, 0, P, papers),
            excluded(4, 0, S, linked(right(4, 0), cell(4, 1), S, below(row))),
        ],
    };
    refuse_each(
        &board,
        &actions,
        &reason,
        &[
            (
                &|reason| entries(reason).swap(0, 1),
                "rules out paper in (4, 1) where rock in (4, 1) is due",
            ),
            (
                &|reason| entries(reason)[2].cell = cell(4, 0),
                "rules out scissors in (4, 0) where scissors in (4, 1) is due",
            ),
            (
                &|reason| entries(reason)[0].why = Exclusion::Noted,
                "the certificate against rock in (4, 1) fails: no earlier step",
            ),
            (
                &|reason| *parts(reason).1 = far.clone(),
                "a certificate looks through 2 signs, more than a what-if may",
            ),
            (
                &|reason| {
                    let edge = right(5, 0);
                    *parts(reason).1 = Contradiction::Rule {
                        violation: Violation::Sign { edge },
                    };
                },
                "does not end in the stated break of a rule",
            ),
        ],
    );
    // Without the assumption nothing is wrong with the cell.
    let mut other = reason.clone();
    if let Reason::WhatIf { assumed, .. } = &mut other {
        *assumed = R;
    }
    refused(
        board.read(&[eliminate(5, 0, R)], &other),
        "the cell (5, 0) holds rock, not paper",
    );
}

#[test]
fn a_hand_without_a_place_is_checked() {
    // The fourth row lacks both of its papers. The assumed one takes the
    // place in its own column and, through the sign, the one in the second.
    let board = board(
        "+-------------+
         | .>. . . . P |
         |             |
         | . . R . P . |
         |     =   =   |
         | . . R=R P . |
         |       v     |
         | . . S S R . |
         | ^ = v       |
         | . . P . . . |
         |           ^ |
         | . . . .=. . |
         +-------------+",
    );
    let below = linked(down(3, 1), cell(4, 1), P, quota(Line::Row(4), &[2, 5]));
    let reason = Reason::WhatIf {
        cell: cell(4, 5),
        assumed: P,
        chain: vec![],
        contradiction: Contradiction::NoPlace {
            line: Line::Row(3),
            hand: P,
            cells: vec![],
            blocked: vec![
                excluded(3, 1, P, below),
                excluded(3, 5, P, quota(Line::Col(5), &[0, 4])),
            ],
        },
    };
    let actions = [eliminate(4, 5, P)];
    assert_eq!(board.read(&actions, &reason), Ok(()));

    fn told(reason: &mut Reason) -> (&mut Line, &mut Hand, &mut Vec<Cell>, &mut Vec<Excluded>) {
        match parts(reason).1 {
            Contradiction::NoPlace {
                line,
                hand,
                cells,
                blocked,
            } => (line, hand, cells, blocked),
            other => panic!("{other:?} leaves no hand without a place"),
        }
    }
    let enough = "the line holds paper 0 times and has 2 cells left for it, which is enough";
    refuse_each(
        &board,
        &actions,
        &reason,
        &[
            (
                &|reason| {
                    told(reason).3.remove(0);
                },
                enough,
            ),
            (
                &|reason| {
                    told(reason).3.pop();
                },
                enough,
            ),
            (
                &|reason| told(reason).3.swap(0, 1),
                "the blocked cells are not in the order",
            ),
            (
                &|reason| told(reason).3[1].why = Exclusion::Noted,
                "the certificate against paper in (3, 5) fails: no earlier step",
            ),
            (
                &|reason| told(reason).3[1].hand = R,
                "the entry of the cell (3, 5) is about rock, not paper",
            ),
            (
                &|reason| told(reason).2.push(cell(3, 0)),
                "the cell (3, 0) is empty and does not hold paper",
            ),
            (
                &|reason| *told(reason).0 = Line::Row(2),
                "in 1 cells, and the reason lists 0",
            ),
            (
                &|reason| {
                    *told(reason).1 = S;
                    *told(reason).2 = vec![cell(3, 2), cell(3, 3)];
                    told(reason).3.clear();
                },
                "the line holds scissors 2 times and needs no more of them",
            ),
        ],
    );
}

#[test]
fn a_line_that_is_short_by_two_does_not_need_every_blocked_cell() {
    // The first row lacks both of its papers and has two cells for them, one
    // tied to the other. The assumed paper takes the first of these away and
    // the second with it.
    let board = board(
        "+-------------+
         | R R S S .=. |
         |             |
         | . . . . P . |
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
    let full = quota(Line::Col(4), &[1, 3]);
    let entries = [
        excluded(0, 4, P, full.clone()),
        excluded(0, 5, P, linked(right(0, 4), cell(0, 4), P, full)),
    ];
    let read = |blocked: &[Excluded]| {
        let reason = Reason::WhatIf {
            cell: cell(3, 4),
            assumed: P,
            chain: vec![],
            contradiction: Contradiction::NoPlace {
                line: Line::Row(0),
                hand: P,
                cells: vec![],
                blocked: blocked.to_vec(),
            },
        };
        board.read(&[eliminate(3, 4, P)], &reason)
    };
    assert_eq!(read(&entries), Ok(()));
    assert_eq!(read(&entries[..1]), Ok(()));
    assert_eq!(read(&entries[1..]), Ok(()));
    refused(read(&[]), "has 2 cells left for it, which is enough");
}

/// A what-if of four moves in three rounds that leaves a cell without a
/// hand.
fn long() -> (Board, Step) {
    let board = board(
        "+-------------+
         | .>. . . . . |
         |             |
         | . . R .=. . |
         |     ^ v     |
         | . . P . .>. |
         |           v |
         | . . . . .>. |
         |         ^   |
         | . . P . . . |
         |   v     v   |
         | S . . R . . |
         +-------------+",
    );
    let wins = |edge, from, hand| sign(edge, Sign::FirstWins, from, hand);
    let loses = sign(down(3, 4), Sign::SecondWins, cell(3, 4), R);
    let pair = Exclusion::PairQuota {
        edge: right(1, 3),
        line: Line::Row(1),
        cells: vec![cell(1, 2)],
    };
    let beside = linked(right(1, 3), cell(1, 4), P, quota(Line::Col(4), &[2, 4]));
    let below = linked(down(1, 3), cell(2, 3), P, quota(Line::Row(2), &[2, 4]));
    let reason = Reason::WhatIf {
        cell: cell(3, 4),
        assumed: R,
        chain: vec![
            link(1, (3, 5), S, &wins(right(3, 4), cell(3, 4), R)),
            link(1, (4, 4), P, &loses),
            link(2, (2, 5), R, &wins(down(2, 5), cell(3, 5), S)),
            link(3, (2, 4), P, &wins(right(2, 4), cell(2, 5), R)),
        ],
        contradiction: Contradiction::NoHand {
            cell: cell(1, 3),
            excluded: [
                excluded(1, 3, R, pair),
                excluded(1, 3, P, beside),
                excluded(1, 3, S, below),
            ],
        },
    };
    let step = Step {
        technique: Technique::WhatIfLong,
        actions: vec![eliminate(3, 4, R)],
        reason,
    };
    (board, step)
}

#[test]
fn the_rounds_build_on_each_other() {
    let (board, step) = long();
    assert_eq!(board.read(&step.actions, &step.reason), Ok(()));
    refuse_each(
        &board,
        &step.actions,
        &step.reason,
        &[
            (
                &|reason| parts(reason).0[3].round = 2,
                "a move of round 2: the cell (2, 5) is empty and does not hold rock",
            ),
            (
                &|reason| parts(reason).0[2].round = 1,
                "a move of round 1: the cell (3, 5) is empty and does not hold scissors",
            ),
            (
                &|reason| {
                    parts(reason).0.remove(2);
                },
                "a move of round 3: the cell (2, 5) is empty and does not hold rock",
            ),
            (
                &|reason| parts(reason).0.swap(0, 1),
                "a move of round 1: it is not in the order",
            ),
            (
                &|reason| {
                    parts(reason).0.pop();
                },
                "the certificate against paper in (1, 3) fails",
            ),
        ],
    );
}

#[test]
fn the_length_decides_between_the_two_techniques() {
    let read = |board: &Board, step: &Step, short_chain, long_chain| {
        let config = LogicConfig {
            short_chain,
            long_chain,
            ..LogicConfig::default()
        };
        verify_step(&board.puzzle, board.puzzle.givens(), step, &config)
    };
    // Four deductions and the cell without a hand.
    let (board, step) = long();
    assert_eq!(read(&board, &step, 4, Some(12)), Ok(()));
    assert_eq!(read(&board, &step, 4, Some(5)), Ok(()));
    assert_eq!(read(&board, &step, 4, None), Ok(()));
    refused(
        read(&board, &step, 3, Some(4)),
        "the what-if has the length 5, more than the 4",
    );
    refused(read(&board, &step, 5, Some(12)), "is one of what-if-short");
    let mut short = step.clone();
    short.technique = Technique::WhatIfShort;
    assert_eq!(read(&board, &short, 5, Some(5)), Ok(()));
    refused(read(&board, &short, 4, Some(12)), "is one of what-if-long");
    refused(read(&board, &short, 4, None), "is one of what-if-long");

    // Two deductions, which end in two hands for one cell.
    let (board, reason) = conflict();
    let mut step = Step {
        technique: Technique::WhatIfShort,
        actions: vec![eliminate(1, 0, S)],
        reason,
    };
    assert_eq!(read(&board, &step, 2, Some(2)), Ok(()));
    step.technique = Technique::WhatIfLong;
    assert_eq!(read(&board, &step, 1, Some(2)), Ok(()));
    refused(
        read(&board, &step, 1, Some(1)),
        "the length 2, more than the 1",
    );
}
