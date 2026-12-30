//! The JSON shapes, one document per kind.
//!
//! Most documents are steps that the solver takes on a board that the test
//! draws, so they pin what a page is really sent. Each was checked by hand
//! against its board and against the engine contract.

use std::fmt::Debug;

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::{Board, Dir, Puzzle};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::super::chain::Search;
use super::super::state::State;
use super::super::{Found, LogicConfig, LogicSolver};
use super::*;

mod three;

/// Checks that `value` is written as `json` and read back from it.
fn check<T>(value: &T, json: Value)
where
    T: Serialize + DeserializeOwned + PartialEq + Debug,
{
    assert_eq!(serde_json::to_value(value).unwrap(), json);
    assert_eq!(&serde_json::from_value::<T>(json).unwrap(), value);
}

/// The message with which `json` is refused as a `T`.
fn refused<T: DeserializeOwned + Debug>(json: Value) -> String {
    serde_json::from_value::<T>(json).unwrap_err().to_string()
}

fn puzzle(text: &str) -> Puzzle {
    text.parse().expect("the text draws a puzzle")
}

/// The step that the solver takes first on the board that `text` draws,
/// where every hand counts as placed.
fn first_step(text: &str) -> Step {
    let puzzle = puzzle(text);
    let step = LogicSolver::default().next_step(&puzzle, puzzle.givens());
    step.unwrap().expect("the board has a step")
}

/// The what-if with the shortest chain on the board that `text` draws, as the
/// step that the solver makes of it. On some of these boards the solver takes
/// a rectangle first.
fn what_if(text: &str) -> Step {
    let puzzle = puzzle(text);
    let state = State::new(&puzzle, puzzle.givens());
    let mut search = Search::new(&puzzle);
    let refutation = search.shortest(&state, usize::MAX);
    let found = Found::WhatIf(refutation.expect("the board has a what-if"));
    LogicSolver::default().step(&found, &state, &mut search)
}

#[test]
fn a_tier_is_its_name() {
    let names = ["easy", "medium", "hard", "expert", "master"];
    for (tier, name) in Difficulty::ALL.into_iter().zip(names) {
        check(&tier, json!(name));
    }
    assert_eq!(
        refused::<Difficulty>(json!("Easy")),
        "`Easy` is not the name of a tier; expected one of: easy, medium, hard, expert, master"
    );
    assert!(refused::<Difficulty>(json!(0)).contains("expected the name of a tier"));
    assert!(refused::<Difficulty>(json!({ "easy": null })).contains("the name of a tier"));
}

#[test]
fn a_technique_is_its_name() {
    let names = [
        "pair",
        "sandwich",
        "sign",
        "quota-full",
        "equal-pair-capped",
        "equal-pair-quota",
        "cross-pair-count",
        "last-one",
        "last-pair",
        "group-count",
        "balanced-block",
        "line-enumeration",
        "rectangle",
        "what-if-short",
        "what-if-long",
    ];
    assert_eq!(names.len(), Technique::LADDER.len());
    for (technique, name) in Technique::LADDER.into_iter().zip(names) {
        check(&technique, json!(name));
    }
    // The techniques of the three-hand game are read under their names as
    // well, which the tests of the type pin.
    for technique in Technique::ALL {
        check(&technique, json!(technique.name()));
    }
    // The kind of the reason of both what-if techniques is no technique.
    assert!(refused::<Technique>(json!("what-if")).starts_with(
        "`what-if` is not the name of a technique; expected one of: pair, sandwich, sign, "
    ));
    assert!(refused::<Technique>(json!(3)).contains("expected the name of a technique"));
    assert!(refused::<Technique>(json!({ "pair": null })).contains("the name of a technique"));
}

#[test]
fn an_action_is_tagged_by_its_kind() {
    let cell = Cell::new(1, 2);
    check(
        &Action::Place { cell, hand: P },
        json!({ "kind": "place", "cell": { "row": 1, "col": 2 }, "hand": 1 }),
    );
    // No technique of the two-hand game rules a hand out, but the shape is
    // there for the game with three.
    check(
        &Action::Eliminate { cell, hand: S },
        json!({ "kind": "eliminate", "cell": { "row": 1, "col": 2 }, "hand": 2 }),
    );
}

#[test]
fn a_pair() {
    let step = first_step(
        "
        +---------+
        | P P R=R |
        |         |
        | R R . . |
        |         |
        | RxP . . |
        |         |
        | P R R P |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "pair",
            "actions": [{ "kind": "place", "cell": { "row": 1, "col": 2 }, "hand": 1 }],
            "reason": {
                "kind": "pair",
                "line": { "row": 1 },
                "cells": [{ "row": 1, "col": 0 }, { "row": 1, "col": 1 }],
                "hand": 0
            }
        }),
    );
}

#[test]
fn a_sandwich() {
    let step = first_step(
        "
        +---------+
        | . P .=. |
        |         |
        | . . . . |
        |         |
        | RxP . . |
        |         |
        | . . R . |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "sandwich",
            "actions": [{ "kind": "place", "cell": { "row": 1, "col": 1 }, "hand": 0 }],
            "reason": {
                "kind": "sandwich",
                "line": { "col": 1 },
                "cells": [{ "row": 0, "col": 1 }, { "row": 2, "col": 1 }],
                "hand": 1
            }
        }),
    );
}

#[test]
fn a_sign() {
    let step = first_step(
        "
        +---------+
        | .x. P R |
        |         |
        | . . . P |
        |         |
        | . . . R |
        |   =     |
        | P R R P |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "sign",
            "actions": [{ "kind": "place", "cell": { "row": 2, "col": 1 }, "hand": 0 }],
            "reason": {
                "kind": "sign",
                "edge": { "row": 2, "col": 1, "dir": "down" },
                "sign": "same",
                "from": { "row": 3, "col": 1 },
                "hand": 0
            }
        }),
    );
}

#[test]
fn a_full_quota() {
    let step = first_step(
        "
        +---------+
        | . P .=. |
        |         |
        | . R . . |
        |         |
        | RxP . . |
        |         |
        | . . R . |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "quota-full",
            "actions": [{ "kind": "place", "cell": { "row": 3, "col": 1 }, "hand": 0 }],
            "reason": {
                "kind": "quota-full",
                "line": { "col": 1 },
                "hand": 1,
                "cells": [{ "row": 0, "col": 1 }, { "row": 2, "col": 1 }]
            }
        }),
    );
}

#[test]
fn an_equal_pair_with_a_cap() {
    let step = first_step(
        "
        +---------+
        | PxRxP R |
        | =       |
        | P . . . |
        |       = |
        | R . . . |
        |         |
        | R . . . |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "equal-pair-capped",
            "actions": [
                { "kind": "place", "cell": { "row": 1, "col": 3 }, "hand": 1 },
                { "kind": "place", "cell": { "row": 2, "col": 3 }, "hand": 1 }
            ],
            "reason": {
                "kind": "equal-pair-capped",
                "line": { "col": 3 },
                "edge": { "row": 1, "col": 3, "dir": "down" },
                "cap": { "row": 0, "col": 3 },
                "hand": 0
            }
        }),
    );
}

#[test]
fn an_equal_pair_without_room() {
    let step = first_step(
        "
        +---------+
        | R . . . |
        |         |
        | . . . . |
        |         |
        | .=. . . |
        | = =     |
        | . . . . |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "equal-pair-quota",
            "actions": [
                { "kind": "place", "cell": { "row": 2, "col": 0 }, "hand": 1 },
                { "kind": "place", "cell": { "row": 3, "col": 0 }, "hand": 1 }
            ],
            "reason": {
                "kind": "equal-pair-quota",
                "line": { "col": 0 },
                "edge": { "row": 2, "col": 0, "dir": "down" },
                "hand": 0,
                "cells": [{ "row": 0, "col": 0 }]
            }
        }),
    );
}

#[test]
fn a_count_of_cross_pairs() {
    let step = first_step(
        "
        +---------+
        | P R .x. |
        |       x |
        | R P . . |
        |       x |
        | P R . . |
        |         |
        | R PxR P |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "cross-pair-count",
            "actions": [{ "kind": "place", "cell": { "row": 2, "col": 3 }, "hand": 0 }],
            "reason": {
                "kind": "cross-pair-count",
                "line": { "col": 3 },
                "pairs": [{ "row": 0, "col": 3, "dir": "down" }],
                "hand": 1,
                "cells": [{ "row": 3, "col": 3 }]
            }
        }),
    );
}

#[test]
fn a_last_one_with_witnesses_of_three_in_a_row() {
    // The second column lacks one rock. In its second or fifth cell the
    // rock would leave three papers in a row, so it goes into the third.
    let step = first_step(
        "
        +-------------+
        | P R R P P R |
        |             |
        | . . P R P . |
        |             |
        | . . R P R . |
        |     = x     |
        | P P R R P R |
        |             |
        | . . PxR R P |
        |         =   |
        | . R P P R . |
        +-------------+",
    );
    check(
        &step,
        json!({
            "technique": "last-one",
            "actions": [
                { "kind": "place", "cell": { "row": 1, "col": 1 }, "hand": 1 },
                { "kind": "place", "cell": { "row": 2, "col": 1 }, "hand": 0 },
                { "kind": "place", "cell": { "row": 4, "col": 1 }, "hand": 1 }
            ],
            "reason": {
                "kind": "last-one",
                "line": { "col": 1 },
                "hand": 0,
                "cells": [{ "row": 0, "col": 1 }, { "row": 5, "col": 1 }],
                "blocked": [
                    {
                        "cell": { "row": 1, "col": 1 },
                        "witness": {
                            "kind": "triple",
                            "cells": [
                                { "row": 2, "col": 1 },
                                { "row": 3, "col": 1 },
                                { "row": 4, "col": 1 }
                            ],
                            "hand": 1
                        }
                    },
                    {
                        "cell": { "row": 4, "col": 1 },
                        "witness": {
                            "kind": "triple",
                            "cells": [
                                { "row": 1, "col": 1 },
                                { "row": 2, "col": 1 },
                                { "row": 3, "col": 1 }
                            ],
                            "hand": 1
                        }
                    }
                ],
                "free": [{ "row": 2, "col": 1 }]
            }
        }),
    );
}

/// The first example of a `last-pair` in the engine contract: the fifth
/// row of a board of six holds `. . . . P R` with `=` between its first
/// two cells.
const LAST_PAIR: &str = concat!(
    r#"{"technique":"last-pair","actions":["#,
    r#"{"kind":"place","cell":{"row":4,"col":0},"hand":1},"#,
    r#"{"kind":"place","cell":{"row":4,"col":1},"hand":1}],"#,
    r#""reason":{"kind":"last-pair","line":{"row":4},"#,
    r#""edge":{"row":4,"col":0,"dir":"right"},"hand":0,"#,
    r#""cells":[{"row":4,"col":5}],"#,
    r#""witness":{"kind":"triple","cells":["#,
    r#"{"row":4,"col":2},{"row":4,"col":3},{"row":4,"col":4}],"hand":1}}}"#,
);

/// The example of a `group-count` with a capped pair in the engine
/// contract: the fourth column of a board of eight holds paper in its
/// rows 4 and 8 and rock in its row 5, counted from 1, with `x` between
/// its first two cells.
const GROUP_COUNT_CAPPED: &str = concat!(
    r#"{"technique":"group-count","actions":["#,
    r#"{"kind":"place","cell":{"row":2,"col":3},"hand":0}],"#,
    r#""reason":{"kind":"group-count","line":{"col":3},"hand":1,"#,
    r#""cells":[{"row":3,"col":3},{"row":7,"col":3}],"#,
    r#""pairs":[{"row":0,"col":3,"dir":"down"}],"#,
    r#""capped":[{"cells":[{"row":5,"col":3},{"row":6,"col":3}],"cap":{"row":4,"col":3}}],"#,
    r#""triples":[]}}"#,
);

/// A `group-count` with a capped pair on both sides of its cap: the third row
/// of a board of eight holds `. . . P . R . P` with `x` between its first two
/// cells.
const GROUP_COUNT_AROUND: &str = concat!(
    r#"{"technique":"group-count","actions":["#,
    r#"{"kind":"place","cell":{"row":2,"col":2},"hand":0}],"#,
    r#""reason":{"kind":"group-count","line":{"row":2},"hand":1,"#,
    r#""cells":[{"row":2,"col":3},{"row":2,"col":7}],"#,
    r#""pairs":[{"row":2,"col":0,"dir":"right"}],"#,
    r#""capped":[{"cells":[{"row":2,"col":4},{"row":2,"col":6}],"cap":{"row":2,"col":5}}],"#,
    r#""triples":[]}}"#,
);

/// The example of a `group-count` with a triple in the engine contract:
/// the second row of a board of eight holds `P . . P . . . .` with `x`
/// between its second and its third cell.
const GROUP_COUNT_TRIPLE: &str = concat!(
    r#"{"technique":"group-count","actions":["#,
    r#"{"kind":"place","cell":{"row":1,"col":7},"hand":0}],"#,
    r#""reason":{"kind":"group-count","line":{"row":1},"hand":1,"#,
    r#""cells":[{"row":1,"col":0},{"row":1,"col":3}],"#,
    r#""pairs":[{"row":1,"col":1,"dir":"right"}],"#,
    r#""capped":[],"#,
    r#""triples":[[{"row":1,"col":4},{"row":1,"col":5},{"row":1,"col":6}]]}}"#,
);

/// Checks that `step` is written as the text `json`, byte for byte, and
/// read back from it.
fn check_text(step: &Step, json: &str) {
    assert_eq!(serde_json::to_string(step).unwrap(), json);
    assert_eq!(&serde_json::from_str::<Step>(json).unwrap(), step);
}

#[test]
fn a_last_pair() {
    let line = Line::Row(4);
    let step = Step {
        technique: Technique::LastPair,
        actions: vec![
            Action::Place {
                cell: Cell::new(4, 0),
                hand: P,
            },
            Action::Place {
                cell: Cell::new(4, 1),
                hand: P,
            },
        ],
        reason: Reason::LastPair {
            line,
            edge: Edge::new(Cell::new(4, 0), Dir::Right),
            hand: R,
            cells: vec![Cell::new(4, 5)],
            witness: Witness::Triple {
                cells: [Cell::new(4, 2), Cell::new(4, 3), Cell::new(4, 4)],
                hand: P,
            },
        },
    };
    check_text(&step, LAST_PAIR);
}

#[test]
fn a_count_of_groups() {
    let capped = Step {
        technique: Technique::GroupCount,
        actions: vec![Action::Place {
            cell: Cell::new(2, 3),
            hand: R,
        }],
        reason: Reason::GroupCount {
            line: Line::Col(3),
            hand: P,
            cells: vec![Cell::new(3, 3), Cell::new(7, 3)],
            pairs: vec![Edge::new(Cell::new(0, 3), Dir::Down)],
            capped: vec![CappedPair {
                cells: [Cell::new(5, 3), Cell::new(6, 3)],
                cap: Cell::new(4, 3),
            }],
            triples: vec![],
        },
    };
    check_text(&capped, GROUP_COUNT_CAPPED);

    let around = Step {
        technique: Technique::GroupCount,
        actions: vec![Action::Place {
            cell: Cell::new(2, 2),
            hand: R,
        }],
        reason: Reason::GroupCount {
            line: Line::Row(2),
            hand: P,
            cells: vec![Cell::new(2, 3), Cell::new(2, 7)],
            pairs: vec![Edge::new(Cell::new(2, 0), Dir::Right)],
            capped: vec![CappedPair {
                cells: [Cell::new(2, 4), Cell::new(2, 6)],
                cap: Cell::new(2, 5),
            }],
            triples: vec![],
        },
    };
    check_text(&around, GROUP_COUNT_AROUND);

    let triple = Step {
        technique: Technique::GroupCount,
        actions: vec![Action::Place {
            cell: Cell::new(1, 7),
            hand: R,
        }],
        reason: Reason::GroupCount {
            line: Line::Row(1),
            hand: P,
            cells: vec![Cell::new(1, 0), Cell::new(1, 3)],
            pairs: vec![Edge::new(Cell::new(1, 1), Dir::Right)],
            capped: vec![],
            triples: vec![[Cell::new(1, 4), Cell::new(1, 5), Cell::new(1, 6)]],
        },
    };
    check_text(&triple, GROUP_COUNT_TRIPLE);
}

#[test]
fn a_balanced_block() {
    let step = first_step(
        "
        +-------------+
        | . . R . PxR |
        |         x   |
        | . RxP . R . |
        |     =       |
        | . . P . .x. |
        |           = |
        | . . R . . . |
        |             |
        | . . .=. .=. |
        |             |
        | . . . P . . |
        +-------------+",
    );
    check(
        &step,
        json!({
            "technique": "balanced-block",
            "actions": [{ "kind": "place", "cell": { "row": 5, "col": 5 }, "hand": 1 }],
            "reason": {
                "kind": "balanced-block",
                "line": { "col": 5 },
                "blocks": [{ "row": 2, "col": 5, "dir": "down" }],
                "pairs": [],
                "hand": 0,
                "cells": [{ "row": 0, "col": 5 }]
            }
        }),
    );
}

#[test]
fn a_line_enumeration() {
    let step = first_step(
        "
        +-------------+
        | . . . . . . |
        |       =     |
        | . . . . . . |
        |             |
        | .=. . . . . |
        |             |
        | . . R P . . |
        |             |
        | . . .=. . . |
        |   =         |
        | . . . .x. . |
        +-------------+",
    );
    check(
        &step,
        json!({
            "technique": "line-enumeration",
            "actions": [{ "kind": "place", "cell": { "row": 4, "col": 3 }, "hand": 0 }],
            "reason": {
                "kind": "line-enumeration",
                "line": { "col": 3 },
                "total": 2,
                "completions": [[0, 0, 1, 1, 0, 1], [1, 1, 0, 1, 0, 0]]
            }
        }),
    );
}

/// A board with a rectangle of which every side has a link of another kind.
const RECTANGLE: &str = "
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
fn a_rectangle() {
    let json = json!({
        "technique": "rectangle",
        "actions": [
            { "kind": "place", "cell": { "row": 0, "col": 0 }, "hand": 0 },
            { "kind": "place", "cell": { "row": 2, "col": 0 }, "hand": 1 },
            { "kind": "place", "cell": { "row": 3, "col": 0 }, "hand": 1 }
        ],
        "reason": {
            "kind": "rectangle",
            "line": { "col": 0 },
            "cells": [{ "row": 2, "col": 0 }, { "row": 3, "col": 0 }],
            "relation": "same",
            "sides": [
                {
                    "cells": [{ "row": 2, "col": 0 }, { "row": 2, "col": 1 }],
                    "relation": "differ",
                    "why": {
                        "kind": "count",
                        "line": { "row": 2 },
                        "pairs": [{ "row": 2, "col": 2, "dir": "right" }]
                    }
                },
                {
                    "cells": [{ "row": 2, "col": 1 }, { "row": 3, "col": 1 }],
                    "relation": "differ",
                    "why": {
                        "kind": "equal-pair",
                        "edge": { "row": 1, "col": 1, "dir": "down" }
                    }
                },
                {
                    "cells": [{ "row": 3, "col": 1 }, { "row": 3, "col": 0 }],
                    "relation": "same",
                    "why": { "kind": "sign", "edge": { "row": 3, "col": 0, "dir": "right" } }
                }
            ],
            "total": 1,
            "completions": [[0, 0, 1, 1]]
        }
    });
    check(&first_step(RECTANGLE), json);
}

/// The step on a board with a rectangle that rests on the list of the ways of
/// a line, as text: a person who compares two documents sees the order of the
/// fields.
const RECTANGLE_WITH_A_LIST: &str = concat!(
    r#"{"technique":"rectangle","actions":["#,
    r#"{"kind":"place","cell":{"row":0,"col":0},"hand":0},"#,
    r#"{"kind":"place","cell":{"row":0,"col":2},"hand":1},"#,
    r#"{"kind":"place","cell":{"row":0,"col":3},"hand":1}],"#,
    r#""reason":{"kind":"rectangle","line":{"row":0},"#,
    r#""cells":[{"row":0,"col":2},{"row":0,"col":3}],"relation":"same","sides":["#,
    r#"{"cells":[{"row":0,"col":2},{"row":1,"col":2}],"relation":"differ","#,
    r#""why":{"kind":"sign","edge":{"row":0,"col":2,"dir":"down"}}},"#,
    r#"{"cells":[{"row":1,"col":2},{"row":1,"col":3}],"relation":"differ","#,
    r#""why":{"kind":"sign","edge":{"row":1,"col":2,"dir":"right"}}},"#,
    r#"{"cells":[{"row":1,"col":3},{"row":0,"col":3}],"relation":"same","#,
    r#""why":{"kind":"list","line":{"col":3},"total":2,"#,
    r#""completions":[[0,0,1,1],[1,1,0,0]]}}],"#,
    r#""total":1,"completions":[[0,0,1,1]]}}"#,
);

#[test]
fn a_rectangle_with_a_list() {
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
    check_text(&step, RECTANGLE_WITH_A_LIST);
}

/// A board on which a paper in the first cell of the third row would force
/// two hands into one cell: the cell behind it is a rock and passes the
/// rock down, while the first column, with its `x` and the paper, leaves a
/// rock for its last cell, which fills the last row with rocks.
const CONFLICT: &str = "
    +---------+
    | . . . . |
    | x   x   |
    | . . .x. |
    |         |
    | .x. . . |
    |   =     |
    | . . . R |
    +---------+";

#[test]
fn a_what_if_that_ends_in_a_conflict() {
    check(
        &what_if(CONFLICT),
        json!({
            "technique": "what-if-short",
            "actions": [{ "kind": "place", "cell": { "row": 2, "col": 0 }, "hand": 0 }],
            "reason": {
                "kind": "what-if",
                "cell": { "row": 2, "col": 0 },
                "assumed": 1,
                "chain": [
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 1 }, "hand": 0 },
                        "reason": {
                            "kind": "sign",
                            "edge": { "row": 2, "col": 0, "dir": "right" },
                            "sign": "differ",
                            "from": { "row": 2, "col": 0 },
                            "hand": 1
                        }
                    },
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 3, "col": 0 }, "hand": 0 },
                        "reason": {
                            "kind": "cross-pair-count",
                            "line": { "col": 0 },
                            "pairs": [{ "row": 0, "col": 0, "dir": "down" }],
                            "hand": 1,
                            "cells": [{ "row": 2, "col": 0 }]
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 3, "col": 1 }, "hand": 0 },
                        "reason": {
                            "kind": "sign",
                            "edge": { "row": 2, "col": 1, "dir": "down" },
                            "sign": "same",
                            "from": { "row": 2, "col": 1 },
                            "hand": 0
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 3, "col": 1 }, "hand": 1 },
                        "reason": {
                            "kind": "quota-full",
                            "line": { "row": 3 },
                            "hand": 0,
                            "cells": [{ "row": 3, "col": 0 }, { "row": 3, "col": 3 }]
                        }
                    }
                ],
                "contradiction": { "kind": "conflict", "cell": { "row": 3, "col": 1 } }
            }
        }),
    );
}

#[test]
fn a_what_if_that_ends_in_three_equal_hands() {
    let step = what_if(
        "
        +---------+
        | . . . . |
        |         |
        | . .=. . |
        |   =     |
        | . .=. . |
        |         |
        | . . R . |
        +---------+",
    );
    // Both ends of the pair under the assumed paper are moves of the
    // chain, each with the reason that fills the two of them.
    check(
        &step,
        json!({
            "technique": "what-if-short",
            "actions": [{ "kind": "place", "cell": { "row": 0, "col": 1 }, "hand": 0 }],
            "reason": {
                "kind": "what-if",
                "cell": { "row": 0, "col": 1 },
                "assumed": 1,
                "chain": [
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 1, "col": 1 }, "hand": 0 },
                        "reason": {
                            "kind": "equal-pair-capped",
                            "line": { "col": 1 },
                            "edge": { "row": 1, "col": 1, "dir": "down" },
                            "cap": { "row": 0, "col": 1 },
                            "hand": 1
                        }
                    },
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 1 }, "hand": 0 },
                        "reason": {
                            "kind": "equal-pair-capped",
                            "line": { "col": 1 },
                            "edge": { "row": 1, "col": 1, "dir": "down" },
                            "cap": { "row": 0, "col": 1 },
                            "hand": 1
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 1, "col": 2 }, "hand": 0 },
                        "reason": {
                            "kind": "sign",
                            "edge": { "row": 1, "col": 1, "dir": "right" },
                            "sign": "same",
                            "from": { "row": 1, "col": 1 },
                            "hand": 0
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 2 }, "hand": 0 },
                        "reason": {
                            "kind": "sign",
                            "edge": { "row": 2, "col": 1, "dir": "right" },
                            "sign": "same",
                            "from": { "row": 2, "col": 1 },
                            "hand": 0
                        }
                    }
                ],
                "contradiction": {
                    "kind": "rule",
                    "violation": { "kind": "triple", "line": { "col": 2 }, "start": 1, "hand": 0 }
                }
            }
        }),
    );
}

#[test]
fn a_what_if_that_ends_in_a_hand_too_many() {
    let step = what_if(
        "
        +---------+
        | . . R . |
        |         |
        | . R . . |
        |       = |
        | P . . . |
        |         |
        | .x.x. . |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "what-if-short",
            "actions": [{ "kind": "place", "cell": { "row": 0, "col": 1 }, "hand": 1 }],
            "reason": {
                "kind": "what-if",
                "cell": { "row": 0, "col": 1 },
                "assumed": 0,
                "chain": [
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 0, "col": 0 }, "hand": 1 },
                        "reason": {
                            "kind": "pair",
                            "line": { "row": 0 },
                            "cells": [{ "row": 0, "col": 1 }, { "row": 0, "col": 2 }],
                            "hand": 0
                        }
                    },
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 0, "col": 3 }, "hand": 1 },
                        "reason": {
                            "kind": "pair",
                            "line": { "row": 0 },
                            "cells": [{ "row": 0, "col": 1 }, { "row": 0, "col": 2 }],
                            "hand": 0
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 1, "col": 0 }, "hand": 0 },
                        "reason": {
                            "kind": "sandwich",
                            "line": { "col": 0 },
                            "cells": [{ "row": 0, "col": 0 }, { "row": 2, "col": 0 }],
                            "hand": 1
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 1, "col": 3 }, "hand": 0 },
                        "reason": {
                            "kind": "equal-pair-capped",
                            "line": { "col": 3 },
                            "edge": { "row": 1, "col": 3, "dir": "down" },
                            "cap": { "row": 0, "col": 3 },
                            "hand": 1
                        }
                    }
                ],
                "contradiction": {
                    "kind": "rule",
                    "violation": { "kind": "quota", "line": { "row": 1 }, "hand": 0, "count": 3 }
                }
            }
        }),
    );
}

#[test]
fn a_what_if_that_ends_in_a_broken_sign() {
    let step = what_if(
        "
        +---------+
        | . . .x. |
        | x   =   |
        | . .x.x. |
        |   x     |
        | P . . . |
        |         |
        | R . . . |
        +---------+",
    );
    check(
        &step,
        json!({
            "technique": "what-if-short",
            "actions": [{ "kind": "place", "cell": { "row": 2, "col": 3 }, "hand": 0 }],
            "reason": {
                "kind": "what-if",
                "cell": { "row": 2, "col": 3 },
                "assumed": 1,
                "chain": [
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 1 }, "hand": 0 },
                        "reason": {
                            "kind": "quota-full",
                            "line": { "row": 2 },
                            "hand": 1,
                            "cells": [{ "row": 2, "col": 0 }, { "row": 2, "col": 3 }]
                        }
                    },
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 2 }, "hand": 0 },
                        "reason": {
                            "kind": "quota-full",
                            "line": { "row": 2 },
                            "hand": 1,
                            "cells": [{ "row": 2, "col": 0 }, { "row": 2, "col": 3 }]
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 1, "col": 1 }, "hand": 1 },
                        "reason": {
                            "kind": "sign",
                            "edge": { "row": 1, "col": 1, "dir": "down" },
                            "sign": "differ",
                            "from": { "row": 2, "col": 1 },
                            "hand": 0
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 1, "col": 2 }, "hand": 1 },
                        "reason": {
                            "kind": "equal-pair-capped",
                            "line": { "col": 2 },
                            "edge": { "row": 0, "col": 2, "dir": "down" },
                            "cap": { "row": 2, "col": 2 },
                            "hand": 0
                        }
                    }
                ],
                "contradiction": {
                    "kind": "rule",
                    "violation": {
                        "kind": "sign",
                        "edge": { "row": 1, "col": 1, "dir": "right" }
                    }
                }
            }
        }),
    );
}

/// A board on which a rock in the second cell of the second row leads to
/// three rocks in a row over five deductions.
const LONG: &str = "
    +---------+
    | . .=. . |
    | x       |
    | . . P . |
    |   =     |
    | . . . . |
    |         |
    | .=. . . |
    +---------+";

#[test]
fn a_long_what_if_with_witnesses_of_a_broken_sign() {
    // The chain has five deductions, more than a short what-if may have,
    // and they fill eight cells. Three of them are a last-one whose
    // blocked cells would break a sign. Outside a chain no step has such
    // a witness: a cheaper technique always fills an empty cell at a sign
    // that a last-one could run into.
    assert!(LogicConfig::default().short_chain < 5);
    check(
        &what_if(LONG),
        json!({
            "technique": "what-if-long",
            "actions": [{ "kind": "place", "cell": { "row": 1, "col": 1 }, "hand": 1 }],
            "reason": {
                "kind": "what-if",
                "cell": { "row": 1, "col": 1 },
                "assumed": 0,
                "chain": [
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 0, "col": 1 }, "hand": 1 },
                        "reason": {
                            "kind": "last-one",
                            "line": { "col": 1 },
                            "hand": 0,
                            "cells": [{ "row": 1, "col": 1 }],
                            "blocked": [
                                {
                                    "cell": { "row": 0, "col": 1 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 1, "col": 1, "dir": "down" }
                                    }
                                },
                                {
                                    "cell": { "row": 3, "col": 1 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 1, "col": 1, "dir": "down" }
                                    }
                                }
                            ],
                            "free": [{ "row": 2, "col": 1 }]
                        }
                    },
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 1 }, "hand": 0 },
                        "reason": {
                            "kind": "last-one",
                            "line": { "col": 1 },
                            "hand": 0,
                            "cells": [{ "row": 1, "col": 1 }],
                            "blocked": [
                                {
                                    "cell": { "row": 0, "col": 1 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 1, "col": 1, "dir": "down" }
                                    }
                                },
                                {
                                    "cell": { "row": 3, "col": 1 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 1, "col": 1, "dir": "down" }
                                    }
                                }
                            ],
                            "free": [{ "row": 2, "col": 1 }]
                        }
                    },
                    {
                        "round": 1,
                        "action": { "kind": "place", "cell": { "row": 3, "col": 1 }, "hand": 1 },
                        "reason": {
                            "kind": "last-one",
                            "line": { "col": 1 },
                            "hand": 0,
                            "cells": [{ "row": 1, "col": 1 }],
                            "blocked": [
                                {
                                    "cell": { "row": 0, "col": 1 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 1, "col": 1, "dir": "down" }
                                    }
                                },
                                {
                                    "cell": { "row": 3, "col": 1 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 1, "col": 1, "dir": "down" }
                                    }
                                }
                            ],
                            "free": [{ "row": 2, "col": 1 }]
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 3, "col": 0 }, "hand": 1 },
                        "reason": {
                            "kind": "sign",
                            "edge": { "row": 3, "col": 0, "dir": "right" },
                            "sign": "same",
                            "from": { "row": 3, "col": 1 },
                            "hand": 1
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 0, "col": 0 }, "hand": 0 },
                        "reason": {
                            "kind": "last-one",
                            "line": { "row": 0 },
                            "hand": 1,
                            "cells": [{ "row": 0, "col": 1 }],
                            "blocked": [
                                {
                                    "cell": { "row": 0, "col": 0 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 0, "col": 1, "dir": "right" }
                                    }
                                },
                                {
                                    "cell": { "row": 0, "col": 3 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 0, "col": 1, "dir": "right" }
                                    }
                                }
                            ],
                            "free": [{ "row": 0, "col": 2 }]
                        }
                    },
                    {
                        "round": 2,
                        "action": { "kind": "place", "cell": { "row": 0, "col": 2 }, "hand": 1 },
                        "reason": {
                            "kind": "last-one",
                            "line": { "row": 0 },
                            "hand": 1,
                            "cells": [{ "row": 0, "col": 1 }],
                            "blocked": [
                                {
                                    "cell": { "row": 0, "col": 0 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 0, "col": 1, "dir": "right" }
                                    }
                                },
                                {
                                    "cell": { "row": 0, "col": 3 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 0, "col": 1, "dir": "right" }
                                    }
                                }
                            ],
                            "free": [{ "row": 0, "col": 2 }]
                        }
                    },
                    {
                        "round": 3,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 2 }, "hand": 0 },
                        "reason": {
                            "kind": "pair",
                            "line": { "col": 2 },
                            "cells": [{ "row": 0, "col": 2 }, { "row": 1, "col": 2 }],
                            "hand": 1
                        }
                    },
                    {
                        "round": 3,
                        "action": { "kind": "place", "cell": { "row": 2, "col": 0 }, "hand": 0 },
                        "reason": {
                            "kind": "last-one",
                            "line": { "col": 0 },
                            "hand": 0,
                            "cells": [{ "row": 0, "col": 0 }],
                            "blocked": [
                                {
                                    "cell": { "row": 1, "col": 0 },
                                    "witness": {
                                        "kind": "sign",
                                        "edge": { "row": 0, "col": 0, "dir": "down" }
                                    }
                                }
                            ],
                            "free": [{ "row": 2, "col": 0 }]
                        }
                    }
                ],
                "contradiction": {
                    "kind": "rule",
                    "violation": { "kind": "triple", "line": { "row": 2 }, "start": 0, "hand": 0 }
                }
            }
        }),
    );
}

#[test]
fn the_parts_of_a_reason_have_their_own_shapes() {
    let cell = Cell::new(0, 3);
    let edge = Edge::new(Cell::new(0, 2), Dir::Right);
    let sign = Witness::Sign { edge };
    check(
        &sign,
        json!({ "kind": "sign", "edge": { "row": 0, "col": 2, "dir": "right" } }),
    );
    let triple = Witness::Triple {
        cells: [Cell::new(0, 0), Cell::new(0, 1), Cell::new(0, 2)],
        hand: P,
    };
    check(
        &triple,
        json!({
            "kind": "triple",
            "cells": [{ "row": 0, "col": 0 }, { "row": 0, "col": 1 }, { "row": 0, "col": 2 }],
            "hand": 1
        }),
    );
    check(
        &Blocked {
            cell,
            witness: sign,
        },
        json!({
            "cell": { "row": 0, "col": 3 },
            "witness": { "kind": "sign", "edge": { "row": 0, "col": 2, "dir": "right" } }
        }),
    );
    check(
        &CappedPair {
            cells: [Cell::new(0, 1), Cell::new(0, 2)],
            cap: cell,
        },
        json!({
            "cells": [{ "row": 0, "col": 1 }, { "row": 0, "col": 2 }],
            "cap": { "row": 0, "col": 3 }
        }),
    );
    check(
        &Contradiction::Conflict { cell },
        json!({ "kind": "conflict", "cell": { "row": 0, "col": 3 } }),
    );
    check(
        &Contradiction::Rule {
            violation: Violation::Sign { edge },
        },
        json!({
            "kind": "rule",
            "violation": { "kind": "sign", "edge": { "row": 0, "col": 2, "dir": "right" } }
        }),
    );
    // A move of a chain is its round, its action and its reason. The
    // premises, by which the solver finds the chain, are not written.
    let implication = Implication {
        round: 2,
        action: Action::Place { cell, hand: R },
        reason: Reason::Sign {
            edge,
            sign: Sign::Differ,
            from: Cell::new(0, 2),
            hand: P,
        },
    };
    check(
        &implication,
        json!({
            "round": 2,
            "action": { "kind": "place", "cell": { "row": 0, "col": 3 }, "hand": 0 },
            "reason": {
                "kind": "sign",
                "edge": { "row": 0, "col": 2, "dir": "right" },
                "sign": "differ",
                "from": { "row": 0, "col": 2 },
                "hand": 1
            }
        }),
    );
}

/// A puzzle with one solution that the techniques of the lowest tier
/// find.
const SMALL: &str = "
    +---------+
    | .=. . . |
    |         |
    | .xR . . |
    |         |
    | . . . . |
    |       x |
    | P . . . |
    +---------+";

/// The solution of [`SMALL`].
const SMALL_SOLUTION: [[Hand; 4]; 4] = [[R, R, P, P], [P, R, P, R], [R, P, R, P], [P, P, R, R]];

#[test]
fn a_relation_is_its_name() {
    check(&Relation::Same, json!("same"));
    check(&Relation::Differ, json!("differ"));
    assert_eq!(
        refused::<Relation>(json!("equal")),
        "`equal` is not the name of a relation; expected one of: same, differ"
    );
    for other in [json!(0), json!({ "same": null }), json!(["same"])] {
        assert!(refused::<Relation>(other).contains("expected the name of a relation"));
    }
}

#[test]
fn a_hint_with_a_step() {
    let puzzle = puzzle(SMALL);
    let board = Board::new(puzzle.givens().clone());
    let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
    // The step is a field of its own and not spread out next to the kind.
    check(
        &hint,
        json!({
            "kind": "step",
            "step": {
                "technique": "sign",
                "actions": [{ "kind": "place", "cell": { "row": 1, "col": 0 }, "hand": 1 }],
                "reason": {
                    "kind": "sign",
                    "edge": { "row": 1, "col": 0, "dir": "right" },
                    "sign": "differ",
                    "from": { "row": 1, "col": 1 },
                    "hand": 0
                }
            }
        }),
    );
}

#[test]
fn a_hint_with_mistakes() {
    let puzzle = puzzle(SMALL);
    let mut board = Board::new(puzzle.givens().clone());
    // Two wrong entries, the later one first, and a right one.
    board.set(Cell::new(2, 3), Some(R));
    board.set(Cell::new(0, 1), Some(P));
    board.set(Cell::new(2, 0), Some(R));
    let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
    check(
        &hint,
        json!({
            "kind": "mistakes",
            "cells": [{ "row": 0, "col": 1 }, { "row": 2, "col": 3 }]
        }),
    );
}

#[test]
fn a_hint_on_a_solved_board() {
    let puzzle = puzzle(SMALL);
    let mut board = Board::new(puzzle.givens().clone());
    for cell in Cell::all(4) {
        let hand = SMALL_SOLUTION[usize::from(cell.row)][usize::from(cell.col)];
        board.set(cell, Some(hand));
    }
    let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
    check(&hint, json!({ "kind": "solved" }));
}

#[test]
fn a_hint_of_a_solver_that_is_stuck() {
    // The equal pair of the first row needs its cap, and the solver may
    // only use the techniques of the lowest tier.
    let puzzle = puzzle(
        "
        +---------+
        | R .=. . |
        |         |
        | P . . . |
        |         |
        | P R P R |
        |         |
        | R P R P |
        +---------+",
    );
    let board = Board::new(puzzle.givens().clone());
    let easy = LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Easy,
        ..LogicConfig::default()
    });
    let hint = easy.hint(&puzzle, &board).unwrap();
    check(&hint, json!({ "kind": "stuck" }));
}

#[test]
fn the_fields_are_written_in_the_order_of_the_contract() {
    // A reader of JSON does not care, but a person who compares two
    // documents does.
    let text = serde_json::to_string(&what_if(CONFLICT)).unwrap();
    assert!(text.starts_with(concat!(
        r#"{"technique":"what-if-short","#,
        r#""actions":[{"kind":"place","cell":{"row":2,"col":0},"hand":0}],"#,
        r#""reason":{"kind":"what-if","cell":{"row":2,"col":0},"assumed":1,"#,
        r#""chain":[{"round":1,"action":{"kind":"place","cell":{"row":2,"col":1},"hand":0},"#,
        r#""reason":{"kind":"sign","edge":{"row":2,"col":0,"dir":"right"},"#,
        r#""sign":"differ","from":{"row":2,"col":0},"hand":1}},"#,
    )));
    assert!(text.ends_with(r#"],"contradiction":{"kind":"conflict","cell":{"row":3,"col":1}}}}"#));

    let hint = Hint::Mistakes {
        cells: vec![Cell::new(0, 1)],
    };
    assert_eq!(
        serde_json::to_string(&hint).unwrap(),
        r#"{"kind":"mistakes","cells":[{"row":0,"col":1}]}"#
    );
    assert_eq!(
        serde_json::to_string(&Hint::Solved).unwrap(),
        r#"{"kind":"solved"}"#
    );
}

/// The JSON of a step with a pair, for the tests that change it.
fn pair_json() -> Value {
    json!({
        "technique": "pair",
        "actions": [{ "kind": "place", "cell": { "row": 1, "col": 2 }, "hand": 1 }],
        "reason": {
            "kind": "pair",
            "line": { "row": 1 },
            "cells": [{ "row": 1, "col": 0 }, { "row": 1, "col": 1 }],
            "hand": 0
        }
    })
}

#[test]
fn an_unknown_field_is_refused() {
    assert!(serde_json::from_value::<Step>(pair_json()).is_ok());

    let mut step = pair_json();
    step["difficulty"] = json!("easy");
    assert!(refused::<Step>(step).contains("unknown field `difficulty`"));

    let mut step = pair_json();
    step["reason"]["cap"] = json!({ "row": 1, "col": 3 });
    assert!(refused::<Step>(step).contains("unknown field `cap`"));

    let mut step = pair_json();
    step["actions"][0]["note"] = json!(true);
    assert!(refused::<Step>(step).contains("unknown field `note`"));

    let witness =
        json!({ "kind": "sign", "edge": { "row": 0, "col": 0, "dir": "down" }, "hand": 0 });
    assert!(refused::<Witness>(witness).contains("unknown field `hand`"));
    let blocked = json!({
        "cell": { "row": 0, "col": 0 },
        "witness": { "kind": "sign", "edge": { "row": 0, "col": 0, "dir": "down" } },
        "free": false
    });
    assert!(refused::<Blocked>(blocked).contains("unknown field `free`"));
    let capped = json!({
        "cells": [{ "row": 0, "col": 0 }, { "row": 0, "col": 1 }],
        "cap": { "row": 0, "col": 2 },
        "hand": 0
    });
    assert!(refused::<CappedPair>(capped).contains("unknown field `hand`"));
    let mut step: Value = serde_json::from_str(LAST_PAIR).unwrap();
    step["reason"]["free"] = json!([]);
    assert!(refused::<Step>(step).contains("unknown field `free`"));
    let mut step: Value = serde_json::from_str(GROUP_COUNT_TRIPLE).unwrap();
    step["reason"]["blocks"] = json!([]);
    assert!(refused::<Step>(step).contains("unknown field `blocks`"));
    let mut step: Value = serde_json::from_str(RECTANGLE_WITH_A_LIST).unwrap();
    step["reason"]["opposite"] = json!({ "row": 1 });
    assert!(refused::<Step>(step).contains("unknown field `opposite`"));
    let mut step: Value = serde_json::from_str(RECTANGLE_WITH_A_LIST).unwrap();
    step["reason"]["sides"][0]["line"] = json!({ "col": 2 });
    assert!(refused::<Step>(step).contains("unknown field `line`"));
    let mut step: Value = serde_json::from_str(RECTANGLE_WITH_A_LIST).unwrap();
    step["reason"]["sides"][0]["why"]["sign"] = json!("differ");
    assert!(refused::<Step>(step).contains("unknown field `sign`"));
    let contradiction = json!({ "kind": "conflict", "cell": { "row": 0, "col": 0 }, "round": 2 });
    assert!(refused::<Contradiction>(contradiction).contains("unknown field `round`"));
    let implication = json!({
        "round": 1,
        "action": pair_json()["actions"][0],
        "reason": pair_json()["reason"],
        "premises": []
    });
    assert!(refused::<Implication>(implication).contains("unknown field `premises`"));

    // Also next to the kind of a hint that has no field.
    for kind in ["solved", "stuck"] {
        let hint = json!({ "kind": kind, "cells": [] });
        assert!(
            refused::<Hint>(hint).contains("unknown field `cells`"),
            "{kind}"
        );
    }
    let hint = json!({ "kind": "step", "step": pair_json(), "cells": [] });
    assert!(refused::<Hint>(hint).contains("unknown field `cells`"));
}

#[test]
fn a_missing_or_wrong_field_is_refused() {
    let mut step = pair_json();
    step.as_object_mut().unwrap().remove("actions");
    assert!(refused::<Step>(step).contains("missing field `actions`"));

    let mut step = pair_json();
    step["reason"].as_object_mut().unwrap().remove("hand");
    assert!(refused::<Step>(step).contains("missing field `hand`"));

    let mut step = pair_json();
    step["reason"].as_object_mut().unwrap().remove("kind");
    assert!(refused::<Step>(step).contains("missing field `kind`"));

    let mut step = pair_json();
    step["reason"]["kind"] = json!("triple");
    assert!(refused::<Step>(step).contains("unknown variant `triple`"));

    // The kind of the reason of a what-if is not the name of a technique,
    // and the other way round.
    let mut step = pair_json();
    step["technique"] = json!("what-if");
    assert!(refused::<Step>(step).contains("`what-if` is not the name of a technique"));
    let mut step = pair_json();
    step["reason"]["kind"] = json!("what-if-short");
    assert!(refused::<Step>(step).contains("unknown variant `what-if-short`"));

    // A pair has two cells, and a field that is there holds its value.
    let mut step = pair_json();
    step["reason"]["cells"] = json!([{ "row": 1, "col": 0 }]);
    assert!(refused::<Step>(step).contains("invalid length 1"));
    let mut step = pair_json();
    let third = json!({ "row": 1, "col": 2 });
    step["reason"]["cells"].as_array_mut().unwrap().push(third);
    assert!(refused::<Step>(step).contains("invalid length 3"));
    let mut step = pair_json();
    step["reason"]["hand"] = Value::Null;
    assert!(refused::<Step>(step).contains("invalid type: null"));
    let mut step = pair_json();
    step["reason"]["hand"] = json!(3);
    assert!(refused::<Step>(step).contains("expected 0, 1 or 2"));

    // A reason of the newer kinds lists all of its fields, also an empty
    // list, and its parts have their sizes.
    let mut step: Value = serde_json::from_str(LAST_PAIR).unwrap();
    step["reason"].as_object_mut().unwrap().remove("witness");
    assert!(refused::<Step>(step).contains("missing field `witness`"));
    let mut step: Value = serde_json::from_str(GROUP_COUNT_TRIPLE).unwrap();
    step["reason"].as_object_mut().unwrap().remove("capped");
    assert!(refused::<Step>(step).contains("missing field `capped`"));
    let mut step: Value = serde_json::from_str(GROUP_COUNT_TRIPLE).unwrap();
    step["reason"]["triples"][0].as_array_mut().unwrap().pop();
    assert!(refused::<Step>(step).contains("invalid length 2"));
    let mut step: Value = serde_json::from_str(GROUP_COUNT_CAPPED).unwrap();
    step["reason"]["capped"][0]
        .as_object_mut()
        .unwrap()
        .remove("cap");
    assert!(refused::<Step>(step).contains("missing field `cap`"));
    let mut step: Value = serde_json::from_str(GROUP_COUNT_CAPPED).unwrap();
    let third = json!({ "row": 7, "col": 3 });
    let cells = &mut step["reason"]["capped"][0]["cells"];
    cells.as_array_mut().unwrap().push(third);
    assert!(refused::<Step>(step).contains("invalid length 3"));

    // A rectangle has three sides of two cells each, and each has its link.
    let refused_with = |change: &dyn Fn(&mut Value)| {
        let mut step: Value = serde_json::from_str(RECTANGLE_WITH_A_LIST).unwrap();
        change(&mut step["reason"]);
        refused::<Step>(step)
    };
    let remove = |part: &mut Value, field: &str| {
        part.as_object_mut().unwrap().remove(field);
    };
    assert!(refused_with(&|reason| remove(reason, "relation")).contains("field `relation`"));
    let two = |reason: &mut Value| drop(reason["sides"].as_array_mut().unwrap().pop());
    assert!(refused_with(&two).contains("invalid length 2"));
    let one = |reason: &mut Value| drop(reason["cells"].as_array_mut().unwrap().pop());
    assert!(refused_with(&one).contains("invalid length 1"));
    let no_why = |reason: &mut Value| remove(&mut reason["sides"][1], "why");
    assert!(refused_with(&no_why).contains("missing field `why`"));
    let no_total = |reason: &mut Value| remove(&mut reason["sides"][2]["why"], "total");
    assert!(refused_with(&no_total).contains("missing field `total`"));
    let link = |reason: &mut Value| reason["sides"][0]["why"]["kind"] = json!("pair");
    assert!(refused_with(&link).contains("unknown variant `pair`"));

    assert!(refused::<Hint>(json!({ "kind": "hint" })).contains("unknown variant `hint`"));
    assert!(refused::<Hint>(json!({ "kind": "mistakes" })).contains("missing field `cells`"));
    assert!(refused::<Hint>(json!({ "step": pair_json() })).contains("missing field `kind`"));
}

/// Every copy of `json` in which one field `kind`, at whatever depth, holds
/// a number in place of the name.
fn with_a_number_as_a_kind(json: &Value) -> Vec<Value> {
    let mut copies = Vec::new();
    let mut add = |key: &dyn Fn(&mut Value) -> &mut Value, part: &Value| {
        for part in with_a_number_as_a_kind(part) {
            let mut copy = json.clone();
            *key(&mut copy) = part;
            copies.push(copy);
        }
    };
    match json {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                add(&|copy| &mut copy[index], item);
            }
        }
        Value::Object(fields) => {
            for (name, field) in fields {
                add(&|copy| &mut copy[name], field);
            }
            if fields.contains_key("kind") {
                // Every type with a kind has a first and a second one.
                for number in [0, 1] {
                    let mut copy = json.clone();
                    copy["kind"] = json!(number);
                    copies.push(copy);
                }
            }
        }
        _ => {}
    }
    copies
}

/// Checks that no kind in the step of `json` can be a number.
fn check_kinds(json: &Value) {
    assert!(serde_json::from_value::<Step>(json.clone()).is_ok());
    let copies = with_a_number_as_a_kind(json);
    assert!(copies.len() >= 4, "an action and a reason: {json}");
    for copy in copies {
        // As a value and as text, which are two readers.
        let read = serde_json::from_str::<Step>(&copy.to_string());
        for message in [refused::<Step>(copy.clone()), read.unwrap_err().to_string()] {
            assert!(message.contains("expected a string"), "{message}: {copy}");
        }
    }
}

#[test]
fn a_kind_is_read_from_its_name_and_not_from_a_number() {
    let steps = [CONFLICT, LONG].map(|text| serde_json::to_value(what_if(text)).unwrap());
    for json in &steps {
        check_kinds(json);
    }
    // A what-if has kinds inside of kinds: those of the moves, of their
    // reasons, of the witnesses and of what is broken in the end.
    let count = steps
        .each_ref()
        .map(|json| with_a_number_as_a_kind(json).len());
    assert!(count.iter().all(|&count| count > 20), "{count:?}");
    check_kinds(&serde_json::from_str(LAST_PAIR).unwrap());
    // Three actions, the reason and three links, each with two numbers.
    let rectangle = serde_json::to_value(first_step(RECTANGLE)).unwrap();
    assert_eq!(with_a_number_as_a_kind(&rectangle).len(), 14);
    check_kinds(&rectangle);
    for hint in [
        json!({ "kind": 2 }),
        json!({ "kind": 1, "step": pair_json() }),
    ] {
        assert!(refused::<Hint>(hint).contains("expected a string"));
    }
}

#[test]
fn a_list_of_the_field_values_is_not_read() {
    // A list is the other way in which the derived code would read a
    // value with named fields: the values in the order of the fields, or
    // the kind and then the fields.
    let action = pair_json()["actions"][0].clone();
    let reason = pair_json()["reason"].clone();
    let cell = json!({ "row": 0, "col": 0 });
    let edge = json!({ "row": 0, "col": 0, "dir": "down" });
    let line = json!({ "row": 1 });

    let step = json!(["pair", [action], reason]);
    assert!(refused::<Step>(step).contains("expected a map with the fields of a step"));
    let listed = json!(["place", cell, 1]);
    assert!(refused::<Action>(listed).contains("expected a map with the fields of an action"));
    let listed = json!(["pair", line, [cell, cell], 0]);
    assert!(refused::<Reason>(listed).contains("expected a map with the fields of a reason"));
    let listed = json!([cell, { "kind": "sign", "edge": edge }]);
    assert!(refused::<Blocked>(listed).contains("a map with the fields of a blocked cell"));
    let listed = json!(["sign", edge]);
    assert!(refused::<Witness>(listed).contains("a map with the fields of a witness"));
    let listed = json!([[cell, cell], cell]);
    assert!(refused::<CappedPair>(listed).contains("a map with the fields of a capped pair"));
    let side = json!([[cell, cell], "same", { "kind": "sign", "edge": edge }]);
    assert!(refused::<Side>(side).contains("a map with the fields of a side of a rectangle"));
    let link = json!(["sign", edge]);
    assert!(refused::<Link>(link).contains("a map with the fields of a link"));
    let listed = json!([1, action, reason]);
    assert!(refused::<Implication>(listed).contains("a map with the fields of a move of a chain"));
    let listed = json!(["conflict", cell]);
    assert!(refused::<Contradiction>(listed).contains("a map with the fields of a contradiction"));
    let listed = json!(["solved"]);
    assert!(refused::<Hint>(listed).contains("expected a map with the fields of a hint"));
    assert!(refused::<Hint>(json!("solved")).contains("expected a map with the fields of a hint"));

    // Nor inside another value.
    let mut step = pair_json();
    step["reason"] = json!(["pair", line, [cell, cell], 0]);
    assert!(refused::<Step>(step).contains("expected a map with the fields of a reason"));
    let mut step = pair_json();
    step["actions"] = json!([["place", cell, 1]]);
    assert!(refused::<Step>(step).contains("expected a map with the fields of an action"));
    let hint = json!({ "kind": "step", "step": ["pair", [action], reason] });
    assert!(refused::<Hint>(hint).contains("expected a map with the fields of a step"));
}

#[test]
fn every_step_of_a_solution_survives_json() {
    // A puzzle that needs a line enumeration, one that needs what-ifs of
    // both lengths, and the boards with a rectangle and with a what-if from
    // above, each followed to its solution.
    let enumeration = "
        +-------------+
        | . . . . . . |
        |       =     |
        | . . . . . . |
        |             |
        | .=. . . . . |
        |             |
        | . . R P . . |
        |             |
        | . . .=. . . |
        |   =         |
        | . . . .x. . |
        +-------------+";
    let what_ifs = "
        +-------------+
        | . . . . . . |
        |             |
        | .=. .x. . . |
        |             |
        | . . . . . . |
        |           x |
        | . . . . . P |
        | x           |
        | .x. . . .=. |
        |         =   |
        | . P . R . . |
        +-------------+";
    let mut techniques = Vec::new();
    for text in [enumeration, what_ifs, RECTANGLE, CONFLICT, LONG] {
        let result = LogicSolver::default().solve_with_difficulty(&puzzle(text));
        let result = result.unwrap();
        assert!(result.solution.is_some(), "{text}");
        for step in &result.steps {
            let json = serde_json::to_string(step).unwrap();
            assert_eq!(&serde_json::from_str::<Step>(&json).unwrap(), step);
            let hint = Hint::Step(step.clone());
            let json = serde_json::to_string(&hint).unwrap();
            assert_eq!(serde_json::from_str::<Hint>(&json).unwrap(), hint);
            techniques.push(step.technique);
        }
    }
    assert!(techniques.len() > 30);
    for technique in [
        Technique::Pair,
        Technique::Sandwich,
        Technique::Sign,
        Technique::QuotaFull,
        Technique::EqualPairCapped,
        Technique::EqualPairQuota,
        Technique::LineEnumeration,
        Technique::Rectangle,
        Technique::WhatIfShort,
        Technique::WhatIfLong,
    ] {
        assert!(techniques.contains(&technique), "{technique}");
    }
}
