//! `Serialize` and `Deserialize` for the steps and the hints.
//!
//! These are the JSON shapes of the engine contract, which a web page
//! reads. A value with several kinds is a map with the field `kind`, which
//! names the kind in kebab case, next to the fields of that kind. The parts
//! that come from `guchopa-core` (cells, lines, edges, hands, signs and
//! violations) have the shapes of that crate.
//!
//! | Type            | JSON                                                    |
//! |-----------------|---------------------------------------------------------|
//! | `Difficulty`    | its name, such as `"easy"`                              |
//! | `Technique`     | its name, such as `"quota-full"` or `"what-if-short"`   |
//! | `Action`        | `{ "kind": "place", "cell": ..., "hand": 1 }`, or the kind `eliminate` |
//! | `Step`          | `{ "technique": ..., "actions": [...], "reason": ... }` |
//! | `Reason`        | `{ "kind": "pair", "line": ..., "cells": [...], "hand": 0 }` and eighteen more kinds |
//! | `Relation`      | its name, `"same"` or `"differ"`                        |
//! | `Side`          | `{ "cells": [..., ...], "relation": ..., "why": ... }`  |
//! | `Link`          | `{ "kind": "sign", "edge": ... }`, `{ "kind": "equal-pair", "edge": ... }`, `{ "kind": "count", "line": ..., "pairs": [...] }` or `{ "kind": "list", "line": ..., "total": 2, "completions": [...] }` |
//! | `Excluded`      | `{ "cell": ..., "hand": 0, "why": ... }`                |
//! | `Exclusion`     | `{ "kind": "quota", "line": ..., "cells": [...] }` and six more kinds |
//! | `Unit`          | `{ "cells": [...], "states": [..., ..., ...] }`         |
//! | `UnitState`     | `{ "hands": [...], "count": 1, "status": "kept" }`, or the status `refuted`, or `dead` with the field `"dead": ...` |
//! | `Blocked`       | `{ "cell": ..., "witness": ... }`                       |
//! | `CappedPair`    | `{ "cells": [..., ...], "cap": ... }`                   |
//! | `Witness`       | `{ "kind": "triple", "cells": [...], "hand": 0 }` or `{ "kind": "sign", "edge": ... }` |
//! | `Implication`   | `{ "round": 1, "action": ..., "reason": ... }`          |
//! | `Contradiction` | `{ "kind": "conflict", "cell": ... }`, `{ "kind": "rule", "violation": ... }`, `{ "kind": "no-hand", "cell": ..., "excluded": [..., ..., ...] }` or `{ "kind": "no-place", "line": ..., "hand": 0, "cells": [...], "blocked": [...] }` |
//! | `Hint`          | `{ "kind": "mistakes", "cells": [...] }`, `{ "kind": "step", "step": ... }`, `{ "kind": "solved" }` or `{ "kind": "stuck" }` |
//!
//! The kind of a reason is the name of its technique, except that the two
//! what-if techniques share the kind `what-if`, that the `linked-` and the
//! `chained-` form of `last-hand` and of `last-place` have the kind of the
//! plain form, and that `long-line-fit` has the kind `line-fit`. The fields of
//! a reason are those of [`Reason`], under the same names and in the same
//! order, and so are the fields of a side, of a link and of an exclusion.
//!
//! Reading is as strict as in `guchopa-core`: a value with named fields is
//! read from a map of exactly these fields and from nothing else, and a
//! kind, a tier, a technique or a relation from its name and from nothing
//! else. Reading checks the shape only. Whether a step that was read is
//! right on a board is a question for the solver.

use std::fmt;
use std::marker::PhantomData;

use guchopa_core::{Cell, Edge, Hand, Line, Sign, Violation};
use serde::de::value::MapAccessDeserializer;
use serde::de::{
    self, Deserialize, DeserializeSeed, Deserializer, IntoDeserializer, MapAccess, Visitor,
};
use serde::ser::{Serialize, Serializer};

use super::hint::Hint;
use super::step::{
    Action, Blocked, CappedPair, Contradiction, Difficulty, Excluded, Exclusion, Implication, Link,
    Reason, Relation, Side, Step, Technique, Unit, UnitState, UnitStatus, Witness,
};

/// The JSON shape of a type with named fields: a copy of its declaration
/// from which the code that writes and reads the type itself is derived.
trait Shape<'de> {
    /// The type that has the shape.
    type Value;

    /// Reads a value from a map, as the derived code does.
    fn read<D: Deserializer<'de>>(deserializer: D) -> Result<Self::Value, D::Error>;
}

/// Reads the value of the shape `T` from a map and from nothing else.
/// `what` names the value in the message for anything that is not a map.
///
/// On its own, the derived code asks the data format for anything and
/// would also read a list that starts with the name of the kind, or, for a
/// type with one kind, a list of the field values. And a format may hand
/// over the declared fields only, so that the derived code never sees a
/// field that it should reject as unknown. Asking for a map leaves no
/// choice: the format refuses everything else, and the derived code is
/// shown every entry, of which [`Entries`] checks the kind.
fn from_map<'de, D, T>(deserializer: D, what: &'static str) -> Result<T::Value, D::Error>
where
    D: Deserializer<'de>,
    T: Shape<'de>,
{
    struct FromMap<T> {
        what: &'static str,
        shape: PhantomData<T>,
    }

    impl<'de, T: Shape<'de>> Visitor<'de> for FromMap<T> {
        type Value = T::Value;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a map with the fields of {}", self.what)
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T::Value, A::Error> {
            let at_kind = false;
            T::read(MapAccessDeserializer::new(Entries { map, at_kind }))
        }
    }

    deserializer.deserialize_map(FromMap::<T> {
        what,
        shape: PhantomData,
    })
}

/// The entries of a map, whose field `kind` has to hold a string.
///
/// The field names the kind of a value that has several. The derived code
/// also takes the number of a kind there, from a value that it has put aside
/// while it looked for the kind of the value around it.
struct Entries<A> {
    map: A,
    /// Whether the value that comes next is the one of `kind`.
    at_kind: bool,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Entries<A> {
    type Error = A::Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, A::Error>
    where
        K: DeserializeSeed<'de>,
    {
        let Some(name) = self.map.next_key::<String>()? else {
            return Ok(None);
        };
        self.at_kind = name == "kind";
        seed.deserialize(name.into_deserializer()).map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, A::Error>
    where
        V: DeserializeSeed<'de>,
    {
        if self.at_kind {
            let kind: String = self.map.next_value()?;
            return seed.deserialize(kind.into_deserializer());
        }
        self.map.next_value_seed(seed)
    }
}

/// Writes and reads the type `$value` in the shape `$shape`, which is
/// derived for it. `$what` names a value of the type in a message.
macro_rules! shaped {
    ($value:ident, $shape:ident, $what:literal) => {
        impl Serialize for $value {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                $shape::serialize(self, serializer)
            }
        }

        impl<'de> Shape<'de> for $shape {
            type Value = $value;

            fn read<D: Deserializer<'de>>(deserializer: D) -> Result<$value, D::Error> {
                $shape::deserialize(deserializer)
            }
        }

        impl<'de> Deserialize<'de> for $value {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$value, D::Error> {
                from_map::<D, $shape>(deserializer, $what)
            }
        }
    };
}

/// Reads one of `values` from its name, which `name` gives, and from
/// nothing else. `what` names the value in the message for anything that
/// is not a string.
///
/// The derived code for an enum without fields would also read a map with
/// the name as its only key.
fn from_name<'de, D, T>(
    deserializer: D,
    what: &'static str,
    values: &'static [T],
    name: fn(T) -> &'static str,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Copy,
{
    struct FromName<T: 'static> {
        what: &'static str,
        values: &'static [T],
        name: fn(T) -> &'static str,
    }

    impl<T: Copy> Visitor<'_> for FromName<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "the name of {}", self.what)
        }

        fn visit_str<E: de::Error>(self, name: &str) -> Result<T, E> {
            let mut values = self.values.iter().copied();
            values
                .find(|&value| (self.name)(value) == name)
                .ok_or_else(|| {
                    let mut known = String::new();
                    for &value in self.values {
                        let separator = if known.is_empty() { "" } else { ", " };
                        known.push_str(separator);
                        known.push_str((self.name)(value));
                    }
                    E::custom(format_args!(
                        "`{name}` is not the name of {}; expected one of: {known}",
                        self.what
                    ))
                })
        }
    }

    deserializer.deserialize_str(FromName { what, values, name })
}

impl Serialize for Difficulty {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Difficulty {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Difficulty, D::Error> {
        from_name(deserializer, "a tier", &Difficulty::ALL, Difficulty::name)
    }
}

impl Serialize for Technique {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Technique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Technique, D::Error> {
        from_name(
            deserializer,
            "a technique",
            &Technique::ALL,
            Technique::name,
        )
    }
}

/// The JSON shape of an [`Action`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    remote = "Action",
    rename = "Action",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum ActionShape {
    Place { cell: Cell, hand: Hand },
    Eliminate { cell: Cell, hand: Hand },
}

shaped!(Action, ActionShape, "an action");

/// The JSON shape of a [`Step`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Step", rename = "Step", deny_unknown_fields)]
struct StepShape {
    technique: Technique,
    actions: Vec<Action>,
    reason: Reason,
}

shaped!(Step, StepShape, "a step");

/// The JSON shape of a [`Reason`]. The kinds are the names of the
/// techniques; techniques that share a kind of reason share its name.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    remote = "Reason",
    rename = "Reason",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum ReasonShape {
    Pair {
        line: Line,
        cells: [Cell; 2],
        hand: Hand,
    },
    Sandwich {
        line: Line,
        cells: [Cell; 2],
        hand: Hand,
    },
    Sign {
        edge: Edge,
        sign: Sign,
        from: Cell,
        hand: Hand,
    },
    QuotaFull {
        line: Line,
        hand: Hand,
        cells: Vec<Cell>,
    },
    EqualPairCapped {
        line: Line,
        edge: Edge,
        cap: Cell,
        hand: Hand,
    },
    EqualPairQuota {
        line: Line,
        edge: Edge,
        hand: Hand,
        cells: Vec<Cell>,
    },
    CrossPairCount {
        line: Line,
        pairs: Vec<Edge>,
        hand: Hand,
        cells: Vec<Cell>,
    },
    LastOne {
        line: Line,
        hand: Hand,
        cells: Vec<Cell>,
        blocked: Vec<Blocked>,
        free: Vec<Cell>,
    },
    LastPair {
        line: Line,
        edge: Edge,
        hand: Hand,
        cells: Vec<Cell>,
        witness: Witness,
    },
    GroupCount {
        line: Line,
        hand: Hand,
        cells: Vec<Cell>,
        pairs: Vec<Edge>,
        capped: Vec<CappedPair>,
        triples: Vec<[Cell; 3]>,
    },
    BalancedBlock {
        line: Line,
        blocks: Vec<Edge>,
        pairs: Vec<Edge>,
        hand: Hand,
        cells: Vec<Cell>,
    },
    LineEnumeration {
        line: Line,
        total: u16,
        completions: Vec<Vec<Hand>>,
    },
    Rectangle {
        line: Line,
        cells: [Cell; 2],
        relation: Relation,
        sides: [Side; 3],
        total: u16,
        completions: Vec<Vec<Hand>>,
    },
    LastHand {
        cell: Cell,
        hand: Hand,
        excluded: [Excluded; 2],
    },
    LastPlace {
        line: Line,
        hand: Hand,
        cells: Vec<Cell>,
        blocked: Vec<Excluded>,
    },
    LineCount {
        line: Line,
        hand: Hand,
        need: u8,
        cells: Vec<Cell>,
        units: Vec<Unit>,
    },
    HandFit {
        line: Line,
        hand: Hand,
        need: u8,
        cells: Vec<Cell>,
        units: Vec<Unit>,
        fits: Vec<Vec<Cell>>,
    },
    LineFit {
        line: Line,
        total: u16,
        completions: Vec<Vec<Hand>>,
        excluded: Vec<Excluded>,
    },
    WhatIf {
        cell: Cell,
        assumed: Hand,
        chain: Vec<Implication>,
        contradiction: Contradiction,
    },
}

shaped!(Reason, ReasonShape, "a reason");

impl Serialize for Relation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Relation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Relation, D::Error> {
        let both = &[Relation::Same, Relation::Differ];
        from_name(deserializer, "a relation", both, Relation::name)
    }
}

/// The JSON shape of a [`Side`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Side", rename = "Side", deny_unknown_fields)]
struct SideShape {
    cells: [Cell; 2],
    relation: Relation,
    why: Link,
}

shaped!(Side, SideShape, "a side of a rectangle");

/// The JSON shape of a [`Link`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    remote = "Link",
    rename = "Link",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum LinkShape {
    Sign {
        edge: Edge,
    },
    EqualPair {
        edge: Edge,
    },
    Count {
        line: Line,
        pairs: Vec<Edge>,
    },
    List {
        line: Line,
        total: u16,
        completions: Vec<Vec<Hand>>,
    },
}

shaped!(Link, LinkShape, "a link");

/// The JSON shape of an [`Excluded`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Excluded", rename = "Excluded", deny_unknown_fields)]
struct ExcludedShape {
    cell: Cell,
    hand: Hand,
    why: Exclusion,
}

shaped!(Excluded, ExcludedShape, "an excluded hand");

/// The JSON shape of an [`Exclusion`]. The kind without a field is declared
/// with an empty list of fields, so that a field next to it is rejected as
/// unknown.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    remote = "Exclusion",
    rename = "Exclusion",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum ExclusionShape {
    Noted {},
    Quota {
        line: Line,
        cells: Vec<Cell>,
    },
    Triple {
        cells: [Cell; 2],
    },
    Differ {
        edge: Edge,
    },
    PairQuota {
        edge: Edge,
        line: Line,
        cells: Vec<Cell>,
    },
    PairCapped {
        edge: Edge,
        cap: Cell,
    },
    Linked {
        edge: Edge,
        via: Cell,
        hand: Hand,
        why: Box<Exclusion>,
    },
}

shaped!(Exclusion, ExclusionShape, "an exclusion");

/// The JSON shape of a [`Unit`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Unit", rename = "Unit", deny_unknown_fields)]
struct UnitShape {
    cells: Vec<Cell>,
    states: [UnitState; 3],
}

shaped!(Unit, UnitShape, "a unit");

/// The status of a [`UnitState`] without what belongs to it.
#[derive(Clone, Copy)]
enum StatusName {
    Kept,
    Refuted,
    Dead,
}

impl StatusName {
    const ALL: [StatusName; 3] = [StatusName::Kept, StatusName::Refuted, StatusName::Dead];

    fn name(self) -> &'static str {
        match self {
            StatusName::Kept => "kept",
            StatusName::Refuted => "refuted",
            StatusName::Dead => "dead",
        }
    }
}

impl<'de> Deserialize<'de> for StatusName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<StatusName, D::Error> {
        let names = &StatusName::ALL;
        from_name(deserializer, "a status", names, StatusName::name)
    }
}

/// The JSON shape of a [`UnitState`], for writing. What rules a dead state
/// out is a field of its own, behind the name of the status.
#[derive(serde::Serialize)]
#[serde(rename = "UnitState")]
struct UnitStateOut<'a> {
    hands: &'a [Hand],
    count: u8,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    dead: Option<&'a Excluded>,
}

impl Serialize for UnitState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (status, dead) = match &self.status {
            UnitStatus::Kept => (StatusName::Kept, None),
            UnitStatus::Refuted => (StatusName::Refuted, None),
            UnitStatus::Dead(entry) => (StatusName::Dead, Some(entry)),
        };
        let out = UnitStateOut {
            hands: &self.hands,
            count: self.count,
            status: status.name(),
            dead,
        };
        out.serialize(serializer)
    }
}

/// The JSON shape of a [`UnitState`], for reading. The field `dead` has to
/// be there for a dead state and nowhere else.
#[derive(serde::Deserialize)]
#[serde(rename = "UnitState", deny_unknown_fields)]
struct UnitStateIn {
    hands: Vec<Hand>,
    count: u8,
    status: StatusName,
    #[serde(default, deserialize_with = "present")]
    dead: Option<Excluded>,
}

/// Reads the value of an optional field that is there. On its own, an
/// `Option` would also read `null` as `None`.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

impl<'de> Shape<'de> for UnitStateIn {
    type Value = UnitState;

    fn read<D: Deserializer<'de>>(deserializer: D) -> Result<UnitState, D::Error> {
        let read = UnitStateIn::deserialize(deserializer)?;
        let status = match (read.status, read.dead) {
            (StatusName::Kept, None) => UnitStatus::Kept,
            (StatusName::Refuted, None) => UnitStatus::Refuted,
            (StatusName::Dead, Some(entry)) => UnitStatus::Dead(entry),
            (StatusName::Dead, None) => return Err(de::Error::missing_field("dead")),
            (StatusName::Kept | StatusName::Refuted, Some(_)) => {
                let fields = &["hands", "count", "status"];
                return Err(de::Error::unknown_field("dead", fields));
            }
        };
        Ok(UnitState {
            hands: read.hands,
            count: read.count,
            status,
        })
    }
}

impl<'de> Deserialize<'de> for UnitState {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<UnitState, D::Error> {
        from_map::<D, UnitStateIn>(deserializer, "a state of a unit")
    }
}

/// The JSON shape of a [`Blocked`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Blocked", rename = "Blocked", deny_unknown_fields)]
struct BlockedShape {
    cell: Cell,
    witness: Witness,
}

shaped!(Blocked, BlockedShape, "a blocked cell");

/// The JSON shape of a [`CappedPair`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "CappedPair", rename = "CappedPair", deny_unknown_fields)]
struct CappedPairShape {
    cells: [Cell; 2],
    cap: Cell,
}

shaped!(CappedPair, CappedPairShape, "a capped pair");

/// The JSON shape of a [`Witness`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    remote = "Witness",
    rename = "Witness",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum WitnessShape {
    Triple { cells: [Cell; 3], hand: Hand },
    Sign { edge: Edge },
}

shaped!(Witness, WitnessShape, "a witness");

/// The JSON shape of an [`Implication`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Implication", rename = "Implication", deny_unknown_fields)]
struct ImplicationShape {
    round: u16,
    action: Action,
    reason: Reason,
}

shaped!(Implication, ImplicationShape, "a move of a chain");

/// The JSON shape of a [`Contradiction`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    remote = "Contradiction",
    rename = "Contradiction",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum ContradictionShape {
    Conflict {
        cell: Cell,
    },
    Rule {
        violation: Violation,
    },
    NoHand {
        cell: Cell,
        excluded: [Excluded; 3],
    },
    NoPlace {
        line: Line,
        hand: Hand,
        cells: Vec<Cell>,
        blocked: Vec<Excluded>,
    },
}

shaped!(Contradiction, ContradictionShape, "a contradiction");

/// The JSON shape of a [`Hint`], for writing. The step of a hint is a
/// field of its own, next to the kind.
#[derive(serde::Serialize)]
#[serde(rename = "Hint", tag = "kind", rename_all = "kebab-case")]
enum HintOut<'a> {
    Mistakes { cells: &'a [Cell] },
    Step { step: &'a Step },
    Solved,
    Stuck,
}

impl Serialize for Hint {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let out = match self {
            Hint::Mistakes { cells } => HintOut::Mistakes { cells },
            Hint::Step(step) => HintOut::Step { step },
            Hint::Solved => HintOut::Solved,
            Hint::Stuck => HintOut::Stuck,
        };
        out.serialize(serializer)
    }
}

/// The JSON shape of a [`Hint`], for reading. The kinds without a field
/// are declared with an empty list of fields, so that a field next to
/// their kind is rejected as unknown.
#[derive(serde::Deserialize)]
#[serde(
    rename = "Hint",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum HintIn {
    Mistakes { cells: Vec<Cell> },
    Step { step: Step },
    Solved {},
    Stuck {},
}

impl<'de> Shape<'de> for HintIn {
    type Value = Hint;

    fn read<D: Deserializer<'de>>(deserializer: D) -> Result<Hint, D::Error> {
        Ok(match HintIn::deserialize(deserializer)? {
            HintIn::Mistakes { cells } => Hint::Mistakes { cells },
            HintIn::Step { step } => Hint::Step(step),
            HintIn::Solved {} => Hint::Solved,
            HintIn::Stuck {} => Hint::Stuck,
        })
    }
}

impl<'de> Deserialize<'de> for Hint {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Hint, D::Error> {
        from_map::<D, HintIn>(deserializer, "a hint")
    }
}

#[cfg(test)]
mod tests;
