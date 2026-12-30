# guchopa-solver

Line tables and solvers for the guchopa logic puzzles: an exact solver, which finds every
solution, and a logic solver, which solves a puzzle step by step the way a person does, rates its
difficulty and gives hints. The crate builds on `guchopa-core` and has no other dependency; the
feature `serde` adds `serde` for the JSON shapes of the steps and the hints.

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
| `logic::Step`, `logic::Action`, `logic::Reason` | One step of such a solution: the technique, what it does to which cells and the reason, which is enough to check the step. |
| `logic::Technique`, `logic::Difficulty` | The techniques of both games in the order in which the solver tries them, and the five tiers of difficulty. |
| `logic::Side`, `logic::Relation`, `logic::Link` | For the two-hand game: a side of a rectangle, whether its two cells hold the same hand or different hands, and the certificate for that. |
| `logic::Excluded`, `logic::Exclusion`, `logic::Marks` | For the three-hand game: a hand that an empty cell cannot hold with the certificate for it, and the hands that earlier steps have ruled out. |
| `logic::Unit`, `logic::UnitState`, `logic::UnitStatus` | For the three-hand game: empty cells of a line that signs tie together, and what a step says about each of the three ways to fill them. |
| `logic::Hint`, `logic::HintError`, `logic::InvalidBoard` | What the solver tells a player about a board in progress, and why it has no answer for a puzzle or a board. |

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

`logic::LogicSolver` solves a puzzle the way a person does. Each of the two games has a ladder of
techniques. This section describes the solver with the ladder of the two-hand game; what is
different with three hands is the subject of [Three hands](#three-hands).

Most techniques are a piece of reasoning about one row or column that can be followed without
trying anything out. The solver looks for the first place where the cheapest technique applies,
fills the cells that follow there, and starts over from the bottom of the ladder. The search
order is fixed: the techniques in the order of the ladder, for each technique the rows from top
to bottom and then the columns from left to right, and within a line the order in which the
technique scans it. Where no technique of a single line applies, the solver looks for a
[rectangle](#rectangle), which puts four lines together, and only where there is none does it
suppose a hand in a [what-if](#what-if). A puzzle therefore always gets the same steps.

The scan of a line depends on what the technique looks for. `pair`, `sandwich`, `sign` and
`equal-pair-capped` go through the positions in ascending order, and the hand is the one of the
cells that they find. The techniques that count a hand, which are `quota-full`,
`equal-pair-quota`, `cross-pair-count`, `last-one`, `last-pair`, `group-count` and
`balanced-block`, try rock and then paper; `equal-pair-quota` and `last-pair` go through the
positions once for each hand. So "positions ascending, rock before paper" is not the order of
every technique. It shows where an `=` pair has a cap on both sides with different hands, which
only happens inside a what-if: the two caps make two moves for the same cells, and the one of
the cap before the pair comes first, whatever it holds. The chain of a what-if lists the
deductions of a round in this order.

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
| 7 | `cross-pair-count` | medium | Every `x` between two empty cells holds one A. When one or more such pairs, none sharing a cell, and the placed A add up to `h`, every other empty cell of the line holds B. |
| 8 | `last-one` | medium | A line lacks a single A. A cell is *blocked* when A in it and B in every other empty cell of the line make three equal hands in a row or break a sign. Every blocked cell holds B, and a single cell that is not blocked holds A. |
| 9 | `last-pair` | medium | A line lacks two A, and an `=` joins two empty cells. When A in both of them and B in every other empty cell of the line make three equal hands in a row or break a sign, both hold B. |
| 10 | `group-count` | hard | A *group* is a set of empty cells of which at least one holds A: the two ends of an `x`; two empty cells that make three in a row together with a B before them, behind them or between them, a *capped pair*, which cannot both hold B; and three empty cells in a row, a *triple*. When groups that share no cell, at least one of them a capped pair or a triple, and the placed A add up to `h`, every other empty cell of the line holds B. |
| 11 | `balanced-block` | hard | An `=` between two empty cells whose two neighbours in the line are empty as well makes a *block* of four cells, which holds A twice. When such blocks, the pairs of `cross-pair-count` and the placed A, none sharing a cell, add up to `h`, every other empty cell of the line holds B. The blocks and pairs are picked from the first cell of the line on, a block before a pair. |
| 12 | `line-enumeration` | hard | The completions of a line are few enough to list, and a cell holds the same hand in all of them. |
| 13 | `rectangle` | expert | Four empty cells are the corners of a rectangle, and each of three of its sides shows whether its two cells hold the same hand or different hands. That settles the fourth side, which lies in the line of the step, and rules a completion of this line out. The completions that are left are few enough to list, and a cell holds the same hand in all of them. |
| 14 | `what-if-short` | master | A hand in an empty cell forces a short chain of deductions that ends in a contradiction: the cell holds the other hand. |
| 15 | `what-if-long` | master | The same with a longer chain. |

The document [The techniques](../../docs/techniques.md#two-hands-how-to-read-this-part) explains
them in plain words, each with a board to follow.

The techniques 1 to 12 look at a single row or column. A `line-enumeration` is a step only
while the line has at most `max_completions` completions, 3 unless the configuration says
otherwise, and its reason lists them all. The `rectangle` and the two what-if techniques have
sections of their own below.

A `last-pair` shows what breaks, like a blocked cell of a `last-one` does: the first three equal
hands in a row of the line that it tries, of either hand, and without such three the first
broken sign.

The groups of a `group-count` for the hand A are picked in two walks along the line, each from its
first cell on. The first walk takes pairs of neighbours. Where a cell and the next one are both
empty, an `x` between them makes them a pair; without an `x`, a B in the cell before them makes them
a capped pair, and failing that a B in the cell behind them. The walk goes on behind a pair that it
took and at the next cell otherwise. The second walk takes every three neighbouring empty cells of
which none is in a pair, and goes on behind them. If the groups of the walks meet the premise and
leave an empty cell to fill, they are the groups of the step.

The walks never take a capped pair with the B between its two cells, and a pair that they take can
stand in the way of two other groups. Where the groups of the walks make no step, the solver looks
at the largest choices of groups: those in which no two groups share a cell and which have as many
groups as such a choice can have. The step has the first of them that meets the premise and leaves
an empty cell to fill, if there is one. The order of two choices is decided at the first cell at
which not the same group starts in both: the one with the pair of this cell and the next one comes
first, then the one with the triple, then the one with the pair around a B, and last the one in
which no group starts there.

Other groups could prove the same step, and a reason with any groups that meet the premise is a
valid certificate; the solver gives the ones of this definition. A capped pair or a triple has to
be among them, because pairs of `x` alone are a `cross-pair-count`. On boards up to 6x6, every
`group-count` fills cells that a `last-one` fills as well, which comes first, so the technique
makes steps from 8x8 on.

A `Step` names its technique, lists its `Action`s, which are the cells that it fills, and
carries a `Reason`. The reason is a certificate: it names the line, the placed cells and the
signs of the premise, so that the step can be checked against the board without running the
solver. A step never states what the board already shows, and no step relies on the solution of
the puzzle.

The feature `testing` adds the module `logic::verify`, which does that check. It is meant for
tests. `verify_step` and `verify_reason` read a reason as a certificate on the board that the
step was found on, with nothing but the puzzle and the placed cells and with no code of the
solver, down to every move of a what-if. `first_step` follows the definition of the solver to
the letter and returns the step that a solver has to take first on a board. By the same definition,
`instances` lists every instance of the techniques 1 to 12 on a board, and `rectangles` every
`rectangle`. These three are slow and exist to be compared with. For the three-hand game all but
`rectangles`, which that game does not have, come in a form with marks as well, such as
`verify_step_with_marks`. The tests of this crate hold every step of the solver on
generated puzzles to the reader and to `first_step`, and the comfort condition to its
definition written out on these lists.

The solver answers seven questions:

- `solve_with_difficulty(puzzle)`: every step from the givens on, the solution if the steps
  reach it, and the `Difficulty`, which is the highest tier among the techniques of the steps. A
  puzzle that the techniques do not solve has no difficulty: it is unrated.
- `solvable(puzzle)`: whether the techniques solve the puzzle. It builds no steps and no
  reasons and stops at the first board where no technique applies.
- `count_steps(puzzle)`: the same, and how often each technique makes a step on the way, also as
  cheap as that. `count_steps_up_to(puzzle, technique, most)` gives up as soon as the technique
  makes more than `most` steps, for a caller that wants puzzles with few of them.
- `next_step(puzzle, placed)`: the first step on a board in progress.
- `instances(puzzle, placed)`: every place on a board in progress where one of the techniques
  1 to 12 applies, each as the step that it would make, in the search order. The first of them
  is the step of `next_step`. A rectangle or a what-if is never among them, so where the list is
  empty the step of `next_step` is one of these, or there is none.
- `comfortable(puzzle)`: whether the puzzle leaves more than one place to look on two ways
  through it; see [Comfort](#comfort).
- `hint(puzzle, board)`: what a player should do next; see [Hints](#hints).

A `LogicConfig` limits the solver to the techniques up to a tier, so `solvable` also tells
whether a puzzle is at most that hard. The configuration also holds the largest number of
completions that a step lists, `max_completions`. Two more limits are for three hands alone:
`max_long_completions`, the larger number of completions that a `long-line-fit` may list, and
`max_fits`, the largest number of fits. Two numbers are about the chain of a what-if. `short_chain`
decides which of its two names a what-if has and nothing else. `long_chain` is a limit on the length
and an option: by default it is `None`, and a chain can have any length. All questions are answered
for both games.

The program `guchopa-analysis` measures the solver on puzzles of both games: how it rates puzzles
from which no clue can be removed, how often each technique makes a step, how long the chains of
the what-if steps are and how long a call takes. The
[record of the calibration](../../docs/logic-solver-analysis.md) has its tables for each game and
the reasons for the tiers and the limits. The command `report minimal` gives these ratings
for two-hand puzzles with hands and signs that were made without asking the solver, 3,000 at 6x6 and
1,000 at 8x8:

| Size | easy | medium | hard | expert | master | unrated |
|---|---|---|---|---|---|---|
| 6x6 | 7.6 % | 55.2 % | 6.5 % | 9.9 % | 20.4 % | 0.4 % |
| 8x8 | 0.2 % | 29.5 % | 10.4 % | 7.3 % | 50.5 % | 2.1 % |

Its command `report limits` counts the deductions in the chains of these puzzles. At 6x6, 793 of the
what-if steps have a chain of 1 to 4 deductions, 521 one of 5 to 8, 73 one of 9 to 12 and 15 a
longer one, of 17 at most. At 8x8 the numbers are 1,074, 713, 202 and 87, and the longest chain has
30 deductions. So 43.4 % of the steps at 6x6 and 48.3 % of those at 8x8 are a `what-if-long`.

The part `times` of the report has the time of a call, on such puzzles of all styles. At these two
sizes a rating takes less than twenty-five microseconds on average when no what-if is needed. For a
master puzzle it takes less than two hundred at 6x6 and about four hundred and fifty at 8x8. On the
larger boards a call takes longer: at 12x12 it is thirty to fifty microseconds on average without a
what-if and a little less than two milliseconds for a master puzzle.

### Rectangle

What three lines say about two cells each can settle what two cells of a fourth line have to do with
each other, and that can leave this line few ways to be completed. A `rectangle` supposes nothing:
every statement in its reason is true of the board and stays true. The solver looks for it where no
technique of a single line applies.

In this section, a *way* of a line is one of its completions, as a `line-enumeration` lists them: it
keeps the placed cells of the line, its quota, the ban on three equal hands in a row and the signs
inside the line. A *link* joins two empty cells of one line and gives their *relation*: `same` when
they hold the same hand and `differ` when they hold different hands. There are four kinds of links.
They are tried in the order of the table, and the first one that joins two cells is their link.

| Kind | Relation | What joins the two cells |
|---|---|---|
| `sign` | `same` for `=`, `differ` for `x` | They are neighbours, and the edge between them carries a sign. |
| `equal-pair` | `differ` | An `=` lies between two empty cells of the line. One of the two cells is an end of it, and the other one is the cell directly before or directly behind the pair: with the same hand the three would be three in a row. Of two such pairs, the link names the first one in the line. |
| `count` | `differ` | They are the only empty cells of the line outside the pairs that a `cross-pair-count` counts, picked from the first cell of the line on, and beside these pairs the line lacks each hand once. The line may have no such pair: the two are then its last empty cells. |
| `list` | what the ways show | The line has at least one way and at most `max_completions`, and the two cells hold the same hand in all of them or different hands in all of them. |

A rectangle is made of a line L, two empty cells u and v of L, u before v, and another line M of the
same direction. The line that crosses L at u meets M in the cell a, and the one that crosses L at v
meets it in the cell b. These two have to be empty as well, and each of the three *sides* u and a,
a and b, b and v needs a link. Then u and v hold the same hand when none or two of the three links
say `differ`, and different hands when one or all three do. The technique applies when the ways of
L in which u and v are in this relation

- are at least one and at most `max_completions`,
- are fewer than all ways of L, so that the relation rules a way out, and
- agree on at least one empty cell of L.

The step fills every empty cell of L that holds the same hand in all of these ways. All ways of L
can agree on such a cell already. Where L has few of them, a `line-enumeration` fills the cell
before the solver looks for a rectangle. Where it has more, they are too many to list, and the
relation is what makes the list short enough.

The instances of a board are ordered by L, the rows before the columns, then by the position of u,
then by that of v, and then by M. The solver takes the first one. Its reason, `Reason::Rectangle`,
names L, u, v and their relation, lists the three sides on the way from u to v, each with its two
cells, their relation and the link that shows it, and ends with the ways of L that are left.

### What-if

Where no technique of a single line applies and there is no rectangle either, the solver tries a
hand in an empty cell and follows the moves that this forces. If they end in a contradiction, the
cell holds the other hand. The search is defined step by step, so that a board always gives the same
step and another implementation of the definition finds the same one:

1. The assumptions are tried in a fixed order: the empty cells in row-major order, and in each
   cell rock before paper.
2. The moves are found in rounds. A round looks at the board as the round before left it and
   keeps every *instance* of the techniques 1 to 9 there: every place where one of them
   applies, with all the cells that it fills, in the search order of the solver. Two instances
   can fill the same cell, and both are kept. The moves of a round are made together.
3. A round ends in a contradiction when two of its moves put different hands into one cell,
   which then stays empty, or when the placed cells break a rule. The first round is the
   first that can end in one, and its end is looked at like that of any other round, also
   when it has no instance and makes no move: an assumed hand that breaks a rule by itself is
   refuted there, with a chain of no deduction. Only a round that ends without a
   contradiction is asked whether it had an instance: where the moves run out in this way,
   the assumption shows nothing. So the answer for a hand never depends on whether some other
   line of the board happens to have an instance. The solver itself never asks about such a
   hand: on a board that breaks no rule, `pair`, `sandwich`, `sign` or `quota-full` rules it
   out before any what-if is tried. A board that breaks a rule before anything is assumed is
   outside of this definition: every assumption "ends" in its first round there, with a
   violation that need not concern its cell. `hint` never looks for a step on such a board,
   because it reports the wrong entries first.
4. The *chain* of a contradiction is what a reader has to follow to see it. It is built from
   the contradiction backwards. Needed at first are the moves that fill the cells of the
   contradiction: both hands of a cell that two moves disagree on, three equal hands in a row,
   the two ends of a broken sign, or every cell with the hand that a line holds too often. The
   rounds are gone through from the last to the first. While a move of the round is needed,
   the instance of the round that makes the most needed moves is taken, and of several the
   first in the search order. Its needed moves enter the chain with its reason, and the moves
   that filled its premise are needed in their place. The premise of an instance is every
   placed cell that its reason names, which for a `last-one` is every placed cell of the line.
5. Every instance taken is one *deduction*, and the length of a chain is the number of its
   deductions. A deduction counts once, however many cells of the chain it fills and also
   where an earlier technique fills one of them. A move that the contradiction does not rest
   on is not part of the chain.
6. The first round with a contradiction decides: of several contradictions the one with the
   shortest chain counts, and of equal ones the first. The cells that two moves disagree on
   come first, in row-major order, and then the broken rules in the order of
   `guchopa_core::violations`.
7. The step is the assumption with the shortest chain, and of equal ones the first. A chain of
   at most `short_chain` deductions, 4 by default, makes it a `what-if-short`, and a longer one a
   `what-if-long`. The chain can have any length, unless the configuration sets the limit
   `long_chain`. A chain that is longer than this limit and than `short_chain` is no step then,
   neither for a rating nor for a hint.

The reason `Reason::WhatIf` names the cell and the assumed hand, lists the chain and ends with
the contradiction. The chain lists moves, not deductions: each `Implication` fills one cell and
has the number of its round and the reason of its deduction, so a deduction that fills two
cells of the chain is two moves with the same reason. The moves are sorted by their rounds,
within a round by the search order of their deductions, and within a deduction by the order in
which it fills its cells. The moves of a deduction therefore stand together, and
`logic::deductions` splits a chain into them. A reader can go through the rounds on the board
with the assumed hand and check each move with the moves of the rounds before it. A chain never
contains a what-if, nor one of the techniques 10 to 13.

The search does not have to follow every assumption to its end. It asks the exact solver for
one solution of the board and skips the hands of that solution, which no chain of forced moves
can refute, and it gives an assumption up once its rounds are as many as the best chain so far
has deductions, where that is known to be safe: a contradiction of the second or a later round
has at least as many deductions as rounds, unless a line of the board has three separate pairs
of empty cells with an `x` between them. Neither changes the step that is found.

### Comfort

A puzzle that keeps as few clues as its difficulty allows often has a single place to go on at
a time, and a player who does not see it is stuck. `LogicSolver::comfortable(puzzle)` asks for
more. It speaks of the *instances* of a board, which are the entries of `instances`: the
techniques 1 to 12 as far as the configuration allows them.

- The *width* of a board is the number of cells that at least one instance fills.
- A board is a *bottleneck* when it has two or more empty cells and every instance fills the
  same set of cells. One instance that fills two cells is one place to look, and so are two
  techniques that fill the same cells. Two instances that fill different sets are two places,
  also when one set contains the other.
- A *walk* starts at the givens and applies one instance after the other. It fails on a board
  that is not full and has no instance, and on a bottleneck.

A puzzle is comfortable when the width of its givens is at least three, or the number of its
empty cells if that is smaller, and two walks fill the board: the one that takes the first
instance of every board, which is the path of the solver, and the one that takes the last
instance, which belongs to the last technique of the ladder that has one, in the last line that
has one.

With three hands `instances` lists the techniques 1 to 11 of that ladder, and an instance can
rule a hand out instead of filling a cell. The cells of an instance are all cells to which it
does something. Up to the medium tier every instance of either game fills cells and does nothing
else.

This is a filter on two orders of play and not a property of every order. A player who takes
the deductions in another order can still come to a board with one place to look; the README
of `guchopa-generator` reports how often that happens on its puzzles. A rectangle and a what-if take
no part in it: a board where only one of these helps has no instance, so a puzzle that needs one is
never comfortable. The answer depends on the cap of the configuration, because a technique of a
higher tier can be the second place to look. `guchopa-generator` asks for comfort
when it is asked for an easy or a medium puzzle, with a solver that stops at that tier.

### Hints

`LogicSolver::hint(puzzle, board)` takes a `guchopa_core::Board`, which holds the givens of the
puzzle together with the entries of a player, and answers with a `Hint`:

```rust
use guchopa_core::{Board, Cell, Hand, Puzzle};
use guchopa_solver::logic::{Hint, LogicSolver, Technique};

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
let solver = LogicSolver::default();
let mut board = Board::new(puzzle.givens().clone());

// The sign beside the rock makes its other end a paper.
let Ok(Hint::Step(step)) = solver.hint(&puzzle, &board) else {
    panic!("the board has a step");
};
assert_eq!(step.technique, Technique::Sign);

// The solution has a paper in the last cell of the first row.
board.set(Cell::new(0, 3), Some(Hand::Rock));
let cells = vec![Cell::new(0, 3)];
assert_eq!(solver.hint(&puzzle, &board), Ok(Hint::Mistakes { cells }));
```

The answer is found in this order:

1. The exact solver solves the puzzle. A puzzle without a solution or with several has no hint:
   the errors `HintError::NoSolution` and `HintError::NotUnique`.
2. If filled cells of the board differ from the solution, the hint is `Hint::Mistakes` with
   these cells in row-major order. No step is looked for on such a board, since a step on a
   wrong board can conclude anything. An entry can be wrong without breaking a rule.
3. If the board is full, the hint is `Hint::Solved`.
4. Otherwise the hint is `Hint::Step` with the step that the solver takes first when every
   filled cell is known, as `next_step` returns it. With three hands the notes of the board count
   as well, as described [below](#hints-and-notes-with-three-hands).
5. If the solver has no step there and may use a what-if, it takes a look of last resort in the
   three-hand game. What that finds is a `Hint::Step` too, with one more what-if: a
   [hint of last resort](#a-hint-of-last-resort-with-three-hands).
6. Otherwise the hint is `Hint::Stuck`.

The answer `Hint::Stuck` comes where no technique applies and no single assumption leads to a
contradiction by forced moves alone, and from a solver whose configuration allows less than the
default one. Every puzzle with one solution that has no rating has such a board. A puzzle with a
rating can have one as well, once the player has filled cells that the solver would have come to
later. With the default configuration such boards of generated puzzles are known in the three-hand
game, and all of them lack notes that the hints up to there would have left. With two hands none is
known, but nothing rules one out. A caller should keep an answer for it, such as revealing a cell.

A chain does not notice everything that is impossible on the board that it comes to. In the two-hand
game, a `cross-pair-count` asks for just as many pairs of cells joined by `x` as the line has room
for. A line with more of them cannot be completed, but the technique says nothing about it, so a
chain can go on there. No board without a hint is known from this.

The rating of a puzzle speaks of the order in which the solver fills the board. A player who only
follows the hints keeps to that order and gets no hint that is harder than the rating. Right entries
that the solver would have made later lead to boards that are not on its way, and there the rating
is no promise about the hints, in either game:

- On a puzzle that is rated easy, medium, hard or expert, no hint of a higher tier than the rating
  is known. The tests of this crate look for one in many games with such entries and find none. That
  is a measurement and no proof.
- Master is the last tier, so no hint is above that rating. But a hint on a master puzzle can be a
  what-if with a longer chain than any step on the way of the solver.

The second point is so because the length of a chain is not monotone in the board. A chain is not
the shortest proof of its contradiction: the first round with a contradiction decides, and of
the instances of a round that make as many of the needed moves the first in the search order is
taken, not the one that rests on the fewest cells. When the player has filled a cell that the
solver would have come to later, the rounds hold other instances, and the chain of an assumption
can grow although the board shows more. A test of this crate has a master puzzle of 6x6 whose only
what-if has a chain of 4 deductions. After one right entry the hint is a what-if with a chain of 5.

The notes of the board tell what the player thinks, and nothing is concluded from them. In the
two-hand game they are not read at all. A board of another size, or one that does not hold every
given of the puzzle, is refused with `HintError::InvalidBoard` before the puzzle is solved.

The hints of a game that starts at the givens and follows every hint are the steps of
`solve_with_difficulty`. With three hands, following a hint includes writing down what it rules out.
On a puzzle without a rating the hints end where the steps end, and the answer is `Hint::Stuck`.

### Three hands

A cell of the three-hand game that does not hold a hand still has two left. So most of what the
placed cells and the signs say about an empty cell is what it *cannot* hold, and the techniques
of this game start from there.

Before a technique looks at a board, the solver notes for every empty cell the hands that are
*excluded* in it. This bookkeeping, the *exclusion table*, is no step. Every exclusion comes with
one certificate, a `logic::Exclusion`, and has a *reach*, the number of signs that the
certificate looks through. In the table, `q` is how often a full line holds each hand, which is a
third of the size of the board, and a *link* is a sign that fixes the hand at its other end: `=`,
`<` or `>`, but not `x`.

| Kind | Reach | The hand is excluded in the cell because |
|---|---|---|
| `noted` | 0 | an earlier step has ruled it out there |
| `quota` | 0 | the row or the column of the cell holds it `q` times already |
| `triple` | 0 | two placed cells next to the cell hold it and would make three in a row with it |
| `differ` | 0 | an `x` joins the cell to a placed cell that holds it |
| `pair-quota` | 1 | an `=` joins the cell to an empty cell, both would hold it, and their line lacks it only once |
| `pair-capped` | 1 | an `=` joins the cell to an empty cell, and the two would make three in a row with the cell before or behind them |
| `linked` | 1 more than the certificate it rests on | a link joins the cell to an empty cell that would then have to hold a hand that is excluded there |

The table is made in rounds, one for every reach, and an exclusion keeps the first certificate
of the smallest reach in a fixed order: the kinds in the order above, the row of the cell before
its column, and its neighbours in the order left, right, up, down. A board therefore always gives
the same certificates. An exclusion is not remembered: every board gets a table of its own.

| # | Technique | Tier | Premise and conclusion |
|---|---|---|---|
| 1 | `sign` | easy | One end of a link is placed: the other end holds the hand that the link asks for. |
| 2 | `last-hand` | easy | Two of the three hands are excluded in a cell, with reach 0: it holds the third. |
| 3 | `last-place` | easy | A line needs a hand as many times more as it has empty cells in which the hand is not excluded, with reach 0: it goes into all of them. |
| 4 | `linked-last-hand` | medium | As 2, with exclusions of reach 1 at most. |
| 5 | `linked-last-place` | medium | As 3, with exclusions of reach 1 at most. |
| 6 | `chained-last-hand` | hard | As 2, with every exclusion of the table. |
| 7 | `chained-last-place` | hard | As 3, with every exclusion of the table. |
| 8 | `line-count` | hard | A line needs a hand some times more. A state of a unit is impossible when it holds the hand too often beside the least that the other units of the line hold, or not often enough beside the most that they hold. |
| 9 | `hand-fit` | hard | The ways to put the missing hands of one kind into a line, the *fits*, are few enough to list. A state of a unit that agrees with none of them is impossible. |
| 10 | `line-fit` | hard | The completions of a line are few enough to list. A cell that holds the same hand in all of them takes it, and any other loses the hands that it holds in none. |
| 11 | `long-line-fit` | expert | As 10, for a line with more completions than a `line-fit` lists. |
| 12 | `what-if-short` | master | A hand in an empty cell forces a short chain of deductions that ends in a contradiction: the cell loses the hand. |
| 13 | `what-if-long` | master | The same with a longer chain. |

The document [The techniques](../../docs/techniques.md#three-hands-how-to-read-this-part) explains
them in plain words, each with a board to follow, and before them the reasons why a cell cannot hold
a hand.

A place belongs to the first of the three forms that shows it: a cell that is left with one hand
at reach 0 is a `last-hand` and nothing else. The solver goes through the board line by line for
`sign`, with the rows before the columns; cell by cell in row-major order for the forms of
`last-hand`; for those of `last-place`, for `line-count` and for `hand-fit` line by line, and in
each line rock before paper before scissors; and line by line for `line-fit` and `long-line-fit`.

The techniques 8 to 11 look at a line as a whole and use every exclusion of the table. A *unit* of
a line is a run of consecutive empty cells, as long as possible, in which links join the
neighbours. A placed cell, a slot without a sign and an `x` end a unit, and an empty cell can be a
unit of its own. The hand in the first cell of a unit fixes the others, so a unit has three
*states*. A state with a hand that is excluded in its cell is *dead*; the others are *live*, and
the premises above speak of these alone. What follows from the impossible states is the same for
`line-count` and `hand-fit`: a unit that is left with one state takes its hands, and in a unit that
is left with two every cell loses its hand under the third. Where a unit would be left with none,
the board has no solution and the technique says nothing.

A fit is a set of as many empty cells as the line still needs of the hand. Inside every unit it is
where one of the live states has the hand, and together with the placed cells it makes no three in
a row. A completion keeps every rule inside the line, the `x` signs included, and gives no cell an
excluded hand. A `hand-fit` lists at most `max_fits` fits and a `line-fit` at most
`max_completions` completions, 3 each unless the configuration says otherwise. A `long-line-fit`
lists more than `max_completions` completions and at most `max_long_completions`, which is 6, so a
line whose list is short enough for a `line-fit` never has a `long-line-fit`. The two are the same
piece of reasoning and share the reason `Reason::LineFit`; the number of its completions tells
which of them a step is.

These limits cost little. A line *says something new* when an empty cell has a hand that is not
excluded there and that no valid completion of the line gives it. Without a mark, every line of six
cells that says something new has an instance of one of the eleven techniques. With links as the only
signs there are 104,712 such lines, and one of the first ten techniques, those up to the hard tier,
has an instance on every one of them. With every sign there are 494,718, and fewer than three in a
thousand of these have nothing but a `long-line-fit`: all of those have an `x`, which ties no unit
together. Of random lines of nine and twelve cells with signs and marks of every kind, fewer than
one in five hundred of those that say something new have no instance. Without the limit on the
completions there is no such line.

These four techniques can rule a hand out in a cell without filling it, and a what-if does nothing
else. A solution carries the eliminations along as *marks*, `logic::Marks`, and
`next_step_with_marks` and `instances_with_marks` take them next to the placed cells.

A what-if is defined like the one of the two-hand game, with these differences:

- The assumptions are the hands that the table does not exclude: the empty cells in row-major order,
  and in each cell rock before paper before scissors. Only a
  [hint of last resort](#a-hint-of-last-resort-with-three-hands) assumes a hand that the table
  excludes.
- The rounds follow the techniques 1 to 5, so no exclusion inside a what-if looks through more than
  one sign. Every round makes the table anew from its own board. The marks stay in force.
- The contradictions are looked for on the board with the assumed hand alone as well, before the
  first round. There are two more kinds, which come after the conflicts and the broken rules: an
  empty cell in which all three hands are excluded, and a line that cannot take a hand as often
  as it has to, because the cells that hold it and the ones in which it is not excluded are too
  few. They carry the certificates for what is excluded. The first two kinds stand on the board,
  but these a reader still has to see, so each of them adds one to the length, which
  `logic::chain_length` gives.
- An exclusion is no deduction. It is written out where it is used, and what it rests on belongs to
  the premise of the deduction: the placed cells that its certificate names.
- The step rules the assumed hand out. The cell is left with two hands or with one.

The search gives an assumption up as soon as its what-if can be no shorter than the best so far.
That is always safe here: a contradiction at the end of round `r` makes a length of at least `r`.
It skips the hands of a solution as with two hands, as long as the marks are true in it.

A puzzle is unrated when the solver comes to a board on which no technique has a step and no single
what-if ends in a contradiction, however long its chain may be. What-ifs are never put inside one
another.

With `--hands 3`, the program `guchopa-analysis` measures the solver on puzzles of this game. The
[record of the calibration](../../docs/logic-solver-analysis.md#the-three-hand-game-the-decisions)
has its tables and tells what follows from them. These are the ratings of puzzles with hands and
signs from which no clue can be removed, 3,000 of each size:

| Size | easy | medium | hard | expert | master | unrated |
|---|---|---|---|---|---|---|
| 6x6 | 0.4 % | 19.6 % | 19.6 % | 0.0 % | 58.0 % | 2.3 % |
| 9x9 | 0.0 % | 0.1 % | 2.9 % | 0.7 % | 46.2 % | 50.0 % |

With many signs 32.7 % of such puzzles are unrated at 6x6 and 98.5 % at 9x9, and without signs none
at 6x6 and 0.4 % at 9x9. Of the what-if steps of the puzzles with hands and signs at 6x6, 7,192 have
a length of 1 to 4, 2,593 one of 5 to 8, 462 one of 9 to 12 and 95 a greater one, of 21 at most.
This command prints these tables:

```bash
cargo run --release -p guchopa-analysis -- report minimal limits --hands 3 --minimal 3000
```

The part `times` of the report has the time of a call, on such puzzles of all styles. The record has
its table. When no what-if is needed, a rating takes about ten to twenty microseconds on average at
6x6 and about twenty to fifty at 9x9; the one expert puzzle of that sample took some eighty. A
master puzzle takes about one millisecond at 6x6 and a little more than two and a half at 9x9.

#### Hints and notes with three hands

A step of this game can rule a hand out without filling the cell, and the filled cells of a board
do not tell whether the player knows it already. The notes do. A note is the set of hands that
the player still holds possible in an empty cell. It *shows* the elimination of every hand that
it does not hold, and an empty note shows nothing.

`hint` concludes nothing from a note, and a note is never a mistake. The solver finds its
eliminations itself, and the notes only decide which of them the player has:

1. The solver goes through the puzzle from its givens, as for a rating. The eliminations of these
   steps that the notes show are in force from the start. They are marks like those of a
   solution.
2. On the board with these marks the solver looks for its first step. When all actions of the step
   are eliminations that the notes show, it is applied and not returned, and the solver looks again.
   Every other step is the hint, also when the notes show a part of it.

So a note is read where the solver comes to its elimination itself: at a step of its way from the
givens, or with its next step on the board of the hint. On a rated puzzle, in a game with hints
alone, that is every note that a hint has asked for. It need not be so after an entry of the player,
nor on a puzzle without a rating once the way has ended: a hint can then be found on a board that
the way does not pass. It can rule a hand out that no step of the way rules out, and when the solver
finds another step first on a later board, that elimination is not in force. The hint can then be
harder than the notes would allow: most often a `linked-last-hand` where they allow a `last-hand`,
and sometimes a what-if where they allow an easy step. The
[record](../../docs/logic-solver-analysis.md#why-a-hint-reads-the-notes) says how often that was
seen.

```rust
use guchopa_core::{Board, Cell, Hand, HandSet, Puzzle};
use guchopa_solver::logic::{Action, Hint, LogicSolver};

let puzzle: Puzzle = "hands=3
    +-------------+
    | . . . S=S . |
    |             |
    | . . P . . . |
    |             |
    | . . . . . . |
    |   v     ^   |
    | . . . . .<. |
    |     ^ ^ ^ v |
    | .=. . . . . |
    | v           |
    | . . . . R=R |
    +-------------+"
    .parse()
    .expect("the text is a puzzle");
let solver = LogicSolver::default();
let mut board = Board::new(puzzle.givens().clone());
let actions = |board: &Board| match solver.hint(&puzzle, board) {
    Ok(Hint::Step(step)) => step.actions,
    other => panic!("the board has a step: {other:?}"),
};

// The fifth column has one more rock to come, and three of its cells that
// signs tie together hold it, whichever of them it is.
let cell = Cell::new(1, 4);
assert_eq!(actions(&board), [Action::Eliminate { cell, hand: Hand::Rock }]);

// Once the note of the cell says so, the next step follows from it.
board.set_note(cell, HandSet::from_iter([Hand::Paper, Hand::Scissors]));
assert_eq!(actions(&board), [Action::Place { cell, hand: Hand::Paper }]);
```

So a certificate `noted` in a hint speaks of a hand that the note of its cell does not hold, and
a reader checks it there. A program that shows hints takes the hand of an elimination out of the
note of the cell when the player accepts it, and sets a note that is empty, or would become
empty, to the two other hands. In a game with hints alone the hints are then the steps of
`solve_with_difficulty` one by one, and none is harder than the rating. This also holds when the
notes are candidates that the program keeps itself, as long as these leave out only what the
filled cells rule out. For a game with entries of the player that the solver would have made later,
[Hints](#hints) says what is known.

#### A hint of last resort with three hands

A right entry of the player can leave the solver without a step on a board of a puzzle that it
solves from the givens. On its way a step has ruled a hand out of a cell, and a later what-if rests
on that mark. After the entry the exclusion table has the same hand there, with a reach of 1 or
more. No step says once more what the table has, so the mark never comes. A chain looks through one
sign at most, so the what-if can be lost.

So the two points above are followed by a third, the look of last resort. It applies only where the
second one has found no hint, and only if the configuration allows a what-if:

3. The solver goes through the puzzle from its givens once more, with the same configuration, as far
   as it gets. An elimination of one of these steps is *hidden* on the board that the second point
   has come to when its cell is empty there and the table excludes the hand with a reach of 1 or
   more. The hand is then no mark, and it takes a look through one sign or more at an empty
   neighbour to see that it is ruled out. The hint is the what-if of the first hidden elimination,
   in the order of the steps and of their actions, that leads to a contradiction on that board with
   a chain that is no longer than the configuration allows.

This is an ordinary step of `what-if-short` or `what-if-long`, by its length, and its one action
rules the hand out. Its rounds, its chain and its contradiction are those of every other what-if.
Only the assumption is one that the solver itself never makes, so a program that reads hints must
not expect that the assumed hand of a what-if is still possible in its cell by the signs of the
board. Once the player has noted the elimination, it is in force by the first point.

`next_step_with_marks` and `solve_with_difficulty` know nothing of this look, so it changes no
rating.

Such a hint says nothing that is wrong, but the look need not find one. A chain that runs into the
cell of a mark can put the hand there that the mark rules out, and goes on, so a hidden elimination
need not have a what-if. Boards of puzzles with a rating are known on which none has. They hold
right entries and lack notes that a game of hints would have left, because the player has erased
them or the page does not keep them; a test of this crate has one. Nor does the look lead any
further than the solver. Where its way ends without a solution, a player who has written down all of
its eliminations has none that is hidden.

#### Comparing two implementations

The example `step_lines` prints the steps of every puzzle of a file, of either game, as lines of
JSON. With a second file of such lines, or with `-` for lines on standard input, it compares them
with the steps of the solver instead, as text and as JSON values, and reports the puzzles that
differ. This is how the solver is held against another implementation of the same definition:

```bash
cargo run --release -p guchopa-solver --example step_lines -- puzzles.txt
other-solver puzzles.txt | cargo run --release -p guchopa-solver --example step_lines -- puzzles.txt -
```

With `--hints` it does the same for hints. A further file has a line for every board: the number
of the puzzle, the rows of the board as letters, and the notes, such as
`0 ...SS./..P.../....../....../....../....RR 1,4:PS`. The documentation of the example describes
both kinds of lines.

```bash
cargo run --release -p guchopa-solver --example step_lines -- --hints puzzles.txt boards.txt
cargo run --release -p guchopa-solver --example step_lines -- --hints puzzles.txt boards.txt answers.txt
```

### JSON

With the feature `serde`, the steps and the hints implement `Serialize` and `Deserialize` in
the shapes of the engine contract, which a web page reads. The parts that come from
`guchopa-core`, which are cells, lines, edges, hands, signs and violations, have the shapes of
that crate.

| Type | JSON |
|---|---|
| `Difficulty` | Its name: `"easy"`, `"medium"`, `"hard"`, `"expert"` or `"master"`. |
| `Technique` | Its name, as in the table of the ladder: `"quota-full"`, `"what-if-short"`. |
| `Action` | `{ "kind": "place", "cell": { "row": 1, "col": 2 }, "hand": 1 }`; the kind `eliminate` exists for the three-hand game. |
| `Step` | `{ "technique": ..., "actions": [...], "reason": ... }` |
| `Reason` | A map with the field `kind` and the fields of that kind of reason, under the names of the fields of `Reason`: `{ "kind": "pair", "line": { "row": 1 }, "cells": [..., ...], "hand": 0 }`. The kind is the name of the technique, with three exceptions: both what-if techniques have the kind `what-if`, the `linked-` and `chained-` forms of `last-hand` and `last-place` have the kind of the plain form, and `long-line-fit` has the kind `line-fit`. |
| `Side` | `{ "cells": [..., ...], "relation": ..., "why": ... }`, with a `Relation` in `relation` and a `Link` in `why`: one of the three `sides` of the reason `rectangle` |
| `Relation` | Its name: `"same"` or `"differ"`. |
| `Link` | `{ "kind": "sign", "edge": ... }`, `{ "kind": "equal-pair", "edge": ... }`, `{ "kind": "count", "line": ..., "pairs": [...] }` or `{ "kind": "list", "line": ..., "total": 2, "completions": [..., ...] }` |
| `Excluded` | `{ "cell": ..., "hand": 0, "why": ... }`, with an `Exclusion` in `why` |
| `Exclusion` | `{ "kind": "noted" }`, or one of the kinds `quota`, `triple`, `differ`, `pair-quota`, `pair-capped` and `linked` with the fields of that kind: `{ "kind": "linked", "edge": ..., "via": ..., "hand": 2, "why": ... }` |
| `Unit` | `{ "cells": [...], "states": [..., ..., ...] }`, with three times a `UnitState` in `states` |
| `UnitState` | `{ "hands": [0, 1], "count": 1, "status": "kept" }`, or with the status `refuted`; the status `dead` comes with a further field `dead`, which holds an `Excluded` |
| `Blocked` | `{ "cell": ..., "witness": ... }` |
| `CappedPair` | `{ "cells": [..., ...], "cap": ... }` |
| `Witness` | `{ "kind": "triple", "cells": [..., ..., ...], "hand": 0 }` or `{ "kind": "sign", "edge": ... }` |
| `Implication` | `{ "round": 1, "action": ..., "reason": ... }` |
| `Contradiction` | `{ "kind": "conflict", "cell": ... }` or `{ "kind": "rule", "violation": ... }`; with three hands also `{ "kind": "no-hand", "cell": ..., "excluded": [..., ..., ...] }` and `{ "kind": "no-place", "line": ..., "hand": 0, "cells": [...], "blocked": [...] }` |
| `Hint` | `{ "kind": "mistakes", "cells": [...] }`, `{ "kind": "step", "step": ... }`, `{ "kind": "solved" }` or `{ "kind": "stuck" }` |

Rows and columns are counted from zero, and every list is in the order that the documentation of its
field gives, so a board always gives the same document. Reading is strict, as in `guchopa-core`: a
value with named fields is read from a map of exactly these fields, and a kind, a tier, a technique
or a relation from its name. Reading checks the shape only; whether a step that was read is right on
a board is a question for the solver or for `logic::verify`.
