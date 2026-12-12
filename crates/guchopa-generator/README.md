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
| `sample_solution`, `sampled_sizes`, `exact_sizes` | The first step on its own: a random full board, the sizes it is drawn at, and the sizes at which it is exactly uniformly distributed. |
| `SwitchChain`, `diagonal_board`, `switch_proposals` | The chain of random moves that draws the large boards, the board it starts from and the number of its proposals. |
| `reduce` | The second step on its own: from a full board to a minimal puzzle. |
| `GameRng`, `Draw` | The random number generator of a seed, and the two ways in which the crate draws from a generator. |

`generate` offers the two-hand game on boards of size 4, 6 and 8, and refuses everything else with
`GenerateError::Unsupported` before it draws a random number. `sample_solution` and `reduce`
already work for the three-hand game, the first at 6x6 and the second on every board, and
`sample_solution` also draws the boards of the two-hand game from 10x10 to 16x16.

## How a puzzle is made

1. **A full board.** `sample_solution` draws the rows of the board one after the other, each
   uniformly from the table of all valid lines, and starts over as soon as a row breaks a column.
   Every valid board has the same chance in each attempt, so the boards that come out are exactly
   uniformly distributed. The number of attempts grows fast with the board: about 14 at 4x4, 700
   at 6x6 and 144,000 at 8x8 with two hands, and 15,000 at 6x6 with three hands. Larger boards
   are drawn in another way, which [Full boards](#full-boards) describes.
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

## Full boards

`sample_solution` draws a full board on its own. How it does that depends on the size:

| Game | Sizes | Method | Distribution of the boards |
|---|---|---|---|
| two hands | 4, 6, 8 | rows by rejection | exactly uniform |
| three hands | 6 | rows by rejection | exactly uniform |
| two hands | 10, 12, 14, 16 | chain of switch moves | randomised, not proven uniform |

`sampled_sizes` lists all of these sizes and `exact_sizes` the ones with the exact method. The
three-hand game has no sampler for 9x9 and 12x12.

### The chain of switch moves

A `SwitchChain` holds a full board. A *switch move* names two rows and two columns. When the
four cells at their crossings form a checkerboard, `x y` above `y x` with two different hands,
the move exchanges the two hands in both rows, which keeps how often every row and every column
holds each hand. The move is refused, and the board stays as it is, when one of the four lines
would then hold three equal hands in a row.

For a large board the chain starts at the `diagonal_board`, the checkerboard with rock in the top
left corner, and makes `switch_proposals(n)` proposals, which is n<sup>5</sup> for a board of
size n. The board it has then reached is the sample. A proposal takes two random numbers: the
number of a pair of rows and the number of a pair of columns, each below n (n - 1) / 2, where the
pairs (i, j) with i < j are numbered in ascending order of j and then of i. Both are drawn
whatever the board holds, so every board of a size takes the same number of random numbers, up
to the few that `Draw::below` rejects. The start, the order of these draws and the number of
proposals are part of what a seed means.

Every proposal is as likely as the one that takes it back. A chain like that visits all the
boards that it can reach equally often in the long run; what has to be measured is which boards
it reaches and how long the long run is.

### What the measurements say

The example `sampler_stats` produces the numbers of this section.

- **Reach.** At 4x4, 6x6 and 8x8 all boards can be listed (90, then 11,222 and 12,413,918), and
  the accepted moves connect every one of them to every other. At 10x10 every board has at least
  one move. At 12x12 some boards have no move at all, so the chain can neither reach nor leave
  them; a test pins one. A search that looks only at the boards with few moves finds them
  without listing all boards.
- **The small boards, exactly.** The distribution of the chain after t proposals can be computed
  for every board at once. From the diagonal board, its total variation distance to the uniform
  distribution falls below 0.001 after 35 proposals at 4x4, 352 at 6x6 and 2,143 at 8x8. No
  board has more moves than the diagonal board at 4x4 and 6x6. From the board with the fewest
  moves, 6x6 takes 970 proposals: the second eigenvalue of the chain is 0.99169 there, a
  relaxation time of 120 proposals.
- **The chain against all boards of 8x8.** In 200,000 boards of the chain, the patterns of the
  lines, the patterns of neighbouring lines and the agreement with the start differ visibly from
  the exact frequencies after 1,000 proposals and no longer after 2,000, and with the 32,768
  proposals of the formula they fit as well as boards of the exact sampler.
- **How the number grows.** What the chain forgets last is its start: the number of cells that
  agree with it falls to half the board like exp(-t / tau), and the distance of 0.001 above is
  reached after 7, 8 and 10 times tau. This tau can be measured at every size. It is 44
  proposals at 6x6, 213 at 8x8, 621 at 10x10, 1,454 at 12x12, 3,009 at 14x14 and 5,180 at
  16x16, so n<sup>5</sup> proposals are between 150 and 200 times tau at each size: 22 times
  what 6x6 needs and 15 times what 8x8 needs.
- **The large boards.** Exchanging the hands, mirroring and transposing map boards to boards.
  So uniformly drawn boards agree with any fixed board in half their cells on average, and a
  line has the patterns of its mirror image equally often. In 20,000 boards of every size from
  10x10 to 16x16 both hold for n<sup>5</sup> proposals and for a sixteenth of them, and both fail
  by far for a 64th.
- **Time.** A board takes about 3 ms at 10x10 and 30 ms at 16x16.

### What is not known

- Which share of the boards the chain reaches at 10x10 and above. The boards are too many to
  list. Nothing rules out small groups of boards at 10x10 that are connected to each other
  only, 12x12 holds boards that the chain cannot reach, and nothing says how many there are at
  12x12 or beyond. The sampler never returns such a board.
- How far the boards of a large size are from uniformly distributed. There is no exact number to
  compare with. The properties above are necessary and not sufficient, and the number of
  proposals is carried over from the small boards on the assumption that a larger board does not
  need many more times tau than a small one.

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

The example `sampler_stats` measures the chain that draws the large boards. Without an argument
it prints every section that takes at most a few minutes; the name of a section runs that section
alone:

```bash
cargo run --release -p guchopa-generator --example sampler_stats
cargo run --release -p guchopa-generator --example sampler_stats -- mixing8
```

| Section | What it prints |
|---|---|
| `graph` | The boards of 4x4, 6x6 and 8x8 and the moves between them: connected components and moves per board. Takes about 2 GB of memory. |
| `mixing` | The exact distribution of the chain after t proposals at 4x4 and 6x6, and the second eigenvalue. |
| `mixing8` | The same at 8x8 from the diagonal board. Only when asked for: it takes about half an hour. |
| `compare` | Boards of the chain at 8x8 against the exact frequencies, for several numbers of proposals. |
| `decay` | How fast the agreement with the start falls at every size. |
| `diagnostics` | The properties of uniformly drawn boards at 10x10 to 16x16, for the proposals of the sampler and for too few. |
| `stuck` | A search for the boards with the fewest moves at 6x6, 8x8 and 10x10. |
| `stuck12` | The boards of 12x12 without a move. Only when asked for: it takes several hours. |
| `speed` | The time of `sample_solution` per board. |
