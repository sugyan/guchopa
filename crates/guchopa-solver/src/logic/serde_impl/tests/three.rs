//! The JSON shapes of the three-hand game: one document per kind of
//! exclusion, of reason and of contradiction.

use serde_json::json;

use super::*;
use crate::logic::three::testing::{eliminate, excluded, linked, quota, unit};

/// A row and a column with a cell that they share.
const ROW: Line = Line::Row(1);
const COL: Line = Line::Col(2);

fn cell(row: u8, col: u8) -> Cell {
    Cell::new(row, col)
}

/// The edge from the shared cell to the right and the one downwards.
fn right() -> Edge {
    Edge::new(cell(1, 2), Dir::Right)
}

fn down() -> Edge {
    Edge::new(cell(1, 2), Dir::Down)
}

/// Every kind of exclusion with its document.
fn exclusions() -> [(Exclusion, Value); 7] {
    [
        (Exclusion::Noted, json!({ "kind": "noted" })),
        (
            Exclusion::Quota {
                line: ROW,
                cells: vec![cell(1, 0), cell(1, 5)],
            },
            json!({
                "kind": "quota",
                "line": { "row": 1 },
                "cells": [{ "row": 1, "col": 0 }, { "row": 1, "col": 5 }]
            }),
        ),
        (
            Exclusion::Triple {
                cells: [cell(1, 1), cell(1, 3)],
            },
            json!({
                "kind": "triple",
                "cells": [{ "row": 1, "col": 1 }, { "row": 1, "col": 3 }]
            }),
        ),
        (
            Exclusion::Differ { edge: right() },
            json!({ "kind": "differ", "edge": { "row": 1, "col": 2, "dir": "right" } }),
        ),
        (
            Exclusion::PairQuota {
                edge: down(),
                line: COL,
                cells: vec![cell(5, 2)],
            },
            json!({
                "kind": "pair-quota",
                "edge": { "row": 1, "col": 2, "dir": "down" },
                "line": { "col": 2 },
                "cells": [{ "row": 5, "col": 2 }]
            }),
        ),
        (
            Exclusion::PairCapped {
                edge: down(),
                cap: cell(3, 2),
            },
            json!({
                "kind": "pair-capped",
                "edge": { "row": 1, "col": 2, "dir": "down" },
                "cap": { "row": 3, "col": 2 }
            }),
        ),
        (
            Exclusion::Linked {
                edge: right(),
                via: cell(1, 3),
                hand: S,
                why: Box::new(Exclusion::Linked {
                    edge: Edge::new(cell(0, 3), Dir::Down),
                    via: cell(0, 3),
                    hand: P,
                    why: Box::new(Exclusion::Noted),
                }),
            },
            json!({
                "kind": "linked",
                "edge": { "row": 1, "col": 2, "dir": "right" },
                "via": { "row": 1, "col": 3 },
                "hand": 2,
                "why": {
                    "kind": "linked",
                    "edge": { "row": 0, "col": 3, "dir": "down" },
                    "via": { "row": 0, "col": 3 },
                    "hand": 1,
                    "why": { "kind": "noted" }
                }
            }),
        ),
    ]
}

/// A step of `linked-last-hand` as the solver takes it.
const LAST_HAND: &str = concat!(
    r#"{"technique":"linked-last-hand","#,
    r#""actions":[{"kind":"place","cell":{"row":1,"col":0},"hand":1}],"#,
    r#""reason":{"kind":"last-hand","cell":{"row":1,"col":0},"hand":1,"excluded":["#,
    r#"{"cell":{"row":1,"col":0},"hand":0,"why":{"kind":"pair-capped","#,
    r#""edge":{"row":1,"col":0,"dir":"down"},"cap":{"row":3,"col":0}}},"#,
    r#"{"cell":{"row":1,"col":0},"hand":2,"why":{"kind":"pair-quota","#,
    r#""edge":{"row":1,"col":0,"dir":"down"},"line":{"col":0},"#,
    r#""cells":[{"row":4,"col":0},{"row":8,"col":0}]}}]}}"#,
);

/// A step of `chained-last-place` as the solver takes it.
const LAST_PLACE: &str = concat!(
    r#"{"technique":"chained-last-place","actions":["#,
    r#"{"kind":"place","cell":{"row":2,"col":2},"hand":1},"#,
    r#"{"kind":"place","cell":{"row":5,"col":2},"hand":1}],"#,
    r#""reason":{"kind":"last-place","line":{"col":2},"hand":1,"cells":[],"blocked":["#,
    r#"{"cell":{"row":3,"col":2},"hand":1,"why":{"kind":"quota","line":{"row":3},"#,
    r#""cells":[{"row":3,"col":1},{"row":3,"col":4}]}},"#,
    r#"{"cell":{"row":4,"col":2},"hand":1,"why":{"kind":"linked","#,
    r#""edge":{"row":4,"col":2,"dir":"right"},"via":{"row":4,"col":3},"hand":2,"#,
    r#""why":{"kind":"linked","edge":{"row":3,"col":3,"dir":"down"},"#,
    r#""via":{"row":3,"col":3},"hand":1,"why":{"kind":"quota","line":{"row":3},"#,
    r#""cells":[{"row":3,"col":1},{"row":3,"col":4}]}}}}]}}"#,
);

/// A step of `line-count` as the solver takes it.
const LINE_COUNT: &str = concat!(
    r#"{"technique":"line-count","actions":["#,
    r#"{"kind":"eliminate","cell":{"row":1,"col":4},"hand":0}],"#,
    r#""reason":{"kind":"line-count","line":{"col":4},"hand":0,"need":1,"#,
    r#""cells":[{"row":5,"col":4}],"units":["#,
    r#"{"cells":[{"row":1,"col":4}],"states":["#,
    r#"{"hands":[0],"count":1,"status":"refuted"},"#,
    r#"{"hands":[1],"count":0,"status":"kept"},"#,
    r#"{"hands":[2],"count":0,"status":"kept"}]},"#,
    r#"{"cells":[{"row":2,"col":4},{"row":3,"col":4},{"row":4,"col":4}],"states":["#,
    r#"{"hands":[0,1,2],"count":1,"status":"kept"},"#,
    r#"{"hands":[1,2,0],"count":1,"status":"kept"},"#,
    r#"{"hands":[2,0,1],"count":1,"status":"kept"}]}]}}"#,
);

/// A step of `hand-fit` as the solver takes it.
const HAND_FIT: &str = concat!(
    r#"{"technique":"hand-fit","actions":["#,
    r#"{"kind":"eliminate","cell":{"row":4,"col":2},"hand":1},"#,
    r#"{"kind":"eliminate","cell":{"row":4,"col":3},"hand":1},"#,
    r#"{"kind":"eliminate","cell":{"row":4,"col":4},"hand":2}],"#,
    r#""reason":{"kind":"hand-fit","line":{"row":4},"hand":2,"need":2,"cells":[],"units":["#,
    r#"{"cells":[{"row":4,"col":0},{"row":4,"col":1}],"states":["#,
    r#"{"hands":[0,0],"count":0,"status":"kept"},"#,
    r#"{"hands":[1,1],"count":0,"status":"kept"},"#,
    r#"{"hands":[2,2],"count":2,"status":"kept"}]},"#,
    r#"{"cells":[{"row":4,"col":2},{"row":4,"col":3},{"row":4,"col":4}],"states":["#,
    r#"{"hands":[0,0,1],"count":0,"status":"kept"},"#,
    r#"{"hands":[1,1,2],"count":1,"status":"refuted"},"#,
    r#"{"hands":[2,2,0],"count":2,"status":"kept"}]},"#,
    r#"{"cells":[{"row":4,"col":5}],"states":["#,
    r#"{"hands":[0],"count":0,"status":"kept"},"#,
    r#"{"hands":[1],"count":0,"status":"kept"},"#,
    r#"{"hands":[2],"count":1,"status":"dead","dead":{"cell":{"row":4,"col":5},"hand":2,"#,
    r#""why":{"kind":"quota","line":{"col":5},"#,
    r#""cells":[{"row":0,"col":5},{"row":2,"col":5}]}}}]}],"#,
    r#""fits":[[{"row":4,"col":0},{"row":4,"col":1}],[{"row":4,"col":2},{"row":4,"col":3}]]}}"#,
);

/// A step of `line-fit` as the solver takes it.
const LINE_FIT: &str = concat!(
    r#"{"technique":"line-fit","actions":["#,
    r#"{"kind":"eliminate","cell":{"row":3,"col":1},"hand":1},"#,
    r#"{"kind":"eliminate","cell":{"row":4,"col":1},"hand":0},"#,
    r#"{"kind":"eliminate","cell":{"row":5,"col":1},"hand":2}],"#,
    r#""reason":{"kind":"line-fit","line":{"col":1},"total":2,"#,
    r#""completions":[[1,0,0,2,2,1],[1,2,2,0,1,0]],"excluded":["#,
    r#"{"cell":{"row":1,"col":1},"hand":1,"why":{"kind":"quota","line":{"row":1},"#,
    r#""cells":[{"row":1,"col":2},{"row":1,"col":5}]}},"#,
    r#"{"cell":{"row":2,"col":1},"hand":1,"why":{"kind":"pair-quota","#,
    r#""edge":{"row":1,"col":1,"dir":"down"},"line":{"col":1},"#,
    r#""cells":[{"row":0,"col":1}]}}]}}"#,
);

/// A step of `long-line-fit` as the solver takes it. Its reason has the kind of
/// a `line-fit`.
const LONG_LINE_FIT: &str = concat!(
    r#"{"technique":"long-line-fit","actions":["#,
    r#"{"kind":"eliminate","cell":{"row":5,"col":1},"hand":2},"#,
    r#"{"kind":"eliminate","cell":{"row":5,"col":2},"hand":0}],"#,
    r#""reason":{"kind":"line-fit","line":{"row":5},"total":4,"#,
    r#""completions":[[0,0,1,2,2,1],[1,0,1,2,2,0],[1,1,2,0,0,2],[2,1,2,0,0,1]],"#,
    r#""excluded":[{"cell":{"row":5,"col":3},"hand":1,"why":{"kind":"linked","#,
    r#""edge":{"row":5,"col":3,"dir":"right"},"via":{"row":5,"col":4},"hand":1,"#,
    r#""why":{"kind":"noted"}}},"#,
    r#"{"cell":{"row":5,"col":4},"hand":1,"why":{"kind":"noted"}}]}}"#,
);

/// A step of `what-if-short` as the solver takes it. The assumed hand alone
/// leaves a cell without a hand.
const NO_HAND: &str = concat!(
    r#"{"technique":"what-if-short","actions":["#,
    r#"{"kind":"eliminate","cell":{"row":5,"col":0},"hand":1}],"#,
    r#""reason":{"kind":"what-if","cell":{"row":5,"col":0},"assumed":1,"chain":[],"#,
    r#""contradiction":{"kind":"no-hand","cell":{"row":4,"col":1},"excluded":["#,
    r#"{"cell":{"row":4,"col":1},"hand":0,"why":{"kind":"quota","line":{"row":4},"#,
    r#""cells":[{"row":4,"col":3},{"row":4,"col":4}]}},"#,
    r#"{"cell":{"row":4,"col":1},"hand":1,"why":{"kind":"linked","#,
    r#""edge":{"row":4,"col":0,"dir":"right"},"via":{"row":4,"col":0},"hand":1,"#,
    r#""why":{"kind":"quota","line":{"col":0},"#,
    r#""cells":[{"row":3,"col":0},{"row":5,"col":0}]}}},"#,
    r#"{"cell":{"row":4,"col":1},"hand":2,"why":{"kind":"linked","#,
    r#""edge":{"row":4,"col":1,"dir":"down"},"via":{"row":5,"col":1},"hand":1,"#,
    r#""why":{"kind":"quota","line":{"row":5},"#,
    r#""cells":[{"row":5,"col":0},{"row":5,"col":2}]}}}]}}}"#,
);

/// Another one, whose assumed hand leaves a row without a place for paper.
const NO_PLACE: &str = concat!(
    r#"{"technique":"what-if-short","actions":["#,
    r#"{"kind":"eliminate","cell":{"row":4,"col":5},"hand":1}],"#,
    r#""reason":{"kind":"what-if","cell":{"row":4,"col":5},"assumed":1,"chain":[],"#,
    r#""contradiction":{"kind":"no-place","line":{"row":3},"hand":1,"cells":[],"blocked":["#,
    r#"{"cell":{"row":3,"col":1},"hand":1,"why":{"kind":"linked","#,
    r#""edge":{"row":3,"col":1,"dir":"down"},"via":{"row":4,"col":1},"hand":1,"#,
    r#""why":{"kind":"quota","line":{"row":4},"#,
    r#""cells":[{"row":4,"col":2},{"row":4,"col":5}]}}},"#,
    r#"{"cell":{"row":3,"col":5},"hand":1,"why":{"kind":"quota","line":{"col":5},"#,
    r#""cells":[{"row":0,"col":5},{"row":4,"col":5}]}}]}}}"#,
);

#[test]
fn an_exclusion_is_tagged_by_its_kind() {
    for (why, json) in exclusions() {
        check(&why, json.clone());
        check(
            &Excluded {
                cell: cell(1, 2),
                hand: R,
                why,
            },
            json!({ "cell": { "row": 1, "col": 2 }, "hand": 0, "why": json }),
        );
    }
}

#[test]
fn a_last_hand() {
    let edge = Edge::new(cell(1, 0), Dir::Down);
    let step = Step {
        technique: Technique::LinkedLastHand,
        actions: vec![Action::Place {
            cell: cell(1, 0),
            hand: P,
        }],
        reason: Reason::LastHand {
            cell: cell(1, 0),
            hand: P,
            excluded: [
                Excluded {
                    cell: cell(1, 0),
                    hand: R,
                    why: Exclusion::PairCapped {
                        edge,
                        cap: cell(3, 0),
                    },
                },
                Excluded {
                    cell: cell(1, 0),
                    hand: S,
                    why: Exclusion::PairQuota {
                        edge,
                        line: Line::Col(0),
                        cells: vec![cell(4, 0), cell(8, 0)],
                    },
                },
            ],
        },
    };
    check_text(&step, LAST_HAND);
}

#[test]
fn a_last_place() {
    let quota = Exclusion::Quota {
        line: Line::Row(3),
        cells: vec![cell(3, 1), cell(3, 4)],
    };
    let step = Step {
        technique: Technique::ChainedLastPlace,
        actions: [2, 5]
            .map(|row| Action::Place {
                cell: cell(row, 2),
                hand: P,
            })
            .to_vec(),
        reason: Reason::LastPlace {
            line: Line::Col(2),
            hand: P,
            cells: vec![],
            blocked: vec![
                Excluded {
                    cell: cell(3, 2),
                    hand: P,
                    why: quota.clone(),
                },
                Excluded {
                    cell: cell(4, 2),
                    hand: P,
                    why: Exclusion::Linked {
                        edge: Edge::new(cell(4, 2), Dir::Right),
                        via: cell(4, 3),
                        hand: S,
                        why: Box::new(Exclusion::Linked {
                            edge: Edge::new(cell(3, 3), Dir::Down),
                            via: cell(3, 3),
                            hand: P,
                            why: Box::new(quota),
                        }),
                    },
                },
            ],
        },
    };
    check_text(&step, LAST_PLACE);
}

#[test]
fn a_line_count() {
    use UnitStatus::{Kept, Refuted};
    let step = Step {
        technique: Technique::LineCount,
        actions: vec![eliminate(1, 4, R)],
        reason: Reason::LineCount {
            line: Line::Col(4),
            hand: R,
            need: 1,
            cells: vec![cell(5, 4)],
            units: vec![
                unit(
                    [cell(1, 4)],
                    [([R], 1, Refuted), ([P], 0, Kept), ([S], 0, Kept)],
                ),
                unit(
                    [cell(2, 4), cell(3, 4), cell(4, 4)],
                    [
                        ([R, P, S], 1, Kept),
                        ([P, S, R], 1, Kept),
                        ([S, R, P], 1, Kept),
                    ],
                ),
            ],
        },
    };
    check_text(&step, LINE_COUNT);
}

#[test]
fn a_hand_fit() {
    use UnitStatus::{Dead, Kept, Refuted};
    let quota = Excluded {
        cell: cell(4, 5),
        hand: S,
        why: Exclusion::Quota {
            line: Line::Col(5),
            cells: vec![cell(0, 5), cell(2, 5)],
        },
    };
    let step = Step {
        technique: Technique::HandFit,
        actions: vec![eliminate(4, 2, P), eliminate(4, 3, P), eliminate(4, 4, S)],
        reason: Reason::HandFit {
            line: Line::Row(4),
            hand: S,
            need: 2,
            cells: vec![],
            units: vec![
                unit(
                    [cell(4, 0), cell(4, 1)],
                    [([R, R], 0, Kept), ([P, P], 0, Kept), ([S, S], 2, Kept)],
                ),
                unit(
                    [cell(4, 2), cell(4, 3), cell(4, 4)],
                    [
                        ([R, R, P], 0, Kept),
                        ([P, P, S], 1, Refuted),
                        ([S, S, R], 2, Kept),
                    ],
                ),
                unit(
                    [cell(4, 5)],
                    [([R], 0, Kept), ([P], 0, Kept), ([S], 1, Dead(quota))],
                ),
            ],
            fits: vec![vec![cell(4, 0), cell(4, 1)], vec![cell(4, 2), cell(4, 3)]],
        },
    };
    check_text(&step, HAND_FIT);
}

#[test]
fn a_line_fit() {
    let step = Step {
        technique: Technique::LineFit,
        actions: vec![eliminate(3, 1, P), eliminate(4, 1, R), eliminate(5, 1, S)],
        reason: Reason::LineFit {
            line: Line::Col(1),
            total: 2,
            completions: vec![vec![P, R, R, S, S, P], vec![P, S, S, R, P, R]],
            excluded: vec![
                Excluded {
                    cell: cell(1, 1),
                    hand: P,
                    why: Exclusion::Quota {
                        line: Line::Row(1),
                        cells: vec![cell(1, 2), cell(1, 5)],
                    },
                },
                Excluded {
                    cell: cell(2, 1),
                    hand: P,
                    why: Exclusion::PairQuota {
                        edge: Edge::new(cell(1, 1), Dir::Down),
                        line: Line::Col(1),
                        cells: vec![cell(0, 1)],
                    },
                },
            ],
        },
    };
    check_text(&step, LINE_FIT);
}

#[test]
fn a_line_fit_with_a_longer_list() {
    let step = Step {
        technique: Technique::LongLineFit,
        actions: vec![eliminate(5, 1, S), eliminate(5, 2, R)],
        reason: Reason::LineFit {
            line: Line::Row(5),
            total: 4,
            completions: vec![
                vec![R, R, P, S, S, P],
                vec![P, R, P, S, S, R],
                vec![P, P, S, R, R, S],
                vec![S, P, S, R, R, P],
            ],
            excluded: vec![
                Excluded {
                    cell: cell(5, 3),
                    hand: P,
                    why: Exclusion::Linked {
                        edge: Edge::new(cell(5, 3), Dir::Right),
                        via: cell(5, 4),
                        hand: P,
                        why: Box::new(Exclusion::Noted),
                    },
                },
                Excluded {
                    cell: cell(5, 4),
                    hand: P,
                    why: Exclusion::Noted,
                },
            ],
        },
    };
    check_text(&step, LONG_LINE_FIT);
}

/// The step that rules `assumed` out in the cell because of `contradiction`,
/// without a move.
fn refuted(at: Cell, assumed: Hand, contradiction: Contradiction) -> Step {
    Step {
        technique: Technique::WhatIfShort,
        actions: vec![Action::Eliminate {
            cell: at,
            hand: assumed,
        }],
        reason: Reason::WhatIf {
            cell: at,
            assumed,
            chain: vec![],
            contradiction,
        },
    }
}

#[test]
fn a_what_if_that_leaves_a_cell_without_a_hand() {
    let (left, below) = (
        Edge::new(cell(4, 0), Dir::Right),
        Edge::new(cell(4, 1), Dir::Down),
    );
    let contradiction = Contradiction::NoHand {
        cell: cell(4, 1),
        excluded: [
            excluded(4, 1, R, quota(Line::Row(4), &[3, 4])),
            excluded(
                4,
                1,
                P,
                linked(left, cell(4, 0), P, quota(Line::Col(0), &[3, 5])),
            ),
            excluded(
                4,
                1,
                S,
                linked(below, cell(5, 1), P, quota(Line::Row(5), &[0, 2])),
            ),
        ],
    };
    check_text(&refuted(cell(5, 0), P, contradiction), NO_HAND);
}

#[test]
fn a_what_if_that_leaves_a_hand_without_a_place() {
    let below = Edge::new(cell(3, 1), Dir::Down);
    let contradiction = Contradiction::NoPlace {
        line: Line::Row(3),
        hand: P,
        cells: vec![],
        blocked: vec![
            excluded(
                3,
                1,
                P,
                linked(below, cell(4, 1), P, quota(Line::Row(4), &[2, 5])),
            ),
            excluded(3, 5, P, quota(Line::Col(5), &[0, 4])),
        ],
    };
    check_text(&refuted(cell(4, 5), P, contradiction), NO_PLACE);
}

#[test]
fn a_contradiction_has_the_fields_of_its_kind_and_no_other() {
    for text in [NO_HAND, NO_PLACE] {
        let step: Value = serde_json::from_str(text).unwrap();
        let mut json = step["reason"]["contradiction"].clone();
        json["round"] = json!(1);
        assert!(refused::<Contradiction>(json.clone()).contains("unknown field `round`"));
        json.as_object_mut().unwrap().remove("round");
        let fields: Vec<String> = json.as_object().unwrap().keys().cloned().collect();
        for field in fields {
            let mut json = json.clone();
            json.as_object_mut().unwrap().remove(&field);
            let message = refused::<Contradiction>(json);
            assert!(
                message.contains(&format!("missing field `{field}`")),
                "{message}"
            );
        }
    }

    // A cell without a hand has a certificate for each of the three.
    let step: Value = serde_json::from_str(NO_HAND).unwrap();
    let mut json = step["reason"]["contradiction"].clone();
    let entry = json["excluded"].as_array_mut().unwrap().pop().unwrap();
    assert!(refused::<Contradiction>(json.clone()).contains("invalid length 2"));
    let entries = json["excluded"].as_array_mut().unwrap();
    entries.extend([entry.clone(), entry]);
    assert!(refused::<Contradiction>(json).contains("invalid length 4"));
}

#[test]
fn a_state_of_a_unit_says_what_rules_it_out_when_it_is_dead_and_only_then() {
    let hand_fit: Value = serde_json::from_str(HAND_FIT).unwrap();
    let states = hand_fit["reason"]["units"][2]["states"].clone();
    let (kept, dead) = (states[1].clone(), states[2].clone());
    for state in [&kept, &dead] {
        assert!(serde_json::from_value::<UnitState>(state.clone()).is_ok());
    }

    let mut bare = dead.clone();
    bare.as_object_mut().unwrap().remove("dead");
    assert!(refused::<UnitState>(bare.clone()).contains("missing field `dead`"));
    bare["dead"] = Value::Null;
    assert!(refused::<UnitState>(bare).contains("a map with the fields of an excluded hand"));
    for status in ["kept", "refuted"] {
        let mut told = dead.clone();
        told["status"] = json!(status);
        assert!(refused::<UnitState>(told).contains("unknown field `dead`"));
    }

    // The status is one of three names and nothing else.
    let mut state = kept.clone();
    state["status"] = json!("possible");
    assert_eq!(
        refused::<UnitState>(state.clone()),
        "`possible` is not the name of a status; expected one of: kept, refuted, dead"
    );
    state["status"] = json!({ "kept": null });
    assert!(refused::<UnitState>(state).contains("expected the name of a status"));

    // The other fields are all there, and no further one is.
    for field in ["hands", "count", "status"] {
        let mut state = kept.clone();
        state.as_object_mut().unwrap().remove(field);
        let message = refused::<UnitState>(state);
        assert!(message.contains(&format!("missing field `{field}`")));
    }
    let mut state = kept.clone();
    state["cell"] = json!({ "row": 4, "col": 5 });
    assert!(refused::<UnitState>(state).contains("unknown field `cell`"));
    let listed = json!([[0], 0, "kept"]);
    assert!(refused::<UnitState>(listed).contains("a map with the fields of a state of a unit"));

    // A unit has three states.
    let mut unit = hand_fit["reason"]["units"][2].clone();
    unit["states"].as_array_mut().unwrap().pop();
    assert!(refused::<Unit>(unit.clone()).contains("invalid length 2"));
    let states = unit["states"].as_array_mut().unwrap();
    states.extend([dead, kept]);
    assert!(refused::<Unit>(unit.clone()).contains("invalid length 4"));
    unit["hand"] = json!(0);
    assert!(refused::<Unit>(unit).contains("unknown field `hand`"));
}

#[test]
fn a_kind_is_read_from_its_name_and_not_from_a_number() {
    for text in [
        LAST_HAND, LAST_PLACE, LINE_COUNT, HAND_FIT, LINE_FIT, NO_HAND, NO_PLACE,
    ] {
        check_kinds(&serde_json::from_str(text).unwrap());
    }
}

#[test]
fn a_wrong_shape_is_refused() {
    let step = |text: &str| serde_json::from_str::<Value>(text).unwrap();

    // An unknown field, also next to the kind that has none, and inside a
    // certificate that another one rests on.
    let noted = json!({ "kind": "noted", "cells": [] });
    assert!(refused::<Exclusion>(noted).contains("unknown field `cells`"));
    for (_, mut json) in exclusions() {
        json["reach"] = json!(0);
        assert!(refused::<Exclusion>(json).contains("unknown field `reach`"));
    }
    let mut deep = step(LAST_PLACE);
    deep["reason"]["blocked"][1]["why"]["why"]["why"]["cap"] = json!({ "row": 0, "col": 0 });
    assert!(refused::<Step>(deep).contains("unknown field `cap`"));
    let mut entry = step(LAST_HAND)["reason"]["excluded"][0].clone();
    entry["reach"] = json!(1);
    assert!(refused::<Excluded>(entry).contains("unknown field `reach`"));
    let mut placed = step(LAST_PLACE);
    placed["reason"]["need"] = json!(2);
    assert!(refused::<Step>(placed).contains("unknown field `need`"));

    // A missing field.
    for (_, mut json) in exclusions() {
        let fields: Vec<String> = json.as_object().unwrap().keys().cloned().collect();
        for field in fields {
            let value = json.as_object_mut().unwrap().remove(&field).unwrap();
            let message = refused::<Exclusion>(json.clone());
            assert!(
                message.contains(&format!("missing field `{field}`")),
                "{message}"
            );
            json[field] = value;
        }
    }
    let mut placed = step(LAST_PLACE);
    placed["reason"].as_object_mut().unwrap().remove("cells");
    assert!(refused::<Step>(placed).contains("missing field `cells`"));

    // Each of the three reasons about a whole line has all of its fields
    // and no other.
    for text in [LINE_COUNT, HAND_FIT, LINE_FIT] {
        let mut read = step(text);
        read["reason"]["blocked"] = json!([]);
        assert!(refused::<Step>(read.clone()).contains("unknown field `blocked`"));
        let reason = read["reason"].as_object_mut().unwrap();
        reason.remove("blocked");
        let fields: Vec<String> = reason.keys().cloned().collect();
        for field in fields {
            let mut read = step(text);
            read["reason"].as_object_mut().unwrap().remove(&field);
            let message = refused::<Step>(read);
            assert!(
                message.contains(&format!("missing field `{field}`")),
                "{message}"
            );
        }
    }

    // A cell has two other hands, no more and no fewer, and a triple two
    // placed cells.
    let mut last = step(LAST_HAND);
    let entries = last["reason"]["excluded"].as_array_mut().unwrap();
    let entry = entries.pop().unwrap();
    assert!(refused::<Step>(last.clone()).contains("invalid length 1"));
    let entries = last["reason"]["excluded"].as_array_mut().unwrap();
    entries.extend([entry.clone(), entry]);
    assert!(refused::<Step>(last).contains("invalid length 3"));
    let triple = json!({ "kind": "triple", "cells": [{ "row": 0, "col": 0 }] });
    assert!(refused::<Exclusion>(triple).contains("invalid length 1"));

    // A technique is no kind of a reason when it shares one.
    for (text, technique) in [
        (LAST_HAND, "linked-last-hand"),
        (LONG_LINE_FIT, "long-line-fit"),
    ] {
        let mut shared = step(text);
        shared["reason"]["kind"] = json!(technique);
        let message = refused::<Step>(shared);
        assert!(message.contains(&format!("unknown variant `{technique}`")));
    }

    // Neither a list of the values nor the bare name of the kind.
    assert!(refused::<Exclusion>(json!("noted")).contains("a map with the fields of an exclusion"));
    let listed = json!(["noted"]);
    assert!(refused::<Exclusion>(listed).contains("a map with the fields of an exclusion"));
    let listed = json!([{ "row": 0, "col": 0 }, 0, { "kind": "noted" }]);
    assert!(refused::<Excluded>(listed).contains("a map with the fields of an excluded hand"));
}
