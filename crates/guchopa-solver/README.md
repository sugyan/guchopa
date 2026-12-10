# guchopa-solver

Line tables for the guchopa logic puzzles, the ground that the solvers of this crate stand on.
The crate builds on `guchopa-core` and has no other dependency.

## Example

```rust
use guchopa_core::{Hand, HandSet, Hands, Rules, Sign};
use guchopa_solver::LineTable;

let rules = Rules { hands: Hands::Two };
let table = LineTable::get(rules, 4).expect("the rules allow the size");
assert_eq!(table.len(), 6);

// The lines that start with a rock and have `x` between their last two cells.
let any = HandSet::full(rules.hands);
let cells = [HandSet::only(Hand::Rock), any, any, any];
let signs = [None, None, Some(Sign::Differ)];
let fitting = table.matching(cells, signs);
let lines: Vec<String> = fitting
    .iter()
    .map(|index| table.hands(index).map(Hand::letter).collect())
    .collect();
assert_eq!(lines, ["RPRP", "RPPR"]);

// Both have a paper in the second cell.
assert_eq!(fitting.candidates(1), HandSet::only(Hand::Paper));
```

## Types

| Type | Description |
|---|---|
| `LineTable`, `PatternSet` | Every valid way to fill one row or column of a board, and the subsets of them that fit what is known about a line. |

## Line tables

Every rule of the game lives inside one line: a row or a column holds every hand equally often
and never three equal hands in a row, and both cells of a sign lie in one line. A `LineTable`
lists the lines that keep the first two rules, the *patterns*, for one game and one board size:

| Hands | Size | Patterns |
|---|---|---|
| 2 | 4, 6, 8, 10 | 6, 14, 34, 84 |
| 2 | 12, 14, 16 | 208, 518, 1,296 |
| 3 | 6, 9, 12 | 90, 1,314, 21,084 |

The patterns are numbered in lexicographic order, with rock before paper before scissors, so an
index below `len()` names a pattern for good. `LineTable::get` builds a table when it is first
asked for and shares it for the rest of the process. `matching` returns the patterns that fit the
candidates of the cells and the signs of a line as a `PatternSet`, which counts and lists them,
picks the one at a given rank and tells which hands they leave for each cell.
