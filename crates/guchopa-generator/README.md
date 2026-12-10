# guchopa-generator

Seeded generator of guchopa logic puzzles. The crate builds on `guchopa-core` and on the exact
solver of `guchopa-solver`; its random numbers come from `rand_core` and `rand_chacha`. It needs no
source of entropy and builds for WebAssembly.

A generated puzzle has exactly one solution and is *minimal*: it loses that solution when any one
of its clues is removed. Rating the difficulty of a puzzle, and generating a puzzle of a chosen
difficulty, are planned.

## Example

```rust
use guchopa_core::{Hands, Rules};
use guchopa_generator::{GeneratorParams, generate_seeded};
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

let verdict = ExactSolver::new().uniqueness(&generated.puzzle);
assert_eq!(verdict, Uniqueness::Unique(generated.solution));
```

## Items

| Item | Description |
|---|---|
| `generate`, `generate_seeded` | Make a puzzle from a random number generator or from a seed. |
| `GeneratorParams`, `Style` | What to make: the rules, the board size and which clues the puzzle keeps. |
| `Generated`, `Stats` | The puzzle with its solution, and the numbers of its givens and signs. |
| `GenerateError` | The reason why no puzzle was made. |
| `supported_sizes` | The board sizes that `generate` offers for a rule set. |
| `GENERATOR_VERSION` | Grows whenever a seed starts to give a different puzzle. |
| `sample_solution`, `sampled_sizes` | The first step on its own: a uniformly random full board. |
| `reduce` | The second step on its own: from a full board to a minimal puzzle. |
| `GameRng`, `Draw` | The random number generator of a seed, and the two ways in which the crate draws from a generator. |

`generate` offers the two-hand game on boards of size 4, 6 and 8, and refuses everything else with
`GenerateError::Unsupported` before it draws a random number. `sample_solution` and `reduce`
already work for the three-hand game, the first at 6x6 and the second on every board.

## How a puzzle is made

1. **A full board.** `sample_solution` draws the rows of the board one after the other, each
   uniformly from the table of all valid lines, and starts over as soon as a row breaks a column.
   Every valid board has the same chance in each attempt, so the boards that come out are exactly
   uniformly distributed. The number of attempts grows fast with the board: about 14 at 4x4, 700
   at 6x6 and 144,000 at 8x8 with two hands, and 15,000 at 6x6 with three hands. Larger boards
   need a different sampler, which is planned.
2. **Every clue.** The board is given away completely: a hand in every cell and a sign on every
   edge. With three hands a sign says which hand wins, never just that the hands differ.
3. **Removal.** `reduce` tries to take each clue away once, in a random order. A clue stays away
   when the exact solver still finds exactly one solution, and is put back otherwise. One pass
   is enough for a minimal puzzle, because a clue that was needed stays needed when even more
   clues are gone. At least one given hand always remains: without one, renaming the hands would
   turn the solution into a second one.

The `Style` sets the order of the removal:

| Style | Name | Order | Clues left at 6x6 |
|---|---|---|---|
| `Style::Mixed` | `mixed` | hands and signs in one random order | about 4 hands and 6 signs |
| `Style::SignHeavy` | `sign-heavy` | all hands in random order, then all signs | 1 hand and about 9 signs |
| `Style::Classic` | `classic` | the signs are all removed, then the hands are tried | about 9 hands |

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
  The feature enables the `serde` feature of `guchopa-core`, which covers the puzzle and the
  solution.

## Measuring

The example `generate_stats` generates puzzles for a range of seeds and prints the average
numbers of givens and signs per style, and the time per puzzle:

```bash
cargo run --release -p guchopa-generator --example generate_stats
```
