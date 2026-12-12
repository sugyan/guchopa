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
| `SwitchChain`, `diagonal_board`, `chain_proposals` | The chain of random moves that draws the large boards, the board it starts from and the number of its proposals. |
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
| two hands | 10, 12, 14, 16 | chain of switch and cycle moves | randomised, not proven uniform |

`sampled_sizes` lists all of these sizes and `exact_sizes` the ones with the exact method. The
three-hand game has no sampler for 9x9 and 12x12.

### The chain of switch and cycle moves

A `SwitchChain` holds a full board. A *switch move* names two rows and two columns. When the
four cells at their crossings form a checkerboard, `x y` above `y x` with two different hands,
the move exchanges the two hands in both rows, which keeps how often every row and every column
holds each hand. A *cycle move* does the same along a cycle of three rows and three columns: the
row r<sub>i</sub> must hold `x` in the column c<sub>i</sub> and `y` in the next column of the
cycle, and the move exchanges the hands of these six cells. Either move is refused, and the board
stays as it is, when one of its lines would then hold three equal hands in a row.

For a large board the chain starts at the `diagonal_board`, the checkerboard with rock in the top
left corner, and makes `chain_proposals(n)` proposals, which is n<sup>5</sup> for a board of size
n. The board it has then reached is the sample. A proposal draws three numbers with
`Draw::below`, whatever the board holds. The first, `below(8)`, is the kind of the move: zero is
a cycle move and every other number a switch move. With p = n (n - 1) / 2 pairs and
t = n (n - 1) (n - 2) / 6 sets of three lines, a switch move then draws `below(p)` for its pair
of rows and `below(p)` for its pair of columns, and a cycle move `below(t)` for its rows and
`below(6 t)` for its columns, a set of three in one of its six orders. The pairs (i, j) with
i < j are numbered in ascending order of j and then of i, the sets (i, j, k) in ascending order
of k, j and i, and the six orders lexicographically. The start, the order of these draws and the
number of proposals are part of what a seed means. The start is a fixed board, so a seed means
the same whatever the search order of the exact solver is.

A move that is made twice gives the first board again, so the chain is as likely to go from one
board to another as to come back. A chain like that visits all the boards that it can reach
equally often in the long run; what has to be measured is which boards it reaches and how long
the long run is.

### What the measurements say

The example `sampler_stats` produces the numbers of this section.

- **Reach.** At 4x4, 6x6 and 8x8 all boards can be listed (90, then 11,222 and 12,413,918), and
  the accepted switch moves alone connect every one of them to every other. A search that turns
  back from a board as soon as it has a switch move shows that every board of 10x10 has one, and
  that 32 boards of 12x12 have none: switch moves alone can neither reach nor leave them. This
  is why the chain has cycle moves. Half of these boards have 58 accepted cycle moves and the
  other half 25, so the chain leaves them about once in 40,000 and once in 93,000 proposals, of
  the 248,832 of a sample.
- **The small boards, exactly.** The distribution of the chain after t proposals can be computed
  for every board at once. From the diagonal board, its total variation distance to the uniform
  distribution falls below 0.001 after 37 proposals at 4x4, 395 at 6x6 and 2,419 at 8x8. At 4x4
  and 6x6 no other first board needs fewer. The worst first boards of 6x6 have three switch
  moves, and a chain from them needs 904 proposals. The second eigenvalue of the chain at 6x6 is
  0.99055, a relaxation time of 106 proposals. The boards of two million short chains fit the
  computed distribution, so the computation describes the chain that runs.
- **The chain against all boards of 8x8.** In 200,000 boards of the chain, the patterns of the
  lines, the patterns of neighbouring lines and the agreement with the start differ visibly from
  the exact frequencies after 1,000 proposals and no longer after 2,000 or more, where they fit
  as well as boards that are picked from the list of all boards. The exact distance is 0.036
  after 1,000 proposals and 0.0026 after 2,000, so this comparison sees a distance of a few
  hundredths and misses one of a few thousandths.
- **How the number grows.** How fast a chain forgets an earlier board can be measured at every
  size. The example follows the cells that agree with that board and the pairs of equal
  neighbours, from the start and from late boards of a long chain. The slowest decay it finds is
  that of the agreement with a late board: like exp(-t / tau) with tau at 98 proposals at 6x6,
  428 at 8x8, 1,621 at 10x10, 3,273 at 12x12, 7,165 at 14x14 and 14,308 at 16x16. The distance
  of 0.001 took 4.0 times tau at 6x6 and 5.7 times tau at 8x8, and n<sup>5</sup> proposals are
  between 62 and 79 times tau at every size, more than ten times what 8x8 took. The multiple
  that a board needs grows with its size, and two sizes do not say how. The example carries the
  two numbers on in four ways; with each of them, the n<sup>5</sup> proposals of the sampler are
  this many times what a board needs:

  | From 6x6 and 8x8 on | 10x10 | 12x12 | 14x14 | 16x16 |
  |---|---|---|---|---|
  | the multiple of tau grows by the same 1.6 with every size | 8.5 | 8.5 | 7.1 | 6.0 |
  | the needed proposals grow as a power of n, n<sup>6.3</sup> | 10.1 | 8.0 | 6.5 | 5.5 |
  | the multiple of tau grows in proportion to the cells | 7.9 | 7.4 | 5.6 | 4.3 |
  | the multiple of tau grows by the same factor 1.4 with every size | 7.7 | 6.8 | 4.7 | 3.3 |

  So the margin is eight to ten at 10x10 and between three and six at 16x16, and it rests on
  two sizes.
- **The large boards.** Exchanging the hands, mirroring and transposing map boards to boards.
  So uniformly drawn boards agree with any fixed board in half their cells on average, and a
  line has the patterns of its mirror image equally often. In 20,000 boards of every size from
  10x10 to 16x16 both hold for n<sup>5</sup> proposals and for a sixteenth of them, and both fail
  by far for a 64th. A row and the column of the same number also have the same patterns, but
  that holds for any number of proposals, because the start is its own transpose.
- **Time.** A board takes about 3 ms at 10x10, 7 ms at 12x12, 16 ms at 14x14 and 32 ms at
  16x16 on one core.

### What is not known

- Whether the chain reaches every board at 10x10 and above. The boards are too many to list.
  The search above rules out boards without a move up to 12x12 and cannot be run beyond that,
  and nothing rules out groups of boards that are connected to each other only, at any of these
  sizes. The sampler never returns a board that the chain cannot reach.
- How far the boards of a large size are from uniformly distributed. There is no exact number to
  compare with. The properties above are necessary and not sufficient, and the number of
  proposals rests on two assumptions. The first is that a large board does not need more times
  tau than the table above allows for. The second is about what fades more slowly than the two
  numbers that the example follows. One such thing is known: the chain stays on a board without
  a switch move far longer than tau, which the next point is about and which concerns 32 boards
  of 12x12. The assumption is that nothing else fades more slowly, or only on as few boards.
- How often the chain draws the boards that it seldom leaves. It reaches such a board as seldom
  as it leaves it. Of 10,000 chains that start on one of the 12x12 boards with 25 cycle moves,
  6.9 % are still there after the proposals of a sample, and 0.2 % of the chains that start on
  one with 58 cycle moves; the counts of the moves say the same. So the sampler is expected to
  draw 16 boards of 12x12 about 7 % less often than the others. That cannot be measured on the
  sampler itself, which hardly ever draws any given board of this size. Whether 14x14 and
  16x16 have boards without a switch move, and with how few cycle moves, is not known. With 25
  of them such a board would stay about once in 8 times at 14x14 and once in 6 times at 16x16.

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
| `mixing` | The exact distribution of the chain after t proposals at 4x4 and 6x6, the second eigenvalue, and a check of the computation against the chain itself. |
| `mixing8` | The exact distribution at 8x8 from the diagonal board. Only when asked for: it takes several minutes. |
| `starts` | The number of proposals that a chain needs from every first board of 4x4 and 6x6. Only when asked for: it takes several minutes. |
| `compare` | Boards of the chain at 8x8 against the exact frequencies, for several numbers of proposals. |
| `decay` | How fast a chain forgets an earlier board at every size from 6x6, next to the number of proposals of the sampler, and that number in units of what a board needs when 6x6 and 8x8 are carried on. |
| `diagnostics` | The properties of uniformly drawn boards at 10x10 to 16x16, for the proposals of the sampler and for too few. |
| `stuck` | A search for the boards with the fewest switch moves at 6x6, 8x8 and 10x10. |
| `stuck12` | The boards of 12x12 without a switch move and their cycle moves. Only when asked for: it takes more than an hour. |
| `stay` | How often a chain that starts on a board of 12x12 without a switch move is still there after the proposals of the sampler. |
| `speed` | The time of `sample_solution` per board. |
