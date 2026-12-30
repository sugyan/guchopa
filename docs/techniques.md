# The techniques

These are the ways of reasoning that guchopa puzzles are made for, from the simplest to the longest.
The hints of the game use them under the same names, and the difficulty of a puzzle is that of the
hardest one it needs. If you do not know the rules yet, start with [How to play](rules.md).

Each game has techniques of its own, and you can read the part about one without the other:

- [two hands](#two-hands-how-to-read-this-part), with fifteen techniques;
- [three hands](#three-hands-how-to-read-this-part), with thirteen.

## Two hands: how to read this part

- `R` is a rock, `P` is a paper and a dot is an empty cell. `=` joins two equal hands and `x`
  joins two different ones. (The app draws the `x` as `×`.)
- Rows are counted from the top and columns from the left. `r1c4=P` is a paper in row 1,
  column 4.
- **Every example stands for its mirror images as well.** What is said about a row holds for a
  column. What is said about rocks holds for papers, if you swap the two everywhere. Left and right
  can be swapped, too.
- *Three in a row* means three equal hands next to each other, in a row or in a column.
- A row may hold each hand in half of its cells: twice on a 4x4 board, three times on a 6x6 board,
  and so on up to six times on a 12x12 board. A row is *full* of a hand when it holds it that often.

Every example is a board with a step below it. It is the first step that the solver, the program
behind the hints, takes there. Most of these boards are almost empty, so that nothing distracts from
the cells that matter; they are not whole puzzles. The name in brackets behind each title is the one
that the command-line tool prints.

A hint, from the tool or in the app, needs a puzzle with exactly one solution. Of these boards only
those under [expert](#two-hands-expert) and [master](#two-hands-master) are such puzzles, so the
tool gives a hint for them and refuses the others. When a clue on one of them plays no part in the
step, the puzzle would have more than one solution without it.

The solver always takes the first technique of this list that works anywhere on the board. You can
use them in any order.

## Two hands: easy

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

## Two hands: medium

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
So you can count the pair as one rock. When the rocks that the row holds already and the pairs
together are all the rocks that it may hold, every other empty cell is paper. Two pairs that you
count must not share a cell.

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

## Two hands: hard

Now you look at a whole row or column at once. All that you need still stands in this one row or
column.

### 10. Counting groups (`group-count`)

This is counting `x` pairs with more kinds of groups. A *group* is a set of empty cells that holds
at least one paper. There are three kinds:

- two empty cells joined by an `x`: one of them is a paper;
- two empty cells that would make three rocks in a row together with a rock: the rock stands before
  them, behind them or between them;
- three empty cells in a row: they cannot all be rocks.

Find groups that share no cell. Any such groups will do. When the papers that the row holds already
and the groups together make as many papers as it may hold, every group holds exactly one, and no
paper is left for the other empty cells. They are rocks.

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

In the next example, the rock of a group stands between its two cells.

```text
+-----------------+
| .x. . P . R . P |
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
group-count: r1c3=R
```

Row 1 may hold four papers and has two, in columns 4 and 8. The `x` pair in columns 1 and 2 holds
one. The rock in column 6 has an empty cell on each side. Columns 5 and 7 are not both rocks, or
columns 5 to 7 would be three in a row. So there is a paper in them. That makes four. The cell in
column 3 is a rock.

You need this one on boards of 8x8 and larger. On smaller boards *last one* finds the same cells.

### 11. Balanced block (`balanced-block`)

An `=` joins two empty cells, and the cells on both sides of them are empty as well. That is a
block of four cells. Whatever the middle two are, the outer two are the other hand, because the
middle two would otherwise be part of three in a row. So the block holds two rocks and two papers.
You do not know where, but you can count it. When the rocks that the row holds already, two for
every block and one for every `x` pair beside it are all that it may hold, every other empty cell is
paper.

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

## Two hands: expert

### 13. Rectangle (`rectangle`)

Now none of the twelve techniques above works anywhere on the board. Each of them stays within a
single row or column. So you look at two rows together, or at two columns.

Take two empty cells of a row, and the two cells in the same columns of another row. If these are
empty as well, the four are the corners of a rectangle. Neither the two cells nor the two rows have
to be neighbours. Go around the rectangle from corner to corner. Along each side the hand either
stays the same or changes to the other one. After four sides you are back in the cell where you
started, with the hand that you started with. So the hand has changed an even number of times.

**When you know for three of the sides whether their two cells are equal or different, you know it
for the fourth.** Count the sides that say "different". If there are none or two, the cells of the
fourth side are equal. If there is one, or if there are three, they are different.

You suppose nothing for this. You still do not know which hand any of the four cells holds. You
know how two of them belong together, and that is true of the board as it is. It works like a sign
between the two cells that nobody printed.

**Now complete the row of the fourth side with this sign.** Go through the ways that respect it, as
in [all completions](#12-all-completions-line-enumeration). A cell that is the same in all of them
is certain. The solver does this only when there are at most three of them.

Without this sign the row can have many more ways than three. You do not have to list those. That is
the point of the technique. You need it when the row has too many ways to list without the sign, or
when it has few and they agree on no empty cell. With the sign that nobody printed, a short list is
left, and its ways agree on a cell.

```text
+---------+
| . . . R |
| = =     |
| .=. . . |
|         |
| . . . . |
|         |
| . . . . |
+---------+
rectangle: r1c1=P r1c2=P r1c3=R
```

Row 1 can be completed in three ways, `R P P R`, `P R P R` and `P P R R`, and none of its empty
cells is the same in all three. Now look at the four cells in rows 1 and 2 of columns 1 and 2. They
are all empty. Start in row 1, column 1, and go around:

- down column 1, across an `=`: the same hand;
- along row 2, across an `=`: the same hand;
- up column 2, across an `=`: the same hand.

No side says "different", so the cells in columns 1 and 2 of row 1 are equal as well. Only
`P P R R` has two equal hands there. It fills the whole row.

This row had three ways from the start: a row of four that holds a hand never has more. On a board
of 6x6 or larger, the row usually has more than three, and it is the rectangle that makes the list
short.

```text
+-------------+
| . . . P . . |
|   x =       |
| P .x. . . . |
|             |
| . . . . .=. |
|             |
| . . . . . . |
|             |
| . . . . . P |
|             |
| .=. . . . . |
+-------------+
rectangle: r1c1=P r1c2=R r1c3=R
```

Row 1 has only a paper, in column 4. It can be completed in seven ways, and you do not write them
down. Look at the cells in rows 1 and 2 of columns 2 and 3. They are all empty. Go around from
row 1, column 2:

- down column 2, across an `x`: the other hand;
- along row 2, across an `x`: the other hand again;
- up column 3, across an `=`: the same hand.

Two sides say "different", so the cells in columns 2 and 3 of row 1 are equal. If they were papers,
columns 2 to 4 would be three in a row. So they are rocks, and the cell in column 1 is a paper, or
there would be three rocks in a row. The last rock and the last paper go to columns 5 and 6, in
either order. So two of the seven ways are left, `P R R P R P` and `P R R P P R`, and columns 1, 2
and 3 are the same in both.

If an `=` stood between columns 2 and 3, you would see the two rocks at once (*blocked = pair*). The
rectangle gives you this `=`.

**How you know a side.** There are four ways to see that two empty cells of a row are equal or
different. The solver tries them in this order.

1. **A sign between them.** `=` says equal, and `x` says different.
2. **An empty `=` pair and the cell next to it.** The two cells of the pair hold the same hand. If
   the cell next to the pair held it too, there would be three in a row. So this cell is different
   from each cell of the pair.
3. **One rock and one paper left.** The two are the last empty cells of their row, and the row still
   needs one rock and one paper. So they are different. Empty cells that an `x` joins are left out
   of this count, as in [counting x pairs](#7-counting-x-pairs-cross-pair-count): such a pair takes
   one rock and one paper whatever happens.
4. **All completions.** Their row can be completed in at most three ways, and the two cells are
   equal in every one of them, or different in every one of them.

The next example has the first three of these. It fills cells of a column, so the fourth side of the
rectangle lies in that column.

```text
+---------+
| . . . R |
|         |
| R . . . |
|   =     |
| . . .x. |
|         |
| .=. . . |
+---------+
rectangle: r1c1=R r3c1=P r4c1=P
```

Column 1 has a rock in row 2. It can be completed in three ways, from the top: `R R P P`, `P R R P`
and `P R P R`. Look at the cells in rows 3 and 4 of columns 1 and 2, and go around from row 3,
column 1:

- **Along row 3: different.** The `x` joins columns 3 and 4 of this row, and these two take one rock
  and one paper. Columns 1 and 2 are the only other empty cells, and they get the other rock and the
  other paper.
- **Down column 2: different.** The `=` joins rows 2 and 3 of this column, and the cell in row 4 is
  the one next to this pair.
- **Back along row 4: equal.** An `=` joins columns 1 and 2.

Two sides say "different", so the cells in rows 3 and 4 of column 1 are equal. Only `R R P P` has
two equal hands there.

The last example has a side that you know from all completions, and again two ways are left at the
end.

```text
+---------+
| . . P . |
| x =     |
| . . .=. |
|         |
| . . . R |
|         |
| . . . . |
+---------+
rectangle: r1c4=R
```

Row 1 has a paper in column 3. It can be completed in three ways: `R R P P`, `R P P R` and
`P R P R`. Look at the cells in rows 1 and 2 of columns 1 and 2, and go around from row 1, column 1:

- **Down column 1: different.** There is an `x`.
- **Along row 2: equal.** The `=` joins columns 3 and 4 of this row. If they are papers, columns 1
  and 2 are rocks, and if they are rocks, columns 1 and 2 are papers. So the row can only be
  `R R P P` or `P P R R`. You do not know which, but columns 1 and 2 are equal both times.
- **Up column 2: equal.** There is an `=`.

One side says "different", so the cells in columns 1 and 2 of row 1 are different. That leaves out
`R R P P`. In both of the other ways, `R P P R` and `P R P R`, column 4 is a rock. You do not know
yet which of columns 1 and 2 is the paper.

The solver goes through the rows from the top and then through the columns from the left, and it
takes the first rectangle that settles a cell. It never goes around more than four cells, and it
never uses a list of more than three ways. For a side that it knows from all completions, the list
has all the ways of the row of this side. For the row that it fills, the list has only the ways that
fit the rectangle. How many ways this row has without the rectangle makes no difference.

There is one case in which a long list helps you without a rectangle. On a board of 8x8 or larger, a
single row may have more than three ways that all agree on a cell, and none of the twelve techniques
above finds it. You do not have to look for such a row. If you list all its ways anyway, you need no
rectangle at this point.

## Two hands: master

### 14. What if? (`what-if-short`) and 15. What if? Long chain (`what-if-long`)

Now none of the thirteen techniques above gets you any further. So you ask: what if this cell were a
paper? You follow what that forces, step by step, until something breaks. Then the cell is not a
paper. It is a rock. This is no guess. You do not hope that you were right; you prove that you
would be wrong.

Here too, a single row of a board of 8x8 or larger may have more than three ways that all agree on a
cell. If you list them anyway, you need no "what if?" at this point.

```text
+---------+
| . . P . |
|         |
| R . . . |
|   x     |
| . .=. . |
|         |
| .=. . . |
+---------+
what-if-short: r3c1=P (chain of 3)
```

Suppose the cell in row 3, column 1 is a **rock**.

- **Round 1.** An `=` joins columns 2 and 3 of row 3. Next to this pair is now a rock. The pair
  cannot be rock as well, so both cells are papers (*blocked = pair*).
- **Round 2.** In column 3, the cell in row 2 is between two papers now, so it is a rock
  (*sandwich*). In column 2, an `x` joins rows 2 and 3. The cell in row 3 is a paper now, so the one
  in row 2 is a rock (*sign*).
- **The end.** Row 2 has rocks in columns 2 and 3 now, and there is one in column 1. That is three
  in a row, which cannot be. (Other chains end with too many of one hand in a row, or with a sign
  that does not hold.)

So the cell in row 3, column 1 is not a rock. It is a paper. In short:

```text
suppose r3c1=R
round 1, equal-pair-capped: r3c2=P r3c3=P
round 2, sandwich: r2c3=R
round 2, sign: r2c2=R
contradiction: rock three times in a row in row 2, from column 1 to column 3
```

**Rounds.** In every round you look at the board as the round before left it, and you fill in
everything that is needed from there. The steps of one round do not need each other, so you can
take them in any order.

**How long is a chain?** Its length is the number of its steps of reasoning, the *deductions*. It
is not the number of cells. In round 1 above, one piece of reasoning fills two cells, and it counts
once. So this chain fills four cells and has three deductions. Only what the contradiction needs
is counted. If a cell can be reached in two ways, the way that gives more of the needed cells
counts, once.

- Up to **four** deductions make a *what if?*.
- **Five or more** make a *what if? with a long chain*.

Both are master steps, and the name only tells how much there is to follow. A master puzzle can ask
for either, as often as it takes. A long chain has no upper end: on boards of 10x10 and 12x12 with
signs, chains of more than forty deductions come up.

The solver looks at both hands in every empty cell and takes the shortest chain that it finds on the
whole board. So when its chain is long, it has found no shorter one. Inside a chain it uses the
techniques 1 to 9 only, so neither the hard ones nor the rectangle. It never supposes a second thing
inside the first.

Here is a longer one. It ends in yet another way: one cell would have to be two hands at once.

```text
+---------+
| R . . . |
|         |
| . .x. . |
|         |
| P . . . |
|   =   = |
| . . .x. |
+---------+
what-if-long: r1c2=P (chain of 6)
```

Suppose the cell in row 1, column 2 is a **rock**.

- **Round 1.** Row 1 has its two rocks now, so the cells in columns 3 and 4 are papers (*full
  count*). Column 2 has one rock now and needs just one more. It cannot be in row 3 or in row 4,
  because the `=` joins these two and only one of them would be a rock. So it is in row 2
  (*last one*).
- **Round 2.** In row 2, the `x` joins columns 2 and 3. Column 2 is a rock now, so column 3 is a
  paper (*sign*). Column 4 has a paper in row 1 now, and room for only one more. The `=` joins rows
  3 and 4 of this column, so both are rocks (*no room for an = pair*). The chain needs only the one
  in row 4.
- **Round 3.** Look at row 4, column 3. The `x` joins it with column 4, where a rock is now, so it
  has to be a paper (*sign*). But column 3 has its two papers now, in rows 1 and 2, so it has to be
  a rock (*full count*). It cannot be both.

So the cell in row 1, column 2 is a paper. The chain has six deductions, two in every round:

```text
suppose r1c2=R
round 1, quota-full: r1c3=P r1c4=P
round 1, last-one: r2c2=R
round 2, sign: r2c3=P
round 2, equal-pair-quota: r4c4=R
round 3, sign: r4c3=P
round 3, quota-full: r4c3=R
contradiction: r4c3=R and r4c3=P at once
```

**Can a hint be harder than the puzzle?** The difficulty of a puzzle belongs to the way that the
solver takes. If you follow the hints from the start, you go this way, and no hint is harder than
the difficulty. When you fill in cells of your own in another order, you can come to a board that is
not on this way. In a puzzle from easy to expert, no hint that is harder than the difficulty is
known there either. In a master puzzle no hint can be harder: a "what if?" is the hardest step there
is, however long its chain is. After cells of your own, the chain of a hint can be longer than any
on the way of the solver. It is still the shortest one that the solver finds on your board.

## Three hands: how to read this part

- `R` is a rock, `P` is a paper, `S` is scissors, and a dot is an empty cell.
- `=` joins two equal hands. Every other sign is open towards the winner: `>` and `v` say that the
  left or the upper cell wins, `<` and `^` that the right or the lower one does. Rock beats
  scissors, scissors beat paper, and paper beats rock.
- Rows are counted from the top and columns from the left. `r1c4=P` is a paper in row 1, column 4.
  `r1c4!=P` says that this cell is not a paper. It stays empty, and you [write
  down](rules.md#when-a-step-fills-no-cell) what it can still be.
- **Every example stands for its mirror images as well.** What is said about a row holds for a
  column. Left and right can be swapped, if you turn the signs around: `>` becomes `<`. The hands
  can be exchanged in a circle: put paper for rock, scissors for paper and rock for scissors, and
  every hand still beats the one that it beat before.
- A row of a 6x6 board holds each hand twice, and one of a 9x9 board three times. A row is *full* of
  a hand when it holds it that often.
- The line `hands=3` above a board says which game it belongs to.

Below every board stands the step that the solver, the program behind the hints, takes first there.
Where two steps stand below it, the solver takes one after the other. Most of these boards are
almost empty, so that nothing distracts from the cells that matter; they are not whole puzzles. The
name in brackets behind each title is the one that the command-line tool prints.

A hint, from the tool or in the app, needs a puzzle with exactly one solution. Of these boards only
the three under [master](#three-hands-master) are such puzzles, so the tool gives a hint for them
and refuses the others. When a clue on one of them plays no part in the step, the puzzle needs it
all the same. Without it, there would be more than one solution, or the solver would take another
step first.

The solver always takes the first technique of this list that works anywhere on the board. You can
use them in any order.

## Three hands: why a cell cannot hold a hand

A cell of this game that is not a rock can still be a paper or scissors. So most of the time you
find out what a cell *cannot* hold. That alone is not a step yet. But nearly every technique below
rests on such reasons, and there are seven of them. The lines below this board are examples of the
first six:

```text
hands=3
+-------------------+
| R R . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . S . S . . S . |
| ^                 |
| . . . . . . . . . |
| =                 |
| . . P . P . . .=. |
|                   |
| . . . . . . . . . |
|                   |
| . . . R .=. . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
+-------------------+
r3c1!=S: full count
r1c3!=R: three in a row
r5c8!=P: pair without room
r7c5!=R: capped pair
r4c1!=R: look through one sign
r5c1!=R: look along two signs
```

- **A full count.** Row 3 has its three scissors. So the cell in column 1 of this row is not
  scissors, and neither is any other empty cell of the row.
- **Three in a row.** The cells in columns 1 and 2 of row 1 are rocks. A rock in column 3 would make
  three in a row. On a 6x6 board you never need this reason: there, a row with two rocks is full of
  them.
- **A pair without room.** The `=` in row 5 joins the empty cells in columns 8 and 9. If one of them
  were a paper, the other one would be a paper as well. But the row has two papers, and room for
  only one more. So neither of the two is a paper.
- **A capped pair.** The `=` in row 7 joins the empty cells in columns 5 and 6, and the cell next to
  them, in column 4, is a rock. If the two were rocks, that would make three in a row. So neither is
  a rock. On a 6x6 board the row has no room for such a pair anyway.
- **A look through a sign.** The `^` in column 1 stands between rows 3 and 4, and the cell in row 4
  wins. If it were a rock, the cell in row 3 would have to lose to it and be scissors. But row 3 is
  full of scissors. So the cell in row 4 is not a rock. You can look through an `=` in the same way:
  if one of its cells were a rock, the other one would have to be a rock as well.
- **A look along several signs.** Go on from there. The `=` in column 1 joins rows 4 and 5. If the
  cell in row 5 were a rock, the one in row 4 would be a rock as well, and the one in row 3
  scissors. So the cell in row 5 is not a rock either. This look goes along two signs, and it can go
  along more.
- **A note.** An earlier step has ruled the hand out, and you have written that down.

How far you have to look makes the difference between the difficulties. For the easy techniques, a
full count and three in a row are enough. For the medium ones you also look through one sign, and
the two kinds of pairs belong there. For the hard ones and the expert one you look along as many
signs as it takes. A note counts for all of them, because there is nothing to look for: you have
written it down.

## Three hands: easy

Every step fills a cell. In an easy puzzle it needs only what stands on the board. In a hard, an
expert or a master one these techniques also use what you have written down.

### 1. Sign (`sign`)

One end of a sign is filled. Then you know the other end. An `=` has the same hand there. Any other
sign is open towards the winner, and only one hand fits: the one that wins against the hand you see,
or the one that loses to it.

```text
hands=3
+-------------+
| . P>. . . . |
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
sign: r1c3=R
```

The `>` in row 1 is open towards column 2, so the paper there wins. Paper beats rock: the cell in
column 3 is a rock.

```text
hands=3
+-------------+
| . . . . . . |
|             |
| . . S . . . |
|     ^       |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
sign: r3c3=R
```

The `^` in column 3 is open towards row 3, so the cell there wins against the scissors in row 2.
Rock beats scissors: the cell in row 3 is a rock.

### 2. Last hand (`last-hand`)

Two of the three hands are ruled out in a cell. It takes the third one.

```text
hands=3
+-------------+
| . . P . . . |
|             |
| R . . . R . |
|             |
| . . . . . . |
|             |
| . . P . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
last-hand: r2c3=S
```

Look at the cell in row 2, column 3. Row 2 has its two rocks, so the cell is not a rock. Column 3
has its two papers, so the cell is not a paper. It is scissors.

### 3. Last places (`last-place`)

A row still needs a hand, and it has only as many cells left for it as it needs. They all take it.

```text
hands=3
+-------------+
| R P . . . . |
|             |
| . . S . . . |
|             |
| . . . . S . |
|             |
| . . . . . . |
|             |
| . . S . . . |
|             |
| . . . . S . |
+-------------+
last-place: r1c4=S r1c6=S
```

Row 1 has no scissors yet and needs two. The cell in column 3 is not scissors, because column 3 has
its two scissors already. The cell in column 5 is not scissors for the same reason. Two cells are
left for two scissors, in columns 4 and 6, and both take them. (The cells in columns 3 and 5 stay
empty. One is a rock and one is a paper, but you do not know which.)

## Three hands: medium

These are the last two techniques again. Now you also look through a sign, at the empty cell behind
it. You look through one sign and no further, and every step still fills a cell.

### 4. Last hand through a sign (`linked-last-hand`)

Two hands are ruled out in a cell, and at least one of them because of the empty cell behind a sign.

```text
hands=3
+-------------+
| . . .>. . . |
|             |
| . . S . . . |
|             |
| . . . R . . |
|             |
| . . . . . . |
|             |
| . . S . . . |
|             |
| . . . R . . |
+-------------+
linked-last-hand: r1c3=R
```

Look at the cell in row 1, column 3.

- It is not scissors: column 3 has its two scissors.
- It is not a paper. The `>` says that it wins against the cell on its right. If it were a paper,
  that one would have to be a rock. But that one is in column 4, which has its two rocks.

So it is a rock.

In the next example you look at a pair.

```text
hands=3
+-------------+
| R . . .=. . |
|             |
| . . . . . . |
|             |
| . . . P . . |
|             |
| . . . . . . |
|             |
| . . . P . . |
|             |
| . . . . . . |
+-------------+
linked-last-hand: r1c4=S
```

Look at the cell in row 1, column 4. The `=` joins it with the cell in column 5.

- It is not a rock. If it were, the cell in column 5 would be a rock as well. But row 1 has one rock
  and room for only one more.
- It is not a paper: column 4 has its two papers.

So it is scissors.

### 5. Last places through a sign (`linked-last-place`)

A row has only as many cells left for a hand as it needs, and at least one of the others is ruled
out because of the empty cell behind a sign.

```text
hands=3
+-------------+
| R P . . . . |
|         v   |
| P . P . . . |
|             |
| . . S . . . |
|             |
| . . . . . . |
|             |
| . . S . . . |
|             |
| . . . . . . |
+-------------+
linked-last-place: r1c4=S r1c6=S
```

Row 1 has no scissors yet and needs two.

- The cell in column 3 is not scissors: column 3 has its two scissors.
- The cell in column 5 is not scissors. The `v` says that it wins against the cell below it. If it
  were scissors, that one would have to be a paper. But row 2 has its two papers.

Two cells are left, in columns 4 and 6. Both are scissors.

## Three hands: hard

Now you write down what the empty cells can still be. You look along any number of signs, or at a
whole row at once. The last three of these techniques can also rule a hand out and leave the cell
empty.

### 6. Last hand along a chain of signs (`chained-last-hand`)

This is the last hand once more. For at least one of the two hands you have to follow two signs or
more.

```text
hands=3
+-------------+
| . . .>.>. . |
|     =       |
| S . . . S . |
|             |
| . . . . P . |
|             |
| . . . . . . |
|             |
| . . . . P . |
|             |
| . . . . . . |
+-------------+
chained-last-hand: r1c3=P
```

Look at the cell in row 1, column 3.

- It is not a rock. Follow the two signs to the right. If it were a rock, the cell in column 4 would
  have to lose to it and be scissors. Then the cell in column 5 would have to lose to those and be a
  paper. But column 5 has its two papers.
- It is not scissors. If it were, the `=` would make the cell below it scissors as well. But that
  one is in row 2, which has its two scissors.

So it is a paper.

### 7. Last places along a chain of signs (`chained-last-place`)

These are the last places once more. For at least one of the cells that are ruled out you have to
follow two signs or more.

```text
hands=3
+-------------+
| R P . . . . |
|         v   |
| . . . . .>. |
|             |
| . . S . . . |
|             |
| . . . . . R |
|             |
| . . S . . . |
|             |
| . . . . . R |
+-------------+
chained-last-place: r1c4=S r1c6=S
```

Row 1 has no scissors yet and needs two.

- The cell in column 3 is not scissors: column 3 has its two scissors.
- The cell in column 5 is not scissors. Follow the signs. If it were scissors, the cell below it, in
  row 2, would have to lose to it and be a paper. Then the cell on the right of that one, in
  column 6, would have to lose to the paper and be a rock. But column 6 has its two rocks.

Two cells are left, in columns 4 and 6. Both are scissors.

### 8. Counting ways (`line-count`)

Signs join the empty cells of a row into *groups*. In a group, one hand decides all the others. So
there are only three ways to fill it, one for each hand of its first cell. An empty cell without a
sign to another empty cell of the row is a group of its own.

Now take one hand, and count how often every way brings it. You know how often the row still needs
this hand. A way is out when it brings too many, even if all the other groups bring as few as they
can. It is also out when it brings too few, even if all the others bring as many as they can.

```text
hands=3
+-------------+
| . . P . . . |
|             |
| . . . . . . |
|     v       |
| . . . . . . |
|     v       |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . R . . . |
+-------------+
line-count: r5c3!=R
line-count: r5c3=S
```

In column 3, the cells in rows 2, 3 and 4 are a group. Each of the first two wins against the cell
below it. So the three ways are, from top to bottom, `R S P`, `P R S` and `S P R`. Every one of them
has each hand exactly once.

- Count the rocks. The column has one, in row 6, and needs one more. The group brings it, whichever
  way it is filled. So the cell in row 5 is not a rock. This is the first step, and it fills no
  cell. You write it down.
- Count the papers. The column has one, in row 1, and the group brings the other one. So the cell in
  row 5 is not a paper either. With your note that leaves scissors.

A count can also decide a whole group:

```text
hands=3
+-------------+
| .<. .=.<. P |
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
line-count: r1c3=S r1c4=S r1c5=R
```

Row 1 has no scissors yet and needs two. The cells in columns 1 and 2 are one group, and those in
columns 3, 4 and 5 are another.

- The cells in columns 1 and 2 do not tie, so they bring one scissors at most.
- In the other group, the first two cells are the same, and the third one wins against them. So its
  ways are `R R P`, `P P S` and `S S R`. The second one is out from the start: the row has one paper
  and room for only one more.
- `R R P` brings no scissors. Together with the one, at most, from columns 1 and 2, that is too few.

Only `S S R` is left.

### 9. Fitting one hand (`hand-fit`)

A row still needs a hand a few times. Look for every way to place it: as often as the row needs it,
never three in a row, and in every group as one of its ways has it. If there are only a few ways to
place it, look at what they share. A cell that has the hand in all of them takes it. A way of a
group that goes with none of them is out. The solver does this only when there are at most three
ways to place the hand.

```text
hands=3
+-------------+
| .=. .=.<. . |
|             |
| . . . . . . |
|             |
| . . . . . S |
|             |
| . . . . . . |
|             |
| . . . . . S |
|             |
| . . . . . . |
+-------------+
hand-fit: r1c3!=P r1c4!=P r1c5!=S
```

Row 1 has no scissors yet and needs two. The cell in column 6 is not scissors, because column 6 has
its two scissors. In columns 1 and 2, both cells are scissors or neither is. The group in columns 3,
4 and 5 has the ways `R R P` without scissors, `P P S` with one, and `S S R` with two.

So there are only two ways to place the two scissors: in columns 1 and 2, or in columns 3 and 4.
Neither of them goes with `P P S`, which has scissors in column 5. So this way is out. The cells in
columns 3 and 4 are not paper, and the one in column 5 is not scissors.

In puzzles without signs you need this technique more than any other hard one. There, every empty
cell is a group of its own:

```text
hands=3
+-------------------+
| P . . . S P S . S |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
+-------------------+
hand-fit: r1c8=R
```

Row 1 has no rock yet and needs three. Four cells are empty, in columns 2, 3, 4 and 8. Rocks in
columns 2, 3 and 4 would be three in a row. So there are three ways to place the rocks: in columns
2, 3 and 8, in columns 2, 4 and 8, or in columns 3, 4 and 8. All of them have a rock in column 8.

### 10. Fitting a whole line (`line-fit`)

Sometimes a row can be completed in a few ways only. Write them all down. A cell that is the same in
every one of them is certain. A hand that a cell has in none of them is out there. The solver does
this only when there are at most three ways.

```text
hands=3
+-------------+
| . P .=. .>. |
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
line-fit: r1c1!=P r1c5!=R r1c6!=S
```

The `=` in row 1 joins the cells in columns 3 and 4. They are not papers, because the row has one
paper and room for only one more.

- If they are rocks, the row still needs one paper and two scissors. The cell in column 5 wins
  against the one in column 6, so the two are scissors and paper. The other scissors are in
  column 1: `S P R R S P`.
- If they are scissors, the row still needs two rocks and one paper. The cell in column 5 wins
  against the one in column 6, so the two are paper and rock. The other rock is in column 1:
  `R P S S P R`.

No cell is the same both times. But the cell in column 1 is never a paper, the one in column 5 is
never a rock, and the one in column 6 is never scissors.

## Three hands: expert

### 11. Fitting a whole line, 4 to 6 ways (`long-line-fit`)

This is [fitting a whole line](#10-fitting-a-whole-line-line-fit) again, and it only asks for more
patience. None of the ten techniques above works anywhere on the board. But some row can be
completed in four, five or six ways. Write them all down, as before. A cell that is the same in
every one of them is certain. A hand that a cell has in none of them is out there.

```text
hands=3
+-------------+
| .<. .=. . . |
|             |
| . . R . . . |
|             |
| . . . . . . |
|             |
| . . R . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
long-line-fit: r1c1!=P r1c2!=S
```

The `=` in row 1 joins the cells in columns 3 and 4. They are not rocks, because column 3 has its
two rocks. The `<` says that the cell in column 2 wins against the one in column 1.

- If the pair is scissors, the row still needs two rocks and two papers. So the cells in columns 1
  and 2 are rock and paper. The other rock and the other paper are left for columns 5 and 6, and
  they can go either way: `R P S S R P` and `R P S S P R`.
- If the pair is paper, the row still needs two rocks and two scissors. So the cells in columns 1
  and 2 are scissors and rock. The other rock and the other scissors are left for columns 5 and 6,
  and they can go either way: `S R P P R S` and `S R P P S R`.

These are four ways, and no cell is the same in all of them. But the cell in column 1 is never a
paper, and the one in column 2 is never scissors.

The next list is longer. It has five ways, and it fills two cells:

```text
hands=3
+-------------------+
| . . . R R .>. .=. |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
|                   |
| . . . . . . . . . |
+-------------------+
long-line-fit: r1c8=S r1c9=S
```

Row 1 has two rocks. It still needs one rock, three papers and three scissors. The `=` joins the
cells in columns 8 and 9. They are not rocks, because the row has room for only one more. The `>`
says that the cell in column 6 wins against the one in column 7. It is not a rock, or there would be
three in a row, from column 4 to column 6. So the two are either paper and rock, or scissors and
paper.

- **The cells in columns 8 and 9 are papers.** This does not work out. With paper and rock in
  columns 6 and 7, all three scissors would go to columns 1 to 3, and that is three in a row. With
  scissors and paper in columns 6 and 7, there would be three papers in a row, from column 7 to
  column 9.
- **The cells in columns 8 and 9 are scissors.** Now there are five ways.
  - With paper and rock in columns 6 and 7, two papers and the third scissors are left for columns 1
    to 3. They can go in any order: `P P S R R P R S S`, `P S P R R P R S S` and
    `S P P R R P R S S`.
  - With scissors and paper in columns 6 and 7, a rock and two papers are left for columns 1 to 3.
    The rock cannot go to column 3, next to the other two: `R P P R R S P S S` and
    `P R P R R S P S S`.

The cells in columns 8 and 9 are scissors in all five of them.

Six ways are the limit. The solver leaves a row with more of them alone.

## Three hands: master

### 12. What if? (`what-if-short`) and 13. What if? Long chain (`what-if-long`)

Now none of the eleven techniques above gets you any further. So you ask: what if this cell were a
rock? You follow what that forces, step by step, until something breaks. Then the cell is not a
rock. This is no guess. You do not hope that you were right; you prove that you would be wrong.

A "what if?" never fills a cell. It rules out one hand in one cell. You write that down, and often
it is just what an easier technique was waiting for.

On a board of 9x9 you may still find a row that gives something away here: there are more than six
ways to complete it, and all of them agree on something. Nobody asks you to list that many. If you
do it all the same, you need no "what if?" at this point.

```text
hands=3
+-------------+
| . . . P S S |
|             |
| .=.>. . . . |
|   =     =   |
| . .>. R . . |
|             |
| . . P R . . |
|             |
| . .>. . . . |
| ^           |
| . . . S . . |
+-------------+
what-if-short: r2c2!=S (chain of 3)
```

Suppose the cell in row 2, column 2 is **scissors**.

- **Round 1.** In row 2, the `>` says that this cell wins against the one in column 3. Scissors beat
  paper, so that one is a paper (*sign*). In column 2, the `=` joins the cells in rows 2 and 3, so
  the one in row 3 is scissors as well (*sign*).
- **Round 2.** In row 3, the `>` says that these scissors win against the cell in column 3. So that
  one is a paper, too (*sign*).
- **The end.** Column 3 has papers in rows 2 and 3 now, and there is one in row 4. That is three in
  a row, which cannot be.

So the cell in row 2, column 2 is not scissors. It is a rock or a paper, and you write that down. In
short:

```text
suppose r2c2=S
round 1, sign: r2c3=P
round 1, sign: r3c2=S
round 2, sign: r3c3=P
contradiction: paper three times in a row in column 3, from row 2 to row 4
```

**Rounds.** In every round you look at the board as the round before left it, and you fill in
everything that is needed from there. The steps of one round do not need each other, so you can take
them in any order. Inside a chain only the techniques 1 to 5 are used. All of them fill cells, so
there is nothing to write down on the way. You never suppose a second thing inside the first.

**How a chain ends.** Something breaks in one of these ways:

- A rule is broken: a hand stands three times in a row, a row has too many of it, or a sign does not
  hold.
- A cell would have to be two hands at once.
- An empty cell has no hand left. All three are ruled out there.
- A row needs a hand more often than it has places left for it.

The first two stand on the board. The other two are easy to miss, and you have to look for them.

This chain ends in a cell without a hand:

```text
hands=3
+-------------+
| . .>. . . . |
|           = |
| . . S . . . |
|             |
| .<. S . .>. |
|   v     =   |
| . . . . . R |
|             |
| . . . .>. . |
|       ^ v   |
| . .<. . . . |
+-------------+
what-if-short: r3c5!=R (chain of 3)
```

Suppose the cell in row 3, column 5 is a **rock**.

- **Round 1.** In row 3, the `>` says that this cell wins against the one in column 6, which is
  therefore scissors (*sign*). In column 5, the `=` joins the cells in rows 3 and 4, so the one in
  row 4 is a rock as well (*sign*).
- **The end.** Now look at the cell in row 3, column 2. No hand is left for it:
  - It is not a rock. The `<` says that it wins against the cell on its left. If it were a rock,
    that one would have to be scissors. But row 3 has its two scissors now, in columns 3 and 6.
  - It is not a paper. The `v` says that it wins against the cell below it. If it were a paper, that
    one would have to be a rock. But row 4 has its two rocks now, in columns 5 and 6.
  - It is not scissors: row 3 has its two scissors.

So the cell in row 3, column 5 is not a rock.

```text
suppose r3c5=R
round 1, sign: r3c6=S
round 1, sign: r4c5=R
contradiction: r3c2 has no hand left
```

**How long is a chain?** Its length is the number of its steps of reasoning, the *deductions*. It is
not the number of cells: a technique that fills two cells at once counts once. Only what the
contradiction needs is counted. When a chain ends in a cell without a hand, or in a row with too few
places, you still have to see that, and it counts as one more deduction. So the chain above has a
length of three: two deductions that fill a cell, and the end.

- A length of up to **four** makes a *what if?*.
- A length of **five or more** makes a *what if? with a long chain*.

Both are master steps, and the name only tells how much there is to follow. A master puzzle can ask
for either, as often as it takes. A long chain has no upper end: on boards of 9x9 with mostly signs,
lengths of more than forty come up.

The solver tries every hand that an empty cell can still hold, in every empty cell, and takes the
shortest chain that it finds on the whole board. So when its chain is long, it has found no shorter
one.

Here is a longer one:

```text
hands=3
+-------------+
| . .<.>. . . |
| v   =       |
| . .=. P . . |
|           = |
| . . . . . . |
|       ^     |
| . .<. . . . |
|   ^         |
| . . . .<. . |
| ^           |
| . . . . R . |
+-------------+
what-if-long: r1c1!=P (chain of 5)
```

Suppose the cell in row 1, column 1 is a **paper**.

- **Round 1.** In column 1, the `v` says that this cell wins against the one in row 2, which is
  therefore a rock (*sign*).
- **Round 2.** In row 2, the `=` joins the cells in columns 2 and 3. They are not rocks, because the
  row has one now and room for only one more. They are not papers either: the row has one of those
  as well, in column 4. So the cell in column 3 is scissors (*last hand through a sign*). The one in
  column 2 is scissors, too, but the chain does not need it.
- **Round 3.** In column 3, the `=` joins the cells in rows 1 and 2, so the one in row 1 is scissors
  as well (*sign*).
- **Round 4.** In row 1, these scissors win against the cells on both sides of them. So the cell in
  column 2 is a paper (*sign*), and the one in column 4 is a paper (*sign*).
- **The end.** Row 1 has papers in columns 1, 2 and 4 now. That is one more than it may hold.

So the cell in row 1, column 1 is not a paper. The chain has five deductions:

```text
suppose r1c1=P
round 1, sign: r2c1=R
round 2, linked-last-hand: r2c3=S
round 3, sign: r1c3=S
round 4, sign: r1c2=P
round 4, sign: r1c4=P
contradiction: paper 3 times in row 1, more than the quota allows
```

**Can a hint be harder than the puzzle?** The difficulty of a puzzle belongs to the way that the
solver takes. If you follow the hints from the start and write down what they rule out, you go this
way, and no hint is harder than the difficulty. When you fill in cells of your own in another order,
you can come to a board that is not on this way. In a puzzle from easy to expert, no hint that is
harder than the difficulty is known there either. In a master puzzle no hint can be harder: a "what
if?" is the hardest step there is, however long its chain is. After cells of your own, the chain of
a hint can be longer than any on the way of the solver. It is still the shortest one that the solver
finds on your board, except in the case that comes next.

**A "what if?" about a hand that is out already.** In a master puzzle, after cells of your own, you
can come to a board on which the solver has no step, even with what a hint reads off your notes.
That is rare. The hint is then a "what if?" about a hand that its cell cannot hold anyway. The board
and your notes in other cells show that already, by a pair or by a look through one sign or more, as
explained [above](#three-hands-why-a-cell-cannot-hold-a-hand).

This is no mistake. On its own way the solver ruled this hand out with a step, before the board
showed it, and a later "what if?" can rest on that. On your board the solver has no such step,
because the board and your other notes show it already. So the hint proves it once more, with a
chain, and asks you to write it down. With that note, and with those of the earlier hints, the hints
can go on.

Keep the notes that the hints ask for. As long as you do, no board without a hint is known in a
puzzle that the game makes. Where some of them are missing, a board of a master puzzle can be
without any hint.

**Does a hint use all my notes?** Not always. It uses a note when the solver comes to the same step
itself, and in a puzzle that the game makes, that is always so when you go by the hints alone. After
cells of your own, a hint can pass over a note that an earlier hint asked for. Now and then it is
then a harder step than your notes would need: most often a *last hand through a sign* where a *last
hand* would do. It is never a wrong step.
