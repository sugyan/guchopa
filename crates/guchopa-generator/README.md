# guchopa-generator

Seeded generator of guchopa logic puzzles. The crate builds on `guchopa-core` and on the two
solvers of `guchopa-solver`; its random numbers come from `rand_core` and `rand_chacha`. It needs
no source of entropy and builds for WebAssembly.

A generated puzzle has exactly one solution, and the techniques of the logic solver find it, so
every puzzle has a rating: `easy`, `medium`, `hard`, `expert` or `master`. A puzzle can be asked
for by its difficulty. It keeps no clue that it can do without: when any one of its clues is
removed, it has several solutions or needs a harder technique than it was allowed.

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
| 4 | easy, medium, expert | easy, medium, expert, master | easy |
| 6 | easy to master | easy to master | easy, medium |
| 8 | easy to master | easy to master | easy, medium, expert |

Everything else is refused with `GenerateError::Unsupported` before a random number is drawn.
`capabilities()` returns the table, and `GeneratorParams::is_offered` looks a request up.
`sample_solution` and `reduce` already work for the three-hand game, the first at 6x6 and the
second on every board; `generate` does not offer that game, because the logic solver cannot rate
it yet.

The table is measured, not derived: a difficulty is listed where at least five in a hundred
attempts reach it, counted over a thousand attempts by the example `difficulty_stats`. That is
why some lists have a gap. No attempt at size 4 was rated hard, although some needed a what-if,
and without signs few puzzles need a technique above `medium` at all.

The table says what can be asked for, not what a rating can be. A puzzle that is made without
a difficulty is the first attempt whatever its rating, so now and then it has a rating that its
list lacks: about 2 in a hundred mixed puzzles of size 4 and classic puzzles of size 6, and
about 4 in a hundred classic puzzles of size 8. A program that shows the rating of a puzzle
must not look it up in the list.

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
   none was. A clue stays away when the puzzle without it passes two tests, and is put back
   otherwise:
   - it still has exactly one solution, which the exact solver decides by counting up to two.
     This test is the cheaper one and comes first;
   - the logic solver with the techniques up to the cap, and with its default limits, still
     solves it (`LogicSolver::solvable`).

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

The result is *minimal under the cap*: without any one of its clues, the puzzle has several
solutions or the techniques up to the cap no longer solve it. The repeated passes are what
guarantees this. For the first test one pass would do, because a clue that a puzzle needs for
its single solution stays needed when even more clues are gone. The second test is different:
a clue more nearly always makes a puzzle easier, but a what-if counts the deductions up to the
first contradiction, and one more sign can bring an earlier contradiction, or let a cheaper
technique make a move of the chain from more cells, so that the chain has more deductions than
the solver follows. So a clue that could not go at first can sometimes go later. This is rare:
among 300 attempts at sign-heavy puzzles of size 6 under the cap `master`, a later pass took
another clue in two.

`reduce` is the removal with the first test alone. Its puzzles lose their single solution with
any clue, and some of them are beyond every technique, more of them on the larger boards.

The `Style` sets the order of the removal:

| Style | Name | Order | Clues left at 6x6 |
|---|---|---|---|
| `Style::Mixed` | `mixed` | hands and signs in one random order | about 4 hands and 6 signs |
| `Style::SignHeavy` | `sign-heavy` | all hands in random order, then all signs | 1 hand and about 10 signs |
| `Style::Classic` | `classic` | the signs are all removed, then the hands are tried | about 9 hands |

A style is an order, not a promise about the clues. A mixed puzzle usually keeps hands and
signs, but on a small board the signs can all turn out to be spare: about 2 in a hundred mixed
puzzles of size 4 show hands only. No puzzle of size 6 or 8 did in a sample of 3,000 and of
600.

### Time

Nothing in an attempt is approximated or cut short to save time: every removal is tested as
described, and the measured times leave room. On a desktop machine, an attempt takes about a
millisecond or less at 4x4 and 6x6. At 8x8 it takes 6 to 15 milliseconds on average, of which
about 6 go into drawing the full board; the tests of a removal add little, even under the caps
`expert` and `master`, where the logic solver searches for a what-if. A whole call of `generate`
takes 25 milliseconds or less on average for every request but one, a classic expert puzzle at
8x8: only one attempt in fourteen gives one, so it takes about a tenth of a second on average,
and several times as long for a seed that needs fifty attempts or more, which about one seed in
forty does.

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

The example `generate_stats` generates puzzles for a range of seeds and prints the average
numbers of givens and signs per style, and the time per puzzle:

```bash
cargo run --release -p guchopa-generator --example generate_stats
```

The example `difficulty_stats` gives the numbers behind the capability table. For every size,
style and tier it makes the first attempt of a thousand seeds and prints how many reached the
tier, how the others were rated and how long an attempt takes; then it times `generate` for
everything that the table offers and counts the attempts. Run it after a change to the removal,
to the ladder of the logic solver or to one of its limits, and adjust the table to what it
finds:

```bash
cargo run --release -p guchopa-generator --example difficulty_stats
```
