# The techniques

These are the fourteen ways of reasoning that guchopa puzzles are made for, from the simplest to
the longest. The hints of the game use them under the same names, and the difficulty of a puzzle is
that of the hardest one it needs. If you do not know the rules yet, start with
[How to play](rules.md).

## How to read this page

- `R` is a rock, `P` is a paper and a dot is an empty cell. `=` joins two equal hands and `x`
  joins two different ones. (The app draws the `x` as `×`.)
- Rows are counted from the top and columns from the left. `r1c4=P` is a paper in row 1,
  column 4.
- **Every example stands for its mirror images as well.** What is said about a row holds for a
  column. What is said about rocks holds for papers, if you swap the two everywhere. Left and right
  can be swapped, too.
- *Three in a row* means three equal hands next to each other, in a row or in a column.
- A row of a 4x4 board may hold each hand twice, one of a 6x6 board three times and one of an 8x8
  board four times. A row is *full* of a hand when it holds it that often.

Every example is a board with a step below it. It is the first step that the solver, the program
behind the hints, takes there. Most of these boards are almost empty, so that nothing distracts
from the cells that matter; they are not whole puzzles. The name in brackets behind each title is
the one that the command-line tool prints. A hint, from the tool or in the app, needs a puzzle with
exactly one solution. Of these boards only the two in the last section are such puzzles, so the tool
gives a hint for them and refuses the others.

The solver always takes the first technique of this list that works anywhere on the board. You can
use them in any order.

## Easy

### 1. Pair (`pair`)

Two equal hands stand side by side. A third one next to them would make three in a row. So the
cells at both ends of the pair take the other hand.

```text
+-------------+
| . R R . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
pair: r1c1=P r1c4=P
```

The rocks are in columns 2 and 3 of row 1. A rock in column 1 or in column 4 would be the third.
Both cells are paper.

### 2. Sandwich (`sandwich`)

Two equal hands have exactly one empty cell between them. The same hand in the middle would make
three in a row. So the middle takes the other hand.

```text
+-------------+
| . . . . . . |
|             |
| . P . . . . |
|             |
| . . . . . . |
|             |
| . P . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
sandwich: r3c2=R
```

In column 2, rows 2 and 4 hold paper. A paper in row 3 would join them to three. The cell is a
rock.

### 3. Sign (`sign`)

One end of a sign is filled. Then you know the other end: the same hand beside an `=`, the other
hand beside an `x`.

```text
+---------+
| R=. . . |
|         |
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
sign: r1c2=R
```

The `=` joins columns 1 and 2 of row 1. Column 1 holds a rock, so column 2 holds a rock.

```text
+---------+
| . . . . |
|         |
| . . P . |
|     x   |
| . . . . |
|         |
| . . . . |
+---------+
sign: r3c3=R
```

The `x` joins rows 2 and 3 of column 3. Row 2 holds a paper, so row 3 holds a rock.

### 4. Full count (`quota-full`)

A row holds all the rocks it may hold. All its other cells are paper.

```text
+---------+
| R . . R |
|         |
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
quota-full: r1c2=P r1c3=P
```

Row 1 has a rock in column 1 and one in column 4. Two are all that a row of four may hold. The
cells in columns 2 and 3 are paper.

## Medium

Now you count, or you look at two empty cells at once.

### 5. Blocked = pair (`equal-pair-capped`)

An `=` joins two empty cells, and the cell next to them holds a hand. You do not know yet what the
two are, but they are the same. If they were both the hand next to them, that would make three in
a row. So both take the other hand.

```text
+-------------+
| . . .=. P . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
equal-pair-capped: r1c3=R r1c4=R
```

The `=` joins columns 3 and 4 of row 1, and column 5 holds a paper. Paper in columns 3 and 4 would
make three papers in a row, from column 3 to column 5. Both cells are rocks.

### 6. No room for an = pair (`equal-pair-quota`)

An `=` joins two empty cells, and the row has room for only one more rock. The two cells are
equal, so they would need room for two. They are both paper.

```text
+---------+
| R . .=. |
|         |
| . . . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
equal-pair-quota: r1c3=P r1c4=P
```

Row 1 may hold two rocks and has one, in column 1. The `=` joins columns 3 and 4. Two rocks there
would make three in the row. Both cells are paper.

### 7. Counting x pairs (`cross-pair-count`)

An `x` joins two empty cells. You do not know which is which, but exactly one of them is a rock.
So you can count the pair as one rock. When the rocks on the board and the pairs together are all
the rocks that the row may hold, every other empty cell is paper. Two pairs that you count must
not share a cell.

```text
+-------------+
| .x. .x. . P |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
cross-pair-count: r1c5=R
```

Count the papers of row 1. Columns 1 and 2 hold one, columns 3 and 4 hold one, and column 6 is
one. That makes three, as many as the row may hold. The cell in column 5 is a rock.

### 8. Last one (`last-one`)

A row needs just one more rock. Try it in every empty cell in turn. All the other empty cells
would then be paper. Where that makes three in a row or breaks a sign, the rock cannot go, and
the cell is paper. If only one cell is left where it can go, the rock is there.

```text
+-------------+
| R . . P . R |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
last-one: r1c2=P r1c3=R r1c5=P
```

Row 1 has two of its three rocks, in columns 1 and 6, and three empty cells.

- The last rock in column 2: columns 3, 4 and 5 would be paper, three in a row. It cannot go
  there.
- In column 5: columns 2, 3 and 4 would be paper. It cannot go there either.
- Only column 3 is left. It is the rock, and columns 2 and 5 are paper.

If more than one cell is left, you do not know yet where the rock goes. The cells where it cannot
go are paper all the same.

### 9. Last two (`last-pair`)

This is the same idea with a pair. A row needs exactly two more rocks, and an `=` joins two empty
cells. Try both rocks in this pair. All the other empty cells would then be paper. If that makes
three in a row or breaks a sign, the pair is not rock, so both of its cells are paper.

```text
+-------------+
| .=. . . P R |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
last-pair: r1c1=P r1c2=P
```

Row 1 has one rock, in column 6, and needs two more. The `=` joins columns 1 and 2. If both were
rocks, columns 3 and 4 would be paper, and with the paper in column 5 that makes three in a row.
So columns 1 and 2 are paper.

## Hard

Now you look at a whole row or column at once. All that you need still stands in this one row or
column.

### 10. Counting groups (`group-count`)

This is counting `x` pairs with more kinds of groups. A *group* is a set of empty cells that holds
at least one paper. There are three kinds:

- two empty cells joined by an `x`: one of them is a paper;
- two empty cells next to a rock: if both were rocks, there would be three in a row;
- three empty cells in a row: they cannot all be rocks.

Find groups that share no cell. When the papers on the board and the groups together make as many
papers as the row may hold, every group holds exactly one, and no paper is left for the other
empty cells. They are rocks.

```text
+-----------------+
| P . . R . . P . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
|                 |
| . . . . . . . . |
+-----------------+
group-count: r1c8=R
```

Row 1 may hold four papers and has two, in columns 1 and 7. The rock in column 4 has two empty
cells on each side. Columns 2 and 3 are not both rocks, or columns 2 to 4 would be three in a row.
So there is a paper in them. In the same way there is one in columns 5 and 6. That makes four. The
cell in column 8 is a rock.

You need this one on boards of 8x8. On smaller boards *last one* finds the same cells.

### 11. Balanced block (`balanced-block`)

An `=` joins two empty cells, and the cells on both sides of them are empty as well. That is a
block of four cells. Whatever the middle two are, the outer two are the other hand, because the
middle two would otherwise be part of three in a row. So the block holds two rocks and two papers.
You do not know where, but you can count it. When the rocks on the board, two for every block and
one for every `x` pair beside it are all that the row may hold, every other empty cell is paper.

```text
+-------------+
| R . . .=. . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
balanced-block: r1c2=P
```

In row 1, the `=` joins columns 4 and 5, and columns 3 and 6 are empty. So columns 3 to 6 hold two
rocks. The rock in column 1 is the third, and the row may hold no more. The cell in column 2 is
paper.

### 12. All completions (`line-enumeration`)

Sometimes a row can be completed in a few ways only. Write them all down. A cell that is the same
in every one of them is certain. The solver does this only when there are at most three ways.

```text
+-------------+
| .=. . P . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
line-enumeration: r1c5=R
```

The pair in columns 1 and 2 of row 1 is either rock or paper.

- If it is rock, column 3 is paper. Columns 3 and 4 are then a pair of papers, so column 5 is a
  rock. That is the third rock, and column 6 is paper: `R R P P R P`.
- If it is paper, the row has its three papers. The rest is rock: `P P R P R R`.

Column 5 is a rock both times.

## Expert and master

### 13. What if? (`what-if-short`) and 14. What if? Long chain (`what-if-long`)

Now none of the twelve techniques above gets you any further. So you ask: what if this cell were a
paper? You follow what that forces, step by step, until something breaks. Then the cell is not a
paper. It is a rock. This is no guess. You do not hope that you were right; you prove that you
would be wrong.

On a board of 8x8 you may still find a row that gives something away here: it has more than three
completions, and all of them agree on a cell. Nobody asks you to list that many. If you do it all
the same, you need no "what if?" at this point.

```text
+---------+
| . . . . |
|         |
| . .=. . |
|   =     |
| . .=. . |
|         |
| . . R . |
+---------+
what-if-short: r1c2=R (chain of 3)
```

Suppose the cell in row 1, column 2 is a **paper**.

- **Round 1.** An `=` joins rows 2 and 3 of column 2. Next to this pair is now a paper. The pair
  cannot be paper as well, so both cells are rocks (*blocked = pair*).
- **Round 2.** In row 2, an `=` joins columns 2 and 3. Column 2 is a rock now, so column 3 is one
  as well (*sign*). In row 3 there is another `=` between the same columns, and it does the same
  (*sign*).
- **The end.** Column 3 has rocks in rows 2 and 3 now, and there is one in row 4. That is three in
  a row, which cannot be. (Other chains end with too many of one hand in a row, or with a sign that
  does not hold.)

So the cell in row 1, column 2 is not a paper. It is a rock. In short:

```text
suppose r1c2=P
round 1, equal-pair-capped: r2c2=R r3c2=R
round 2, sign: r2c3=R
round 2, sign: r3c3=R
contradiction: rock three times in a row in column 3, from row 2 to row 4
```

**Rounds.** In every round you look at the board as the round before left it, and you fill in
everything that is needed from there. The steps of one round do not need each other, so you can
take them in any order.

**How long is a chain?** Its length is the number of its steps of reasoning, the *deductions*. It
is not the number of cells. In round 1 above, one piece of reasoning fills two cells, and it counts
once. So this chain fills four cells and has three deductions. Only what the contradiction needs
is counted. If a cell can be reached in two ways, the way that gives more of the needed cells
counts, once.

- Up to **four** deductions make a *what if?*, which is an expert step.
- **Five to twelve** make a *what if? with a long chain*, which is a master step.

The solver looks at both hands in every empty cell and takes the shortest chain of the whole
board. Inside a chain it uses the techniques 1 to 9 only. It never supposes a second thing inside
the first, and it uses none of the hard techniques there.

Here is a longer one. It ends in yet another way: one cell would have to be two hands at once.

```text
+---------+
| .x. . . |
|   =     |
| . .x. . |
|       = |
| P . . . |
|         |
| . . .x. |
+---------+
what-if-long: r2c1=R (chain of 5)
```

Suppose the cell in row 2, column 1 is a **paper**.

- **Round 1.** Rows 2 and 3 of column 1 are now a pair of papers. The cells above and below it, in
  rows 1 and 4, are rocks (*pair*).
- **Round 2.** In row 1, the `x` joins columns 1 and 2, so column 2 is a paper (*sign*). In row 4,
  the `x` joins columns 3 and 4: one of them is a rock. With the rock in column 1 the row has its
  two rocks, so column 2 is a paper (*counting x pairs*).
- **Round 3.** Look at row 2, column 2. The `=` above it joins it with row 1, where a paper is, so
  it has to be a paper (*sign*). But column 2 already has two papers, in rows 1 and 4, so it has
  to be a rock (*full count*). It cannot be both.

So the cell in row 2, column 1 is a rock. The chain has five deductions, one in the first round
and two in each of the others:

```text
suppose r2c1=P
round 1, pair: r1c1=R r4c1=R
round 2, sign: r1c2=P
round 2, cross-pair-count: r4c2=P
round 3, sign: r2c2=P
round 3, quota-full: r2c2=R
contradiction: r2c2=R and r2c2=P at once
```

A hint of the game can show a longer chain than the difficulty lets you expect: one of more than
four deductions in an expert puzzle, or one of more than twelve in a master puzzle. The difficulty
belongs to the way that the solver takes. When you have filled in cells in another order, even the
shortest chain of your board can now and then be longer. The puzzle is still solvable from where you
are, and the hint shows the shortest chain that there is.
