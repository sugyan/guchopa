//! `Serialize` and `Deserialize` for the types that need more than a derive.
//!
//! [`Cell`], [`Line`], [`Dir`], [`Sign`], [`Rules`] and
//! [`Violation`](crate::Violation) derive their implementations next to
//! their definitions. The types in this module have a JSON shape that
//! differs from their Rust shape, or invariants that reading has to check:
//!
//! | Type       | JSON                                                     |
//! |------------|----------------------------------------------------------|
//! | `Hand`     | `0`, `1` or `2`                                          |
//! | `Hands`    | `2` or `3`                                               |
//! | `HandSet`  | the hands in ascending order, such as `[0, 2]`           |
//! | `Edge`     | `{ "row": 1, "col": 2, "dir": "down" }`                  |
//! | `Grid`     | the rows, each a list of hands or `null`                 |
//! | `Signs`    | `{ "right": [...], "down": [...] }`, lists of rows       |
//! | `Puzzle`   | `{ "rules": ..., "size": 4, "givens": ..., "signs": ... }` |
//! | `Solution` | the rows, each a list of hands; written only             |
//! | `Board`    | `{ "cells": ..., "notes": ... }`, `notes` is optional    |
//!
//! Reading uses the public constructors only, so data that does not make a
//! valid value is rejected with the message of the constructor.

use serde::de::{self, Deserialize, Deserializer, Unexpected};
use serde::ser::{Serialize, SerializeStruct, Serializer};

use crate::board::Board;
use crate::geom::{Cell, Dir, Edge, Line};
use crate::grid::{Grid, Signs};
use crate::hand::{Hand, HandSet, Hands};
use crate::puzzle::Puzzle;
use crate::rules::Rules;
use crate::sign::Sign;
use crate::solution::Solution;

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
        let EdgeRepr { row, col, dir } = EdgeRepr::deserialize(deserializer)?;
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
        let SignsRepr { right, down } = SignsRepr::deserialize(deserializer)?;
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
        let repr = PuzzleRepr::deserialize(deserializer)?;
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
/// rows like `cells`.
#[derive(serde::Deserialize)]
#[serde(rename = "Board", deny_unknown_fields)]
struct BoardRepr {
    cells: Grid,
    #[serde(default)]
    notes: Option<Vec<Vec<HandSet>>>,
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
        let repr = BoardRepr::deserialize(deserializer)?;
        let Some(notes) = repr.notes else {
            return Ok(Board::new(repr.cells));
        };
        let n = usize::from(repr.cells.size());
        check_shape("notes", &notes, n, n)?;
        let notes = notes.into_iter().flatten().collect();
        Board::with_notes(repr.cells, notes).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;
    use serde_json::{Value, from_value, json, to_value};

    use super::*;
    use crate::check::{Violation, violations};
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
        let json = json!({ "cells": [[0, null], [null, 1]], "notes": null });
        assert_eq!(from_value::<Board>(json).unwrap(), board);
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
