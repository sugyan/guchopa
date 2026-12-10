# guchopa-solver

Line tables and solvers for the guchopa logic puzzles. The crate builds on `guchopa-core` and has
no other dependency.

## Example

```rust
use guchopa_core::Puzzle;
use guchopa_solver::{ExactSolver, Solver, Uniqueness};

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

let solver = ExactSolver::new();
match solver.uniqueness(&puzzle) {
    Uniqueness::Unique(solution) => {
        assert_eq!(solution.to_string().lines().nth(1), Some("| R R P P |"));
    }
    Uniqueness::NoSolution | Uniqueness::Multiple => panic!("the puzzle has one solution"),
}

// Without its givens the puzzle has eight solutions.
let mut open = puzzle.clone();
for (cell, _) in puzzle.givens().filled() {
    open.remove_given(cell);
}
assert_eq!(solver.solve(&open, 2).len(), 2);
assert_eq!(solver.count(&open, usize::MAX), 8);
```

## Types

| Type | Description |
|---|---|
| `LineTable`, `PatternSet` | Every valid way to fill one row or column of a board, and the subsets of them that fit what is known about a line. |
| `Solver` | The interface of a solver: up to a given number of solutions of a puzzle. |
| `ExactSolver`, `Uniqueness` | The solver that finds every solution, and its answer to the question whether a puzzle has none, one or several. |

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

## Exact solver

`ExactSolver` finds every solution of a puzzle of either game on every board size. It answers
four questions:

- `solve(puzzle, limit)`, the method of the `Solver` trait: up to `limit` solutions;
- `count(puzzle, limit)`: the number of solutions, counted up to `limit`;
- `uniqueness(puzzle)`: no solution, exactly one (with the solution), or more than one;
- `solve_with(puzzle, limit, first)`: like `solve`, but the caller chooses which hand each branch
  of the search tries first. A generator passes random choices to draw a random full board
  without this crate knowing a random number generator. Every board can come up this way, but
  the boards are far from equally likely: some are tens of times as frequent as others.

The solver keeps the candidate hands of every cell and, for every row and column, the set of the
patterns that the line can still become. Revising a line removes the patterns that need a hand
one of its cells has lost, and then removes from its cells the hands that no remaining pattern
uses. This is repeated until nothing changes. If undecided cells remain, the search branches on
the one whose row and column have the fewest patterns left and have run out of patterns most
often so far, and tries its hands in ascending order. The results are the same on every platform.

The solutions of a puzzle do not depend on this order, but the solution that is found first
does. A program that turns a seed into a board with `solve_with` therefore gets other boards for
its seeds when the choice of the branch cell changes. `tests/exact/golden.rs` pins the first
boards of a few searches so that such a change does not pass unnoticed.

A solver reuses the memory of its last search, so build one and keep it when many puzzles are
checked. The example `exact_timing` measures the uniqueness check on the puzzles that a generator
works with: on the way from a board with every clue to a puzzle from which no clue can be
removed, and on that puzzle itself.

```bash
cargo run --release -p guchopa-solver --example exact_timing
```

A search has no limit on its effort: it runs until it has its answer. Up to 12x12 with two hands
and 9x9 with three, a check takes microseconds and the slowest ones stay near a millisecond. On
the largest boards, which are 14x14 and 16x16 with two hands and 12x12 with three, the checks of
one pass over all clues of a board add up to tens or hundreds of milliseconds, and now and then
a single check of a puzzle with few clues takes many times as long as the others. A program
that has to answer quickly should measure these sizes before it offers them.
