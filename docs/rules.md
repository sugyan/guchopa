# How to play guchopa

guchopa is a logic puzzle. You fill a square board with the hands of janken, which is
rock-paper-scissors. There are two games:

- [The game with two hands](#the-game-with-two-hands) has rock and paper. It is the simpler one.
- [The game with three hands](#the-game-with-three-hands) has scissors as well, and it matters which
  hand beats which. You can start with it and leave the other one out.

This page explains the rules of each game and shows one puzzle of it from start to end. The rest of
the page is about both games. It tells what you can rely on, how hard a puzzle can be, and which
puzzles there are.

## The game with two hands

This game has two hands of janken: rock and paper.

### The board

The board has as many rows as columns, and their number is even: 4, 6, 8, 10 or 12. Every cell takes
one hand, rock or paper. Some hands are there from the start and never change. Between some
neighbouring cells stands a sign, `=` or `x`. (The app draws the `x` as `×`.)

On this page a rock is an `R`, a paper is a `P`, and an empty cell is a dot. Here is a small
puzzle:

```text
+---------+
| . . . . |
|         |
| R . . R |
|   =     |
| . . . P |
|       x |
| . . .x. |
+---------+
```

It starts with three hands and three signs. The `=` stands between two cells of the second
column. One `x` stands between two cells of the fourth column, and one between two cells of the
last row.

### The rules

Fill every cell so that all of this is true:

1. **Never three in a row.** No more than two equal hands stand next to each other, neither in a
   row nor in a column. `R R P R` is fine. `R R R P` is not.
2. **As many rocks as papers.** Every row and every column holds both hands equally often. On a
   board with four columns that is two rocks and two papers in each row.
3. **The signs hold.** The two cells beside an `=` have the same hand. The two cells beside an `x`
   have different hands.

That is all. Two rows may look the same, and so may two columns; some related puzzles forbid
that, this one does not. Two equal hands next to each other need no `=` between them: a missing
sign tells you nothing.

### One puzzle from start to end

This is the puzzle from above again. Rows are counted from the top and columns from the left.

**Row 2** already holds two rocks, and it may hold no more. Its two empty cells are paper.

**The two `x` signs.** The one in column 4 joins rows 3 and 4. Row 3 has a paper there, so row 4
has a rock. The one in row 4 joins that rock with the cell in column 3, which is therefore a
paper.

**The `=` sign** in column 2 joins rows 2 and 3. Row 2 has a paper there by now, so row 3 has one
as well. The board looks like this:

```text
+---------+
| . . . . |
|         |
| R P P R |
|   =     |
| . P . P |
|       x |
| . . PxR |
+---------+
```

**Column 2** has two papers next to each other, in rows 2 and 3. A third paper above or below them
would make three in a row. So the cells in rows 1 and 4 are rocks.

**Row 3** has its two papers. Its other two cells are rocks. **Row 4** has its two rocks now. Its
last empty cell, in column 1, is a paper.

```text
+---------+
| . R . . |
|         |
| R P P R |
|   =     |
| R P R P |
|       x |
| P R PxR |
+---------+
```

**Row 1** is left. Every column needs two of each hand. Column 1 has two rocks, so its first cell
is a paper. Column 3 has two papers, so its first cell is a rock. Column 4 has two rocks, so its
first cell is a paper.

```text
+---------+
| P R R P |
|         |
| R P P R |
|   =     |
| R P R P |
|       x |
| P R PxR |
+---------+
```

The board is full and every rule holds, so the puzzle is solved. No cell was a guess: each one
followed from what was there before. You can also take the steps in another order. The end is
always the same.

## The game with three hands

This game has all three hands of janken: rock, paper and scissors. Rock beats scissors, scissors
beat paper, and paper beats rock. Two equal hands tie.

### The board with three hands

The board has 6 or 9 rows and as many columns. Every cell takes one of the three hands. Some hands
are there from the start and never change. Between some neighbouring cells stands a sign. It tells
how the two hands do against each other:

| In a row | In a column | What it says |
|---|---|---|
| `=` | `=` | The two hands tie, so they are the same. |
| `>` | `v` | The left cell wins, or the upper one. |
| `<` | `^` | The right cell wins, or the lower one. |

Such a sign is always open towards the winner. `P>R` is right, because paper beats rock. `R>P` is
wrong.

On this page a rock is an `R`, a paper is a `P`, scissors are an `S`, and an empty cell is a dot.
Here is a small puzzle. (The line above the board only says which game it belongs to.)

```text
hands=3
+-------------+
| .=S . . R=. |
|             |
| . . . . S R |
|     ^       |
| .=. .=. . . |
|             |
| . . . P>. S |
|             |
| . . . .<. . |
| =   ^       |
| P . R . . . |
+-------------+
```

It starts with eight hands and nine signs. Look at three of the signs. The `>` in row 4 stands
between columns 4 and 5, and the cell in column 4 wins. The `<` in row 5 stands between the same
columns, and there the cell in column 5 wins. The lower `^` in column 3 stands between rows 5 and 6,
and the cell in row 6 wins.

### The rules with three hands

Fill every cell so that all of this is true:

1. **Never three in a row.** No more than two equal hands stand next to each other, neither in a row
   nor in a column.
2. **Every hand equally often.** Every row and every column holds rock, paper and scissors equally
   often. On a board with six columns that is two of each in every row, and on one with nine columns
   it is three.
3. **The signs hold.** The two cells beside an `=` have the same hand. Beside any other sign, the
   hand on the open side beats the other one.

That is all. A missing sign tells you nothing: two cells without a sign between them can tie, and
either of them can win.

On a board of 6x6 the second rule takes care of the first. A row that holds only two rocks cannot
have three in a row. On a board of 9x9 you need both.

### A puzzle with three hands from start to end

This is the puzzle from above again. Rows are counted from the top and columns from the left.

**The `=` signs.** Three of them have a hand on one side, and the other side is the same. So row 1
has scissors in column 1 and a rock in column 6. In column 1, row 5 has the paper of row 6.

**The other signs.** In row 4, the paper in column 4 wins against the cell in column 5. Paper beats
rock, so that cell is a rock. In column 3, the rock in row 6 wins against the cell in row 5. Rock
beats scissors, so that cell is scissors. The board looks like this:

```text
hands=3
+-------------+
| S=S . . R=R |
|             |
| . . . . S R |
|     ^       |
| .=. .=. . . |
|             |
| . . . P>R S |
|             |
| P . S .<. . |
| =   ^       |
| P . R . . . |
+-------------+
```

**Row 1** has its two scissors and its two rocks. Its last two cells, in columns 3 and 4, are paper.

**Row 2** has no paper yet and needs two. Where can they go? Not into column 1: that column has its
two papers already, in rows 5 and 6. Not into column 4 either: that one has them in rows 1 and 4.
Two cells are left for two papers, in columns 2 and 3. Both are paper.

**Two more signs.** The upper `^` in column 3 stands between rows 2 and 3, and the cell in row 3
wins. It has to beat the paper in row 2, so it is scissors. In row 3, the `=` beside these scissors
makes the cell in column 4 scissors, too.

**Row 5** has no rock yet and needs two. Column 5 has its two rocks, in rows 1 and 4, and column 6
has them in rows 1 and 2. Two cells are left, in columns 2 and 4, and both are rocks. The `<` says
that the cell in column 5 wins against the rock in column 4, so it is a paper. Now the row has two
papers, two rocks and one of its scissors. The last cell, in column 6, is scissors.

```text
hands=3
+-------------+
| S=S P P R=R |
|             |
| . P P . S R |
|     ^       |
| .=. S=S . . |
|             |
| . . . P>R S |
|             |
| P R S R<P S |
| =   ^       |
| P . R . . . |
+-------------+
```

**Row 3** has its two scissors, so its cell in column 1 is not scissors. It is not a paper either,
because column 1 has its two papers. So it is a rock, and the `=` makes the cell in column 2 a rock
as well. The last two cells of the row, in columns 5 and 6, are paper.

**Column 3** has two papers and two scissors, and one rock. Its last cell, in row 4, is a rock.
**Column 6** has two rocks and two scissors, and one paper. Its last cell, in row 6, is a paper. Now
row 6 has its two papers, and column 5 has its two rocks. The cell where they cross, in row 6 and
column 5, is scissors.

```text
hands=3
+-------------+
| S=S P P R=R |
|             |
| . P P . S R |
|     ^       |
| R=R S=S P P |
|             |
| . . R P>R S |
|             |
| P R S R<P S |
| =   ^       |
| P . R . S P |
+-------------+
```

**Row 4** has its two rocks, and column 1 has its two papers. So the cell in row 4 and column 1 is
scissors. The last cell of the row, in column 2, is a paper. **Column 1** needs one more rock, and
its last cell, in row 2, takes it. The last cell of **row 2**, in column 4, is then scissors.
**Column 4** needs one more rock, in row 6. And the last cell of **row 6**, in column 2, is
scissors.

```text
hands=3
+-------------+
| S=S P P R=R |
|             |
| R P P S S R |
|     ^       |
| R=R S=S P P |
|             |
| S P R P>R S |
|             |
| P R S R<P S |
| =   ^       |
| P S R R S P |
+-------------+
```

The board is full and every rule holds, so the puzzle is solved. Again no cell was a guess, and the
steps can be taken in another order.

### When a step fills no cell

In the puzzle above, every step filled a cell. In a harder one that is not always so. This is new
when you come from the game with two hands. There, a cell that is not a rock is a paper. Here, a
cell that is not a rock can still be a paper or scissors. You have learned something, but you cannot
fill the cell yet. **So write down what a cell can still be**, small, in the cell itself.

This is what such a step looks like. Only one row matters here, so the rest of the board is left
empty:

```text
hands=3
+-------------+
| R . .>.>. S |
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
```

Two signs join the cells in columns 3, 4 and 5 of row 1. Each of the first two wins against the cell
on its right. So there are only three ways to fill the three cells: `R S P`, `P R S` and `S P R`.
You do not know yet which one it is. But each of them has exactly one rock.

Together with the rock in column 1 that makes two rocks, as many as the row may hold. So the cell in
column 2 is not a rock. That is a step, and it fills no cell. Write a small paper and small scissors
into the cell.

Now count the scissors in the same way. One is among the three cells, and one is in column 6. So the
cell in column 2 is not scissors either. In your note only the paper is left: the cell is a paper.

You need notes for hard, expert and master puzzles only. In an easy or a medium puzzle there is
always a step that fills a cell. The app has notes for this game, and its hints read them: a hint
does not repeat a step that your notes show already. So keep the notes that a hint asks for.

## What every puzzle promises

This goes for both games.

- **It has exactly one solution.** Every puzzle is checked for that before you see it.
- **You can find the solution by reasoning alone.** You never have to guess. Every puzzle can be
  solved with a fixed list of techniques, and its difficulty tells how far down that list you have
  to go. [The techniques](techniques.md) are explained one by one, with an example each. The hints
  of the app come from the same list. When you are stuck, you can ask for a hint. It shows you which
  technique to use, and where.
- **It has nothing to spare.** Take away any one of its hands or signs, and the puzzle breaks a
  promise of this page. It has more than one solution, or it is harder than it says. Or, if it is
  one of those that have to be comfortable, it is no longer so in the way described
  [below](#what-comfortable-means). Or, if it is a master puzzle, the techniques no longer solve it.

## Three kinds of clues

You choose what the puzzle starts with. The names are those of the app; the name in brackets is
the one that links and the command-line tool use.

- **Mixed** (`mixed`): some hands and some signs. On a board of 4x4 it happens now and then that no
  sign is left.
- **Mostly signs** (`sign-heavy`): many signs and hardly any hands. Nearly always there is a
  single hand. An easy puzzle now and then has two, and with three hands a medium one can as well.
- **Hands only** (`classic`): no signs at all, and more hands.

## The five difficulties

The difficulty is that of the hardest technique that the puzzle needs. Most steps of a hard puzzle
are easy ones too. It is the one step in between that makes it hard. The five names are the same in
both games, but the techniques behind them are not.

If you follow the hints of the app from the start, none of them is harder than the difficulty says.
When you fill in cells of your own as well, no harder hint is known in an easy, a medium, a hard or
an expert puzzle. In a master puzzle no hint can be harder, because master is the highest of the
five.

Master has no upper limit. Easy, medium, hard and expert each say which kind of reasoning is enough
for the puzzle. Master only says that none of that is enough. Every step still has a proof, and the
hints show it. A small master puzzle can be short work. A large one can be very long, and nobody is
expected to get through it without the hints.

### The difficulties with two hands

- **Easy.** Four simple ideas solve the whole puzzle. Two equal hands stand side by side, or with
  one empty cell between them. A sign stands next to a filled cell. A row or a column has all its
  rocks or all its papers.
- **Medium.** You also have to count. A row needs only one more rock: where can it still go? Two
  empty cells are joined by a sign: what does the pair do to the rest of its row?
- **Hard.** You have to look at a whole row or column at once. You count groups of empty cells, or
  you go through the few ways in which the row can still be completed. You still never have to
  suppose anything.
- **Expert.** At least once, none of these ideas gets you any further. Then you look at two rows or
  two columns together, at four empty cells in the corners of a rectangle. When you know for three
  of its sides whether their two cells are equal or different, you know it for the fourth side as
  well. That is what its row was missing: with it, only a few ways to complete the row are left, and
  they agree on a cell. You still do not suppose anything.
- **Master.** At least once, none of these ideas gets you any further. Then you ask "what if?". You
  suppose a hand in one cell and follow what it forces, until something breaks. So the cell holds
  the other hand. That is a proof and no guess. A master puzzle sets no limit to this. It can ask
  "what if?" many times, and the reasoning behind one question can be long. Every puzzle that needs
  a "what if?" at all is a master puzzle.

The difficulty tells how hard the hardest step is, and not how much there is to do. A bigger board
has more of everything. Most expert puzzles of 4x4 need just one rectangle, and one of 12x12 with
mostly signs needs two on average. With master puzzles the spread is far wider. Most of those of 6x6
ask "what if?" once or twice. One of 12x12 with mostly signs asks ten times on average, and about
one of these questions in seventeen takes more than forty steps of reasoning.

### The difficulties with three hands

- **Easy.** Three simple ideas solve the whole puzzle. A sign stands next to a filled cell. Two
  hands are ruled out in a cell, so it takes the third. A row or a column has only as many places
  left for a hand as it still needs.
- **Medium.** The same ideas, but you also look through a sign, at the empty cell behind it. If this
  cell were a rock, that one would have to be a paper. And if that one cannot be a paper, this one
  is not a rock. You look through one sign and no further.
- **Hard.** You have to [write down](#when-a-step-fills-no-cell) what a cell can still be. You look
  along several signs, you count a whole row at once, or you go through the few ways in which a hand
  or a whole row still fits. You do not need a "what if?" yet.
- **Expert.** At least once you need a longer list. You go through the ways in which a whole row or
  column still fits, as in a hard puzzle, but here there are four, five or six of them. You still do
  not need a "what if?".
- **Master.** At least once, none of these ideas gets you any further. Then you ask "what if?". You
  suppose a hand in one cell and follow what it forces, until something breaks. So the cell does not
  hold that hand, and one or two others are left. That is a proof and no guess. A master puzzle sets
  no limit to this. It can ask "what if?" many times, and the reasoning behind one question can be
  long. Every puzzle that needs a "what if?" at all is a master puzzle.

With three hands, too, the difficulty does not tell how much there is to do. A master puzzle of 6x6
with mixed clues asks "what if?" about six times on average, and one of 9x9 about sixteen times.
With mostly signs it is about sixteen times at 9x9 as well, and about one of these questions in ten
takes more than twenty steps of reasoning.

### What comfortable means

**When you ask for an easy or a medium puzzle, you get a comfortable one.** This is so in both
games. This is what it means, exactly:

- At the start there are at least three cells that you can work out.
- There are two orders of play on which you never come to a board with only one place to look, as
  long as two or more cells are empty. A place is the cell, or the cells, that one step fills. Two
  steps that fill the same cells are one place, whatever their techniques are. The program that
  checks the puzzles keeps a list of all the steps that a technique of this difficulty, or an easier
  one, can take. One of the two orders always takes the first step on that list, and the other one
  always takes the last.

It does not mean more than that. If you go another way, you can still come to a board where only one
place helps you on. That is not rare. When easy puzzles of 6x6 with two hands and mixed clues are
played in a random order, it happens in a little less than half of the games. With mostly signs it
is about two games in three, and with hands only about one in nine. On bigger boards it happens more
often: on one of 12x12 with mostly signs, in nine games out of ten. With three hands and a board of
6x6 it is a little more than half of the games with mixed clues, and about three in four with mostly
signs. With hands only it did not happen in a single one. Without the condition it would happen far
more often, except in those last puzzles, which hardly ever need it. The record of the measurements
has the numbers for every board, with [two hands](logic-solver-analysis.md#comfort) and with
[three](logic-solver-analysis.md#comfort-1).

Hard, expert and master puzzles make no such promise. Neither does a puzzle for which you left the
difficulty open, even when it turns out to be easy or medium. On a board of 6x6 with mixed clues,
most of the easy and medium puzzles that come up this way are not comfortable, in either game.

There is one exception. With three hands, hands only and a board of 6x6, every puzzle is made as an
easy one. So it is comfortable even when you left the difficulty open.

## Which puzzles there are

| Game | Board | Mixed | Mostly signs | Hands only |
|---|---|---|---|---|
| Two hands | 4x4 | easy, medium, expert | easy, medium, expert, master | easy |
| Two hands | 6x6 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, medium |
| Two hands | 8x8 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, medium, master |
| Two hands | 10x10 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, medium, hard, master |
| Two hands | 12x12 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, medium, hard, master |
| Three hands | 6x6 | easy, medium, hard, master | easy, medium, hard, master | easy |
| Three hands | 9x9 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, hard, master |

When the game makes a puzzle of a difficulty, it often turns out easier, and the game tries again. A
difficulty is on this list when at least one try in twenty reaches it. So some combinations are
missing, each for a reason. With two hands:

- **No hard puzzles of 4x4.** A row of four cells is too short for the hard techniques. Where the
  easy and the medium ones stop, only a rectangle or a "what if?" is left.
- **No master puzzles of 4x4 with mixed clues.** They exist, but only about one try in thirty makes
  one. With mostly signs there are just enough.
- **Hands only has fewer on the small boards.** Many of the harder ideas start from a sign, and here
  there is none. On the 4x4 board every such puzzle is easy. At 6x6 not even one try in fifty makes
  a puzzle that is harder than medium. At 8x8 about one try in forty makes a hard puzzle, and one in
  fourteen makes a master puzzle. So the list has master there, but not hard. A row of ten or
  twelve cells has room for more, and hard puzzles come up often.
- **No expert puzzles with hands only.** For a rectangle you have to know three sides, and two of
  the [four ways to know one](techniques.md#13-rectangle-rectangle) start from a sign. At 12x12
  about one try in thirty makes such a puzzle, and on smaller boards even fewer do.

With three hands:

- **No expert puzzles of 6x6.** A row of six cells rarely has a longer list that tells you something
  new. With mostly signs about one try in twenty-four makes such a puzzle, and with mixed clues not
  even one in two hundred.
- **No medium puzzles with hands only.** What makes a puzzle medium is a look through a sign, and
  here there is none.
- **No expert puzzles with hands only.** At 9x9 about one try in twenty-six makes one, and that is
  not enough.
- **Hands only is easy at 6x6.** A harder one exists, but among thousands of puzzles not one came
  up.

The app starts with easy puzzles until you choose something else. You can also ask for any
difficulty. Then you get the first puzzle that comes up, whatever it is, and you see its difficulty
when it is there. Now and then it is one that the table does not have for its board and its clues.
On many boards it is a master puzzle more often than not. With two hands that is so from 8x8 on with
mixed clues, and from 6x6 on with mostly signs. With three hands it is so at both 6x6 and 9x9, with
mixed clues as well as with mostly signs. When you want an easy or a medium puzzle that is
[comfortable](#what-comfortable-means), ask for it by its difficulty.

A board of 12x12 is whole on most phones as well, but its cells are small there. On a very narrow
phone the app shows a part of it, and you swipe sideways to see the rest.

## Seeds: the same puzzle again

Every puzzle is made from a number, its seed. It can be any whole number from 0 to
18446744073709551615. If you name none, one is drawn for you.

The same seed with the same game, the same size, the same kind of clues and the same choice of
difficulty always gives the same puzzle, on every device. The first puzzle on this page, for
example, is the easy 4x4 puzzle with two hands, mixed clues and the seed 13. The one with three
hands is the easy 6x6 puzzle with mixed clues and the seed 28. On the demo page, the address of a
puzzle holds everything that was asked for, so you can send somebody the address and both of you
play the same puzzle.

If you tell somebody the seed in words, tell them your choice of difficulty as well, and not the
difficulty that the app shows. *Any* is a choice of its own. A puzzle that you got with it may turn
out easy, but whoever asks for an *easy* one with the same seed can get another puzzle.

There is one condition: both sides need the same version of the generator, the part of the program
that makes the puzzles. When it is improved, a seed can start to give another puzzle, and the
version goes up by one. This page was written for version 5.
