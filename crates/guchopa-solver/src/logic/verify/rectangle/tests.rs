//! The reader of a rectangle with certificates that are written by hand, and
//! with copies of them that are wrong in one detail.

use guchopa_core::Edge;

use super::super::tests::{accept, board, cell, down, put, refuse, right};
use super::super::{LogicConfig, verify_reason, verify_step};
use super::*;
use crate::logic::step::{Contradiction, Difficulty, Implication, Reason, Step, Technique};

use Hand::{Paper as P, Rock as R};

/// A board and the reason of a rectangle on it, whose three sides have a
/// link of three kinds: the first two cells of the way are the only ones of
/// the third row outside its pair, the next two are one of a pair and the
/// cell behind it, and the last two are joined by a sign. The last two
/// cells of the first column are the same then.
fn rectangle_of_three_kinds() -> (Puzzle, Grid, Rectangle) {
    let (puzzle, placed) = board(&[
        ". . . R", "", "R . . .", "  =    ", ". . .x.", "", ".=. . .",
    ]);
    let rectangle = Rectangle {
        line: Line::Col(0),
        cells: [cell(2, 0), cell(3, 0)],
        relation: Relation::Same,
        sides: [
            Side {
                cells: [cell(2, 0), cell(2, 1)],
                relation: Relation::Differ,
                why: Link::Count {
                    line: Line::Row(2),
                    pairs: vec![right(2, 2)],
                },
            },
            Side {
                cells: [cell(2, 1), cell(3, 1)],
                relation: Relation::Differ,
                why: Link::EqualPair { edge: down(1, 1) },
            },
            Side {
                cells: [cell(3, 1), cell(3, 0)],
                relation: Relation::Same,
                why: Link::Sign { edge: right(3, 0) },
            },
        ],
        total: 1,
        completions: vec![vec![R, R, P, P]],
    };
    (puzzle, placed, rectangle)
}

/// The fields of a [`Reason::Rectangle`], for the tests that change one.
#[derive(Clone)]
struct Rectangle {
    line: Line,
    cells: [Cell; 2],
    relation: Relation,
    sides: [Side; 3],
    total: u16,
    completions: Vec<Vec<Hand>>,
}

impl Rectangle {
    /// The reason that `change` makes of a copy of the fields.
    fn with(&self, change: impl FnOnce(&mut Rectangle)) -> Reason {
        let mut copy = self.clone();
        change(&mut copy);
        Reason::Rectangle {
            line: copy.line,
            cells: copy.cells,
            relation: copy.relation,
            sides: copy.sides,
            total: copy.total,
            completions: copy.completions,
        }
    }
}

#[test]
fn a_rectangle_is_checked() {
    let (puzzle, placed, rectangle) = rectangle_of_three_kinds();
    let reason = rectangle.with(|_| ());
    let actions = [put(0, 0, R), put(2, 0, P), put(3, 0, P)];
    accept(verify_reason(&puzzle, &placed, &actions, &reason));
    let refused = |change: &dyn Fn(&mut Rectangle), cause: &str| {
        let reason = rectangle.with(change);
        refuse(verify_reason(&puzzle, &placed, &actions, &reason), cause);
    };

    // The four cells lie otherwise.
    refused(&|it| it.line = Line::Col(1), "does not lie in Col(1)");
    refused(&|it| it.line = Line::Row(2), "does not lie in Row(2)");
    refused(&|it| it.line = Line::Col(4), "not a line of the board");
    refused(&|it| it.cells.reverse(), "not in the order");
    refused(&|it| it.cells[1] = cell(2, 0), "not in the order");
    refused(
        &|it| it.cells[0] = cell(0, 0),
        "no way from the first cell to the second one",
    );
    refused(
        &|it| it.sides.reverse(),
        "no way from the first cell to the second one",
    );
    refused(
        &|it| it.sides[0].cells.reverse(),
        "no way from the first cell to the second one",
    );
    refused(
        &|it| it.sides[2].cells[1] = cell(2, 0),
        "no way from the first cell to the second one",
    );
    refused(
        &|it| {
            it.sides[0].cells[1] = cell(0, 1);
            it.sides[1].cells[0] = cell(0, 1);
        },
        "(0, 1) and (3, 1) do not lie across",
    );
    refused(
        &|it| {
            it.sides[0].cells[1] = cell(2, 2);
            it.sides[1].cells[0] = cell(2, 2);
        },
        "(2, 2) and (3, 1) do not lie in another line",
    );
    refused(
        &|it| {
            it.sides[0].cells[1] = cell(2, 0);
            it.sides[1].cells = [cell(2, 0), cell(3, 0)];
            it.sides[2].cells[0] = cell(3, 0);
        },
        "(2, 0) and (3, 0) do not lie in another line",
    );
    refused(
        &|it| {
            it.sides[0].cells[1] = cell(2, 4);
            it.sides[1].cells = [cell(2, 4), cell(3, 4)];
            it.sides[2].cells[0] = cell(3, 4);
        },
        "(2, 4) does not lie in Row(2)",
    );

    // The relations do not follow.
    refused(
        &|it| it.sides[0].relation = Relation::Same,
        "the link of the cells (2, 0) and (2, 1) says differ, not same",
    );
    refused(
        &|it| it.sides[2].relation = Relation::Differ,
        "the link of the cells (3, 1) and (3, 0) says same, not differ",
    );
    refused(
        &|it| it.relation = Relation::Differ,
        "2 of the three sides differ, so the two cells are same, not differ",
    );

    // The completions of the line with the relation.
    refused(
        &|it| it.completions = vec![],
        "the completion RRPP of the line with this relation is missing",
    );
    refused(
        &|it| it.completions.push(vec![P, R, R, P]),
        "PRRP is not a completion of the line with this relation",
    );
    refused(&|it| it.total = 2, "has 1 completions, not 2");

    // The actions are for the cells on which these agree.
    let check = |actions: &[Action]| verify_reason(&puzzle, &placed, actions, &reason);
    refuse(
        check(&actions[..2]),
        "(3, 0) follows from the reason and is missing",
    );
    refuse(
        check(&[put(0, 0, R), put(2, 0, P), put(3, 0, R)]),
        "rock in (3, 0) does not follow",
    );
    refuse(
        check(&[put(0, 0, R), put(0, 1, R), put(2, 0, P), put(3, 0, P)]),
        "rock in (0, 1) does not follow",
    );

    // A corner that is placed.
    for corner in [cell(2, 0), cell(2, 1), cell(3, 1), cell(3, 0)] {
        let mut filled = placed.clone();
        filled.set(corner, Some(P));
        refuse(
            verify_reason(&puzzle, &filled, &actions, &reason),
            "is not empty",
        );
    }
}

/// Reads `why` as the link of two cells of `line`, given by their positions,
/// on a board that shows `cells` in this line and nothing else.
fn read(cells: &str, line: Line, ends: [u8; 2], why: Link) -> Result<Relation, String> {
    let (puzzle, placed) = board(&[cells]);
    let view = View::read(&puzzle, &placed, line).unwrap();
    let side = Side {
        cells: ends.map(|pos| line.cell(pos)),
        // The link says what the relation is.
        relation: Relation::Same,
        why,
    };
    link(&view, &side)
}

/// The top row, in which the links of these tests are.
const ROW: Line = Line::Row(0);

/// Checks that `why` links the cells at `ends` of the top row in both
/// directions and gives `relation`.
#[track_caller]
fn holds(cells: &str, ends: [u8; 2], why: &Link, relation: Relation) {
    let [x, y] = ends;
    for ends in [[x, y], [y, x]] {
        let read = read(cells, ROW, ends, why.clone());
        assert_eq!(read, Ok(relation), "{ends:?} of {cells}");
    }
}

/// Checks that `why` is refused for the cells at `ends` of the top row, in
/// both directions.
#[track_caller]
fn fails(cells: &str, ends: [u8; 2], why: &Link, cause: &str) {
    let [x, y] = ends;
    for ends in [[x, y], [y, x]] {
        refuse(read(cells, ROW, ends, why.clone()).map(|_| ()), cause);
    }
}

#[test]
fn a_link_by_a_sign_is_checked() {
    let sign = |edge| Link::Sign { edge };
    let cells = ".=.x. . . P";
    holds(cells, [0, 1], &sign(right(0, 0)), Relation::Same);
    holds(cells, [1, 2], &sign(right(0, 1)), Relation::Differ);

    fails(cells, [0, 1], &sign(right(0, 1)), "does not join the two");
    fails(cells, [0, 2], &sign(right(0, 0)), "does not join the two");
    fails(cells, [2, 3], &sign(right(0, 2)), "carries no sign");
    fails(cells, [0, 1], &sign(down(0, 0)), "does not lie in Row(0)");
    fails(cells, [0, 1], &sign(right(1, 0)), "does not lie in Row(0)");
    fails(cells, [0, 1], &sign(right(0, 5)), "does not lie in Row(0)");
    fails(cells, [4, 5], &sign(right(0, 4)), "(0, 5) is not empty");
    fails(cells, [0, 6], &sign(right(0, 0)), "(0, 6) does not lie in");
}

#[test]
fn a_link_by_an_equal_pair_is_checked() {
    let pair = |col| Link::EqualPair {
        edge: right(0, col),
    };
    let cells = ". . .=. . .";
    for ends in [[1, 2], [1, 3], [2, 4], [3, 4]] {
        holds(cells, ends, &pair(2), Relation::Differ);
    }
    // Both cells of the pair, two cells beside it, and a cell further on.
    for ends in [[2, 3], [1, 4], [0, 2], [0, 3], [2, 5], [3, 5], [0, 1]] {
        fails(cells, ends, &pair(2), "not one of the pair");
    }
    fails(cells, [1, 2], &pair(1), "does not carry the sign same");
    fails(cells, [1, 2], &pair(5), "does not lie in");
    fails(
        ". . .x. . .",
        [1, 2],
        &pair(2),
        "does not carry the sign same",
    );
    // A pair that is filled tells more than that its cells are equal.
    fails(". . R=R . .", [1, 4], &pair(2), "is not empty");
    fails(". . .=R . .", [1, 2], &pair(2), "(0, 3) is not empty");
    fails(". R .=. . .", [1, 2], &pair(2), "(0, 1) is not empty");
}

#[test]
fn a_link_by_a_count_is_checked() {
    let count = |slots: &[u8]| Link::Count {
        line: ROW,
        pairs: slots.iter().map(|&col| right(0, col)).collect(),
    };
    holds("R . P .", [1, 3], &count(&[]), Relation::Differ);
    holds(". .x. .", [0, 3], &count(&[1]), Relation::Differ);
    holds("R .x. . P .", [3, 5], &count(&[1]), Relation::Differ);
    holds(".x. . .x. .", [2, 5], &count(&[0, 3]), Relation::Differ);

    // Another cell than the ones outside the pairs.
    fails(". .x. .", [0, 1], &count(&[1]), "2 empty cells lie outside");
    fails(". .x. .", [1, 2], &count(&[1]), "2 empty cells lie outside");
    fails(". . P .", [0, 1], &count(&[]), "3 empty cells lie outside");
    // Pairs that the walk along the line does not pick.
    let other = "not the ones that the walk";
    fails(". .x. .", [0, 3], &count(&[]), other);
    fails(".x.x. .", [0, 3], &count(&[1]), other);
    holds(".x.x. .", [2, 3], &count(&[0]), Relation::Differ);
    fails(". . .x.", [0, 1], &count(&[0]), "carry the sign differ");
    fails(
        ".x. . .x. .",
        [2, 5],
        &count(&[3, 0]),
        "not in the order of their positions",
    );
    // The two cells do not hold one of each hand.
    let cause = "does not lack it once";
    fails("P . . P", [1, 2], &count(&[]), cause);
    fails("P P .x. . .", [4, 5], &count(&[2]), cause);
    // The line of the side is another one.
    let why = Link::Count {
        line: Line::Col(0),
        pairs: vec![],
    };
    fails("R . P .", [1, 3], &why, "one of Col(0), not of Row(0)");
}

#[test]
fn a_link_by_a_list_is_checked() {
    let list = |total, rows: &[&str]| Link::List {
        line: ROW,
        total,
        completions: rows
            .iter()
            .map(|row| row.chars().filter_map(Hand::from_letter).collect())
            .collect(),
    };
    let cells = "R R . . . .";
    let both = ["RRPRPP", "RRPPRP"];
    holds(cells, [2, 5], &list(2, &both), Relation::Same);
    holds(cells, [3, 4], &list(2, &both), Relation::Differ);
    let mixed = "are the same in some completions and differ in others";
    fails(cells, [2, 3], &list(2, &both), mixed);
    fails(cells, [4, 5], &list(2, &both), mixed);
    // The placed cells are no cells of a side.
    fails(cells, [0, 2], &list(2, &both), "(0, 0) is not empty");

    let ends = [2, 5];
    fails(cells, ends, &list(1, &both[..1]), "RRPPRP of the line is");
    fails(cells, ends, &list(0, &[]), "RRPRPP of the line is missing");
    let more = ["RRPRPP", "RRPPRP", "RRPPPR"];
    fails(cells, ends, &list(3, &more), "RRPPPR is not a completion");
    let turned = ["RRPPRP", "RRPRPP"];
    fails(cells, ends, &list(2, &turned), "not in lexicographic order");
    fails(cells, ends, &list(3, &both), "has 2 completions, not 3");
    let why = Link::List {
        line: Line::Row(1),
        total: 2,
        completions: vec![vec![R; 6]; 2],
    };
    fails(cells, ends, &why, "one of Row(1), not of Row(0)");
    // A line that cannot be completed says nothing.
    let stuck = "R R . .=. .";
    fails(stuck, [2, 5], &list(0, &[]), "the line has no completion");
}

/// A side of which a sign on `edge` shows the relation.
fn sign(cells: [Cell; 2], relation: Relation, edge: Edge) -> Side {
    let why = Link::Sign { edge };
    Side {
        cells,
        relation,
        why,
    }
}

#[test]
fn a_rectangle_whose_ways_agree_on_no_cell_is_refused() {
    // The first two cells of the first row are the same, and the two ways
    // that this leaves agree on no cell.
    let (puzzle, placed) = board(&[". . . .", "x x    ", ".=. . ."]);
    let [u, v, a, b] = [cell(0, 0), cell(0, 1), cell(1, 0), cell(1, 1)];
    let fields = Rectangle {
        line: ROW,
        cells: [u, v],
        relation: Relation::Same,
        sides: [
            sign([u, a], Relation::Differ, down(0, 0)),
            sign([a, b], Relation::Same, right(1, 0)),
            sign([b, v], Relation::Differ, down(0, 1)),
        ],
        total: 2,
        completions: vec![vec![R, R, P, P], vec![P, P, R, R]],
    };
    let cause = "the ways with this relation agree on no empty cell";
    let reason = fields.with(|_| ());
    refuse(verify_reason(&puzzle, &placed, &[], &reason), cause);
}

#[test]
fn a_rectangle_that_rules_out_no_way_is_refused() {
    // The last two cells of the first row differ, and they do in all ways of
    // the row, which agree on the first cell by themselves.
    let (puzzle, placed) = board(&[".xR . .", "    = =", ". . .x."]);
    let [u, v, a, b] = [cell(0, 2), cell(0, 3), cell(1, 2), cell(1, 3)];
    let fields = Rectangle {
        line: ROW,
        cells: [u, v],
        relation: Relation::Differ,
        sides: [
            sign([u, a], Relation::Same, down(0, 2)),
            sign([a, b], Relation::Differ, right(1, 2)),
            sign([b, v], Relation::Same, down(0, 3)),
        ],
        total: 2,
        completions: vec![vec![P, R, R, P], vec![P, R, P, R]],
    };
    let actions = [put(0, 0, P)];
    let cause = "the relation of the two cells rules out no way of the line";
    let reason = fields.with(|_| ());
    refuse(verify_reason(&puzzle, &placed, &actions, &reason), cause);
}

#[test]
fn a_rectangle_can_fill_a_cell_on_which_all_ways_of_the_line_agree() {
    // The second column has two more ways, P R R P P R P R and P R P R R P R P.
    // They have a rock in the second cell as well.
    let mut lines = [""; 15];
    lines[0] = ". P . . . . . .";
    lines[7] = "  =            ";
    lines[9] = "    =          ";
    lines[10] = ". .x. . . . . .";
    lines[12] = ". .=. . . . . .";
    let (puzzle, placed) = board(&lines);
    let [u, v, a, b] = [cell(5, 1), cell(6, 1), cell(5, 2), cell(6, 2)];
    let fields = Rectangle {
        line: Line::Col(1),
        cells: [u, v],
        relation: Relation::Same,
        sides: [
            sign([u, a], Relation::Differ, right(5, 1)),
            Side {
                cells: [a, b],
                relation: Relation::Differ,
                why: Link::EqualPair { edge: down(4, 2) },
            },
            sign([b, v], Relation::Same, right(6, 1)),
        ],
        total: 2,
        completions: vec![vec![P, R, R, P, P, R, R, P], vec![P, R, P, R, R, P, P, R]],
    };
    let actions = [put(1, 1, R)];
    let reason = fields.with(|_| ());
    accept(verify_reason(&puzzle, &placed, &actions, &reason));

    // The list is that of the relation, not that of the line.
    let reason = fields.with(|it| {
        it.total = 3;
        it.completions.insert(1, vec![P, R, R, P, P, R, P, R]);
    });
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "PRRPPRPR is not a completion of the line with this relation",
    );
}

#[test]
fn a_step_with_a_rectangle_keeps_the_configuration() {
    let (puzzle, placed, rectangle) = rectangle_of_three_kinds();
    let step = Step {
        technique: Technique::Rectangle,
        actions: vec![put(0, 0, R), put(2, 0, P), put(3, 0, P)],
        reason: rectangle.with(|_| ()),
    };
    let config = LogicConfig::default();
    let one = LogicConfig {
        max_completions: 1,
        ..config
    };
    for config in [config, one] {
        accept(verify_step(&puzzle, &placed, &step, &config));
    }
    let renamed = Step {
        technique: Technique::LineEnumeration,
        ..step.clone()
    };
    refuse(
        verify_step(&puzzle, &placed, &renamed, &config),
        "its reason is one of rectangle",
    );
    let hard = LogicConfig {
        max_tier: Difficulty::Hard,
        ..config
    };
    refuse(
        verify_step(&puzzle, &placed, &step, &hard),
        "the technique rectangle is expert, above the tier hard",
    );
    let none = LogicConfig {
        max_completions: 0,
        ..config
    };
    refuse(
        verify_step(&puzzle, &placed, &step, &none),
        "lists 1 completions, more than the 0",
    );

    // The list of a link is under the same limit as that of the reason.
    let (puzzle, placed) = board(&[
        ". R . .", "    x  ", "P R .x.", "", "R P .x.", "  =   =", ". P . .",
    ]);
    let [u, v, a, b] = [cell(0, 2), cell(0, 3), cell(1, 2), cell(1, 3)];
    let sign = |cells, edge| Side {
        cells,
        relation: Relation::Differ,
        why: Link::Sign { edge },
    };
    let step = Step {
        technique: Technique::Rectangle,
        actions: vec![put(0, 0, R), put(0, 2, P), put(0, 3, P)],
        reason: Reason::Rectangle {
            line: ROW,
            cells: [u, v],
            relation: Relation::Same,
            sides: [
                sign([u, a], down(0, 2)),
                sign([a, b], right(1, 2)),
                Side {
                    cells: [b, v],
                    relation: Relation::Same,
                    why: Link::List {
                        line: Line::Col(3),
                        total: 2,
                        completions: vec![vec![R, R, P, P], vec![P, P, R, R]],
                    },
                },
            ],
            total: 1,
            completions: vec![vec![R, R, P, P]],
        },
    };
    accept(verify_step(&puzzle, &placed, &step, &config));
    refuse(
        verify_step(&puzzle, &placed, &step, &one),
        "lists 2 completions, more than the 1",
    );
}

#[test]
fn no_move_of_a_chain_is_a_rectangle() {
    let (puzzle, placed, rectangle) = rectangle_of_three_kinds();
    let implication = Implication {
        round: 1,
        action: put(0, 0, R),
        reason: rectangle.with(|_| ()),
    };
    let reason = Reason::WhatIf {
        cell: cell(3, 3),
        assumed: R,
        chain: vec![implication],
        contradiction: Contradiction::Conflict { cell: cell(0, 0) },
    };
    let actions = [put(3, 3, P)];
    refuse(
        verify_reason(&puzzle, &placed, &actions, &reason),
        "a chain has no move of the technique rectangle",
    );
}
