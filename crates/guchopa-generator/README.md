# guchopa-generator

Seeded generator of guchopa logic puzzles. The crate builds on `guchopa-core` and on the two
solvers of `guchopa-solver`; its random numbers come from `rand_core` and `rand_chacha`. It needs
no source of entropy and builds for WebAssembly.

A generated puzzle has exactly one solution, and the techniques of the logic solver find it, so
every puzzle has a rating: `easy`, `medium`, `hard`, `expert` or `master`. A puzzle can be asked
for by its difficulty. A master puzzle is one in which a hand has to be tried and followed until it
fails, a *what-if*. It can ask for any number of them, each with a chain of any length, and no
puzzle of another difficulty asks for any. A puzzle keeps no clue that it can do without: when any
one of its clues is removed, it has several solutions, or the techniques that it was allowed no
longer solve it. A puzzle that is asked for as easy or medium is also [*comfortable*](#comfort): it
opens with at least three cells that can be deduced and does not lead a player from one single
place to look to the next, and it keeps the clues that this takes. A puzzle that is made without a
difficulty can be rated easy or medium as well, but as a rule nothing makes it comfortable.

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
| `sample_solution`, `NotSampled` | The first step on its own: a random full board, and the error for a size that is not drawn. |
| `sampled_sizes`, `exact_sizes` | The sizes at which full boards are drawn, and those among them at which the boards are exactly uniformly distributed. |
| `FrequencySquares` | The squares with every hand equally often in every line, counted and drawn exactly uniformly; the full boards of the three-hand game are among them. |
| `SwitchChain`, `diagonal_board`, `chain_proposals` | The chain of random moves that draws the large boards of both games, the board it starts from and the number of its proposals. |
| `reduce_within` | The second step on its own: from a full board to a puzzle within a tier. |
| `reduce` | The removal without a tier: a puzzle that has one solution and may be beyond the techniques. |
| `GameRng`, `Draw` | The random number generator of a seed, and the two ways in which the crate draws from a generator. |

## What is offered

`generate` serves the two-hand game on boards of size 4, 6, 8, 10 and 12 and the three-hand game
on boards of size 6 and 9. For each size and style it offers the difficulties of this table, and a
request without a difficulty wherever the table has a line:

| Game | Size | `mixed` | `sign-heavy` | `classic` |
|---|---|---|---|---|
| two hands | 4 | easy, medium, expert | easy, medium, expert, master | easy |
| two hands | 6 | easy to master | easy to master | easy, medium |
| two hands | 8 | easy to master | easy to master | easy, medium, master |
| two hands | 10 | easy to master | easy to master | easy, medium, hard, master |
| two hands | 12 | easy to master | easy to master | easy, medium, hard, master |
| three hands | 6 | easy, medium, hard, master | easy, medium, hard, master | easy |
| three hands | 9 | easy to master | easy to master | easy, hard, master |

*Easy to master* are all five of them.

Everything else is refused with `GenerateError::Unsupported` before a random number is drawn.
`capabilities()` returns the table, and `GeneratorParams::is_offered` looks a request up.

The three-hand game holds its boards of 12x12 back: they come from a chain that is not proven to
reach every board, so no puzzles are made of them. Without a sign no puzzle of this game is medium,
because every technique of that tier looks through one.

The two-hand boards of 10x10 and 12x12 come from such a chain as well. They are *randomised, not
proven uniform*: every one of them keeps the rules, and every puzzle has one solution and its rating
like any other, but it is not proven that the chain reaches every board, nor that it draws all of
them equally often. [Full boards](#full-boards) tells what is known about it. The boards of 14x14
and 16x16 are drawn in the same way, and no puzzles are made of them.

The steps behind `generate` reach further than the table. `sample_solution`, `reduce` and
`reduce_within` work for every size of the three-hand game and for the two-hand game up to 16x16.

The table is a decision with a rule behind it, the same one in both games. A difficulty is listed
for a size and a style when at least five in a hundred attempts under that cap are rated with it and
a puzzle of it takes at most 400 milliseconds on average, which is less than a second in a browser
on the same machine. The time of a puzzle is the mean time of an attempt divided by the share of the
attempts that reach the difficulty. It depends on the machine, so the limit on it has a margin:
below 320 milliseconds a difficulty is listed, above 480 it is not, and in between it is listed when
at least ten in a hundred attempts reach it.

The command `report yield --times` of `guchopa-analysis`, with `--hands 3` for the three-hand game,
measures both numbers and names every line on which the rule and the table disagree; so far there is
none, and two tests of that crate hold the table to the share of the attempts. A measurement that
contradicts the table is a reason to look at both, and not by itself a reason to change the table.

### The lists of two hands

The
[record of the calibration](../../docs/logic-solver-analysis.md#the-rule-of-the-capability-table)
has the rule and the numbers of every line of the two-hand game.

They are why some lists have a gap or stop early. No attempt at size 4 is rated hard, although some
need a `rectangle` or a what-if, and a what-if is needed by three attempts in a hundred in the
mixed style, which is too few, and by six with many signs. Without signs few puzzles of the small
boards need a technique above `medium` at all: one or two in a hundred at size 6. At size 8 seven in
a hundred are master puzzles, which is enough, and hard and expert ones stay too rare. From size 10
on every difficulty is reached often enough in the styles with signs. Without signs an expert
puzzle stays rare there as well: about three attempts in a hundred give one. The share alone
decides all of these lists: a difficulty that takes too long for the rule is reached too rarely for
it as well.

The table says what can be asked for, not what a rating can be. A puzzle that is made without
a difficulty is the first attempt whatever its rating, so now and then it has a rating that its
list lacks: about 3 in a hundred mixed puzzles of size 4, 3 or 4 in a hundred classic puzzles of
size 8, and 1 or 2 in a hundred classic puzzles of the other sizes above 4. A program that shows the
rating of a puzzle must not look it up in the list.

### The lists of three hands

The
[record of the calibration](../../docs/logic-solver-analysis.md#the-rule-with-three-hands)
has the rule and the numbers of every line of the three-hand game as well. These are its shares of
the attempts that reach a difficulty under it as the cap, out of 5,000 attempts at size 6 and 3,000
at size 9 for every cap:

| Size | Style | `easy` | `medium` | `hard` | `expert` | `master` |
|---|---|---|---|---|---|---|
| 6 | `mixed` | 100.0 % | 94.6 % | 61.3 % | 0.4 % | 61.1 % |
| 6 | `sign-heavy` | 100.0 % | 99.1 % | 89.7 % | 4.2 % | 94.1 % |
| 6 | `classic` | 100.0 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % |
| 9 | `mixed` | 100.0 % | 99.8 % | 98.1 % | 19.7 % | 95.8 % |
| 9 | `sign-heavy` | 100.0 % | 100.0 % | 99.9 % | 44.8 % | 99.9 % |
| 9 | `classic` | 100.0 % | 0.0 % | 74.7 % | 3.9 % | 18.8 % |

The shares alone decide what is listed. No difficulty on the lists takes as much as a quarter of the
limit on the time: the slowest, a master puzzle of size 9 with many signs, takes 89.96 milliseconds
on average. Only an expert puzzle of size 6 in the mixed style would take too long, with 589.24
milliseconds, and it is too rare for the rule as well. Without a sign no attempt is medium, because
every technique of that tier looks through a sign. At size 6 none of these classic attempts was
harder than easy; such puzzles exist, but they are very rare. The table has no expert puzzle at that
size, although it has master ones: hardly any puzzle of the small board needs a `long-line-fit`, a
line with four to six ways left, and no what-if.

A three-hand puzzle that is made without a difficulty is never harder than the last difficulty of
its list. It can have a rating in between that the list lacks, as an expert puzzle of size 6 has.

## How a puzzle is made

`generate` makes *attempts*. Each attempt takes its random numbers from where the one before
stopped:

1. **A full board.** `sample_solution` draws the rows of the board one after the other, each
   uniformly from the table of all valid lines, and starts over as soon as a row breaks a column.
   Every valid board has the same chance in each try, so the boards that come out are exactly
   uniformly distributed. The number of tries grows fast with the board: about 14 at 4x4, 700
   at 6x6 and 144,000 at 8x8 with two hands, and 15,000 at 6x6 with three hands. The boards of
   9x9 are exactly uniform as well, but drawn in another way. Those above 9x9 are drawn in a
   third one, by a chain of random moves, and are not proven to be uniform:
   [Full boards](#full-boards) describes all three.
2. **Every clue.** The board is given away completely: a hand in every cell and a sign on every
   edge. With three hands a sign says which hand wins, never just that the hands differ.
3. **Removal under a cap.** `reduce_within` tries to take each clue away once, in a random
   order. The *cap* is the difficulty that was asked for. When none was, it is `master`, the
   highest tier, with two hands, and the last difficulty that the table lists for the size and
   the style with three. A clue stays away when the puzzle without it passes these tests, and is
   put back otherwise:
   - it still has exactly one solution, which the exact solver decides by counting up to two.
     This test is the cheapest one and comes first;
   - the logic solver with its default limits and the techniques up to the cap still solves it
     (`LogicSolver::solvable`). Both kinds of a what-if are of the tier `master`. Under every other
     cap the solver tries none, and under this one it takes as many as the puzzle needs, each with
     a chain of any length;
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

The result is *minimal under the cap*: without any one of its clues, the puzzle fails one of the
tests. The repeated passes are what guarantees this. For the first test one pass would do, because
a clue that a puzzle needs for its single solution stays needed when even more clues are gone. The
tests that ask the solver are different: a clue more nearly always makes a puzzle easier, but not
always. One more sign can change the pairs that a `rectangle` counts with, and so take away what one
of its sides rests on. With three hands, one more sign can be what rules a hand out in a cell, seen
from there through two signs or more. No step says so then, because the board shows it, and a
what-if, which looks through one sign at most, goes on without it and can miss the contradiction. So
a clue that could not go at first can sometimes go later. Under the caps above `medium` this is
rare: a later pass takes another clue in one or two attempts in a hundred under the cap `master` at
9x9 with three hands and many signs, and in hardly any elsewhere.

The condition of comfort makes it common: a clue more can take a place to look away, by giving a
cell that was one. Under the caps `easy` and `medium` a later pass takes a clue in at most one
attempt in six at 4x4, and as a rule in more of them the larger the board is. With two hands and
many signs it does so in two of three attempts or more for an easy puzzle of 10x10 or 12x12. All
these shares were counted outside this repository, and no table of the record has them.

### Comfort

This section is about the puzzles that are asked for as easy or medium. A two-hand puzzle that is
made without a difficulty is made under the cap `master` and is not held to the condition, whatever
its rating: of 1,000 mixed puzzles of size 6 that were made this way, 72 were rated easy and 565
medium, and 91.7 % and 83.0 % of these are not comfortable.

This and the numbers below are about the two-hand game. The condition is the same with three hands,
and there it also holds for a request without a difficulty where the list of the table ends at
`easy`. The record of the calibration has
[the numbers of that game](../../docs/logic-solver-analysis.md#comfort-with-three-hands).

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
look. The command `report comfort` of `guchopa-analysis` plays the puzzles in random orders and
counts such boards. On 500 puzzles of each kind at 6x6 and 300 at 8x8, with 20 orders per
puzzle, the share of the orders that met at least one, and the number of such boards on an
average order, without the condition and with it:

| Puzzles | Without comfort | With comfort |
|---|---|---|
| 6x6 mixed, easy | 85.2 %, 3.99 boards | 44.4 %, 0.88 boards |
| 6x6 mixed, medium | 60.6 %, 1.69 | 17.6 %, 0.27 |
| 6x6 sign-heavy, easy | 99.5 %, 8.75 | 65.0 %, 1.78 |
| 6x6 sign-heavy, medium | 94.8 %, 3.97 | 27.2 %, 0.45 |
| 6x6 classic, easy | 49.9 %, 1.52 | 11.2 %, 0.18 |
| 6x6 classic, medium | 22.3 %, 0.45 | 5.2 %, 0.07 |
| 8x8 mixed, easy | 89.0 %, 5.57 | 54.7 %, 1.55 |
| 8x8 mixed, medium | 74.1 %, 3.12 | 32.3 %, 0.68 |
| 8x8 sign-heavy, easy | 99.7 %, 12.18 | 77.5 %, 3.27 |
| 8x8 sign-heavy, medium | 97.5 %, 6.65 | 48.0 %, 1.13 |
| 8x8 classic, easy | 70.7 %, 2.97 | 26.2 %, 0.55 |
| 8x8 classic, medium | 37.6 %, 1.21 | 11.0 %, 0.19 |

So the condition takes most of these boards away, not all of them. It costs clues. Of the
same puzzles, an easy one of size 6 keeps 5.75 hands and 6.77 signs on average in the mixed
style, where the removal without the condition left 4.94 and 6.34; with many signs it keeps 14.40
signs instead of 11.89, and without signs 10.20 hands instead of 9.62. A medium puzzle keeps 0.36
hands and 0.52 signs more in the mixed style and 1.94 signs more with many signs. The effect is
largest with many signs, because a single given hand with signs around it rarely opens three
cells: without the condition, such an easy puzzle opened 1.19 cells on average.

`reduce` is the removal with the first test alone. Its puzzles lose their single solution with
any clue, and some of them are beyond every technique, more of them on the larger boards.

The `Style` sets the order of the removal:

| Style | Name | Order | Clues left at 6x6 |
|---|---|---|---|
| `Style::Mixed` | `mixed` | hands and signs in one random order | about 4 hands and 6 signs |
| `Style::SignHeavy` | `sign-heavy` | all hands in random order, then all signs | 1 hand and about 9 signs |
| `Style::Classic` | `classic` | the signs are all removed, then the hands are tried | about 9 hands |

The numbers are those of a two-hand request without a difficulty. An easy puzzle keeps the most
clues, as the section on comfort tells, and a medium one keeps fewer. Above that the difficulty says
little about their number: hard, expert and master puzzles of the mixed style at 6x6 all have
between 3 and 4 hands and between 6 and 7 signs on average.

A style is an order, not a promise about the clues. A mixed puzzle usually keeps hands and
signs, but on a small board the signs can all turn out to be spare. In counts outside this
repository, about 2 in a hundred mixed puzzles of size 4 that were made without a difficulty showed
hands only, and about 9 in a hundred of those that were asked for as easy. No mixed puzzle of a
larger board did in the samples of the record.
And a sign-heavy puzzle nearly always keeps a single hand, but an easy one now and then keeps
two: about 5 in a hundred at size 4 and 1 in a hundred at size 6.

### Time

Nothing in an attempt is approximated or cut short to save time: every removal is tested as
described, and the measured times leave room. The record of the calibration has a [table of
times](../../docs/logic-solver-analysis.md#times) for the two-hand game, taken on one thread of one
machine. An attempt took less than 2 milliseconds on average there at 4x4 and 6x6. At 8x8 it took 8
to 19 milliseconds, of which about 7 went into drawing the full board, at 10x10 it took 6 to 60 and
at 12x12 14 to 188. On these two largest boards the attempts under the cap `master` with many signs
take longest: the solver is asked after every removal whether it still gets through, and where that
takes a what-if, the answer takes it many times as long as elsewhere. Far behind them come the
attempts for a medium puzzle with many signs, which are asked for comfort as well, and at 12x12
those under the cap `master` in the mixed style.

A call of `generate` without a difficulty is one attempt under the cap `master`. Of the calls with a
difficulty, the slowest are those for a master puzzle of 12x12 with many signs. They are nearly
always one attempt as well and took some 190 milliseconds on average. Next come those for a master
puzzle of 8x8 without signs, with about twelve attempts and some 120 milliseconds. All others took
less than 70 milliseconds on average. The slowest single call of that run took more than half a
second, for a master puzzle of 8x8 without signs. A seed can take longer still.

The [table of times](../../docs/logic-solver-analysis.md#times-1) of the three-hand game was made in
the same way. An attempt under a cap that is offered took 2 to 9 milliseconds on average at 6x6 and
2 to 90 at 9x9, where those for a master puzzle with many signs are the slowest. A call without a
difficulty is one attempt under the last difficulty of its line. Of the calls with a difficulty,
those for a master puzzle of 9x9 with many signs took some 90 milliseconds on average, nearly always
with one attempt. A master puzzle of 9x9 in the mixed style took some 37 and an expert puzzle some
33, the latter with about five attempts, and all others took less than 30. The slowest single call
of that run took 229 milliseconds, for a master puzzle of 9x9 with many signs. The first board of
9x9 that a process draws takes about 0.08 seconds more, once: the squares of that size are counted
then.

## Full boards

`sample_solution` draws a full board on its own. How it does that depends on the size:

| Game | Sizes | Method | Distribution of the boards |
|---|---|---|---|
| two hands | 4, 6, 8 | rows by rejection | exactly uniform |
| three hands | 6 | rows by rejection | exactly uniform |
| three hands | 9 | squares by rejection | exactly uniform |
| two hands | 10, 12, 14, 16 | chain of switch and cycle moves | randomised, not proven uniform |
| three hands | 12 | chain of switch moves and trades | randomised, not proven uniform |

`sampled_sizes` lists all of these sizes and `exact_sizes` the ones with an exact method. Everything
that decides which board the random numbers give is part of what a seed means. For the squares, on
which the three-hand puzzles of 9x9 depend, that is the order of the choices and of the draws. For
the chain, on which the two-hand puzzles of 10x10 and 12x12 depend, it is the start, the moves, the
order of the draws of a proposal and the number of the proposals. A change to any of this needs a
new `GENERATOR_VERSION`. No puzzle depends on the boards of 14x14 and 16x16 with two hands and of
12x12 with three, because `generate` offers none of these sizes.

### Two hands

#### The chain of switch and cycle moves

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
of k, j and i, and the six orders lexicographically. The start is a fixed board, so a seed means
the same whatever the search order of the exact solver is.

A move that is made twice gives the first board again, so the chain is as likely to go from one
board to another as to come back. A chain like that visits all the boards that it can reach
equally often in the long run; what has to be measured is which boards it reaches and how long
the long run is.

#### What the measurements say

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

#### What is not known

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

### Three hands

#### The squares of 9x9

Without the rule about three equal hands in a row, a board of 9x9 only has to hold every hand
three times in every row and in every column. Such a square is a *frequency square*, and
`FrequencySquares` counts and draws them. How a square can go on after some rows depends only on
how often every column holds every hand, and not on which column that is. So 5,022 cases stand for
all beginnings of a square, and the squares that go on from a case are counted from those that go
on from the cases one row later. There are 1,033,025,737,762,847,539,200 squares, and about one in
71 is a board.

**The boards are uniformly distributed, and this is a theorem.**

1. Every row is drawn with the probability t / s, where s squares begin with the rows so far and t
   of them have this row next. Over the rows of a square these fractions multiply to one divided
   by the number of all squares, so every square comes up with the same probability.
2. A square in which a line holds three equal hands in a row is thrown away as a whole, and the
   next one starts from nothing. The other squares are the boards, and an attempt gives each of
   them with the same probability.
3. So every board comes out with the same probability, however many attempts it takes.

The theorem rests on four things:

- *The counts are exact.* They are whole numbers without rounding. A unit test goes through the
  whole table and holds every count to the rows that fit and to the counts one row later, which
  it finds in a way of its own. That covers every case, so the numbers are proved from the last
  row upwards.
- *A row is drawn with the probability that the counts give.* A number below s picks how many
  columns of each kind take which hand, in proportion to the squares that go on, and a shuffle
  among the columns of a kind makes the rows of this choice equally likely.
- *A number below a bound has no bias.* `Draw::below` is unbiased. For a bound above 2<sup>32</sup>
  a number is put together from two of its results, and one that is not below the bound is
  replaced as a whole.
- *A rejected square is rejected as a whole.* Nothing of it is used again.

It speaks of random numbers that are independent and uniform, as the statements about the other
exact sizes do. A seed has 64 bits, which makes about 1.3 seeds for every board of 9x9, so the
first boards of all seeds are a sample of the boards and cannot hold each of them equally often.

The documentation of `FrequencySquares` says in which order the choices are and the random numbers
are taken. An attempt ends at the first row with which a line holds three equal hands.

**What was measured is whether the code does what the argument says.** None of this is
part of the proof; what it can find is a mistake in the code. The numbers come from the tests that
run with `--include-ignored` and from the sections of `sampler_stats` that are named.

- *Against the exact numbers, at 6x6.* The same code counts and draws the squares of 6x6, and
  every one of them is a board. There are 35,599,500, as many as the exact solver finds. A test
  draws 4,000,000 boards and counts how often two of them are equal. This gives a chi-square
  statistic over all boards at once: 35,595,526, where uniform boards give 35,599,499 on average
  with a standard deviation of 8,438. In 200,000 boards, the 16,347 classes of boards under the
  symmetries of the diagonal board, the patterns of the lines, the places in which neighbouring
  lines agree and the other numbers of the table below fit their exact frequencies as well
  (`compare3`).
- *Against the rows, at 6x6.* 20,000 boards from the squares and 20,000 that are drawn row by row
  look alike in the patterns of the lines, in the places in which neighbouring lines agree, in
  the equal neighbours and in the accepted switch moves.
- *Against the chain, at 9x9.* The chain of the next section has nothing in common with the
  squares, and the boards of the two methods look alike (`compare9`, with its table below).

**What it costs.** Of 200,000 boards of 9x9, a board took 70.6 squares on average and 862 at most
(`count3`). A board takes about 0.04 milliseconds natively and 0.07 in WebAssembly on one core,
where the chain would take about 2 and 4.4. The first board of this size in a process has to wait
for the counts, which take about 0.08 seconds natively and 0.12 to 0.14 in WebAssembly (`speed`
has the native times). The table then stays for the rest of the process: 5,022 cases and 373,955
choices, 12 bytes for each choice and about 4.6 MB in all. The memory of a WebAssembly module
grows by about 8.8 MB while the table is built.

#### The chain of switch moves and trades

At 12x12 the squares would not do. A square has 24 lines there that must keep the rule about three
equal hands, and only 21,084 of the 34,650 patterns of a line do, so nearly every square would be
thrown away. The boards of 12x12 come from a chain of random moves, as those of the large boards
with two hands do. The chain works at 6x6 and at 9x9 as well. The sampler does not use it there,
but these are the sizes at which it can be compared with boards that are known to be uniform.

With three hands, a switch move is the same: two rows hold `x y` and `y x` in two columns, and the
move exchanges the two hands in both rows. The other move is a *trade*. It names two rows and three
columns in which one row holds all three hands, `x y z`, and the other the same hands moved on by
one place, `y z x` or `z x y`; the two rows exchange these three cells. A trade of two columns in
three rows is the same move with rows and columns exchanged. Every line keeps how often it holds
each hand. Either move is refused, and the board stays as it is, when one of its lines would then
hold three equal hands in a row.

These two are the smallest exchanges between two lines. Take two rows and another way to fill
them that keeps the hands of each row and of each column. In a column that changes, the two rows
exchange an `x` and a `y`. Since each row keeps its hands, such a column needs another one that
gives the `x` back, directly from `y` or through the third hand `z`: that is a switch move or a
trade, and the rest of the changes splits up in the same way. The switch moves alone would not do.
The board where the chain starts, the `diagonal_board`, has the hand (row + column) mod 3 in every
cell, and no switch move at all.

A sample is the board after `chain_proposals(n)` = n<sup>5</sup> proposals from the diagonal
board, which is 248,832 at 12x12 and would be 59,049 at 9x9. A proposal draws three numbers
whatever the board holds. The first, `below(8)`, is the kind of the move: zero is a trade of two
rows, one a trade of two columns and every other number a switch move. A switch move then draws
`below(p)` for its rows and `below(p)` for its columns, and a trade `below(p)` for the two lines
that make the exchange and `below(t)` for the three lines that cross them, with p, t and the
numbers of the pairs and of the sets as above.

#### What is proved about the chain

By an argument, or by a computation that goes through every case. The sections `graph3`,
`mixing3` and `stuck3` of the example `sampler_stats` repeat the computations.

- **What the chain does in the long run.** A move that is made twice gives the first board again,
  and a proposal is drawn whatever the board holds. So the chain is as likely to go from one board
  to another as to come back, and visits all the boards that it can reach equally often in the
  long run.
- **Reach at 6x6.** The chain reaches every one of the 35,599,500 boards, and the trades alone
  do: no board is more than 8 trades away from the diagonal board. The computation takes the
  images of a board under the 2,304 symmetries of the diagonal board as one class. It reaches
  16,347 classes, and their boards add up to the number that the exact solver counts. Without
  trades, 2,700 boards could be neither reached nor left. No line of 6x6 can hold three equal
  hands, so this size does not show how refused moves limit the reach of the chain on a larger
  board.
- **The distribution at 6x6.** From the diagonal board, the total variation distance to the
  uniform distribution falls below 0.01 after 264 proposals, below 0.001 after 370 and below
  0.000001 after 689. The n<sup>5</sup> proposals are 7,776, which is 21 times what 0.001 takes.
  These numbers come from the probabilities of all classes, computed step by step, and not from a
  sample. That they describe the chain that runs was measured: the boards of 1,600,000 chains of
  36 proposals fit them (chi-square 7,784 with 7,893 degrees of freedom).
- **No board of 9x9 is cut off by itself.** A search through all boards, row by row, looks for
  one in which no switch move and no trade of two rows is accepted, and turns back as soon as the
  placed rows have a move that is accepted whatever the rows below hold. A move of the last two
  placed rows counts only if the rows below cannot complete three equal hands with what it puts
  there. From 115 first rows, which stand for all 1,314 because renaming the hands and mirroring
  a board keep its moves, the search places 6,965,986,979 beginnings of boards. It finds no board
  without a move and never places an eighth row. This rules out single boards, not groups of
  boards that lead to each other only. A unit test of the example holds the rule by which the
  search turns back to the chain itself: on random boards, the chain accepts every move that the
  rule calls certain while only the first rows are known, and it accepts no move that the rule
  does not find once all rows are known.
- **How many proposals are enough.** Let N be the number of boards, and let nothing about the
  chain decay more slowly than exp(-t / tau). Then after ln(500 &radic;N) times tau proposals, from
  any first board, the distance to the uniform distribution is below 0.001. This is the usual
  bound for a chain with a symmetric matrix that has no negative eigenvalue. This one has none,
  because no board accepts half of the proposals: two lines have at most (n / 3)<sup>2</sup> switch
  moves and (n / 3)<sup>3</sup> trades, so at most three proposals in ten are accepted. When the
  chain cannot reach all boards, the bound holds for the boards that it can reach. What is not
  proved is how large tau is.

#### What was measured about the chain

With fixed seeds, by the sections of the example that are named.

- **How many boards there are** (`count3`). About 1.46 &middot; 10<sup>19</sup> at 9x9 and about
  1.2 &middot; 10<sup>37</sup> at 12x12, with standard errors of 0.2 and of 12 per cent. With
  these numbers the bound above is 28 tau at 9x9 and 49 tau at 12x12.
- **How fast the chain forgets** (`decay3`). In 100,000 runs per size, the example follows the
  cells that agree with the start, the cells and the pairs of neighbouring cells that agree with a
  late board of a long chain, and the number of equal neighbours. The slowest decay is that of the
  agreement with the start:

  | Size | slowest tau | n<sup>5</sup> in units of it | proposals that are enough for it | n<sup>5</sup> in units of these |
  |---|---|---|---|---|
  | 6x6 | 47 | 167 | 694 | 11.2 |
  | 9x9 | 363 | 163 | 10,253 | 5.8 |
  | 12x12 | 1,100 | 226 | 53,789 | 4.6 |

  At 6x6 the exact value is 46.2, the largest over all functions that treat the lines i and i + 3
  alike (`mixing3`). So the n<sup>5</sup> proposals would still bring the distance below 0.001 if
  something at 9x9 decayed 5.8 times as slowly as the slowest thing that was found, and at 12x12
  4.6 times.
- **The chain against the uniform boards of 9x9** (`compare9`). The example draws a million boards
  with the sampler, from the squares, and compares 200,000 boards of the chain with them. Each
  number is a chi-square statistic on the scale of a standard normal variable: for the patterns
  of a line, for the number of places in which a line and the next one agree (of both, the
  largest over all lines), for the number of equal neighbours, for the number of cells that agree
  with the start, and for the number of accepted switch moves:

  | Proposals | patterns | next line | equal neighbours | agreement | switch moves |
  |---|---|---|---|---|---|
  | 250 | 389.4 | 43.7 | 138.8 | 339.5 | 53.8 |
  | 500 | 215.1 | 10.5 | 26.9 | 239.4 | 11.2 |
  | 1,000 | 44.0 | 2.3 | -0.7 | 82.9 | 0.1 |
  | 1,500 | 5.5 | 1.7 | -1.0 | 25.3 | -1.3 |
  | 2,000 | 2.1 | 1.9 | -0.8 | 5.9 | 1.7 |
  | 3,000 | 2.4 | 2.8 | -1.9 | 0.3 | 0.3 |
  | 4,000 | 1.2 | 2.7 | -2.0 | 1.0 | 0.0 |
  | 59,049 | 1.7 | 0.9 | 0.4 | 0.3 | 0.6 |
  | uniform boards, mean of five | 2.2 | 1.6 | -0.3 | 0.3 | 0.6 |
  | uniform boards, largest of five | 3.1 | 2.2 | 1.1 | 0.9 | 1.8 |

  From 3,000 proposals on, the boards of the chain fit about as well as the last two rows, which
  are five times 200,000 other boards of the sampler against the same million. The boards of the
  sampler have 28.043 pairs of equal neighbours on average and those of the chain 28.045, with
  standard errors of 0.004 and 0.009.
  The same comparison at 6x6, where the distance is known, shows what it can see (`compare3`): with
  200,000 boards, the agreement with the start sees a distance of 0.005 and misses one of 0.0005,
  and the patterns of the lines see one of 0.013.
- **Reach at 9x9** (`reach3`). A million boards of the sampler, which are uniform, were led to the
  diagonal board by accepted moves, and every one of them arrived. The moves back are the same, so
  the chain can reach all of them. If more than three boards in a million could not be reached,
  such a sample would have shown one with a probability above 95 %.
- **12x12.** There are no exactly uniform boards of this size to compare with. Ten thousand boards
  that the exact solver finds in a random order, which are not uniform, all led to the diagonal
  board (`reach3`). Chains that start on such boards and chains that start on the diagonal board
  give boards that differ clearly after a 64th of the n<sup>5</sup> proposals, in the number of
  cells that agree with the diagonal board, and no longer after a 32nd, in 20,000 boards of each
  (`diagnostics12`). From a 32nd on, the boards also agree with the diagonal board in a third of
  their cells on average, as uniform boards do.
- **Boards that are hard to leave** (`moves3`). None were seen. In the long run the chain accepts
  5.0 % of its proposals at 9x9 and 3.0 % at 12x12. Of 100,000 uniform boards of 9x9, the one with
  the fewest switch moves has 40 and the one with the fewest trades 54, and each accepts at least
  one proposal in 32. Of 10,000 boards of the chain at 12x12, each accepts at least one in 46.
- **The share of trades** (`shares3`). With one proposal in two a trade, 6x6 needs 345 proposals
  for a distance of 0.001 instead of 370, and the late decays are slower, 341 instead of 309 at
  9x9 and 1,155 instead of 989 at 12x12. With one in sixteen it is the other way round: 505, 287
  and 864. One in four lies between the two and is no sharp optimum.
- **Time** (`speed`). A board of 12x12 takes about 8 ms on one core.

#### What is not known

This is about 12x12 only, because the boards of 6x6 and of 9x9 come from exact methods. At 12x12
the sampler relies on two things about the chain that nothing above proves.

- That the chain reaches every board. No board of 9x9 is cut off by itself, and at most three
  boards of 9x9 in a million are out of reach, at a confidence of 95 %. At 12x12 there is no such
  number, because the boards that were led to the start there are not uniform. The sampler never
  returns a board that the chain cannot reach.
- That nothing decays much more slowly than what was followed. The number of proposals rests on
  tau, and tau is the slowest decay that was found, not the slowest that there is. So the distance
  of the boards of 12x12 from the uniform distribution is not known, and there is nothing to
  compare them with. At 9x9, where there is, the comparison above sees no distance after
  n<sup>5</sup> proposals, and it would miss a few thousandths.

## Reproducibility

The same seed, the same parameters and the same `GENERATOR_VERSION` give the same puzzle on every
platform, natively and in WebAssembly. What a seed means is therefore made of everything that a
puzzle comes out of, in either game: the draws of the full board, the order of the removal, the
tests of the removal, and with them the techniques of the logic solver, their limits and the comfort
condition. For the two-hand boards of 10x10 and 12x12, the draws of the full board are those of the
chain, so the board that it starts from, its moves, the order of its draws and the number of its
proposals must stay as they are. A change that gives one seed another puzzle raises the version. A
difficulty that the table did not list and lists now does not, with one exception: when it is the
last one of a line of the three-hand game, it is the new cap of a request without a difficulty, and
these puzzles change.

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

The program `guchopa-analysis` measures what the generator makes: how often an attempt reaches each
difficulty and the time per puzzle, which are the two numbers of the rule behind the capability
table, the numbers of clues and the attempts of every request, what the comfort condition does, and
what the generator would make with other limits. With `--hands 3` it does so for the three-hand
game. Run it after a change to the removal, to the ladder of the logic solver or to one of its
limits. A line on which the rule and the table disagree is something to report and to decide, not
something to fix in the table on the spot:

```bash
cargo run --release -p guchopa-analysis -- report --times
cargo run --release -p guchopa-analysis -- report yield comfort texture
cargo run --release -p guchopa-analysis -- report --hands 3 --times
```

The example `sampler_stats` measures how the large boards are drawn. Without an argument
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
| `graph3` | Three hands: the boards of 6x6 and the moves between them: which boards the moves reach, and the moves per board. |
| `mixing3` | Three hands: the exact distribution of the chain after t proposals at 6x6, the second eigenvalue, and a check of the computation against the chain itself. |
| `shares3` | Three hands: how fast the chain would be with more or fewer trades. |
| `compare3` | Three hands: boards of the chain at 6x6 against the exact frequencies, for several numbers of proposals, and boards from the squares and from the rows. |
| `count3` | Three hands: how many boards there are at 9x9 and at 12x12, and how many squares a board of 9x9 takes. |
| `compare9` | Three hands: boards of the chain at 9x9 against those of the sampler, which are uniform, for several numbers of proposals. |
| `decay3` | Three hands: how fast a chain forgets an earlier board at every size, and how many proposals are enough for the slowest decay. |
| `stuck3` | Three hands: a search through all boards of 9x9 for one without a move. Only when asked for: it takes a quarter of an hour. |
| `moves3` | Three hands: how many moves random boards of 9x9 and 12x12 have. |
| `reach3` | Three hands: random boards of 9x9 and 12x12 that are led to the start by accepted moves. |
| `diagnostics12` | Three hands: boards of 12x12 from two kinds of first boards against each other. |
| `speed` | Both games: the time of `sample_solution` per board, and the time to count the squares of 9x9. |
