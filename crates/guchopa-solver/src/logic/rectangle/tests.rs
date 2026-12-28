//! Boards with the exact instances of the technique, and boards on which a
//! premise just fails.

use guchopa_core::Hand::{Paper as P, Rock as R};
use guchopa_core::{Edge, Line, Puzzle};

use super::*;
use crate::logic::techniques::testing::{cell, down, place, right};
use crate::logic::{Difficulty, LogicConfig, LogicSolver, verify};

/// The board that `text` draws. Its givens are the placed cells.
fn board(text: &str) -> Puzzle {
    text.parse().expect("the text draws a board")
}

/// The steps of all instances on the board that `text` draws, in the order of
/// the scan, for a solver that lists at most `max_completions` completions.
///
/// The definition has to list the same steps, and [`first`] has to find the
/// first of them.
fn steps_within(max_completions: u8, text: &str) -> Vec<Step> {
    let puzzle = board(text);
    let placed = puzzle.givens();
    let state = State::new(&puzzle, placed);
    let config = LogicConfig {
        max_completions,
        ..LogicConfig::default()
    };
    let most = usize::from(max_completions);
    let mut steps = Vec::new();
    let flow = scan(&state, most, &mut |rectangle| {
        steps.push(rectangle.step(&state, most));
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()));
    let defined: Vec<Step> = verify::rectangles(&puzzle, placed, &config).collect();
    assert_eq!(steps, defined, "{puzzle}");
    let found = first(&state, most).map(|rectangle| rectangle.step(&state, most));
    assert_eq!(found.as_ref(), steps.first(), "{puzzle}");
    steps
}

/// [`steps_within`] the limit of the default configuration.
fn steps(text: &str) -> Vec<Step> {
    steps_within(3, text)
}

/// The step of the solver on a board on which no technique of a single line
/// has an instance. It has to be that of the definition.
fn first_step(text: &str) -> Step {
    let puzzle = board(text);
    let solver = LogicSolver::default();
    let in_line = solver.instances(&puzzle, puzzle.givens());
    assert_eq!(in_line, Ok(Vec::new()), "{puzzle}");
    let step = solver.next_step(&puzzle, puzzle.givens());
    let step = step.expect("two hands");
    let defined = verify::first_step(&puzzle, puzzle.givens(), &solver.config());
    assert_eq!(step, defined, "{puzzle}");
    step.expect("the board has a step")
}

/// The ways of a line with the given letters, one per cell.
fn ways(rows: &[&str]) -> Vec<Vec<Hand>> {
    let hands = |row: &&str| row.chars().filter_map(Hand::from_letter).collect();
    rows.iter().map(hands).collect()
}

/// A side between two cells, each given by its row and its column.
fn side(cells: [(u8, u8); 2], relation: Relation, why: Link) -> Side {
    Side {
        cells: cells.map(|(row, col)| cell(row, col)),
        relation,
        why,
    }
}

/// A link by the list of all ways of `line`.
fn list(line: Line, rows: &[&str]) -> Link {
    Link::List {
        line,
        total: u16::try_from(rows.len()).unwrap(),
        completions: ways(rows),
    }
}

/// A link by a count without a pair: the last two empty cells of `line`.
fn last_two_of(line: Line) -> Link {
    let pairs = vec![];
    Link::Count { line, pairs }
}

/// An instance on one line of text, with rows and columns counted from 0: the
/// line, the way from u to v with the sign of every side, `=` or `x`, and the
/// kind of its link, and what the step fills.
fn told(step: &Step) -> String {
    let Reason::Rectangle {
        line, cells, sides, ..
    } = &step.reason
    else {
        panic!("another reason: {step:?}");
    };
    let name = |cell: Cell| format!("r{}c{}", cell.row, cell.col);
    let mut text = match line {
        Line::Row(row) => format!("row {row}: "),
        Line::Col(col) => format!("column {col}: "),
    };
    text += &name(cells[0]);
    for side in sides {
        let mark = match side.relation {
            Relation::Same => '=',
            Relation::Differ => 'x',
        };
        let kind = match side.why {
            Link::Sign { .. } => "sign",
            Link::EqualPair { .. } => "equal-pair",
            Link::Count { .. } => "count",
            Link::List { .. } => "list",
        };
        text += &format!(" {mark}({kind}) {}", name(side.cells[1]));
    }
    text += ":";
    for action in &step.actions {
        text += &format!(" {}={}", name(action.cell()), action.hand().letter());
    }
    text
}

const SAME: Relation = Relation::Same;
const DIFFER: Relation = Relation::Differ;

#[test]
fn two_signs_and_a_list_settle_two_cells_of_a_row() {
    let step = first_step(
        "
        +---------+
        | . R . . |
        |     x   |
        | P R .x. |
        |         |
        | R P .x. |
        |   =   = |
        | . P . . |
        +---------+",
    );
    // The first row can be R R P P, P R R P or P R P R, and its last two cells
    // are the same in the first of these only.
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(0, 0, R), place(0, 2, P), place(0, 3, P)],
        reason: Reason::Rectangle {
            line: Line::Row(0),
            cells: [cell(0, 2), cell(0, 3)],
            relation: SAME,
            sides: [
                side([(0, 2), (1, 2)], DIFFER, Link::Sign { edge: down(0, 2) }),
                side([(1, 2), (1, 3)], DIFFER, Link::Sign { edge: right(1, 2) }),
                side(
                    [(1, 3), (0, 3)],
                    SAME,
                    list(Line::Col(3), &["RRPP", "PPRR"]),
                ),
            ],
            total: 1,
            completions: ways(&["RRPP"]),
        },
    };
    assert_eq!(step, expected);
}

/// A board on which two cells of the third row are the last two empty cells of
/// their columns.
const LAST_TWO: &str = "
    +---------+
    | . R P . |
    |     x   |
    | P=P R R |
    | x       |
    | R . . . |
    |   x     |
    | . .=. . |
    +---------+";

#[test]
fn the_last_two_cells_of_a_column_make_a_side() {
    // The third column has two ways, P R R P and P R P R, so a list would say
    // the same of its last two cells. The count comes first. The third row has
    // three ways, and its middle cells are the same in one of them.
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(2, 1, P), place(2, 2, P), place(2, 3, R)],
        reason: Reason::Rectangle {
            line: Line::Row(2),
            cells: [cell(2, 1), cell(2, 2)],
            relation: SAME,
            sides: [
                side([(2, 1), (3, 1)], DIFFER, Link::Sign { edge: down(2, 1) }),
                side([(3, 1), (3, 2)], SAME, Link::Sign { edge: right(3, 1) }),
                side([(3, 2), (2, 2)], DIFFER, last_two_of(Line::Col(2))),
            ],
            total: 1,
            completions: ways(&["RPPR"]),
        },
    };
    assert_eq!(first_step(LAST_TWO), expected);
}

/// A board with a single instance, in the first column.
const ONE: &str = "
    +---------+
    | . . . R |
    |         |
    | R . . . |
    |   =     |
    | . . .x. |
    |         |
    | .=. . . |
    +---------+";

#[test]
fn a_count_with_a_pair_and_a_cell_behind_an_equal_pair_are_sides() {
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(0, 0, R), place(2, 0, P), place(3, 0, P)],
        reason: Reason::Rectangle {
            line: Line::Col(0),
            cells: [cell(2, 0), cell(3, 0)],
            relation: SAME,
            sides: [
                side(
                    [(2, 0), (2, 1)],
                    DIFFER,
                    Link::Count {
                        line: Line::Row(2),
                        pairs: vec![right(2, 2)],
                    },
                ),
                side(
                    [(2, 1), (3, 1)],
                    DIFFER,
                    Link::EqualPair { edge: down(1, 1) },
                ),
                side([(3, 1), (3, 0)], SAME, Link::Sign { edge: right(3, 0) }),
            ],
            total: 1,
            completions: ways(&["RRPP"]),
        },
    };
    assert_eq!(first_step(ONE), expected);
    assert_eq!(steps(ONE), [expected]);
}

#[test]
fn two_ways_that_are_left_settle_the_cell_on_which_they_agree() {
    let step = first_step(
        "
        +---------+
        | .x. . . |
        |         |
        | . . P . |
        |   =   = |
        | . . .=. |
        |         |
        | . . . . |
        +---------+",
    );
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(1, 0, R)],
        reason: Reason::Rectangle {
            line: Line::Row(1),
            cells: [cell(1, 1), cell(1, 3)],
            relation: DIFFER,
            sides: [
                side([(1, 1), (2, 1)], SAME, Link::Sign { edge: down(1, 1) }),
                side(
                    [(2, 1), (2, 3)],
                    DIFFER,
                    Link::EqualPair { edge: right(2, 2) },
                ),
                side([(2, 3), (1, 3)], SAME, Link::Sign { edge: down(1, 3) }),
            ],
            total: 2,
            completions: ways(&["RRPP", "RPPR"]),
        },
    };
    assert_eq!(step, expected);
}

#[test]
fn a_placed_corner_leaves_no_rectangle() {
    // The board of `ONE` with a hand in the corner a, whichever it is, and
    // with one in the corner b. What the hand forces elsewhere is a matter of
    // the techniques of a line.
    for (row, col) in [(2, 1), (3, 1)] {
        for hand in [R, P] {
            let mut puzzle = board(ONE);
            puzzle.set_given(cell(row, col), Some(hand)).unwrap();
            assert_eq!(steps(&puzzle.to_string()), [], "{puzzle}");
        }
    }
}

#[test]
fn a_side_without_a_link_leaves_no_rectangle() {
    // Each of the three sides of the rectangle of `ONE` rests on the only clue
    // of its line. Without it the line has all six ways of four empty cells,
    // and the two cells of the side have no link of another kind.
    for edge in [right(2, 2), down(1, 1), right(3, 0)] {
        let mut puzzle = board(ONE);
        assert!(puzzle.remove_sign(edge).is_some());
        assert_eq!(steps(&puzzle.to_string()), [], "{edge:?}");
    }
}

#[test]
fn more_ways_than_a_step_may_list_are_no_instance() {
    // In the second row, one of the second and the third cell is a rock,
    // because the three sides below them all differ, and so is one of the
    // fourth and the fifth: with the rock at its start that leaves a paper for
    // the last cell. There are four ways to do it, and three are the most that
    // a step lists.
    let four = "
        +-------------+
        | . . . . . . |
        |     =       |
        | R . . .x. . |
        |             |
        | . .x. . . . |
        |   =         |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    let about_the_row = |max_completions| {
        let mut found = steps_within(max_completions, four);
        found.retain(|step| told(step).starts_with("row 1:"));
        found
    };
    assert_eq!(about_the_row(3), []);
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(1, 5, P)],
        reason: Reason::Rectangle {
            line: Line::Row(1),
            cells: [cell(1, 1), cell(1, 2)],
            relation: DIFFER,
            sides: [
                side(
                    [(1, 1), (2, 1)],
                    DIFFER,
                    Link::EqualPair { edge: down(2, 1) },
                ),
                side([(2, 1), (2, 2)], DIFFER, Link::Sign { edge: right(2, 1) }),
                side(
                    [(2, 2), (1, 2)],
                    DIFFER,
                    Link::EqualPair { edge: down(0, 2) },
                ),
            ],
            total: 4,
            completions: ways(&["RRPRPP", "RRPPRP", "RPRRPP", "RPRPRP"]),
        },
    };
    assert_eq!(about_the_row(4), [expected]);
}

#[test]
fn a_line_with_more_ways_than_a_step_may_list_gives_no_link() {
    // The last column has two ways, and the rectangle of the first row needs
    // them. The one of the last row rests on signs and a count alone.
    let listed = "
        +---------+
        | . R . . |
        |     x   |
        | P R .x. |
        |         |
        | R P .x. |
        |   =   = |
        | . P . . |
        +---------+";
    let found = |max_completions| -> Vec<String> {
        let found = steps_within(max_completions, listed);
        found.iter().map(told).collect()
    };
    let row = "row 0: r0c2 x(sign) r1c2 x(sign) r1c3 =(list) r0c3: r0c0=R r0c2=P r0c3=P";
    let last_row = "row 3: r3c2 x(count) r2c2 x(sign) r2c3 =(sign) r3c3: r3c0=P r3c2=R r3c3=R";
    assert_eq!(found(3), [row, last_row]);
    assert_eq!(found(2), [row, last_row]);
    assert_eq!(found(1), [last_row]);
}

#[test]
fn a_relation_that_leaves_no_cell_with_one_hand_is_no_instance() {
    // The first two cells of the first row are the same. R R P P and P P R R
    // are left of its six ways, and these agree on no cell.
    let found = steps(
        "
        +---------+
        | . . . . |
        | x x     |
        | .=. . . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(found, []);
}

#[test]
fn a_relation_that_every_way_of_the_line_keeps_is_no_instance() {
    // The last two cells of the first row differ. They do in P R R P and in
    // P R P R, which are all ways of the row, so the relation says nothing
    // that the row does not say by itself.
    let found = steps(
        "
        +---------+
        | .xR . . |
        |     = = |
        | . . .x. |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(found, []);
}

#[test]
fn a_rectangle_fills_a_cell_on_which_all_ways_of_the_line_agree_as_well() {
    // The seventh row has five ways, too many to list, and all of them have a
    // rock in the fifth cell. The sixth cell is a rock in two of them. Without
    // these the other cells are as open as before, and the step fills the two.
    let step = first_step(
        "
        +-----------------+
        | P R=R P R=R P P |
        |   =             |
        | P R R P R P P R |
        |               = |
        | R P P R P P R R |
        |     =           |
        | P R P R P R=R P |
        |                 |
        | R PxR P R . P . |
        |                 |
        | . . . R P . . . |
        |           =     |
        | .=. . P . . . . |
        |                 |
        | R P P R . . R P |
        +-----------------+",
    );
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(6, 4, R), place(6, 5, P)],
        reason: Reason::Rectangle {
            line: Line::Row(6),
            cells: [cell(6, 4), cell(6, 5)],
            relation: DIFFER,
            sides: [
                side([(6, 4), (7, 4)], DIFFER, last_two_of(Line::Col(4))),
                side([(7, 4), (7, 5)], DIFFER, last_two_of(Line::Row(7))),
                side(
                    [(7, 5), (6, 5)],
                    DIFFER,
                    Link::EqualPair { edge: down(5, 5) },
                ),
            ],
            total: 3,
            completions: ways(&["RRPPRPRP", "RRPPRPPR", "PPRPRPRR"]),
        },
    };
    assert_eq!(step, expected);
}

/// A board on which all ways of the second column agree on a cell, which no
/// technique of a single line finds. No clue of the board can be spared, and no
/// smaller board does the same: in a line of six cells the cheaper techniques
/// leave such a cell only where the line has two ways.
const AGREED: &str = "
    +-----------------+
    | . P . . . . . . |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    |   =             |
    | . . . . . . . . |
    |     =           |
    | . .x. . . . . . |
    |                 |
    | . .=. . . . . . |
    |                 |
    | . . . . . . . . |
    +-----------------+";

#[test]
fn a_rectangle_lists_what_a_line_with_too_many_ways_agrees_on() {
    // The second column has four ways: P R R P P R P R, P R P R R P R P and
    // the two of the step. All have a rock in the second cell, but they are one
    // more than a step may list. The sixth and the seventh cell are the same in
    // two of them, and these agree on the second cell and on no other one.
    let expected = Step {
        technique: Technique::Rectangle,
        actions: vec![place(1, 1, R)],
        reason: Reason::Rectangle {
            line: Line::Col(1),
            cells: [cell(5, 1), cell(6, 1)],
            relation: SAME,
            sides: [
                side([(5, 1), (5, 2)], DIFFER, Link::Sign { edge: right(5, 1) }),
                side(
                    [(5, 2), (6, 2)],
                    DIFFER,
                    Link::EqualPair { edge: down(4, 2) },
                ),
                side([(6, 2), (6, 1)], SAME, Link::Sign { edge: right(6, 1) }),
            ],
            total: 2,
            completions: ways(&["PRRPPRRP", "PRPRRPPR"]),
        },
    };
    assert_eq!(first_step(AGREED), expected);

    // A solver that may list four ways has the rectangle as well, and a
    // `line-enumeration` that comes before it.
    assert_eq!(steps_within(4, AGREED), steps(AGREED));
    let solver = LogicSolver::new(LogicConfig {
        max_completions: 4,
        ..LogicConfig::default()
    });
    let puzzle = board(AGREED);
    let step = solver.next_step(&puzzle, puzzle.givens()).unwrap();
    let step = step.expect("the board has a step");
    assert_eq!(step.technique, Technique::LineEnumeration);
    assert_eq!(step.actions, expected.actions);

    // Without any of its clues the board has no rectangle in that column.
    let mut clues = 0;
    let mut check = |puzzle: &Puzzle| {
        let mut about = steps(&puzzle.to_string()).into_iter();
        assert!(!about.any(|step| told(&step).starts_with("column 1:")));
        clues += 1;
    };
    for cell in Cell::all(8) {
        let mut puzzle = board(AGREED);
        if puzzle.remove_given(cell).is_some() {
            check(&puzzle);
        }
    }
    for edge in Edge::all(8) {
        let mut puzzle = board(AGREED);
        if puzzle.remove_sign(edge).is_some() {
            check(&puzzle);
        }
    }
    assert_eq!(clues, 5);
}

#[test]
fn the_instances_are_ordered_by_the_line_its_cells_and_the_opposite_line() {
    // The second row has two rectangles for the same two cells: one with the
    // first row and one with the last row. The third column comes behind all
    // rows.
    let found = steps(
        "
        +---------+
        | . R P . |
        |       = |
        | . P . . |
        | =       |
        | . . .x. |
        |         |
        | . .=. . |
        +---------+",
    );
    let found: Vec<String> = found.iter().map(told).collect();
    let expected = [
        "row 1: r1c0 x(equal-pair) r0c0 x(count) r0c3 =(sign) r1c3: r1c0=R r1c2=P r1c3=R",
        "row 1: r1c0 x(equal-pair) r3c0 =(list) r3c3 x(list) r1c3: r1c0=R r1c2=P r1c3=R",
        "column 2: r2c2 x(sign) r2c3 =(list) r3c3 x(equal-pair) r3c2: r1c2=P r2c2=R r3c2=R",
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_solver_below_the_tier_expert_finds_no_rectangle() {
    let puzzle = board(ONE);
    for max_tier in Difficulty::ALL {
        let solver = LogicSolver::new(LogicConfig {
            max_tier,
            ..LogicConfig::default()
        });
        let step = solver.next_step(&puzzle, puzzle.givens()).unwrap();
        let technique = step.map(|step| step.technique);
        let expected = (max_tier >= Difficulty::Expert).then_some(Technique::Rectangle);
        assert_eq!(technique, expected, "{max_tier}");
    }
}
