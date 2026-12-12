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
| `logic::LogicSolver`, `logic::LogicConfig`, `logic::SolveResult` | The solver that fills a board step by step with techniques that a person can follow, the limits it works within, and what it made of a puzzle. |
| `logic::Step`, `logic::Action`, `logic::Reason` | One step of such a solution: the technique, the cells it fills and the reason, which is enough to check the step. |
| `logic::Technique`, `logic::Difficulty` | The techniques in the order in which the solver tries them, and the five tiers of difficulty. |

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

## Logic solver

`logic::LogicSolver` solves a puzzle of the two-hand game the way a person does. It knows a
ladder of techniques, each a piece of reasoning about one row or column that can be followed
without trying anything out. It looks for the first place where the cheapest technique applies,
fills the cells that follow there, and starts over from the bottom of the ladder. The search
order is fixed: the techniques in the order of the ladder, for each technique the rows from top
to bottom and then the columns from left to right, and within a line the positions in ascending
order, with rock before paper. A puzzle therefore always gets the same steps.

In the table, A is one of the two hands and B is the other one, a cell is *placed* when its hand
is known and *empty* otherwise, and a line holds each hand `h` times.

| # | Technique | Tier | Premise and conclusion |
|---|---|---|---|
| 1 | `pair` | easy | Two neighbouring cells hold A: the empty cells next to the two in the line hold B. |
| 2 | `sandwich` | easy | Two cells hold A and the one cell between them is empty: it holds B. |
| 3 | `sign` | easy | One end of a sign is placed: the other end holds the same hand under `=` and the other hand under `x`. |
| 4 | `quota-full` | easy | A line holds A `h` times: its empty cells hold B. |
| 5 | `equal-pair-capped` | medium | Both ends of an `=` are empty and a cell next to them in the line holds A: both ends hold B. |
| 6 | `equal-pair-quota` | medium | Both ends of an `=` are empty in a line that lacks a single A: both ends hold B. |
| 7 | `cross-pair-count` | medium | Every `x` between two empty cells holds one A. When such pairs, none sharing a cell, and the placed A add up to `h`, every other empty cell of the line holds B. |
| 8 | `last-one` | medium | A line lacks a single A. A cell is *blocked* when A in it and B in every other empty cell of the line make three equal hands in a row or break a sign. Every blocked cell holds B, and a single cell that is not blocked holds A. |
| 9 | `balanced-block` | hard | An `=` between two empty cells whose neighbours in the line are empty too spans four cells with two A and two B. Such blocks are counted together with the pairs of `cross-pair-count`. |
| 10 | `line-enumeration` | hard | The completions of a line are few enough to list, and a cell holds the same hand in all of them. |
| 11 | `what-if-short` | expert | A hand in an empty cell forces a short chain of moves that ends in a contradiction: the cell holds the other hand. |
| 12 | `what-if-long` | master | The same with a longer chain. |

The solver applies the techniques 1 to 8 so far. The four techniques above them have their
names, their tiers and the types of their reasons, but a puzzle that needs one of them is left
unfinished and unrated for now.

A `Step` names its technique, lists its `Action`s, which are the cells that it fills, and
carries a `Reason`. The reason is a certificate: it names the line, the placed cells and the
signs of the premise, so that the step can be checked against the board without running the
solver. A step never states what the board already shows, and nothing in the solver looks at the
solution of the puzzle.

The solver answers three questions:

- `solve_with_difficulty(puzzle)`: every step from the givens on, the solution if the steps
  reach it, and the `Difficulty`, which is the highest tier among the techniques of the steps. A
  puzzle that the techniques do not solve has no difficulty: it is unrated.
- `solvable(puzzle)`: whether the techniques solve the puzzle. It builds no steps and stops at
  the first board where no technique applies.
- `next_step(puzzle, placed)`: the first step on a board in progress, for a hint.

A `LogicConfig` limits the solver to the techniques up to a tier, so `solvable` also tells
whether a puzzle is at most that hard. The configuration also holds the two limits on the length
of a chain and the largest number of completions that a step lists. Puzzles of the three-hand
game are refused with the error `logic::Unsupported`.

The example `logic_stats` builds puzzles from which no clue can be removed, 200 at 6x6 and 40 at
8x8, and prints how the solver rates them, how often each technique makes a step and how long a
call takes:

```bash
cargo run --release -p guchopa-solver --example logic_stats
```

On larger samples of such puzzles the eight techniques solve about half of the 6x6 puzzles and
about a fifth of the 8x8 puzzles; the four easy ones alone solve less than a tenth and almost
none. A call takes a few microseconds.
