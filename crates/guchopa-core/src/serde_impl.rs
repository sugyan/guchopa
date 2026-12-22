//! `Serialize` and `Deserialize` for the public types.
//!
//! [`Cell`], [`Dir`], [`Sign`], [`Rules`] and [`Violation`] derive
//! `Serialize` next to their definitions, and [`Line`] derives both traits
//! there. Everything else is in this module: the types whose JSON shape
//! differs from their Rust shape, and all the reading that has to check
//! something.
//!
//! | Type        | JSON                                                     |
//! |-------------|----------------------------------------------------------|
//! | `Hand`      | `0`, `1` or `2`                                          |
//! | `Hands`     | `2` or `3`                                               |
//! | `HandSet`   | the hands in ascending order, such as `[0, 2]`           |
//! | `Rules`     | `{ "hands": 2 }`                                         |
//! | `Cell`      | `{ "row": 1, "col": 2 }`                                 |
//! | `Dir`       | `"right"` or `"down"`                                    |
//! | `Edge`      | `{ "row": 1, "col": 2, "dir": "down" }`                  |
//! | `Sign`      | `"same"`, `"differ"`, `"first-wins"` or `"second-wins"`  |
//! | `Grid`      | the rows, each a list of hands or `null`                 |
//! | `Signs`     | `{ "right": [...], "down": [...] }`, lists of rows       |
//! | `Puzzle`    | `{ "rules": ..., "size": 4, "givens": ..., "signs": ... }` |
//! | `Solution`  | the rows, each a list of hands; written only             |
//! | `Board`     | `{ "cells": ..., "notes": ... }`, `notes` is optional    |
//! | `Violation` | `{ "kind": "sign", "edge": ... }` and two more kinds     |
//!
//! Reading is strict. It uses the public constructors only, so data that
//! does not make a valid value is rejected with the message of the
//! constructor. A type with named fields is read from a map of exactly
//! these fields and from nothing else, see [`from_map`], and a [`Dir`], a
//! [`Sign`] or the kind of a [`Violation`] is read from its name and from
//! nothing else, see [`from_name`] and [`Entries`]. An optional field is
//! left out or holds its value: `null` is not read in its place.

use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{
    self, Deserialize, DeserializeSeed, Deserializer, IntoDeserializer, MapAccess, Unexpected,
    Visitor,
};
use serde::ser::{Serialize, SerializeStruct, Serializer};

use crate::board::Board;
use crate::check::Violation;
use crate::geom::{Cell, Dir, Edge, Line};
use crate::grid::{Grid, Signs};
use crate::hand::{Hand, HandSet, Hands};
use crate::puzzle::Puzzle;
use crate::rules::Rules;
use crate::sign::Sign;
use crate::solution::Solution;

/// Reads a `T` from a map and from nothing else. `what` names the value in
/// the message for anything that is not a map.
///
/// `T` is a type that derives `Deserialize` with named fields. On its own,
/// such a type asks the data format for a struct, and that is too lenient
/// in two ways. A format may answer with a list of the field values in the
/// order of their declaration, which the derived code reads as well; JSON
/// does. And a format may hand over the declared fields only, so that the
/// derived code never sees a field that it should reject as unknown;
/// `serde-wasm-bindgen` does. Asking for a map leaves no choice: the format
/// refuses everything else, and the derived code is shown every entry, of
/// which [`Entries`] checks the kind.
fn from_map<'de, D, T>(deserializer: D, what: &'static str) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct FromMap<T> {
        what: &'static str,
        value: PhantomData<T>,
    }

    impl<'de, T: Deserialize<'de>> Visitor<'de> for FromMap<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a map with the fields of {}", self.what)
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            let at_kind = false;
            T::deserialize(MapAccessDeserializer::new(Entries { map, at_kind }))
        }
    }

    deserializer.deserialize_map(FromMap {
        what,
        value: PhantomData,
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

/// Reads one of `names` and returns the entry of `values` in its place.
/// `what` names the value in the message for anything that is not a string.
///
/// The derived code for an enum without fields would also read a map with
/// the name as its only key.
fn from_name<'de, D, T>(
    deserializer: D,
    what: &'static str,
    names: &'static [&'static str],
    values: &'static [T],
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Copy,
{
    struct FromName<T: 'static> {
        what: &'static str,
        names: &'static [&'static str],
        values: &'static [T],
    }

    impl<T: Copy> Visitor<'_> for FromName<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "the name of {}", self.what)
        }

        fn visit_str<E: de::Error>(self, name: &str) -> Result<T, E> {
            let mut known = self.names.iter().zip(self.values);
            match known.find(|(known, _)| **known == name) {
                Some((_, value)) => Ok(*value),
                None => Err(E::unknown_variant(name, self.names)),
            }
        }
    }

    deserializer.deserialize_str(FromName {
        what,
        names,
        values,
    })
}

impl Serialize for Hand {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

impl<'de> Deserialize<'de> for Hand {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Hand, D::Error> {
        let index = u8::deserialize(deserializer)?;
        Hand::from_index(usize::from(index)).ok_or_else(|| {
            de::Error::invalid_value(Unexpected::Unsigned(u64::from(index)), &"0, 1 or 2")
        })
    }
}

impl Serialize for Hands {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(*self as u8)
    }
}

impl<'de> Deserialize<'de> for Hands {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Hands, D::Error> {
        let count = u8::deserialize(deserializer)?;
        Hands::from_count(usize::from(count)).ok_or_else(|| {
            de::Error::invalid_value(Unexpected::Unsigned(u64::from(count)), &"2 or 3")
        })
    }
}

impl Serialize for HandSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(*self)
    }
}

/// Reads a list of hands. The order does not matter, and a hand may occur
/// more than once.
impl<'de> Deserialize<'de> for HandSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<HandSet, D::Error> {
        let hands = Vec::<Hand>::deserialize(deserializer)?;
        Ok(hands.into_iter().collect())
    }
}

/// The fields of [`Rules`], for reading.
#[derive(serde::Deserialize)]
#[serde(rename = "Rules", deny_unknown_fields)]
struct RulesRepr {
    hands: Hands,
}

impl<'de> Deserialize<'de> for Rules {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Rules, D::Error> {
        let RulesRepr { hands } = from_map(deserializer, "the rules")?;
        Ok(Rules { hands })
    }
}

/// The fields of a [`Cell`], for reading.
#[derive(serde::Deserialize)]
#[serde(rename = "Cell", deny_unknown_fields)]
struct CellRepr {
    row: u8,
    col: u8,
}

impl<'de> Deserialize<'de> for Cell {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Cell, D::Error> {
        let CellRepr { row, col } = from_map(deserializer, "a cell")?;
        Ok(Cell::new(row, col))
    }
}

impl<'de> Deserialize<'de> for Dir {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Dir, D::Error> {
        const NAMES: [&str; 2] = ["right", "down"];
        const VALUES: [Dir; 2] = [Dir::Right, Dir::Down];
        from_name(deserializer, "a direction", &NAMES, &VALUES)
    }
}

impl<'de> Deserialize<'de> for Sign {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Sign, D::Error> {
        const NAMES: [&str; 4] = ["same", "differ", "first-wins", "second-wins"];
        from_name(deserializer, "a sign", &NAMES, &Sign::ALL)
    }
}

/// The JSON shape of an edge: the coordinates of its first cell next to the
/// direction.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename = "Edge", deny_unknown_fields)]
struct EdgeRepr {
    row: u8,
    col: u8,
    dir: Dir,
}

impl Serialize for Edge {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let repr = EdgeRepr {
            row: self.cell.row,
            col: self.cell.col,
            dir: self.dir,
        };
        repr.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Edge {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Edge, D::Error> {
        let EdgeRepr { row, col, dir } = from_map(deserializer, "an edge")?;
        Ok(Edge::new(Cell::new(row, col), dir))
    }
}

/// Writes the items of an iterator as a list.
struct Seq<I>(I);

impl<I> Serialize for Seq<I>
where
    I: Iterator + Clone,
    I::Item: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.clone())
    }
}

/// The size of a board whose JSON has `rows` rows.
fn board_size<E: de::Error>(what: &str, rows: usize) -> Result<u8, E> {
    u8::try_from(rows).map_err(|_| {
        E::custom(format_args!(
            "{what}: {rows} rows are more than a board has"
        ))
    })
}

/// Checks that `rows` holds `height` rows of `width` entries each.
fn check_shape<T, E: de::Error>(
    what: &str,
    rows: &[Vec<T>],
    height: usize,
    width: usize,
) -> Result<(), E> {
    if rows.len() != height {
        return Err(E::custom(format_args!(
            "{what}: expected {height} rows, found {}",
            rows.len()
        )));
    }
    match rows.iter().enumerate().find(|(_, row)| row.len() != width) {
        Some((index, row)) => Err(E::custom(format_args!(
            "{what}: expected {width} entries in row {index}, found {}",
            row.len()
        ))),
        None => Ok(()),
    }
}

impl Serialize for Grid {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq((0..self.size()).map(|row| Seq(self.line(Line::Row(row)))))
    }
}

/// Reads the rows of a square grid.
impl<'de> Deserialize<'de> for Grid {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Grid, D::Error> {
        let rows = Vec::<Vec<Option<Hand>>>::deserialize(deserializer)?;
        let n = board_size("grid", rows.len())?;
        check_shape("grid", &rows, rows.len(), rows.len())?;
        let mut grid = Grid::new(n);
        for (cell, hand) in Cell::all(n).zip(rows.into_iter().flatten()) {
            grid.set(cell, hand);
        }
        Ok(grid)
    }
}

/// The JSON shape of the signs of a board of size n: `right` holds n rows of
/// n - 1 entries, where `right[r][c]` joins the cells (r, c) and (r, c + 1),
/// and `down` holds n - 1 rows of n entries, where `down[r][c]` joins the
/// cells (r, c) and (r + 1, c).
#[derive(serde::Deserialize)]
#[serde(rename = "Signs", deny_unknown_fields)]
struct SignsRepr {
    right: Vec<Vec<Option<Sign>>>,
    down: Vec<Vec<Option<Sign>>>,
}

impl Serialize for Signs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let n = self.size();
        let right = Seq((0..n).map(|row| Seq(self.line(Line::Row(row)))));
        let down = Seq((0..n.saturating_sub(1)).map(|row| {
            Seq((0..n).map(move |col| self.get(Edge::new(Cell::new(row, col), Dir::Down))))
        }));
        let mut out = serializer.serialize_struct("Signs", 2)?;
        out.serialize_field("right", &right)?;
        out.serialize_field("down", &down)?;
        out.end()
    }
}

impl<'de> Deserialize<'de> for Signs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Signs, D::Error> {
        let SignsRepr { right, down } = from_map(deserializer, "the signs")?;
        let rows = right.len();
        let n = board_size("signs.right", rows)?;
        check_shape("signs.right", &right, rows, rows.saturating_sub(1))?;
        check_shape("signs.down", &down, rows.saturating_sub(1), rows)?;
        let mut signs = Signs::new(n);
        // The order of the edges is all of `right` and then all of `down`,
        // both row by row.
        let entries = right.into_iter().chain(down).flatten();
        for (edge, sign) in Edge::all(n).zip(entries) {
            signs.set(edge, sign);
        }
        Ok(signs)
    }
}

/// The JSON shape of a puzzle. `size` repeats the number of rows of
/// `givens`, for the convenience of the reader.
#[derive(serde::Deserialize)]
#[serde(rename = "Puzzle", deny_unknown_fields)]
struct PuzzleRepr {
    rules: Rules,
    size: u8,
    givens: Grid,
    signs: Signs,
}

impl Serialize for Puzzle {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("Puzzle", 4)?;
        out.serialize_field("rules", &self.rules())?;
        out.serialize_field("size", &self.size())?;
        out.serialize_field("givens", self.givens())?;
        out.serialize_field("signs", self.signs())?;
        out.end()
    }
}

/// Reads a puzzle and checks it with [`Puzzle::new`].
impl<'de> Deserialize<'de> for Puzzle {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Puzzle, D::Error> {
        let repr: PuzzleRepr = from_map(deserializer, "a puzzle")?;
        if repr.givens.size() != repr.size {
            return Err(de::Error::custom(format_args!(
                "the size is {} but the givens have {} rows",
                repr.size,
                repr.givens.size()
            )));
        }
        Puzzle::new(repr.rules, repr.givens, repr.signs).map_err(de::Error::custom)
    }
}

/// Writes the rows of the board, each a list of hands.
///
/// A solution cannot be read back from this shape, which does not name the
/// rules. Read a [`Grid`] and pass it to [`Solution::new`] instead.
impl Serialize for Solution {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq((0..self.size()).map(|row| Seq(self.line(Line::Row(row)))))
    }
}

/// The JSON shape of a board. `notes` holds one list of hands per cell, in
/// rows like `cells`. The field may be left out, which gives `None`; when it
/// is there it holds the rows.
#[derive(serde::Deserialize)]
#[serde(rename = "Board", deny_unknown_fields)]
struct BoardRepr {
    cells: Grid,
    #[serde(default, deserialize_with = "present")]
    notes: Option<Vec<Vec<HandSet>>>,
}

/// Reads the value of an optional field that is there.
///
/// An optional field is left out when it has nothing to say. On its own, an
/// `Option` would also read `null` as `None`; this reads a `T` and nothing
/// else.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// Writes the cells and, when a note is not empty, the notes.
impl Serialize for Board {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let noted = self.notes().iter().any(|note| !note.is_empty());
        let mut out = serializer.serialize_struct("Board", if noted { 2 } else { 1 })?;
        out.serialize_field("cells", self.cells())?;
        if noted {
            let rows = self.notes().chunks(usize::from(self.size()));
            out.serialize_field("notes", &Seq(rows))?;
        } else {
            out.skip_field("notes")?;
        }
        out.end()
    }
}

/// Reads a board. Without `notes` every note is empty.
impl<'de> Deserialize<'de> for Board {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Board, D::Error> {
        let repr: BoardRepr = from_map(deserializer, "a board")?;
        let Some(notes) = repr.notes else {
            return Ok(Board::new(repr.cells));
        };
        let n = usize::from(repr.cells.size());
        check_shape("notes", &notes, n, n)?;
        let notes = notes.into_iter().flatten().collect();
        Board::with_notes(repr.cells, notes).map_err(de::Error::custom)
    }
}

/// The fields of a [`Violation`], for reading.
#[derive(serde::Deserialize)]
#[serde(
    rename = "Violation",
    tag = "kind",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
enum ViolationRepr {
    Triple { line: Line, start: u8, hand: Hand },
    Quota { line: Line, hand: Hand, count: u8 },
    Sign { edge: Edge },
}

impl<'de> Deserialize<'de> for Violation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Violation, D::Error> {
        Ok(match from_map(deserializer, "a violation")? {
            ViolationRepr::Triple { line, start, hand } => Violation::Triple { line, start, hand },
            ViolationRepr::Quota { line, hand, count } => Violation::Quota { line, hand, count },
            ViolationRepr::Sign { edge } => Violation::Sign { edge },
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;
    use serde_json::{Value, from_value, json, to_value};

    use super::*;
    use crate::check::violations;
    use crate::testing::{SMALL, SMALL_SOLUTION, THREE_HANDS, TWO_HANDS, grid, scattered};
    use Hand::{Paper as P, Rock as R, Scissors as S};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// Checks that `value` is written as `json` and that `json` is read as
    /// `value`.
    #[track_caller]
    fn check<T>(value: &T, json: Value)
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        assert_eq!(to_value(value).unwrap(), json);
        assert_eq!(&from_value::<T>(json).unwrap(), value);
    }

    /// The message of the error that reading `json` as a `T` gives.
    #[track_caller]
    fn rejection<T: DeserializeOwned + Debug>(json: Value) -> String {
        from_value::<T>(json).unwrap_err().to_string()
    }

    /// The JSON of the puzzle that `testing::SMALL` draws.
    fn small_json() -> Value {
        json!({
            "rules": { "hands": 2 },
            "size": 4,
            "givens": [
                [null, null, null, null],
                [null, 0, null, null],
                [null, null, null, null],
                [1, null, null, null],
            ],
            "signs": {
                "right": [
                    ["same", null, null],
                    ["differ", null, null],
                    [null, null, null],
                    [null, null, null],
                ],
                "down": [
                    [null, null, null, null],
                    [null, null, null, null],
                    [null, null, null, "differ"],
                ],
            },
        })
    }

    #[test]
    fn a_hand_is_its_index() {
        check(&R, json!(0));
        check(&P, json!(1));
        check(&S, json!(2));
        assert_eq!(
            rejection::<Hand>(json!(3)),
            "invalid value: integer `3`, expected 0, 1 or 2"
        );
        for json in [json!(-1), json!(1.5), json!("R"), json!(null), json!([0])] {
            assert!(from_value::<Hand>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn the_hands_in_play_are_their_number() {
        check(&Hands::Two, json!(2));
        check(&Hands::Three, json!(3));
        assert_eq!(
            rejection::<Hands>(json!(4)),
            "invalid value: integer `4`, expected 2 or 3"
        );
        for json in [json!(0), json!(1), json!("2"), json!(null)] {
            assert!(from_value::<Hands>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn a_hand_set_is_a_list_of_hands() {
        check(&HandSet::EMPTY, json!([]));
        check(&HandSet::only(P), json!([1]));
        check(&HandSet::full(Hands::Two), json!([0, 1]));
        check(&HandSet::full(Hands::Three), json!([0, 1, 2]));
        let rock_and_scissors: HandSet = [R, S].into_iter().collect();
        check(&rock_and_scissors, json!([0, 2]));
        // The order and repetitions do not matter when reading.
        assert_eq!(
            from_value::<HandSet>(json!([2, 0, 2])).unwrap(),
            rock_and_scissors
        );
        for json in [json!([3]), json!(5), json!([[0]]), json!(null)] {
            assert!(from_value::<HandSet>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn rules_name_the_hands() {
        check(&TWO, json!({ "hands": 2 }));
        check(&THREE, json!({ "hands": 3 }));
        // There are no other rules to switch on.
        let message = rejection::<Rules>(json!({ "hands": 2, "uniqueLines": false }));
        assert!(message.contains("unknown field `uniqueLines`"), "{message}");
        let message = rejection::<Rules>(json!({}));
        assert!(message.contains("missing field `hands`"), "{message}");
        assert!(from_value::<Rules>(json!({ "hands": 4 })).is_err());
        assert!(from_value::<Rules>(json!(2)).is_err());
    }

    #[test]
    fn a_cell_is_its_row_and_column() {
        check(&Cell::new(1, 2), json!({ "row": 1, "col": 2 }));
        check(&Cell::new(15, 0), json!({ "row": 15, "col": 0 }));
        for json in [
            json!({ "row": 1 }),
            json!({ "row": 1, "col": 2, "dir": "right" }),
            json!({ "row": 256, "col": 0 }),
            json!({ "row": -1, "col": 0 }),
            json!({ "row": 0.5, "col": 0 }),
        ] {
            assert!(from_value::<Cell>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn a_line_is_tagged_by_its_kind() {
        check(&Line::Row(3), json!({ "row": 3 }));
        check(&Line::Col(0), json!({ "col": 0 }));
        for json in [
            json!({ "row": 1, "col": 2 }),
            json!({}),
            json!({ "diagonal": 1 }),
            json!({ "Row": 1 }),
            json!("row"),
            json!(1),
        ] {
            assert!(from_value::<Line>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn an_edge_is_its_first_cell_and_its_direction() {
        check(&Dir::Right, json!("right"));
        check(&Dir::Down, json!("down"));
        let edge = Edge::new(Cell::new(1, 2), Dir::Down);
        check(&edge, json!({ "row": 1, "col": 2, "dir": "down" }));
        let edge = Edge::new(Cell::new(0, 14), Dir::Right);
        check(&edge, json!({ "row": 0, "col": 14, "dir": "right" }));
        assert_eq!(
            serde_json::to_string(&edge).unwrap(),
            r#"{"row":0,"col":14,"dir":"right"}"#
        );
        for json in [
            json!({ "row": 1, "col": 2 }),
            json!({ "row": 1, "col": 2, "dir": "left" }),
            json!({ "row": 1, "col": 2, "dir": "Down" }),
            json!({ "cell": { "row": 1, "col": 2 }, "dir": "down" }),
            json!({ "row": 1, "col": 2, "dir": "down", "sign": "same" }),
        ] {
            assert!(from_value::<Edge>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn a_sign_is_its_name() {
        check(&Sign::Same, json!("same"));
        check(&Sign::Differ, json!("differ"));
        check(&Sign::FirstWins, json!("first-wins"));
        check(&Sign::SecondWins, json!("second-wins"));
        for sign in Sign::ALL {
            // The names are the ones that `Display` writes.
            assert_eq!(to_value(sign).unwrap(), json!(sign.to_string()));
        }
        for json in [
            json!("Same"),
            json!("first_wins"),
            json!("firstWins"),
            json!("="),
            json!(0),
            json!(null),
        ] {
            assert!(from_value::<Sign>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn a_grid_is_a_list_of_rows() {
        check(&Grid::new(0), json!([]));
        check(&Grid::new(1), json!([[null]]));
        check(
            &grid(&["R.S", ".P.", "S.."]),
            json!([[0, null, 2], [null, 1, null], [2, null, null]]),
        );
        assert_eq!(
            serde_json::to_string(&grid(&["RP", ".S"])).unwrap(),
            "[[0,1],[null,2]]"
        );
    }

    #[test]
    fn a_grid_has_to_be_square() {
        assert_eq!(
            rejection::<Grid>(json!([[0, 1], [0]])),
            "grid: expected 2 entries in row 1, found 1"
        );
        assert_eq!(
            rejection::<Grid>(json!([[0, 1, 0]])),
            "grid: expected 1 entries in row 0, found 3"
        );
        assert_eq!(
            rejection::<Grid>(json!([[], []])),
            "grid: expected 2 entries in row 0, found 0"
        );
        let rows = vec![Vec::<Option<Hand>>::new(); 256];
        assert_eq!(
            rejection::<Grid>(json!(rows)),
            "grid: 256 rows are more than a board has"
        );
        for json in [json!([[3]]), json!([0]), json!({}), json!(null)] {
            assert!(from_value::<Grid>(json.clone()).is_err(), "{json}");
        }
    }

    #[test]
    fn signs_are_two_lists_of_rows() {
        check(&Signs::new(0), json!({ "right": [], "down": [] }));
        check(&Signs::new(1), json!({ "right": [[]], "down": [] }));
        check(
            &Signs::new(2),
            json!({ "right": [[null], [null]], "down": [[null, null]] }),
        );

        let mut signs = Signs::new(3);
        let right = |row, col| Edge::new(Cell::new(row, col), Dir::Right);
        let down = |row, col| Edge::new(Cell::new(row, col), Dir::Down);
        signs.set(right(0, 1), Some(Sign::Same));
        signs.set(right(2, 0), Some(Sign::FirstWins));
        signs.set(down(0, 2), Some(Sign::Differ));
        signs.set(down(1, 0), Some(Sign::SecondWins));
        check(
            &signs,
            json!({
                "right": [[null, "same"], [null, null], ["first-wins", null]],
                "down": [[null, null, "differ"], ["second-wins", null, null]],
            }),
        );
    }

    #[test]
    fn signs_have_to_fit_a_square_board() {
        assert_eq!(
            rejection::<Signs>(json!({ "right": [[null], [null, null]], "down": [[null, null]] })),
            "signs.right: expected 1 entries in row 1, found 2"
        );
        assert_eq!(
            rejection::<Signs>(json!({ "right": [[null], [null]], "down": [] })),
            "signs.down: expected 1 rows, found 0"
        );
        assert_eq!(
            rejection::<Signs>(json!({ "right": [[null], [null]], "down": [[null]] })),
            "signs.down: expected 2 entries in row 0, found 1"
        );
        assert_eq!(
            rejection::<Signs>(json!({ "right": [], "down": [[]] })),
            "signs.down: expected 0 rows, found 1"
        );
        let message = rejection::<Signs>(json!({ "right": [[]] }));
        assert!(message.contains("missing field `down`"), "{message}");
        let message = rejection::<Signs>(json!({ "right": [[]], "down": [], "up": [] }));
        assert!(message.contains("unknown field `up`"), "{message}");
        let message = rejection::<Signs>(json!({ "right": [["equal"], [null]], "down": [[]] }));
        assert!(message.contains("unknown variant `equal`"), "{message}");
    }

    #[test]
    fn a_puzzle_is_its_rules_size_givens_and_signs() {
        let puzzle: Puzzle = SMALL.parse().unwrap();
        check(&puzzle, small_json());
        assert_eq!(
            serde_json::to_string(&puzzle).unwrap(),
            concat!(
                r#"{"rules":{"hands":2},"size":4,"#,
                r#""givens":[[null,null,null,null],[null,0,null,null],"#,
                r#"[null,null,null,null],[1,null,null,null]],"#,
                r#""signs":{"right":[["same",null,null],["differ",null,null],"#,
                r#"[null,null,null],[null,null,null]],"#,
                r#""down":[[null,null,null,null],[null,null,null,null],"#,
                r#"[null,null,null,"differ"]]}}"#,
            )
        );
    }

    #[test]
    fn the_example_puzzles_survive_json() {
        for text in [SMALL, TWO_HANDS, THREE_HANDS] {
            let puzzle: Puzzle = text.parse().unwrap();
            let json = serde_json::to_string(&puzzle).unwrap();
            let back: Puzzle = serde_json::from_str(&json).unwrap();
            assert_eq!(back, puzzle);
            assert_eq!(back.to_string(), text);
        }

        let json = to_value(THREE_HANDS.parse::<Puzzle>().unwrap()).unwrap();
        assert_eq!(json["rules"], json!({ "hands": 3 }));
        assert_eq!(json["size"], json!(6));
        assert_eq!(json["givens"][2][3], json!(2));
        assert_eq!(json["givens"][5][0], json!(0));
        assert_eq!(json["signs"]["right"][0][2], json!("same"));
        assert_eq!(json["signs"]["right"][5][0], json!("first-wins"));
        assert_eq!(json["signs"]["down"][0][2], json!("second-wins"));
        assert_eq!(json["signs"]["down"][2][3], json!("first-wins"));
        assert_eq!(json["signs"]["right"].as_array().unwrap().len(), 6);
        assert_eq!(json["signs"]["right"][0].as_array().unwrap().len(), 5);
        assert_eq!(json["signs"]["down"].as_array().unwrap().len(), 5);
        assert_eq!(json["signs"]["down"][0].as_array().unwrap().len(), 6);
    }

    #[test]
    fn scattered_clues_survive_json_on_every_size() {
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let puzzle = scattered(rules, n);
                let json = to_value(&puzzle).unwrap();
                // Every clue sits where the shape says.
                for (cell, hand) in puzzle.givens().iter() {
                    let entry = &json["givens"][usize::from(cell.row)][usize::from(cell.col)];
                    assert_eq!(entry, &to_value(hand).unwrap(), "{cell:?}");
                }
                for (edge, sign) in puzzle.signs().iter() {
                    let list = match edge.dir {
                        Dir::Right => "right",
                        Dir::Down => "down",
                    };
                    let (row, col) = (usize::from(edge.cell.row), usize::from(edge.cell.col));
                    let entry = &json["signs"][list][row][col];
                    assert_eq!(entry, &to_value(sign).unwrap(), "{edge:?}");
                }
                assert_eq!(from_value::<Puzzle>(json).unwrap(), puzzle);

                let text = serde_json::to_string(&puzzle).unwrap();
                assert_eq!(serde_json::from_str::<Puzzle>(&text).unwrap(), puzzle);
            }
        }
    }

    #[test]
    fn a_puzzle_of_size_16_survives_json() {
        let mut puzzle = Puzzle::new(TWO, Grid::new(16), Signs::new(16)).unwrap();
        let corner = Cell::new(15, 15);
        let last_right = Edge::new(Cell::new(15, 14), Dir::Right);
        let last_down = Edge::new(Cell::new(14, 15), Dir::Down);
        puzzle.set_given(corner, Some(P)).unwrap();
        puzzle.set_sign(last_right, Some(Sign::Same)).unwrap();
        puzzle.set_sign(last_down, Some(Sign::Differ)).unwrap();

        let json = to_value(&puzzle).unwrap();
        assert_eq!(json["size"], json!(16));
        assert_eq!(json["givens"][15][15], json!(1));
        assert_eq!(json["signs"]["right"][15][14], json!("same"));
        assert_eq!(json["signs"]["down"][14][15], json!("differ"));
        let back: Puzzle = from_value(json).unwrap();
        assert_eq!(back, puzzle);
        assert_eq!(back.givens().count(), 1);
        assert_eq!(back.signs().count(), 2);
    }

    #[test]
    fn a_puzzle_is_checked_when_it_is_read() {
        let with = |change: fn(&mut Value)| {
            let mut json = small_json();
            change(&mut json);
            rejection::<Puzzle>(json)
        };

        assert_eq!(
            with(|json| json["size"] = json!(6)),
            "the size is 6 but the givens have 4 rows"
        );
        assert_eq!(
            with(|json| json["givens"][0][0] = json!(2)),
            "scissors at row 1, column 1 is not in play"
        );
        assert_eq!(
            with(|json| json["signs"]["down"][2][3] = json!("first-wins")),
            "the first-wins sign between row 3, column 4 and row 4, column 4 \
             does not exist in this game"
        );
        assert_eq!(
            with(|json| json["rules"]["hands"] = json!(3)),
            "board size 4 is not supported with 3 hands (supported sizes: 6, 9, 12)"
        );
        assert_eq!(
            with(
                |json| json["signs"] = json!({ "right": [[null], [null]], "down": [[null, null]] })
            ),
            "the givens are for a board of size 4 but the signs for one of size 2"
        );
        assert_eq!(
            with(|json| json["givens"][1] = json!([null, 0, null])),
            "grid: expected 4 entries in row 1, found 3"
        );
        assert_eq!(
            with(|json| json["signs"]["right"][3] = json!([null, null, null, null])),
            "signs.right: expected 3 entries in row 3, found 4"
        );

        let message = with(|json| json["rules"]["uniqueLines"] = json!(true));
        assert!(message.contains("unknown field `uniqueLines`"), "{message}");
        let message = with(|json| json["difficulty"] = json!("easy"));
        assert!(message.contains("unknown field `difficulty`"), "{message}");
        let message = with(|json| {
            json.as_object_mut().unwrap().remove("signs");
        });
        assert!(message.contains("missing field `signs`"), "{message}");
        let message = with(|json| json["givens"][3][0] = json!(3));
        assert!(message.contains("expected 0, 1 or 2"), "{message}");
    }

    #[test]
    fn a_puzzle_of_an_unsupported_size_is_rejected() {
        let empty = |hands: u8, n: usize| {
            json!({
                "rules": { "hands": hands },
                "size": n,
                "givens": vec![vec![Value::Null; n]; n],
                "signs": {
                    "right": vec![vec![Value::Null; n.saturating_sub(1)]; n],
                    "down": vec![vec![Value::Null; n]; n.saturating_sub(1)],
                },
            })
        };
        for (hands, n) in [(2, 4), (2, 16), (3, 6), (3, 12)] {
            let puzzle: Puzzle = from_value(empty(hands, n)).unwrap();
            assert_eq!(usize::from(puzzle.size()), n);
            assert_eq!(puzzle.rules().hands.count(), usize::from(hands));
        }
        for (hands, n) in [(2, 0), (2, 5), (2, 18), (3, 4), (3, 15)] {
            let message = rejection::<Puzzle>(empty(hands, n));
            let expected = format!("board size {n} is not supported with {hands} hands");
            assert!(message.starts_with(&expected), "{message}");
        }
    }

    #[test]
    fn a_solution_is_a_list_of_rows() {
        let solution = Solution::new(TWO, &grid(&SMALL_SOLUTION)).unwrap();
        let json = json!([[0, 0, 1, 1], [1, 0, 1, 0], [0, 1, 0, 1], [1, 1, 0, 0]]);
        assert_eq!(to_value(&solution).unwrap(), json);
        // The rows read back as a grid, which makes a solution with the rules.
        let cells: Grid = from_value(json).unwrap();
        assert_eq!(Solution::new(TWO, &cells), Ok(solution));
    }

    #[test]
    fn a_board_without_notes_is_its_cells() {
        let cells = grid(&["R.", ".P"]);
        let board = Board::new(cells.clone());
        check(&board, json!({ "cells": [[0, null], [null, 1]] }));

        // Notes that are all empty read as no notes.
        let json = json!({ "cells": [[0, null], [null, 1]], "notes": [[[], []], [[], []]] });
        assert_eq!(from_value::<Board>(json).unwrap(), board);
    }

    #[test]
    fn notes_that_are_absent_are_left_out_and_never_null() {
        let cells = json!([[0, null], [null, 1]]);
        let board: Board = from_value(json!({ "cells": cells })).unwrap();
        assert!(board.notes().iter().all(|note| note.is_empty()));
        let written = to_value(&board).unwrap();
        assert!(written.get("notes").is_none(), "{written}");

        assert_eq!(
            refused::<Board>(json!({ "cells": cells, "notes": null })),
            "invalid type: null, expected a sequence"
        );
        // A row of notes or the notes of a cell cannot be `null` either.
        refused::<Board>(json!({ "cells": cells, "notes": [null, [[], []]] }));
        refused::<Board>(json!({ "cells": cells, "notes": [[null, []], [[], []]] }));
    }

    #[test]
    fn a_board_with_notes_lists_them_by_cell() {
        let mut board = Board::new(grid(&["R..", "...", "..S"]));
        board.set_note(Cell::new(0, 1), [P, S].into_iter().collect());
        board.set_note(Cell::new(2, 0), HandSet::only(R));
        check(
            &board,
            json!({
                "cells": [[0, null, null], [null, null, null], [null, null, 2]],
                "notes": [[[], [1, 2], []], [[], [], []], [[0], [], []]],
            }),
        );
    }

    #[test]
    fn the_notes_of_a_board_have_to_fit_its_cells() {
        let cells = json!([[0, null], [null, 1]]);
        let with_notes = |notes: Value| json!({ "cells": cells, "notes": notes });
        assert_eq!(
            rejection::<Board>(with_notes(json!([[[], []]]))),
            "notes: expected 2 rows, found 1"
        );
        assert_eq!(
            rejection::<Board>(with_notes(json!([[[], []], [[]]]))),
            "notes: expected 2 entries in row 1, found 1"
        );
        let message = rejection::<Board>(with_notes(json!([[[3], []], [[], []]])));
        assert!(message.contains("expected 0, 1 or 2"), "{message}");
        let message = rejection::<Board>(json!({ "cells": cells, "marks": [] }));
        assert!(message.contains("unknown field `marks`"), "{message}");
        let message = rejection::<Board>(json!({ "notes": [] }));
        assert!(message.contains("missing field `cells`"), "{message}");
        assert_eq!(
            rejection::<Board>(json!({ "cells": [[0, null]] })),
            "grid: expected 1 entries in row 0, found 2"
        );
    }

    #[test]
    fn a_violation_is_tagged_by_its_kind() {
        let triple = Violation::Triple {
            line: Line::Row(2),
            start: 1,
            hand: R,
        };
        check(
            &triple,
            json!({ "kind": "triple", "line": { "row": 2 }, "start": 1, "hand": 0 }),
        );
        let quota = Violation::Quota {
            line: Line::Col(0),
            hand: P,
            count: 4,
        };
        check(
            &quota,
            json!({ "kind": "quota", "line": { "col": 0 }, "hand": 1, "count": 4 }),
        );
        let sign = Violation::Sign {
            edge: Edge::new(Cell::new(1, 2), Dir::Down),
        };
        check(
            &sign,
            json!({ "kind": "sign", "edge": { "row": 1, "col": 2, "dir": "down" } }),
        );
        assert_eq!(
            serde_json::to_string(&triple).unwrap(),
            r#"{"kind":"triple","line":{"row":2},"start":1,"hand":0}"#
        );
        assert_eq!(
            serde_json::from_str::<Violation>(
                r#"{"kind":"sign","edge":{"row":1,"col":2,"dir":"down"}}"#
            )
            .unwrap(),
            sign
        );

        for json in [
            json!({ "kind": "duplicate-lines", "a": { "row": 0 }, "b": { "row": 1 } }),
            json!({ "kind": "Triple", "line": { "row": 2 }, "start": 1, "hand": 0 }),
            json!({ "kind": "triple", "line": { "row": 2 }, "start": 1 }),
            json!({ "kind": "triple", "line": { "row": 2 }, "start": 1, "hand": 0, "count": 3 }),
            json!({ "line": { "row": 2 }, "start": 1, "hand": 0 }),
            json!("triple"),
        ] {
            assert!(from_value::<Violation>(json.clone()).is_err(), "{json}");
        }
    }

    /// Checks that neither a JSON value nor its text is read as a `T`, and
    /// returns the message for the value.
    #[track_caller]
    fn refused<T: DeserializeOwned + Debug>(json: Value) -> String {
        let text = json.to_string();
        let read = serde_json::from_str::<T>(&text);
        assert!(read.is_err(), "{text} was read as {read:?}");
        let read = from_value::<T>(json);
        assert!(read.is_err(), "{text} was read as {read:?}");
        read.unwrap_err().to_string()
    }

    #[test]
    fn a_list_of_the_field_values_is_not_read() {
        let cells = json!([[0, null], [null, 1]]);
        let line = json!({ "row": 2 });
        let edge = json!({ "row": 1, "col": 2, "dir": "down" });

        assert_eq!(
            refused::<Rules>(json!([2])),
            "invalid type: sequence, expected a map with the fields of the rules"
        );
        assert_eq!(
            refused::<Cell>(json!([1, 2])),
            "invalid type: sequence, expected a map with the fields of a cell"
        );
        assert_eq!(
            refused::<Edge>(json!([1, 2, "down"])),
            "invalid type: sequence, expected a map with the fields of an edge"
        );
        assert_eq!(
            refused::<Signs>(json!([[[null], [null]], [[null, null]]])),
            "invalid type: sequence, expected a map with the fields of the signs"
        );
        let puzzle = small_json();
        let positional = json!([
            puzzle["rules"],
            puzzle["size"],
            puzzle["givens"],
            puzzle["signs"]
        ]);
        assert_eq!(
            refused::<Puzzle>(positional),
            "invalid type: sequence, expected a map with the fields of a puzzle"
        );
        assert_eq!(
            refused::<Board>(json!([cells])),
            "invalid type: sequence, expected a map with the fields of a board"
        );
        assert_eq!(
            refused::<Board>(json!([cells, [[[], []], [[], []]]])),
            "invalid type: sequence, expected a map with the fields of a board"
        );
        for positional in [
            json!(["triple", line, 1, 0]),
            json!(["quota", line, 0, 4]),
            json!(["sign", edge]),
        ] {
            assert_eq!(
                refused::<Violation>(positional),
                "invalid type: sequence, expected a map with the fields of a violation"
            );
        }
    }

    #[test]
    fn a_list_is_not_read_inside_another_value() {
        let mut json = small_json();
        json["rules"] = json!([2]);
        refused::<Puzzle>(json);

        let mut json = small_json();
        json["signs"] = json!([json["signs"]["right"], json["signs"]["down"]]);
        refused::<Puzzle>(json);

        refused::<Violation>(json!({ "kind": "sign", "edge": [1, 2, "down"] }));
        refused::<Vec<Cell>>(json!([{ "row": 0, "col": 0 }, [0, 1]]));
        refused::<Option<Rules>>(json!([3]));
    }

    #[test]
    fn a_kind_is_not_read_from_a_number() {
        /// A value with a violation inside, whose own kind can come last. The
        /// violation is put aside until the kind is known.
        #[derive(Debug, serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "kebab-case")]
        enum Outer {
            Rule { violation: Violation },
        }

        let line = json!({ "row": 1 });
        let edge = json!({ "row": 1, "col": 2, "dir": "down" });
        for (number, mut violation) in [
            json!({ "kind": "triple", "line": line, "start": 1, "hand": 0 }),
            json!({ "kind": "quota", "line": line, "hand": 0, "count": 4 }),
            json!({ "kind": "sign", "edge": edge }),
        ]
        .into_iter()
        .enumerate()
        {
            let inside = json!({ "violation": violation, "kind": "rule" });
            let Outer::Rule { violation: read } = from_value(inside).unwrap();
            assert_eq!(to_value(read).unwrap(), violation);
            violation["kind"] = json!(number);
            let expected = format!("invalid type: integer `{number}`, expected a string");
            assert_eq!(refused::<Violation>(violation.clone()), expected);
            let inside = json!({ "violation": violation, "kind": "rule" });
            assert_eq!(refused::<Outer>(inside), expected);
        }
    }

    #[test]
    fn a_name_is_not_read_from_a_map() {
        assert_eq!(
            refused::<Sign>(json!({ "same": null })),
            "invalid type: map, expected the name of a sign"
        );
        assert_eq!(
            refused::<Dir>(json!({ "right": null })),
            "invalid type: map, expected the name of a direction"
        );
        for json in [json!({ "differ": [] }), json!(["same"]), json!({})] {
            refused::<Sign>(json);
        }
        for json in [
            json!({ "down": {} }),
            json!(["down"]),
            json!(0),
            json!(null),
        ] {
            refused::<Dir>(json);
        }
        assert_eq!(
            refused::<Sign>(json!("equal")),
            "unknown variant `equal`, expected one of \
             `same`, `differ`, `first-wins`, `second-wins`"
        );
        assert_eq!(
            refused::<Dir>(json!("left")),
            "unknown variant `left`, expected `right` or `down`"
        );

        // Neither inside another value.
        refused::<Edge>(json!({ "row": 1, "col": 2, "dir": { "down": null } }));
        let signs = json!({ "right": [[{ "same": null }], [null]], "down": [[null, null]] });
        refused::<Signs>(signs);
    }

    #[test]
    fn an_unknown_field_is_not_read() {
        let unknown = |message: String, field: &str| {
            let expected = format!("unknown field `{field}`");
            assert!(message.contains(&expected), "{message}");
        };
        unknown(refused::<Rules>(json!({ "hands": 2, "size": 4 })), "size");
        unknown(refused::<Cell>(json!({ "row": 1, "col": 2, "x": 0 })), "x");
        unknown(
            refused::<Edge>(json!({ "row": 1, "col": 2, "dir": "down", "sign": "same" })),
            "sign",
        );
        unknown(
            refused::<Signs>(json!({ "right": [[]], "down": [], "left": [] })),
            "left",
        );
        let mut json = small_json();
        json["solution"] = json!([]);
        unknown(refused::<Puzzle>(json), "solution");
        let mut json = small_json();
        json["signs"]["up"] = json!([]);
        unknown(refused::<Puzzle>(json), "up");
        unknown(
            refused::<Board>(json!({ "cells": [[0]], "size": 1 })),
            "size",
        );
        unknown(
            refused::<Violation>(json!({
                "kind": "sign",
                "edge": { "row": 1, "col": 2, "dir": "down" },
                "hand": 0,
            })),
            "hand",
        );
        unknown(
            refused::<Violation>(json!({
                "kind": "sign",
                "edge": { "row": 1, "col": 2, "dir": "down", "sign": "same" },
            })),
            "sign",
        );
    }

    /// A data format that shows the reader of a struct the declared fields
    /// only, as `serde-wasm-bindgen` does with a JavaScript object. It reads
    /// one level of a JSON value.
    struct DeclaredFieldsOnly(Value);

    impl<'de> Deserializer<'de> for DeclaredFieldsOnly {
        type Error = serde_json::Error;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            self.0.deserialize_any(visitor)
        }

        fn deserialize_struct<V: Visitor<'de>>(
            self,
            _name: &'static str,
            fields: &'static [&'static str],
            visitor: V,
        ) -> Result<V::Value, Self::Error> {
            let Value::Object(mut entries) = self.0 else {
                return Err(de::Error::custom("not an object"));
            };
            entries.retain(|key, _| fields.contains(&key.as_str()));
            Value::Object(entries).deserialize_any(visitor)
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq tuple
            tuple_struct map enum identifier ignored_any
        }
    }

    #[test]
    fn an_unknown_field_is_seen_when_a_format_hides_it_from_structs() {
        #[derive(Debug, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Derived {
            row: u8,
        }
        // The format hides the field from a reader that asks for a struct.
        let derived = Derived::deserialize(DeclaredFieldsOnly(json!({ "row": 1, "x": 0 })));
        assert_eq!(derived.unwrap().row, 1);

        #[track_caller]
        fn unknown<T: DeserializeOwned + Debug>(json: Value, field: &str) {
            let message = T::deserialize(DeclaredFieldsOnly(json))
                .unwrap_err()
                .to_string();
            let expected = format!("unknown field `{field}`");
            assert!(message.contains(&expected), "{message}");
        }
        unknown::<Rules>(json!({ "hands": 2, "size": 4 }), "size");
        unknown::<Cell>(json!({ "row": 1, "col": 2, "x": 0 }), "x");
        unknown::<Edge>(
            json!({ "row": 1, "col": 2, "dir": "down", "sign": "same" }),
            "sign",
        );
        unknown::<Signs>(json!({ "right": [[]], "down": [], "left": [] }), "left");
        let mut json = small_json();
        json["solution"] = json!([]);
        unknown::<Puzzle>(json, "solution");
        unknown::<Board>(json!({ "cells": [[0]], "size": 1 }), "size");
        let edge = json!({ "row": 1, "col": 2, "dir": "down" });
        unknown::<Violation>(json!({ "kind": "sign", "edge": edge, "hand": 0 }), "hand");

        // What the format shows in full is still read.
        let cell = Cell::deserialize(DeclaredFieldsOnly(json!({ "row": 1, "col": 2 })));
        assert_eq!(cell.unwrap(), Cell::new(1, 2));
        let puzzle = Puzzle::deserialize(DeclaredFieldsOnly(small_json()));
        assert_eq!(puzzle.unwrap(), SMALL.parse().unwrap());
    }

    #[test]
    fn the_fields_of_a_map_are_read_in_any_order() {
        let cell: Cell = serde_json::from_str(r#"{"col":2,"row":1}"#).unwrap();
        assert_eq!(cell, Cell::new(1, 2));
        let edge: Edge = serde_json::from_str(r#"{"dir":"down","col":2,"row":1}"#).unwrap();
        assert_eq!(edge, Edge::new(Cell::new(1, 2), Dir::Down));
        let violation: Violation =
            serde_json::from_str(r#"{"hand":1,"count":4,"line":{"col":0},"kind":"quota"}"#)
                .unwrap();
        let line = Line::Col(0);
        assert_eq!(
            violation,
            Violation::Quota {
                line,
                hand: P,
                count: 4
            }
        );

        let puzzle: Puzzle = SMALL.parse().unwrap();
        let json = small_json();
        let text = format!(
            r#"{{"signs":{{"down":{},"right":{}}},"givens":{},"size":4,"rules":{}}}"#,
            json["signs"]["down"], json["signs"]["right"], json["givens"], json["rules"],
        );
        assert_eq!(serde_json::from_str::<Puzzle>(&text).unwrap(), puzzle);
    }

    #[test]
    fn the_violations_of_a_board_are_a_list() {
        let puzzle: Puzzle = SMALL.parse().unwrap();
        let cells = grid(&["RPPP", "....", "....", "...."]);
        let found = violations(&puzzle, &cells);
        assert_eq!(
            to_value(&found).unwrap(),
            json!([
                { "kind": "triple", "line": { "row": 0 }, "start": 1, "hand": 1 },
                { "kind": "quota", "line": { "row": 0 }, "hand": 1, "count": 3 },
                { "kind": "sign", "edge": { "row": 0, "col": 0, "dir": "right" } },
            ])
        );
    }
}
