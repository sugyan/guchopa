# How to play guchopa

guchopa is a logic puzzle. You fill a square board with two hands of janken, which is
rock-paper-scissors: rock and paper. This page explains the rules, shows one puzzle from start to
end, and tells what you can rely on.

## The board

The board has as many rows as columns, and their number is even: 4, 6 or 8. Every cell takes one
hand, rock or paper. Some hands are there from the start and never change. Between some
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

## The rules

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

## One puzzle from start to end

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

## What every puzzle promises

- **It has exactly one solution.** Every puzzle is checked for that before you see it.
- **You can find the solution by reasoning alone.** You never have to guess. Every puzzle can be
  solved with a fixed list of techniques, and its difficulty tells how far down that list you have
  to go. [The techniques](techniques.md) are explained one by one, with an example each. When you
  are stuck, the hints of the app show you which one to use, and where.
- **It has nothing to spare.** Take away any one of its hands or signs, and the puzzle breaks a
  promise of this page: it has more than one solution, or it is harder than it says, or, if you
  asked for an easy or a medium one, it is no longer comfortable in the way described
  [below](#the-five-difficulties).

## Three kinds of clues

You choose what the puzzle starts with. The names are those of the app; the name in brackets is
the one that links and the command-line tool use.

- **Mixed** (`mixed`): some hands and some signs. On the smallest board it happens now and then
  that no sign is left.
- **Mostly signs** (`sign-heavy`): many signs and hardly any hands. Nearly always there is a
  single hand. An easy puzzle now and then has two.
- **Hands only** (`classic`): no signs at all, and more hands.

## The five difficulties

The difficulty is that of the hardest technique that the puzzle needs. Most steps of a hard puzzle
are easy ones too. It is the one step in between that makes it hard.

- **Easy.** Four simple ideas solve the whole puzzle. Two equal hands stand side by side, or with
  one empty cell between them. A sign stands next to a filled cell. A row or a column has all its
  rocks or all its papers.
- **Medium.** You also have to count. A row needs only one more rock: where can it still go? Two
  empty cells are joined by a sign: what does the pair do to the rest of its row?
- **Hard.** You have to look at a whole row or column at once. You count groups of empty cells, or
  you go through the few ways in which the row can still be completed. You still never have to
  suppose anything.
- **Expert.** At least once, none of these ideas gets you any further, neither in a row nor in a
  column. Then you ask "what if?". You suppose a hand in one cell and follow what it forces, until
  something breaks. So the cell holds the other hand. That is a proof and no guess, and there is
  a way through every expert puzzle on which it never takes more than four steps of reasoning.
- **Master.** The same, but at least once the reasoning is longer: five to twelve steps.

**When you ask for an easy or a medium puzzle, you get a comfortable one.** This is what that
means, exactly:

- At the start there are at least three cells that you can work out.
- There are two orders of play on which you never come to a board with only one place to look, as
  long as two or more cells are empty. The program that checks the puzzles keeps a list of all the
  places where a technique of this difficulty, or an easier one, works. One of the two orders
  always takes the first place on that list, and the other one always takes the last.

It does not mean more than that. If you go another way, you can still come to a board where only
one place helps you on. That is not rare. When easy puzzles of 6x6 with mixed clues are played in
a random order, it happens in a little less than half of the games. With mostly signs it is about
two games in three, and with hands only about one in nine. Without the condition it would happen
far more often. [The record of the measurements](logic-solver-analysis.md#comfort) has the
numbers for every board.

Hard, expert and master puzzles make no such promise. Neither does a puzzle for which you left the
difficulty open, even when it turns out to be easy or medium. On a board of 6x6 with mixed clues,
most of the easy and medium puzzles that come up this way are not comfortable.

## Which puzzles there are

| Board | Mixed | Mostly signs | Hands only |
|---|---|---|---|
| 4x4 | easy, medium, expert | easy, medium, expert | easy |
| 6x6 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, medium |
| 8x8 | easy, medium, hard, expert, master | easy, medium, hard, expert, master | easy, medium |

Some combinations are missing, each for a reason:

- **No hard puzzles of 4x4.** A row of four cells is too short for the hard techniques. Where the
  easy and the medium ones stop, only a "what if?" is left.
- **No master puzzles of 4x4.** They exist, but they are rare: with mostly signs about one puzzle
  in a hundred, with mixed clues even fewer.
- **Hands only stops early.** Many of the harder ideas start from a sign, and here there is none.
  On the 4x4 board every such puzzle is easy. On the larger boards hard and master puzzles hardly
  ever come up. Expert ones do at 8x8, but looking for one takes too long.

The app starts with easy puzzles until you choose something else. You can also ask for any
difficulty. Then you get the first puzzle that comes up, whatever it is, and you see its difficulty
when it is there. Now and then it is one that this table does not have. When you want an easy or a
medium puzzle that is [comfortable](#the-five-difficulties), ask for it by its difficulty.

## Seeds: the same puzzle again

Every puzzle is made from a number, its seed. It can be any whole number from 0 to
18446744073709551615. If you name none, one is drawn for you.

The same seed with the same size, the same kind of clues and the same choice of difficulty always
gives the same puzzle, on every device. The puzzle on this page, for example, is the easy 4x4 puzzle
with mixed clues and the seed 13. In the web app, the address of a puzzle holds everything that was
asked for, so you can send somebody the address and both of you play the same puzzle.

If you tell somebody the seed in words, tell them your choice of difficulty as well, and not the
difficulty that the app shows. *Any* is a choice of its own. A puzzle that you got with it may turn
out easy, but whoever asks for an *easy* one with the same seed can get another puzzle.

There is one condition: both sides need the same version of the generator, the part of the program
that makes the puzzles. When it is improved, a seed can start to give another puzzle, and the
version goes up by one. This page was written for version 3.

## A game with three hands

A second game adds scissors as the third hand: paper beats rock, scissors beat paper, and rock
beats scissors. Every row and column holds each of the three hands equally often. A sign tells you
that two neighbours tie, or which of the two wins. In the app, choose the game with three hands in
the form; its boards are 6x6 and 9x9. The [README of the project](../README.md#the-three-hand-game)
has the rules and a small puzzle.
