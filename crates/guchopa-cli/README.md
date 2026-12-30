# guchopa-cli

The command-line tool `guchopa`: it generates guchopa logic puzzles, solves them, rates their
difficulty and gives hints.

| Command | What it does |
|---|---|
| `guchopa generate` | Prints a puzzle of either game with exactly one solution, made from a seed. |
| `guchopa solve` | Prints the solution of a puzzle, or the number of its solutions. |
| `guchopa rate` | Prints how hard a puzzle is and which steps solve it. |
| `guchopa hint` | Prints the next step for a board of a puzzle, with its reason. |

```bash
cargo build --release -p guchopa-cli    # builds target/release/guchopa
cargo run -p guchopa-cli -- --help      # or run it through cargo
```

Every command serves both games of guchopa, the one with two hands and the one with three.
`generate` makes a puzzle with three hands when it gets `--hands 3`. A puzzle in the text format
says which game it belongs to, and the other commands read it from there: with three hands it starts
with the line `hands=3`.

## `guchopa generate`

```text
guchopa generate --size <N> [--hands <HANDS>] [--seed <U64>] [--style <STYLE>]
                 [--difficulty <DIFFICULTY>] [--format <FORMAT>]
```

Prints a puzzle with exactly one solution, which the techniques of the logic solver find.

| Option | Values | Meaning |
|---|---|---|
| `--hands` | `2` (default), `3` | The game: rock and paper, or rock, paper and scissors. |
| `--size` | `4`, `6`, `8`, `10`, `12` with two hands; `6`, `9` with three | The number of rows and columns of the board. |
| `--seed` | 0 to 18446744073709551615 | The same seed, game, size, style and difficulty give the same puzzle. Without the option, a seed is taken from the clock and printed to standard error as `seed: <number>`. |
| `--style` | `mixed` (default), `sign-heavy`, `classic` | Which clues the puzzle keeps: given hands and signs, hardly more than one given hand and many signs, or given hands only. |
| `--difficulty` | `easy`, `medium`, `hard`, `expert`, `master` | The rating that the puzzle has: the tier of the hardest technique that it needs, as `guchopa rate` prints it. Without the option, the puzzle has whatever rating it happens to get. |
| `--format` | `text` (default), `json` | How the puzzle is printed. |

Not every difficulty can be had on every board:

| Hands | Size | `mixed` | `sign-heavy` | `classic` |
|---|---|---|---|---|
| 2 | 4 | easy, medium, expert | easy, medium, expert, master | easy |
| 2 | 6 | easy to master | easy to master | easy, medium |
| 2 | 8 | easy to master | easy to master | easy, medium, master |
| 2 | 10, 12 | easy to master | easy to master | easy, medium, hard, master |
| 3 | 6 | easy, medium, hard, master | easy, medium, hard, master | easy |
| 3 | 9 | easy to master | easy to master | easy, hard, master |

A request outside this table fails with a message that lists what is offered for the game.

No difficulty below master asks a player to suppose a hand. An expert puzzle needs a line to be
thought through with more in view than a hard one does: with two hands the four sides of a rectangle
of empty cells, and with three hands a row or column that can still be completed in four to six
ways. In a master puzzle a hand has to be tried and followed until it fails. Nothing limits how often
a puzzle asks for that or how many deductions it takes.

Without `--difficulty`, a puzzle has whatever rating it happens to get, which can be one that its
line of the table does not list. With three hands it is made under the last difficulty of its line,
so a classic puzzle of size 6 is always easy there.

With `--difficulty easy` or `--difficulty medium` the puzzle is made to be comfortable as well: it
opens with at least three cells that can be deduced, and it keeps the clues that give a player
more than one place to look on the way. The README of `guchopa-generator` tells what that means
and what it does not promise. Without the option nothing asks for that, except where a line with
three hands ends at easy, so a puzzle that is rated easy or medium by chance is often not
comfortable.

The text format is the one of `guchopa-core`, where `.` is an empty cell, `R` and `P` are rock and
paper, and `=` and `x` join equal and different hands. The rating of the puzzle is printed to
standard error, as the first line here, so that standard output holds the puzzle alone and can
be piped into the other commands or written to a file:

```text
$ guchopa generate --size 6 --seed 1
difficulty: medium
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
+-------------+
```

The examples of the other commands read this puzzle from the file `puzzle.txt`, written with
`guchopa generate --size 6 --seed 1 > puzzle.txt`. A pipe works as well:
`guchopa generate --size 6 --seed 1 | guchopa rate`.

With three hands the puzzle starts with the line `hands=3`, and `S` stands for scissors. The sign
`=` joins equal hands there, and every other sign points at the loser: `<` and `>` in a row, `^` and
`v` in a column.

```text
$ guchopa generate --hands 3 --size 6 --seed 1
difficulty: master
hands=3
+-------------+
| . .<. .>.<. |
|   =     ^   |
| . . . P . . |
|             |
| . S .<. . . |
|             |
| R . .<. . . |
|   =         |
| . . . . P . |
|         ^ = |
| P . . . . . |
+-------------+
```

With `--format json`, the output is one line with one object:

| Field | Contents |
|---|---|
| `puzzle` | The puzzle: `{ "rules": { "hands": 2 }, "size": 6, "givens": ..., "signs": ... }`, as `guchopa-core` describes it. `hands` is the number of hands in play. |
| `solution` | The rows of the solution, each a list of hands: `0` for rock, `1` for paper and `2` for scissors. |
| `difficulty` | The rating of the puzzle: `"easy"`, `"medium"`, `"hard"`, `"expert"` or `"master"`. |
| `seed` | The seed in decimal digits, as text, because a JSON number cannot hold every seed. |
| `style` | The name of the style. |
| `stats` | `{ "givens": 7, "signs": 2, "attempts": 1 }`: the numbers of given hands and of signs, and how many puzzles were made to get this one. Without a difficulty the first puzzle is taken; with one, puzzles are made until one has that rating. |
| `generatorVersion` | The version of the generator. A seed gives the same puzzle for as long as it stays the same. |

## `guchopa solve`

```text
guchopa solve [--count <LIMIT>] [FILE]
```

Reads a puzzle in the text format from the file, or from standard input when no file is named or
the file is `-`, and prints its solution as a board. Puzzles of both games are solved on every
board size, and the solution of a puzzle with three hands starts with the line `hands=3` as well.

```text
$ guchopa solve puzzle.txt
+-------------+
| R P P R R P |
|             |
| R R P R P P |
|             |
| P P R P R R |
|             |
| R P P R R P |
|             |
| P R R P P R |
|             |
| P R R P P R |
+-------------+
```

A puzzle must have exactly one solution. Otherwise nothing is printed, a message on standard
error says whether the puzzle has no solution or more than one, and the exit status is 1.

With `--count <LIMIT>`, the command prints the number of solutions instead and succeeds whatever
that number is. The search stops at the limit, so a result that equals the limit means "at
least that many":

```text
$ guchopa solve --count 1000 blank-4x4.txt
90
```

## `guchopa rate`

```text
guchopa rate [--steps] [FILE]
```

Reads a puzzle like `solve` does and solves it with the logic solver of `guchopa-solver`, which
uses techniques that a person can follow. It prints the difficulty, which is the tier of the
hardest technique that was needed (`easy`, `medium`, `hard`, `expert` or `master`), the number
of steps, and how many steps each technique made, in the order in which the solver tries the
techniques:

```text
$ guchopa rate puzzle.txt
difficulty: medium
steps: 24
  pair               12
  sandwich            3
  sign                1
  quota-full          6
  equal-pair-capped   1
  last-one            1
```

With `--steps`, a list of the steps follows after an empty line. Each line has the number of the
step, its technique and the cells that the step fills: `r4c3=P` is a paper in row 4, column 3,
counted from 1. A what-if, which tries a hand and follows what it forces to a contradiction,
also shows how many deductions its chain has:

```text
$ cat what-if.txt
+-------------+
| . . . .=. . |
|             |
| . . . .x. . |
|             |
| . . . . . . |
|     =       |
| . .x. R . . |
|   =         |
| . . . . . . |
| =           |
| . . . . . . |
+-------------+
$ guchopa rate --steps what-if.txt | head -n 13
difficulty: master
steps: 30
  pair               14
  sandwich            2
  sign                3
  quota-full          7
  equal-pair-capped   2
  what-if-long        2

  1  what-if-long      r4c5=P  (chain of 6)
  2  what-if-long      r2c3=P  (chain of 15)
  3  equal-pair-capped r3c3=R r4c3=R
  4  pair              r4c2=P
```

A puzzle that the techniques do not solve is `unrated`:

```text
$ cat unrated.txt
+-------------+
| .x. . . . . |
|         x = |
| . . . . . . |
| x           |
| . . . . P . |
|   =         |
| . . . . . . |
|             |
| . . . . . . |
|             |
| .=. .=. . . |
+-------------+
$ guchopa rate --steps unrated.txt
difficulty: unrated
steps: 1 (34 cells left empty)
  what-if-long        1

  1  what-if-long      r4c5=R  (chain of 15)
```

It has one solution, but on the board after this step no technique applies, and no what-if of any
length does. The steps are the ones that the solver found before it stopped, and the command still
succeeds. `generate` never prints such a puzzle. A puzzle without exactly one solution fails as it
does for `solve`.

The three-hand game has techniques of its own, which the README of
[`guchopa-solver`](../guchopa-solver) describes. A step of that game can rule a hand out in a cell
without filling it. In the list, `r2c5!=R` says that the cell in row 2, column 5 cannot be rock,
while `r2c5=P` puts a paper there. A what-if of this game always rules a hand out, the one that it
tries:

```text
$ cat three.txt
hands=3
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
+-------------+
$ guchopa rate --steps three.txt | head -n 14
difficulty: master
steps: 42
  sign                 9
  last-hand           17
  last-place           1
  linked-last-hand     3
  line-count           2
  what-if-short        1
  what-if-long         9

  1  line-count         r2c5!=R
  2  line-count         r2c5=P
  3  what-if-long       r4c5!=S  (chain of 5)
  4  what-if-long       r6c3!=P  (chain of 9)
```

## `guchopa hint`

```text
guchopa hint [--board <FILE>] [--notes <FILE>] [--format <FORMAT>] [FILE]
```

Reads a puzzle like `solve` does and prints the hint for a board of that puzzle: the step that
the logic solver takes first there.

| Option | Values | Meaning |
|---|---|---|
| `--board` | a file, or `-` for standard input | The board of the player in the text format: the given hands of the puzzle together with the entries. Only its hands are read, so the signs may be left out, and the output of `guchopa solve` is a board. With three hands it starts with the line `hands=3`, like the puzzle. Without the option, the board holds the givens alone. |
| `--notes` | a file, or `-` for standard input | With three hands: the hands that the player still holds possible in the empty cells, as described [below](#notes-with-three-hands). |
| `--format` | `text` (default), `json` | How the hint is printed. |

Only one of the puzzle, the board and the notes can come from standard input.

```text
$ guchopa hint puzzle.txt
pair (easy)
In row 4, the cells in columns 4 and 5 both hold rock. A third rock next to them would make three in a row.
So in row 4, columns 3 and 6 are paper.
```

The first line names the technique and its tier, the lines after it tell what the step rests on and
what follows; [The techniques](../../docs/techniques.md) explains those of both games, each with an
example. Rows and columns are counted from 1. A what-if is told round by round and deduction
by deduction. A deduction is one use of a technique, told once with all the cells that it fills, and
the chain is as long as it has deductions. The deductions of a round follow from the assumed hand
and from the rounds before it, so within a round none relies on another. Each of them speaks of the
board before the round, where a cell that the one above it fills is still empty; the heading of a
round with several of them says that they are made at the same time. Where the chain ends with two
hands for one cell, neither hand is told as a fact: the last statement gives both with what each
rests on.

```text
$ guchopa hint what-if.txt
what-if-long (master), a chain of 6 deductions
Suppose row 4, column 5 holds rock. That forces:
  - In row 4, columns 1 and 3 are paper and column 2 is rock: row 4 needs exactly one more rock; its other empty cells will be paper. The rock cannot go into column 1: that would break the x sign between columns 2 and 3. It cannot go into column 3: columns 3 to 5 would then hold rock three times in a row. It cannot go into column 6: columns 1 to 3 would then hold paper three times in a row. That leaves column 2 for it.
Which in turn forces at the same time:
  - Row 5, column 2 is rock: in column 2, an = sign joins the cells in rows 4 and 5: they hold the same hand. The cell in row 4 holds rock.
  - Row 3, column 3 is paper: in column 3, an = sign joins the cells in rows 3 and 4: they hold the same hand. The cell in row 4 holds paper.
  - Row 5, column 1 is rock: in column 1, an = sign joins the empty cells in rows 5 and 6: they hold the same hand. Next to them, the cell in row 4 holds paper, so paper in both would make three in a row. The cell in row 6 takes rock as well, but the chain does not need it.
Now row 5, column 3 would have to be paper and rock at once:
  - paper, because in row 5, the cells in columns 1 and 2 both hold rock. A third rock next to them would make three in a row.
  - rock, because in column 3, the cells in rows 3 and 4 both hold paper. A third paper next to them would make three in a row.
So row 4, column 5 cannot hold rock: it is paper.
```

A move of a chain is told with what that move itself rests on. Where a row or column lacks
one hand and the chain fills a cell that cannot take it, the text names what stops the hand in
that cell and says nothing about the other cells: the hand in that cell follows from this
alone. Only where the chain fills every empty cell of the line in this way, so that the text
has told what stops the hand in each of them, does it add that no cell is left and the line
cannot be completed.

Where a move rests on an `=` pair, its reason speaks of both cells. If the chain fills only one of
them, the text adds that the other one takes the same hand and that the chain does not need it.

A `line-enumeration` lists every way to complete its row or column, of which there are at most
three, and names what rules all other ways out: how many cells each hand still needs there,
the signs at its empty cells and the rule against three equal hands in a row. It does not go
through the other ways one by one; that check is left to the reader.

```text
$ cat hard.txt
+-------------+
| . . . . . . |
|       =     |
| . . . . . . |
|             |
| .=. . . . . |
|             |
| . . R P . . |
|             |
| . . .=. . . |
|   =         |
| . . . .x. . |
+-------------+
$ guchopa hint hard.txt
line-enumeration (hard)
Column 4 can be completed in 2 ways, from top to bottom: R R P P R P and P P R P R R. These are all the ways to fill the column without breaking a rule: the column needs 3 more rock and 2 more paper, an = sign joins the cells in rows 1 and 2, and no three equal hands may stand in a row. A cell that holds the same hand in all of them is certain.
So row 5, column 4 is rock.
```

A `rectangle` names two empty cells of a line and says that they hold the same hand or different
hands. The other three sides of the rectangle, each on a line of its own, are what shows it: a sign
between the two cells of a side, three in a row that would come about, the count of the line, or
every way to complete the line. Then the text lists the ways to complete the line that are left:

```text
$ cat corners.txt
+---------+
| . . . R |
|         |
| R . . . |
|   =     |
| . . .x. |
|         |
| .=. . . |
+---------+
$ guchopa hint corners.txt
rectangle (expert)
In column 1, the empty cells in rows 3 and 4 hold the same hand. With two empty cells of column 2 they are the corners of a rectangle, and its other three sides show this:
  - In row 3, the cells in columns 1 and 2 hold different hands: an x sign joins the empty cells in columns 3 and 4, which take one rock and one paper. The row needs one more of each for its other two empty cells.
  - In column 2, the cells in rows 3 and 4 hold different hands: an = sign joins the empty cells in rows 2 and 3, and with their hand in row 4 as well, rows 2 to 4 would hold it three times in a row.
  - In row 4, the cells in columns 2 and 1 hold the same hand: an = sign joins them.
The hand changes along two of the three sides, and the second change undoes the first, so the two cells of column 1 hold the same hand.
That leaves one way to complete column 1, from top to bottom: R R P P. Every other way to fill the column gives the two cells different hands or breaks a rule: the column needs 1 more rock and 2 more paper, and no three equal hands may stand in a row.
So in column 1, row 1 is rock and rows 3 and 4 are paper.
```

A player who only follows the hints meets no step that is harder than what `rate` prints. After
right entries of their own the board is another one than the solver goes through. No hint of a
higher tier than the rating is known there for a puzzle that is rated easy, medium, hard or expert.
Nothing is rated above master, but a hint on a master puzzle can then have a longer chain than any
that `rate --steps` lists for it.

### Hints with three hands

A cell of the three-hand game that does not hold one hand still has two left, so its hints tell what
cells cannot hold and why. Where the reason looks through signs, the hand is tried in the cell and
followed from sign to sign, to the cell where the hand that a sign asks for is stopped:

```text
$ cat signs.txt
hands=3
+-------------+
| . R . . . . |
|   v     ^ ^ |
| . S .>. . . |
|             |
| . S>P .<. . |
|             |
| . P . .=. . |
|     v v     |
| S>P . . . . |
|   v   v     |
| R=R . . . . |
+-------------+
$ guchopa hint signs.txt
chained-last-hand (hard)
Row 4, column 4 cannot be paper: if it were, the = sign to row 4, column 5 would ask for paper there as well; but row 4 has no room for two more: it holds paper in 1 cell and may hold it in 2. It cannot be scissors: if it were, the v sign to row 5, column 4 would ask for paper there, which loses to scissors; then the v sign to row 6, column 4 would ask for rock there, which loses to paper; but row 6 already holds rock in 2 cells, as many as a row may hold. That leaves rock.
So row 4, column 4 is rock.
```

A sign is called by the mark that the text format draws for it. `=` ties two cells, and the others
are open towards the winner: `>` and `<` between two cells of a row, `v` for an upper cell that wins
and `^` for a lower one. `x` only says that two hands differ.

The steps of a whole row or column look at the cells that signs tie together, because the hand of
one decides those of the others. A `line-count` names these groups with the ways to fill them and
what is out from the start, and then counts: a way is impossible when the line would get the hand
too often, whatever the other cells hold, or not often enough. A `hand-fit` lists choices of cells
for one hand instead, at most three. The hand has to go into the cells of one of them: every other
choice needs a hand in a cell that cannot hold it, or makes three in a row. A way that goes with
none of the listed choices is impossible. The step looks at nothing else, so one of the choices may
still be impossible for another reason; the text names those that an `x` sign forbids. A `line-fit`
lists every way to complete the line, like a `line-enumeration` of the two-hand game, after the
hands that are out there. It has three ways at most, and a `long-line-fit`, which is told in the
same words, has four to six. The letters `R`, `P` and `S` stand for the hands of neighbouring cells,
from left to right or from top to bottom:

```text
$ guchopa hint three.txt
line-count (hard)
Column 5 holds rock in 1 cell and needs it in 1 more. Signs tie the empty cells in rows 3 to 5 together: from top to bottom they are R P S, P S R or S R P. With rock in row 2, the column would get rock in at least 2 more cells, 1 there and 1 in rows 3 to 5, but it needs only 1.
So row 2, column 5 cannot be rock.
In the notes, write PS (paper or scissors) for row 2, column 5.
```

A what-if is told round by round, as in the two-hand game. Each of its deductions is one of the
steps with a sign, with the last hand of a cell or with the last places in a line, and rests on what
the rounds before it have filled as well; none of them looks through more than one sign. There are
two more ways for a chain to end: a cell that can hold none of the three hands, and a row or column
that has fewer cells left for a hand than it needs. Both are told with the reason for everything
that is out. Such an end does not stand on the board, and somebody has to see that nothing is left,
so it counts as a deduction of the chain:

```text
$ cat long.txt
hands=3
+-------------+
| .>. . . . . |
|             |
| . . R .=. . |
|     ^ v     |
| . . P . .>. |
|           v |
| . . . . .>. |
|         ^   |
| . . P . . . |
|   v     v   |
| S . . R . . |
+-------------+
$ guchopa hint long.txt
what-if-long (master), a chain of 5 deductions
Suppose row 4, column 5 holds rock. That forces at the same time:
  - Row 4, column 6 is scissors: in row 4, a > sign joins the cells in columns 5 and 6: the one in column 5 wins. The cell in column 5 holds rock, and rock beats scissors.
  - Row 5, column 5 is paper: in column 5, a ^ sign joins the cells in rows 4 and 5: the one in row 5 wins. The cell in row 4 holds rock, and paper beats rock.
Which in turn forces:
  - Row 3, column 6 is rock: in column 6, a v sign joins the cells in rows 3 and 4: the one in row 3 wins. The cell in row 4 holds scissors, and rock beats scissors.
Which in turn forces:
  - Row 3, column 5 is paper: in row 3, a > sign joins the cells in columns 5 and 6: the one in column 5 wins. The cell in column 6 holds rock, and paper beats rock.
Now no hand is left for row 2, column 4. It cannot be rock: if it were, the = sign to row 2, column 5 would ask for rock there as well; but row 2 has no room for two more: it holds rock in 1 cell and may hold it in 2. It cannot be paper: if it were, the = sign to row 2, column 5 would ask for paper there as well; but column 5 already holds paper in 2 cells, as many as a column may hold. It cannot be scissors: if it were, the v sign to row 3, column 4 would ask for paper there, which loses to scissors; but row 3 already holds paper in 2 cells, as many as a row may hold.
So row 4, column 5 cannot hold rock.
In the notes, write PS (paper or scissors) for row 4, column 5.
```

Where the assumed hand alone brings about such an end, the chain has one deduction and no round.

### Notes with three hands

A step of the three-hand game can rule a hand out in a cell without filling it. The board does not
show whether the player knows that already, so the hint ends with what to write down, and the notes
of the player tell the next hint about it. Without them the same hint comes again.

```text
$ guchopa hint three.txt | tail -n 2
So row 2, column 5 cannot be rock.
In the notes, write PS (paper or scissors) for row 2, column 5.
$ cat notes.txt
. . . . . .
. . . . PS .
. . . . . .
. . . . . .
. . . . . .
. . . . . .
$ guchopa hint --notes notes.txt three.txt | tail -n 1
So row 2, column 5 is paper.
```

The file has a line for every row of the board and in it a token for every cell, with blanks between
them: `.` for a cell without a note, or else the letters of the hands that are still possible there,
in any order. What stands for a filled cell is not looked at, so the old note may stay. A wrong
number of rows or tokens, another letter or a hand twice in a token is an error that names the line
and the token.

Nothing is concluded from a note, and a note is never counted as a mistake. It only tells which of
the solver's own steps the player has made. A step that does nothing but rule hands out is not given
again when the notes show all of it, and later hints can rest on it. Every other step is told as a
whole: where the notes show only a part of it, the hint can rule out the hands of that part once
more. Somebody who starts at the givens, makes every step and writes down what the hints say goes
the way that `guchopa rate --steps` lists. With entries of one's own in between, and on an unrated
puzzle, it can be otherwise: a hint can then rule a hand out by a step that the solver comes to
neither on its way from the givens nor on a later board. The note of it is not read then, and a
later hint can be harder than the notes would allow.

An entry of one's own can also leave the solver without a step on a board of a puzzle that it
solves. The hint can then be one of last resort: it rules a hand out that the board and the notes
rule out already, though only by a look through a sign at an empty neighbour. It is told as a
what-if like any other, and its note counts like those of the solver's own steps.

In the two-hand game a hand that is ruled out fills the cell with the other one. The option is
accepted there as well, but the file is not read.

### Other hints

There are three other hints, each one line:

| Hint | Text | When |
|---|---|---|
| mistakes | `2 entries are wrong: row 1, column 2; row 6, column 1.` | Entries of the board differ from the solution. They are listed and no step is looked for. |
| solved | `The board is solved.` | The board is full and right. |
| stuck | `No technique finds a step on this board.` | No technique applies, no what-if of any length does, and there is no hint of last resort. This comes up on an unrated puzzle. With three hands it can also come up on a rated one, after right entries of the player and where the notes lack what earlier hints would have ruled out. |

All of them are answers, and the command succeeds. It fails for a puzzle without exactly one
solution, for a board that does not belong to the puzzle, which is one of another size or one that
does not hold every given hand, and for notes that do not fit the board.

With `--format json`, the output is one line with the hint in the shape that a web page reads, as
`guchopa-solver` describes it. Rows and columns are counted from 0 there:

```text
$ guchopa hint --format json puzzle.txt
{"kind":"step","step":{"technique":"pair","actions":[{"kind":"place","cell":{"row":3,"col":2},"hand":1},{"kind":"place","cell":{"row":3,"col":5},"hand":1}],"reason":{"kind":"pair","line":{"row":3},"cells":[{"row":3,"col":3},{"row":3,"col":4}],"hand":0}}}
```

## Exit status

| Status | Meaning |
|---|---|
| 0 | Success. |
| 1 | The command failed: a size, a style or a difficulty that is not offered, a difficulty that no attempt reached, a file that cannot be read, a text that is not a puzzle (reported with its line and column), a puzzle without exactly one solution, a board that does not belong to the puzzle, or notes that do not fit the board. The message on standard error starts with `guchopa:`. |
| 2 | The command line is malformed. |
