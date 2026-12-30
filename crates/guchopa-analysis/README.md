# guchopa-analysis

The measurements behind the difficulty tiers of guchopa logic puzzles: how often the generator
reaches each difficulty, what the techniques of the logic solver do in its puzzles, how long the
chains of a what-if are, and what the comfort condition is worth. The program is made for the
development of the generator and the solver. Nothing depends on it, and it changes nothing about
the puzzles. It measures the two-hand game and, with `--hands 3`, the
[three-hand game](#three-hands).

| Command | What it does |
|---|---|
| `guchopa-analysis report` | Prints the measurements as tables in Markdown, or puts them into a document. |
| `guchopa-analysis puzzle` | Prints the measurements of one puzzle, with the chains of its what-if steps. |

```bash
cargo run --release -p guchopa-analysis -- report --quick     # every table on a handful of puzzles
cargo run --release -p guchopa-analysis -- report             # the tables that no machine changes
cargo run --release -p guchopa-analysis -- report --times     # the same and the times
cargo run --release -p guchopa-analysis -- report --hands 3 --times     # the three-hand game
```

Run it in release mode after a change to the removal of the generator, to a technique or to a
limit of the logic solver.

## `guchopa-analysis report`

```text
guchopa-analysis report [PART]... [--hands <2|3>] [--times] [--write <FILE>] [--quick]
                        [--threads <N>] [--sizes <N,...>] [--styles <STYLE,...>]
                        [--first-seed <U64>]
                        [--minimal <N,...>] [--attempts <N,...>] [--puzzles <N,...>]
                        [--played <N,...>] [--orders <N>] [--timed <N,...>]
```

| Part | What it shows |
|---|---|
| `ladder` | The techniques with their tiers, whether a what-if follows them, and the limits of the solver. |
| `minimal` | How the solver rates puzzles that the removal made for a single solution and nothing else, unrated ones included. |
| `limits` | The same ratings with one limit of the solver changed at a time, which for a what-if is one on its length, and the lengths of the chains in these puzzles. The attempts for expert puzzles with other limits on the ways to fill a line that a step lists. The attempts for master puzzles with a limit on the number or on the length of the what-ifs, next to those of the generator, which has neither. |
| `yield` | For every size, style and difficulty the share of the attempts that reach the difficulty, next to the capability table, and the number of attempts of `generate`. |
| `techniques` | The steps of every technique in the puzzles of every difficulty. |
| `what-if` | The what-if steps in the puzzles that were made under the cap `master`: how long their chains are, how many a puzzle needs, how many of them stand on a board where a single line decides a cell but has too many completions to list, how many cells a chain fills, and the techniques of the deductions. Lengths and numbers have a column for each of a few groups. |
| `comfort` | The easy and the medium puzzles with the comfort condition and without it: what it costs, how often a random order of play still meets a board with a single place to look, and how many of the easy and the medium puzzles that were made without a difficulty are not comfortable. |
| `texture` | Clues, steps and places to look on the way of the solver, for every request. |
| `hints` | Three hands only: games with hints alone, once with the hints of the solver, which read the notes, and once with hints that start from the filled cells, and [games with entries of the player](#games-with-hints). |
| `times` | The times, and the whole rule of the capability table, which asks for one. |

Without a part, the report has all that the game has but `times`, which `--times` adds. It is about
the two-hand game unless it is asked for the other one with `--hands 3`. For that game some parts
have more tables, which [a section below](#three-hands) lists.

**The report is reproducible.** The same arguments give the same bytes on every machine and with
any number of threads: a puzzle depends on its seed alone, and the results are put back into the
order of the seeds before anything is counted. The exception is the part `times`, which stands
at the end, says so itself, and is only there when it is asked for. The report starts with the
command that prints it again. How long each sample took goes to standard error.

**In a document.** `--write` puts the report into a document instead of printing it, between
two lines that have to be there once each. Every game has its own:

```text
<!-- guchopa-analysis report: begin -->
<!-- guchopa-analysis report: end -->

<!-- guchopa-analysis report --hands 3: begin -->
<!-- guchopa-analysis report --hands 3: end -->
```

Whatever stands between the two lines of the game is replaced, and the rest of the document stays as
it is, with the part of the other game:

```bash
cargo run --release -p guchopa-analysis -- report --times --write docs/logic-solver-analysis.md
```

[`docs/logic-solver-analysis.md`](../../docs/logic-solver-analysis.md) is that document: the record
of the calibration, with the report on each game in the middle of its part. A test refuses it when
its tables are those of another version of the generator or of another ladder. The samples behind
the two parts are larger than the usual ones on the large boards: those that the next paragraphs
name, and for three hands those of [the section on that game](#three-hands).

**The pages for players** are held to the engine by the same tests:
[How to play](../../docs/rules.md) and [The techniques](../../docs/techniques.md). Every board there
is solved by trying every hand. The steps and the chain below a board are those that the solver takes
there, and the table of the puzzles that there are is the capability table of the generator.

**What is covered.** The sizes are those of the capability table of the generator, so a size that
the generator offers later is in the tables without a change here. `--sizes` takes any size of
which full boards can be drawn, also one that is not offered: the parts `minimal`, `limits`,
`yield` and `times` measure it as well, which is what a decision about the table needs, and the
parts about the puzzles of `generate` leave it out.

**How much.** Every table says how many puzzles it is about and at which seed they start, which
is 0 unless `--first-seed` says otherwise. The work for a puzzle grows fast with the board, so a
number of puzzles is a list of up to three: for the boards up to 6x6, for 8x8 and for larger
ones. The last number of a shorter list holds for the rest.

| Option | Counts | Default | With `--quick` |
|---|---|---|---|
| `--minimal` | puzzles for every size and style | `3000,1000,100` | `6,1` |
| `--attempts` | attempts for every size, style and difficulty | `5000,1000,300` | `6,1` |
| `--puzzles` | puzzles for every request that is offered | `1000,300,100` | `3,1` |
| `--played` | puzzles that are played in random orders, with comfort and as many without, for every size, style and difficulty | `500,300,50` | `3,1` |
| `--orders` | orders of play for each of them | `20` | `2` |
| `--timed` | seeds that are timed for every line, on one thread and twice each | `200,100,20` | `2,1` |

With the defaults the report takes about 35 minutes of processor time, which the threads share: on
four cores it was there after about nine minutes. The times are taken on one thread after that and
add about three and a half. The quick report takes a few seconds.

The default samples of 10x10 and 12x12 are small: a share of 100 puzzles can be five points off.
This is the report with samples in which it is good to between one and three points, those of the
record:

```bash
cargo run --release -p guchopa-analysis -- report --times \
    --minimal 3000,1000 --attempts 5000,1000,3000 --puzzles 1000,300 --played 500,300 \
    --timed 200,100
```

On four cores that nothing else used, it was there after 32 minutes in one run and after 42 in
another.

### Three hands

With `--hands 3` the report is about the three-hand game. It has every part of the two-hand report,
in the terms of this game: the length of a what-if counts one more for some of its ends, and a step
can rule a hand out in place of filling a cell.

These tables are there for this game alone:

| Part | What it adds |
|---|---|
| `limits` | The limits `max_fits` and `max_long_completions`. The attempts for hard puzzles with other limits on the lists of a step, and with the shares of the techniques that look at a whole line. |
| `techniques` | What would move in the easy and the hard puzzles if a technique stood on another rung of the ladder: a `last-place` that fills several cells, a medium tier that looks through more than one sign, and a `line-count` that only fills cells. |
| `what-if` | What the what-ifs end in. |
| `comfort` | The hard puzzles, which the generator does not ask for comfort, as they are and with that condition, and the share of all boards that leave a single place to look. |
| `texture` | The number of steps that fill no cell. |
| `hints` | The whole part. |

The sizes are 6 and 9 unless `--sizes` names others, and 12 can be measured too. At 9x9 the defaults
are the numbers for the larger boards in the table above, which are small. This is the report with
samples in which a share is good to a point or two, those of the record:

```bash
cargo run --release -p guchopa-analysis -- report --hands 3 --times \
    --minimal 3000 --attempts 5000,1000,3000 --puzzles 1000 --played 500 --timed 200,100
```

With the defaults the report takes about 23 minutes of processor time, which the threads share: on
four cores it was there after about six minutes, and the times, which are taken on one thread, add
one. With these samples it was there after 21 to 27 minutes in three runs, the times included.

#### Games with hints

The part `hints` plays the puzzles that were asked for as hard, expert or master. A game starts at
the givens and goes on until the board is full or there is no hint for it. The player does what
every hint says and writes down in the notes what it rules out.

The first table is about games with hints alone. One game on each puzzle takes the hints of the
solver, `LogicSolver::hint`. The columns under *Notes* tell how many of these games go through the
steps of the rating one by one and how many have a hint of a higher tier than the rating. A second
game takes other hints, which know nothing but the filled cells and only leave out a step that the
notes show already. They take no
[look of last resort](../guchopa-solver/README.md#a-hint-of-last-resort-with-three-hands), so the
game ends where the solver has no step from the filled cells alone. The columns under *Cells* tell
the same of these games, and *Cells: stuck* counts those that end on a board without such a hint.
There is no such column for the hints of the solver: the program stops with an error if a game with
them alone ends so.

The second table is about games on the expert and the master puzzles in which the player, on a share
of the turns, fills an empty cell rightly without a hint. The hints are those of the solver. *Above*
counts the games with a hint of a higher tier than the rating, *Last resort* those with a
[hint of last resort](../guchopa-solver/README.md#a-hint-of-last-resort-with-three-hands), and
*Stuck* those that end on a board without a hint. `--played` says how many puzzles of a line are
played like this, which are never more than there are in the first table, and `--orders` how often
each of them is for every share.

## `guchopa-analysis puzzle`

```text
guchopa-analysis puzzle [FILE]
```

Reads a puzzle in the text format of `guchopa-core` from a file, or from standard input, and
prints what the report averages over many puzzles for this one: the line of the table on
texture, the steps of every technique, and every what-if step with its chain, one deduction on a
line. It takes puzzles of both games. The puzzle has to have exactly one solution. In the chains,
`r3c5=P` is a paper in the third row and the fifth column, and `r3c5!=P` says that there is none.

This puzzle comes from
`guchopa generate --size 6 --seed 3 --difficulty master`:

```text
+-------------+
| . . . . . . |
|   =       x |
| . .x. . . . |
|           x |
| . . P . R . |
|   =   x     |
| . . . . . . |
|             |
| . .=. . R . |
|             |
| . . . .=. . |
+-------------+
```

and `guchopa-analysis puzzle` says about it:

```text
| Size | Rating | Givens | Signs | Steps | Of the tier | Width: givens | All boards | Smallest | Single places |
| ---- | ------ | -----: | ----: | ----: | ----------: | ------------: | ---------: | -------: | ------------: |
| 6x6  | master |      3 |     8 |    28 |           1 |             2 |       3.19 |        0 |             4 |

| Technique           | Tier   | Steps |
| ------------------- | ------ | ----: |
| `pair`              | easy   |     7 |
| `sandwich`          | easy   |     3 |
| `sign`              | easy   |     6 |
| `quota-full`        | easy   |     7 |
| `equal-pair-capped` | medium |     2 |
| `balanced-block`    | hard   |     1 |
| `rectangle`         | expert |     1 |
| `what-if-short`     | master |     1 |

Step 4 is a `what-if-short`: r3c6=R fails after 3 deductions in 2 rounds, so r3c6=P.

- round 1, `last-one`: r3c2=R r3c4=P
- round 2, `sign`: r4c2=R
- round 2, `sign`: r4c4=R
- contradiction: rock three times in a row in row 4, from column 2 to column 4
```

With three hands a what-if rules the assumed hand out. One that ends in a cell without a hand, or in
a line without enough places for one, has a length of one more than its deductions. This puzzle needs
one of each kind:

```text
hands=3
+-------------+
| P . . . S P |
|             |
| P . R . . . |
|   = =       |
| . . . . . . |
| v       =   |
| . . . . . . |
|             |
| . .<. . . . |
|       =     |
| . . . . S . |
+-------------+
```

```text
Step 12 is a `what-if-short`: r2c6=P fails after 2 deductions in 1 round, so r2c6!=P. What it ends in counts one more: the length is 3.

- round 1, `last-hand`: r2c4=S
- round 1, `linked-last-place`: r3c4=P
- contradiction: no hand is left for a cell: r5c4!=R r5c4!=P r5c4!=S

Step 14 is a `what-if-short`: r3c2=P fails after 2 deductions in 1 round, so r3c2!=P. What it ends in counts one more: the length is 3.

- round 1, `sign`: r2c2=P
- round 1, `last-place`: r3c4=S r3c6=S
- contradiction: row 5 holds scissors 0 times and has too few places for more: r5c2!=S r5c3!=S r5c4!=S r5c6!=S
```

## What the words mean

- An *attempt* is one round of the generator: a full board, and the removal of its clues under the
  difficulty that was asked for as the *cap*. It *reaches* the difficulty when the solver rates
  the puzzle with it. `generate` makes attempts until one does.
- An *instance* is one place on a board where a technique applies, with all the cells that it fills
  or, with three hands, in which it rules a hand out: what a player sees as one deduction. The
  what-ifs and the `rectangle` are not among them, because the solver asks for one only where
  nothing else applies.
- The *width* of a board is the number of cells to which at least one instance does something. A
  board with two or more empty cells leaves a *single place to look* when all of its instances do
  something to the same cells.
- The *length* of a chain is the number of its deductions. A deduction counts once, however many
  cells it fills. With three hands a chain that ends in a cell without a hand, or in a line without
  enough places for one, is one longer.

## The rule of the capability table

The generator lists a difficulty for a size and a style when at least 5 % of the attempts reach it
and a puzzle takes at most 400 ms on average, which is less than a second in a browser on the same
machine. The rule is the same in both games. The time depends on the machine, so the limit has a
margin around it:

| A puzzle takes | The difficulty is listed |
|---|---|
| less than 320 ms | from 5 % of the attempts on |
| 320 to 480 ms | from 10 % of the attempts on |
| more than 480 ms | never |

The part `yield` shows the first half of the rule and the part `times` both. A small sample cannot
decide on a share close to the limit: from 4 to 6 %, the rule asks for 3,000 attempts or more. One
share in the tables of the record is so close to the limit, that of the expert puzzles of 6x6 with
many signs in the three-hand game: 4.2 % of 5,000 attempts, which is too few for the list.

For each game, a test holds the table to the first half, which does not depend on the machine, and
names what is left out for its time alone, which is nothing so far. The two tests are slow, so they
only run when they are asked for:

```bash
cargo test --release -p guchopa-analysis -- --include-ignored
```

A line on which the rule and the table disagree is something to report and to decide, not
something to change in the table on the spot. The record of the calibration gives the reasons for
the rule, for [two hands](../../docs/logic-solver-analysis.md#the-rule-of-the-capability-table) and
for [three](../../docs/logic-solver-analysis.md#the-rule-with-three-hands).

## How the comfort condition is measured

The removal of the generator asks for comfort under the caps `easy` and `medium` and has no switch
to turn that off. The puzzles without it come from a removal of this crate, which makes the same
tests but this one, on the same boards and with the same random numbers. It takes what it asks for
as an argument: the limits of the solver, how many what-ifs a puzzle may need, and comfort or none.
So the hard puzzles of the three-hand game with comfort come from it as well, and so do the attempts
with other limits in the part `limits`. The tests compare it with the removal of the generator, in
both games: when it asks for the same, which is any number of what-ifs of any length, the two give
the same puzzles under every cap.
