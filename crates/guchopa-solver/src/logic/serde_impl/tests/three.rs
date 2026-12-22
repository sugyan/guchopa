//! The JSON shapes of the three-hand game: one document per kind of
//! exclusion and of reason.

use serde_json::json;

use super::*;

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
    let mut last = step(LAST_HAND);
    last["reason"]["kind"] = json!("linked-last-hand");
    assert!(refused::<Step>(last).contains("unknown variant `linked-last-hand`"));

    // Neither a list of the values nor the bare name of the kind.
    assert!(refused::<Exclusion>(json!("noted")).contains("a map with the fields of an exclusion"));
    let listed = json!(["noted"]);
    assert!(refused::<Exclusion>(listed).contains("a map with the fields of an exclusion"));
    let listed = json!([{ "row": 0, "col": 0 }, 0, { "kind": "noted" }]);
    assert!(refused::<Excluded>(listed).contains("a map with the fields of an excluded hand"));
}
