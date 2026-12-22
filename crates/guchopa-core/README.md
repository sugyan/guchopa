# guchopa-core

Rules, board types and text format of the guchopa logic puzzles. Every other crate of the
workspace builds on the types defined here.

A guchopa puzzle is a square board whose cells take janken (rock-paper-scissors) hands:

- no three equal hands are next to each other in a row or in a column,
- every row and every column holds each hand in play equally often,
- a sign between two neighbouring cells says how their hands relate.

The two-hand game plays with rock and paper on a board of even size from 4 to 16; its signs are
`=` (the same hand) and `x` (different hands). The three-hand game adds scissors on a board of
size 6, 9 or 12, and signs that say which of two neighbours wins.

## Example

```rust
use guchopa_core::{Cell, Grid, Hand, Line, Puzzle, Solution, Violation, is_solved, violations};

// White space around the lines is ignored, so the text may be indented.
let puzzle: Puzzle = "
    +---------+
    | .=. . . |
    |         |
    | .xR . . |
    |         |
    | . . . . |
    |       x |
    | P . . . |
    +---------+"
    .parse()
    .expect("the text is a puzzle");
assert_eq!(puzzle.size(), 4);
assert_eq!(puzzle.givens().get(Cell::new(1, 1)), Some(Hand::Rock));

// Three papers in the first row break two rules at once.
let mut cells = puzzle.givens().clone();
for col in 1..4 {
    cells.set(Cell::new(0, col), Some(Hand::Paper));
}
let line = Line::Row(0);
let hand = Hand::Paper;
assert_eq!(
    violations(&puzzle, &cells),
    [
        Violation::Triple { line, start: 1, hand },
        Violation::Quota { line, hand, count: 3 },
    ]
);

// The solution keeps every rule, every given and every sign.
let rows = ["RRPP", "PRPR", "RPRP", "PPRR"];
let mut cells = Grid::new(4);
for (cell, letter) in Cell::all(4).zip(rows.concat().chars()) {
    cells.set(cell, Hand::from_letter(letter));
}
assert!(is_solved(&puzzle, &cells));

let solution = Solution::new(puzzle.rules(), &cells).expect("the board keeps the rules");
assert!(solution.satisfies(&puzzle));
assert_eq!(solution.to_string().lines().nth(1), Some("| R R P P |"));
```

## Types

| Type | Description |
|---|---|
| `Hand`, `HandSet`, `Hands` | A hand, a set of hands (candidates or notes) and the number of hands in play. |
| `Rules`, `RulesError` | The rule set of a game: the board sizes it allows and how often a line holds each hand. |
| `Cell`, `Line`, `Dir`, `Edge` | The geometry of a board: cells, rows and columns, and the edges between neighbouring cells. |
| `Sign` | The relation that a sign demands of the two cells of its edge. |
| `Grid`, `Signs` | Dense storage for an optional hand per cell and an optional sign per edge. |
| `Puzzle`, `PuzzleError` | The rules, the given hands and the signs of a puzzle, checked to fit together. |
| `Solution`, `SolutionError` | A full board that keeps every rule; `satisfies` compares it with a puzzle. |
| `Board`, `BoardError` | The state of a board that is being played: the hands in the cells and the notes. |
| `Violation`, `violations`, `is_solved` | The definite rule breaks among the filled cells of a board. |
| `ParseError`, `ParseErrorKind` | The reason why a text is not a puzzle, with its line and column. |

## Conventions

- Board sizes and coordinates are `u8` and count from zero; indices into the dense storage are
  `usize`. Messages for people count rows and columns from one.
- Everything is enumerated in a fixed order: cells in row-major order (`Cell::all`), lines as all
  rows and then all columns (`Line::all`), edges as all edges that point right and then all edges
  that point down, both in row-major order of their first cell (`Edge::all`). `index` and
  `from_index` convert between a value and its place in that order.
- The first cell of an edge is the left one of a horizontal pair and the upper one of a vertical
  pair. Both cells lie in one line, where the first cell has the lower position.
- The hands are the elements of Z_3: rock is 0, paper is 1, scissors is 2, and the hand `s + 1`
  beats the hand `s`. With `d = (second - first) mod k` for `k` hands in play, `Sign::Same` means
  `d = 0`, `Sign::Differ` means `d != 0`, `Sign::SecondWins` means `d = 1` and `Sign::FirstWins`
  means `d = 2`. The two win signs exist only with three hands.
- A constructor that takes outside data checks it and returns a typed error. A coordinate
  outside the board is a programming error and panics.
- A `Puzzle` is well formed but not necessarily solvable; counting its solutions is the job of a
  solver.

## Text format

`Puzzle` implements `Display` and `FromStr`, and `Solution` implements `Display`. The board is
drawn in a box; the line `hands=3` in front of the box marks the three-hand game.

```text
hands=3
+-------------+
| . . .=. . . |
|     ^       |
| . . . . . . |
|       ^   = |
| . . . S . . |
|       v     |
| . . . .=. S |
| =           |
| . R . . . . |
|             |
| R>. . . S . |
+-------------+
```

Every other line of the box is a row of cells: `.` is an empty cell, and `R`, `P` and `S` are
rock, paper and scissors. The character between two cells of a row is the sign on their edge.
The lines in between hold the signs on the edges between two rows, each in the column of its two
cells.

| Sign | Between two cells of a row | Between two rows |
|---|---|---|
| `Sign::Same` | `=` | `=` |
| `Sign::Differ` | `x` | `x` |
| `Sign::FirstWins` | `>`, the left hand wins | `v`, the upper hand wins |
| `Sign::SecondWins` | `<`, the right hand wins | `^`, the lower hand wins |

## Features

- `serde`: `Serialize` and `Deserialize` for the public types, in the JSON shapes below.
  Reading is strict. It goes through the same checks as the constructors. A type with named
  fields is read from an object only, never from a list of the field values, and an unknown
  field is rejected in every data format. A `Dir`, a `Sign` or the `kind` of a `Violation` is read
  from its name only. An optional field is left out when it is absent; `null` is not read in its
  place.
  A `Solution` is written only: read a `Grid` and pass it to `Solution::new`.

| Type | JSON |
|---|---|
| `Hand` | `0` for rock, `1` for paper, `2` for scissors |
| `Hands` | `2` or `3` |
| `HandSet` | the hands in ascending order, such as `[0, 2]` |
| `Rules` | `{ "hands": 2 }` |
| `Cell` | `{ "row": 0, "col": 1 }` |
| `Line` | `{ "row": 0 }` or `{ "col": 1 }` |
| `Dir` | `"right"` or `"down"` |
| `Edge` | `{ "row": 0, "col": 1, "dir": "right" }`, with the coordinates of its first cell |
| `Sign` | `"same"`, `"differ"`, `"first-wins"` or `"second-wins"` |
| `Grid` | the rows, each a list of hands or `null` |
| `Signs` | `{ "right": [...], "down": [...] }`: n rows of n - 1 signs or `null`, and n - 1 rows of n |
| `Puzzle` | `{ "rules": ..., "size": 4, "givens": ..., "signs": ... }` |
| `Solution` | the rows, each a list of hands |
| `Board` | `{ "cells": ..., "notes": ... }`; `notes` holds a `HandSet` per cell and is left out when every note is empty |
| `Violation` | `{ "kind": "triple", "line": ..., "start": 1, "hand": 0 }`, `{ "kind": "quota", "line": ..., "hand": 0, "count": 4 }` or `{ "kind": "sign", "edge": ... }` |
