# guchopa-generator

Seeded generator of guchopa logic puzzles. The crate builds on `guchopa-core` and on the two
solvers of `guchopa-solver`; its random numbers come from `rand_core` and `rand_chacha`. It needs
no source of entropy and builds for WebAssembly.

A generated puzzle has exactly one solution, and the techniques of the logic solver find it, so
every puzzle has a rating: `easy`, `medium`, `hard`, `expert` or `master`. A puzzle can be asked
for by its difficulty. It keeps no clue that it can do without: when any one of its clues is
removed, it has several solutions or needs a harder technique than it was allowed. An easy or a
medium puzzle is also *comfortable*: it opens with at least three cells that can be deduced and
does not lead a player from one single place to look to the next, and it keeps the clues that
this takes.

## Example

```rust
use guchopa_core::{Hands, Rules};
use guchopa_generator::{GeneratorParams, generate_seeded};
use guchopa_solver::logic::Difficulty;
use guchopa_solver::{ExactSolver, Uniqueness};

let params = GeneratorParams::new(Rules { hands: Hands::Two }, 6);
let generated = generate_seeded(1, &params).expect("the size is offered");

// The same seed gives this puzzle on every platform.
let text = "\
+-------------+
| . . . . . . |
|             |
| . R . . . . |
|             |
| P . . . .=. |
|             |
| . . . R R . |
|             |
| P . . . . . |
|     =       |
| . R . . P . |
+-------------+";
assert_eq!(generated.puzzle.to_string(), text);
assert_eq!((generated.stats.givens, generated.stats.signs), (7, 2));
assert_eq!(generated.difficulty, Difficulty::Medium);

let verdict = ExactSolver::new().uniqueness(&generated.puzzle);
assert_eq!(verdict, Uniqueness::Unique(generated.solution));

// The same seed with a difficulty: the third puzzle that it makes is a hard one.
let params = GeneratorParams { difficulty: Some(Difficulty::Hard), ..params };
let generated = generate_seeded(1, &params).expect("hard puzzles of this size are offered");
assert_eq!(generated.difficulty, Difficulty::Hard);
assert_eq!(generated.stats.attempts, 3);
```

## Items

| Item | Description |
|---|---|
| `generate`, `generate_seeded` | Make a puzzle from a random number generator or from a seed. |
| `GeneratorParams`, `Style` | What to make: the rules, the board size, which clues the puzzle keeps and, if wanted, its difficulty. |
| `Generated`, `Stats` | The puzzle with its solution and its rating, the numbers of its givens and signs and the number of attempts. |
| `GenerateError` | The reason why no puzzle was made: the request is not offered, or no attempt reached the difficulty. |
| `capabilities`, `Capability` | What `generate` offers: the difficulties for every game, board size and style. |
| `supported_sizes` | The board sizes that `generate` offers for a rule set. |
| `MAX_ATTEMPTS` | How many puzzles `generate` makes at most for one request. |
| `GENERATOR_VERSION` | Grows whenever a seed starts to give a different puzzle. |
| `sample_solution`, `sampled_sizes`, `NotSampled` | The first step on its own: a uniformly random full board. |
| `reduce_within` | The second step on its own: from a full board to a puzzle within a tier. |
| `reduce` | The removal without a tier: a puzzle that has one solution and may be beyond the techniques. |
| `GameRng`, `Draw` | The random number generator of a seed, and the two ways in which the crate draws from a generator. |

## What is offered

`generate` serves the two-hand game on boards of size 4, 6 and 8. For each size and style it
offers the difficulties of this table, and a request without a difficulty wherever the table has
a line:

| Size | `mixed` | `sign-heavy` | `classic` |
|---|---|---|---|
| 4 | easy, medium, expert | easy, medium, expert | easy |
| 6 | easy to master | easy to master | easy, medium |
| 8 | easy to master | easy to master | easy, medium |

Everything else is refused with `GenerateError::Unsupported` before a random number is drawn.
`capabilities()` returns the table, and `GeneratorParams::is_offered` looks a request up.
`sample_solution` and `reduce` already work for the three-hand game, the first at 6x6 and the
second on every board; `generate` does not offer that game, because the logic solver cannot rate
it yet.

The table is a decision with a rule behind it. A difficulty is listed for a size and a style
when at least five in a hundred attempts under that cap are rated with it and a puzzle of it
takes at most 50 milliseconds on average, which is the mean time of an attempt divided by the
share of the attempts that reach the difficulty. The time depends on the machine, so the rule
has a margin: below 40 milliseconds a difficulty is listed, above 60 it is not, and in between
the table decides. The example `difficulty_stats` measures both numbers and marks every line
on which the rule and the table disagree; in a run over 10,000 attempts at the sizes 4 and 6
and 3,000 at size 8 they agreed on every line. A measurement that contradicts the table is a
reason to look at both, and not by itself a reason to change the table.

That is why some lists have a gap or stop early. No attempt at size 4 is rated hard, although
some need a what-if, and a long what-if is found by one attempt in a hundred with many signs
and by fewer otherwise. Without signs few puzzles need a technique above `medium` at all: one
in seventy at size 6, and at size 8 one in thirteen needs a short what-if, so that an expert
puzzle takes about 80 milliseconds.

The table says what can be asked for, not what a rating can be. A puzzle that is made without
a difficulty is the first attempt whatever its rating, so now and then it has a rating that its
list lacks: about 1 in a hundred sign-heavy puzzles of size 4 and classic puzzles of size 6,
about 1 in 600 mixed puzzles of size 4, and about 11 in a hundred classic puzzles of size 8. A
program that shows the rating of a puzzle must not look it up in the list.

## How a puzzle is made

`generate` makes *attempts*. Each attempt takes its random numbers from where the one before
stopped:

1. **A full board.** `sample_solution` draws the rows of the board one after the other, each
   uniformly from the table of all valid lines, and starts over as soon as a row breaks a column.
   Every valid board has the same chance in each try, so the boards that come out are exactly
   uniformly distributed. The number of tries grows fast with the board: about 14 at 4x4, 700
   at 6x6 and 144,000 at 8x8 with two hands, and 15,000 at 6x6 with three hands. Larger boards
   need a different sampler, which is planned.
2. **Every clue.** The board is given away completely: a hand in every cell and a sign on every
   edge. With three hands a sign says which hand wins, never just that the hands differ.
3. **Removal under a cap.** `reduce_within` tries to take each clue away once, in a random
   order. The *cap* is the difficulty that was asked for, or `master`, the highest tier, when
   none was. A clue stays away when the puzzle without it passes these tests, and is put back
   otherwise:
   - it still has exactly one solution, which the exact solver decides by counting up to two.
     This test is the cheapest one and comes first;
   - the logic solver with the techniques up to the cap, and with its default limits, still
     solves it (`LogicSolver::solvable`);
   - under the caps `easy` and `medium` only: it is comfortable for that solver
     (`LogicSolver::comfortable`), which the next section describes. A comfortable puzzle with
     one solution is solved by the solver, so under these caps this test answers the one
     before it as well.

   The clues that are left are then tried again in the same order, pass after pass, until a
   pass takes none. At least one given hand always remains: without one, renaming the hands
   would turn the solution into a second one.
4. **The rating.** The logic solver with all its techniques solves the puzzle and rates it
   (`LogicSolver::solve_with_difficulty`). The rating is never above the cap, but it can be
   below.

Without a difficulty the first attempt is the puzzle. With one, an attempt is the puzzle when
its rating is that difficulty; otherwise the next attempt starts, up to `MAX_ATTEMPTS`, which is
300. An offered difficulty is reached by at least one attempt in twenty, so fewer than one
request in a million runs out of attempts and ends in `GenerateError::TargetNotReached`.

The result is *minimal under the cap*: without any one of its clues, the puzzle fails one of
the tests. The repeated passes are what guarantees this. For the first test one pass would do,
because a clue that a puzzle needs for its single solution stays needed when even more clues
are gone. The second test is different: a clue more nearly always makes a puzzle easier, but a
what-if counts the deductions up to the first contradiction, and one more sign can bring an
earlier contradiction, or let a cheaper technique make a move of the chain from more cells, so
that the chain has more deductions than the solver follows. So a clue that could not go at
first can sometimes go later. Under the caps above `medium` this is rare: among 3,000 attempts
at size 6, a later pass took another clue in 11 under the cap `master` with many signs and in
one in the mixed style. The third test makes it common: a clue more can take a place to look
away, by giving a cell that was one. Under the cap `easy`, a later pass took a clue in 29 of a
hundred mixed attempts of size 6 and in 46 of a hundred with many signs, and under `medium` in
8 and in 10.

### Comfort

A puzzle that is minimal for the easy techniques often leaves exactly one place to look at a
time, and the next one only after that: the solver gets through, but a player has to find the
one spot on every board. The generator therefore asks more of the puzzles under the caps
`easy` and `medium`. A *place to look* is the set of cells that one instance of a technique of
a single line fills, for the techniques up to the cap. A puzzle is comfortable when

- the givens open at least three cells, counted over all instances on the givens (or every
  empty cell, when fewer than three are empty), and
- on two ways through the puzzle no board with two or more empty cells leaves a single place:
  the way of the solver, which always takes the first instance of its order, and the way that
  always takes the last one.

The condition is `LogicSolver::comfortable` of `guchopa-solver`, whose README gives the
definition. It is a filter on these two ways and not a promise about every order of play: a
player who takes the deductions in another order can still come to a board with one place to
look. The example `comfort_stats` plays the puzzles in random orders and counts such boards.
On 400 puzzles of each kind and 20 orders per puzzle, the share of the orders that met at
least one, and the number of such boards on an average order, without the condition and with
it:

| Puzzles | Without comfort | With comfort |
|---|---|---|
| 6x6 mixed, easy | 86 %, 4.0 boards | 44 %, 0.9 boards |
| 6x6 mixed, medium | 60 %, 1.6 | 16 %, 0.2 |
| 6x6 sign-heavy, easy | 99 %, 8.7 | 65 %, 1.8 |
| 6x6 sign-heavy, medium | 95 %, 4.0 | 27 %, 0.4 |
| 8x8 mixed, easy | 88 %, 5.5 | 55 %, 1.5 |
| 8x8 mixed, medium | 74 %, 3.1 | 33 %, 0.7 |
| 8x8 sign-heavy, easy | 100 %, 12.5 | 77 %, 3.3 |
| 8x8 sign-heavy, medium | 98 %, 6.7 | 50 %, 1.2 |

So the condition takes most of these boards away, not all of them. It costs clues. Over the
seeds 0 to 199, an easy puzzle of size 6 keeps 5.7 hands and 7.0 signs on average in the mixed
style, where the removal without the condition left 4.9 and 6.5; with many signs it keeps 14.4
signs instead of 12.0, and without signs 10.2 hands instead of 9.6. A medium puzzle keeps 0.3
hands and 0.6 signs more in the mixed style and 1.9 signs more with many signs. The effect is
largest with many signs, because a single given hand with signs around it rarely opens three
cells: without the condition, such a puzzle opened 1.2 cells on average.

`reduce` is the removal with the first test alone. Its puzzles lose their single solution with
any clue, and some of them are beyond every technique, more of them on the larger boards.

The `Style` sets the order of the removal:

| Style | Name | Order | Clues left at 6x6 |
|---|---|---|---|
| `Style::Mixed` | `mixed` | hands and signs in one random order | about 4 hands and 6 signs |
| `Style::SignHeavy` | `sign-heavy` | all hands in random order, then all signs | 1 hand and about 9 signs |
| `Style::Classic` | `classic` | the signs are all removed, then the hands are tried | about 9 hands |

The numbers are those of a request without a difficulty. An easy puzzle keeps the most clues,
as the section on comfort tells, and a master puzzle the fewest: about 3 hands and 7 signs in
the mixed style at 6x6.

A style is an order, not a promise about the clues. A mixed puzzle usually keeps hands and
signs, but on a small board the signs can all turn out to be spare: about 2 in a hundred mixed
puzzles of size 4 that are made without a difficulty show hands only, and about 9 in a hundred
of the easy ones. No puzzle of size 6 or 8 did in a sample of 3,000 and of 600 under any cap.
And a sign-heavy puzzle nearly always keeps a single hand, but an easy one now and then keeps
two: about 3 in a hundred at size 4 and 1 in a hundred at size 6.

### Time

Nothing in an attempt is approximated or cut short to save time: every removal is tested as
described, and the measured times leave room. On a desktop machine, an attempt takes a
millisecond and a half or less at 4x4 and 6x6. At 8x8 it takes 6 to 15 milliseconds on average,
of which about 5.5 go into drawing the full board; the tests of a removal add less, even under
the caps `expert` and `master`, where the logic solver searches for a what-if. With the comfort
condition, an attempt under the caps `easy` and `medium` takes up to two and a half times as
long at 4x4 and 6x6 as without it, which is still 1.2 milliseconds or less, and up to 3.5
milliseconds longer at 8x8. A whole call of `generate` takes 26 milliseconds or less on average
for every request; the slowest are a master and a hard puzzle in the mixed style at 8x8, which
need three attempts on average. Over the seeds 0 to 29 the longest call took about a tenth of
a second, for a hard puzzle of that kind.

## Reproducibility

The same seed, the same parameters and the same `GENERATOR_VERSION` give the same puzzle on every
platform, natively and in WebAssembly.

- `GameRng::new(seed)` is ChaCha with 20 rounds. The seed fills the first eight bytes of the key
  in little-endian order and the rest of the key is zero.
- Every random choice goes through the trait `Draw`, which is implemented for every generator:
  `below(n)` returns an unbiased number below `n` from 32-bit random numbers by a multiplication
  with rejection, and `shuffle` is the shuffle of Fisher and Yates from the back on top of it.
  Nothing depends on the sampling code of another crate.
- Nothing that feeds a puzzle depends on floating point, on the order of a hash table, on the
  clock or on the width of `usize`.

`generate` takes any generator that implements `rand_core::Rng`, and one generator can make any
number of puzzles in a row. `generate_seeded` starts a new `GameRng` for one puzzle.

## Features

- `serde`: `Serialize` and `Deserialize` for `Style`, which is written as its name and read from
  its name only, and `Serialize` for `Stats`, as `{ "givens": 4, "signs": 6, "attempts": 1 }`.
  The feature enables the `serde` features of `guchopa-core`, which covers the puzzle and the
  solution, and of `guchopa-solver`, which covers the difficulty.

## Measuring

The example `generate_stats` generates puzzles for a range of seeds and prints the average,
the smallest and the largest number of givens and of signs, and the time per puzzle, for every
size and style and there for a request without a difficulty and for every difficulty that is
offered:

```bash
cargo run --release -p guchopa-generator --example generate_stats
```

The example `difficulty_stats` gives the numbers of the rule behind the capability table. For
every size, style and tier it makes the first attempt of the seeds from 0 on, 1,500 of them at
the sizes 4 and 6 and 300 at size 8 unless told otherwise, and prints how many were rated with
the tier, how the others were rated, how long an attempt takes and how long a puzzle of the
tier, what the rule says and whether the table says the same; then it times `generate` for
everything that the table offers and counts the attempts. Run it after a change to the removal,
to the ladder of the logic solver or to one of its limits. A line on which the rule and the
table disagree is something to report and to decide, not something to fix in the table on the
spot:

```bash
cargo run --release -p guchopa-generator --example difficulty_stats
cargo run --release -p guchopa-generator --example difficulty_stats -- 10000 3000 30
```

The example `comfort_stats` plays the easy and the medium puzzles of 6x6 and 8x8 in random
orders and counts the boards that leave a single place to look, as the section on comfort
reports:

```bash
cargo run --release -p guchopa-generator --example comfort_stats
```
