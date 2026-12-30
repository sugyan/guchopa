# guchopa-wasm

The guchopa puzzle engine as a WebAssembly module: the generator, the hints of the logic solver
and the exact solver behind four functions that take and return plain JavaScript values. The demo
page in [`packages/web`](../../packages/web) calls the first three of them, all but `solve`.

```bash
wasm-pack build crates/guchopa-wasm --target web --release
```

builds the module in `crates/guchopa-wasm/pkg`, together with the JavaScript that loads it and with
TypeScript declarations.
The module needs no source of entropy and no clock: a seed gives the same puzzle in a browser as
natively.

## The functions

| Function | Answer |
|---|---|
| `generate(request)` | The puzzle of a seed with its solution and its rating. |
| `hint({ puzzle, board })` | What a player should do next on a board. |
| `info()` | The versions, the ladders of techniques and what `generate` offers. |
| `solve({ puzzle })` | The solution of a puzzle that comes without it. |

All of them serve both games, the one with two hands and the one with three. `hint` and `solve`
take puzzles of every size that a game has, whatever `generate` offers: with two hands also
those of 14x14 and 16x16, and with three also those of 12x12.

These functions and the values that they take and return are the *engine contract*: what a page that
plays the puzzles relies on. Puzzles, boards and their parts have the JSON shapes of `guchopa-core`,
hints and steps those of `guchopa-solver`; both crates list them in their README.

### `generate`

```json
{ "rules": { "hands": 2 }, "size": 4, "seed": "0", "difficulty": "medium", "style": "mixed" }
```

- `rules.hands` names the game: `2` for rock and paper, `3` for the game with scissors.
- `seed` is a whole number from 0 to 18446744073709551615 as text, in decimal digits and in the
  one way to write it: without a sign, a space or a leading zero. It is text because a number of
  JavaScript cannot hold every seed.
- `difficulty` is `easy`, `medium`, `hard`, `expert` or `master`. Without it the puzzle keeps the
  rating that it happens to get. A three-hand puzzle is then made under the last difficulty that
  `info` lists for its size and style, so its rating is that one at most.
- `style` is `mixed`, `sign-heavy` or `classic`; without it the style is `mixed`.

The answer:

```json
{
  "puzzle": {
    "rules": { "hands": 2 },
    "size": 4,
    "givens": [
      [null, 1, null, null],
      [null, null, null, null],
      [0, null, null, null],
      [null, null, 0, null]
    ],
    "signs": {
      "right": [[null, null, "same"], [null, null, null], ["differ", null, null], [null, null, null]],
      "down": [[null, null, null, null], [null, null, null, null], [null, null, null, null]]
    }
  },
  "solution": [[1, 1, 0, 0], [0, 0, 1, 1], [0, 1, 1, 0], [1, 0, 0, 1]],
  "difficulty": "medium",
  "seed": "0",
  "style": "mixed",
  "stats": { "givens": 3, "signs": 2, "attempts": 1 },
  "generatorVersion": 5
}
```

`difficulty` is the rating of the puzzle, which is the difficulty of the request if there was
one. `seed` and `style` repeat the request, with the style that was used if the request named
none. `stats.attempts` counts the puzzles that the generator made until one had the difficulty.
`generatorVersion` tells for how long the seed keeps its puzzle: a generator with another
version may give another one. In a puzzle and its solution, `0` is rock, `1` is paper and `2` is
scissors; the signs of a generated three-hand puzzle are `same`, `first-wins` and `second-wins`.

### `hint`

The request holds a puzzle and a board of the player, which has the givens of the puzzle and
any number of entries. The answer is one of

- `{ "kind": "mistakes", "cells": [...] }`: the filled cells that do not hold the hand of the
  solution;
- `{ "kind": "step", "step": { "technique": ..., "actions": [...], "reason": ... } }`: the
  step that the logic solver takes first on the board, with the reason that makes it right. An
  action puts a hand into a cell (`place`) or, in the three-hand game, says that a cell does not
  hold one (`eliminate`). Where the solver has no step in that game, the answer can still be one: a
  hint of last resort, which is described below;
- `{ "kind": "solved" }`;
- `{ "kind": "stuck" }`: no technique applies, no what-if of any length does, and there is no hint
  of last resort. This is an answer for puzzles that the solver does not rate. With three hands a
  rated puzzle can come to it as well: boards are known that hold right entries of the player and
  lack notes which a game of hints would have left. With two hands no such board of a rated puzzle
  is known, and nothing rules one out. So a caller needs an answer for it, such as revealing a cell.

The length of a chain is the number of its deductions: the runs of moves with the same round and the
same reason, which stand together in the chain. With three hands, a cell that is left without a hand
and a line that is left without a place for one count as one deduction more. A `what-if-short` has a
length of 4 at most, and a `what-if-long` a greater one, without a limit. A master puzzle can need
any number of what-ifs of either kind, and the tables on what-ifs in the record, for
[two hands](../../docs/logic-solver-analysis.md#what-ifs) and for
[three](../../docs/logic-solver-analysis.md#what-ifs-1), tell how many and how long they are. On a
large board an explanation can be a very long one.

A player who only follows the hints gets none that is harder than the `difficulty` of the puzzle.
After right entries of the player that the solver would have made later, no hint of a higher tier
than the rating is known on a puzzle that is rated easy, medium, hard or expert, in either game.
That is measured and not proven. Master is the highest rating, so no hint is above it, but after
such entries a hint on a master puzzle can be a what-if with a longer chain than the puzzle needs.

The notes of a board are checked like its cells. In the two-hand game they have no part in the hint.
In the three-hand game `notes[row][col]` lists the hands that the player still holds possible in the
cell, and an empty list means that the cell has no note. A note shows that a hand is out when it is
not empty and does not hold the hand. The engine never believes a note and never calls one a
mistake; the notes only tell it which of its own eliminations the player has:

- An elimination of the way from the givens to the solution that the notes show is taken as known.
- A step that does nothing but rule out hands that the notes show is passed over, and the answer is
  the step after it.

So a page writes down what an accepted hint rules out: the note of the cell loses the hand, and a
note that was empty, or would become empty, becomes the two other hands. It keeps these notes and
sends them with every board, also when its player does not see them: without them, the hint after an
accepted elimination is that elimination again. In a game that is played by hints alone the hints
are then the steps by which the puzzle is rated, one by one.

After an entry of the player, the solver can be without a step on a board of a three-hand puzzle
that it solves from the givens. A *hint of last resort* can then rule out a hand that the board and
the notes rule out already, though only by a look through a sign at an empty neighbour. It is an
ordinary step, a `what-if-short` or a `what-if-long` with one action, and a page writes the
elimination down like any other. Only the assumption is unusual: it is a hand that is ruled out in
its cell already. The README of `guchopa-solver` has the
[definition](../guchopa-solver/README.md#a-hint-of-last-resort-with-three-hands).

The engine reads a note in these two places and nowhere else. After an entry of the player, and on a
puzzle that the solver does not rate, a hint can rule a hand out that neither of them brings back on
a later board. The note of it is then not taken as known, and the hint can be harder than the notes
would allow: most often a `linked-last-hand` where they allow a `last-hand`, and sometimes a what-if
where they allow an easy step. The
[record](../../docs/logic-solver-analysis.md#why-a-hint-reads-the-notes) says how often that was
seen in games with such entries. The answer does not tell that a note was not read.

### `info`

```json
{
  "engineVersion": "0.1.0",
  "generatorVersion": 5,
  "techniques": [{ "technique": "pair", "difficulty": "easy" }],
  "games": [
    {
      "rules": { "hands": 2 },
      "sizes": [{ "size": 4, "styles": [{ "style": "classic", "difficulties": ["easy"] }] }]
    },
    {
      "rules": { "hands": 3 },
      "sizes": [{ "size": 6, "styles": [{ "style": "classic", "difficulties": ["easy"] }] }],
      "techniques": [{ "technique": "sign", "difficulty": "easy" }]
    }
  ]
}
```

`games` is the capability table of the generator: `generate` serves a request if and only if its
game, its size and its style are listed and its difficulty, if it has one, is among `difficulties`.

| Hands | Size | `mixed` | `sign-heavy` | `classic` |
|---|---|---|---|---|
| 2 | 4 | easy, medium, expert | easy, medium, expert, master | easy |
| 2 | 6 | easy to master | easy to master | easy, medium |
| 2 | 8 | easy to master | easy to master | easy, medium, master |
| 2 | 10, 12 | easy to master | easy to master | easy, medium, hard, master |
| 3 | 6 | easy, medium, hard, master | easy, medium, hard, master | easy |
| 3 | 9 | easy to master | easy to master | easy, hard, master |

`techniques` is the whole ladder of a game, the cheapest technique first. That of the two-hand
game, with fifteen techniques, stands at the top. That of the three-hand game, with thirteen, stands
in the entry of the game, and the entry of the two-hand game has none.

`difficulties` lists what a request can ask for, which is what the generator reaches often enough.
It does not list every rating that an answer can have: a puzzle that is made without a difficulty
keeps the rating that it happens to get, and now and then that is one that the list of its size and
style lacks. With two hands, about 3 in a hundred mixed puzzles of size 4 are master puzzles and 3
or 4 in a hundred classic puzzles of size 8 are rated hard or expert. Of the classic puzzles of size
6, 1 or 2 in a hundred are rated above medium, and of those of size 10 and 12, about 1 in a hundred
is an expert puzzle. With three hands, 2 or 3 in a hundred classic puzzles of size 9 and hardly any
puzzle of size 6 with signs are expert puzzles; none is harder than the last difficulty of its list.
Do not look the `difficulty` of an answer up in the list of `info`.

### `solve`

The request holds a puzzle, and the answer is its solution as a list of rows, which is the form
that `solution` has in the answer of `generate`:

```json
[[1, 1, 0, 0], [0, 0, 1, 1], [0, 1, 1, 0], [1, 0, 0, 1]]
```

`generate` gives the solution next to the puzzle. This function is for a page that has only the
puzzle, for example because its server does not send the solution. The answer comes from the exact
solver, so a puzzle that the techniques do not solve has one too.

## Errors

A function that fails throws a plain object, not an `Error`:

```json
{ "code": "unsupported", "message": "puzzles of size 14 with 2 hands are not offered" }
```

| Code | Meaning |
|---|---|
| `invalid-request` | The request cannot be read or makes no sense: a field is missing, unknown or of another type, the seed is no number as described above, the game has no boards of the size, the board is not one of the puzzle, or its notes do not fit it. |
| `unsupported` | The request is well-formed, but `generate` does not offer the size, the style or the difficulty for the game. `hint` and `solve` never fail with it. |
| `target-not-reached` | None of the attempts of the generator gave a puzzle of the difficulty. |
| `no-solution`, `not-unique` | The puzzle of a hint, or the puzzle to solve, does not have exactly one solution. |
| `internal` | The engine failed without a fault of the request. |

The code is for the program and the message for a person. The message of a request that could
not be read comes from the reader of the data format and is not the same for JavaScript values
as for JSON; the module itself words the message for a request that is no plain object, and for a list
or anything else that is no plain object in the place of an object inside it.

`target-not-reached` is rare by design: a difficulty is offered only where the generator all
but always reaches it, so no seed with this answer is known.

Requests are read strictly. A request is an object with exactly its fields: a list of the field
values, an unknown field such as a misspelt `difficulty`, and `null` or `undefined` in the
place of an optional field are all refused with `invalid-request`. Leave an optional field out
instead.

A request is plain data, as `postMessage` delivers it and as `JSON.parse` returns it. The
request itself and the objects inside it, which are `rules`, `puzzle` with its `rules` and its
`signs`, and `board`, have to be plain objects. A list, a `Map` and a `Set` are refused in their
places, also when they hold pairs of field names and values, and so are a function and an object that
has a `toJSON`. A request whose reading throws, because of a getter or of a proxy, is refused with
`invalid-request` as well, with the message of the exception. The module cannot protect itself from
everything that is no data, such as a getter that throws only when it is read again: an exception of
that kind comes out as it is, and after some thousand of them the instance is of no use any more.

Every failure that a function knows of is thrown as the object above. If a call ever throws
anything else, such as a `RuntimeError` of WebAssembly, the instance of the module is broken
and must not be called again: load a new one, which in a browser means a new worker, or the page
anew.

## Time

The module runs the same code as the native engine and takes one and a half to two times as long for
most requests, and less than one and a half times for those of size 9 with three hands. The numbers
of this section were measured with Node.js on one machine, over the seeds from 0 on: 400 for every
request of the three-hand game and of the two-hand game up to size 8, and 100 at the sizes 10 and
12. Every call was made three to five times, and its shortest time counts. The numbers are what
these seeds took and no bounds. A call makes attempts until one has the difficulty that was asked
for, the seed decides how many, and the time grows with their number. A single attempt can take long
as well: with many signs at the sizes from 9 on, one for a master puzzle takes several times as long
as one for a hard or an expert puzzle, because the solver gets through with what-ifs there.
`generate` gives up after 300 attempts and no sooner.

With two hands on boards of size 4 and 6, `generate` takes less than 8 milliseconds on average for
every request. The slowest are a hard, an expert and a master puzzle in the mixed style at size 6,
which need about five to seven attempts on average, and a master puzzle with many signs. The slowest
call of these seeds took 35 milliseconds, with 34 attempts, and for no request did more than six
calls in a hundred take longer than 20.

At size 8 an attempt takes 16 to 33 milliseconds on average, and `generate` 16 to 64 for every
request but one: a master puzzle without signs takes about twelve attempts and 0.19 seconds on
average, and the slowest of these seeds took 59 attempts and 1.0 seconds. An easy or a medium puzzle
of that size takes 16 to 27 milliseconds on average, and its slowest seed took 0.15 seconds. The
slowest of the other requests are an expert and a hard puzzle in the mixed style, which take three
or four attempts on average: 64 and 52 milliseconds on average, more than 0.1 seconds for one seed
in five and for one in eight, and 0.34 and 0.46 seconds for the slowest of these seeds, with 17 and
20 attempts.

At size 10 `generate` takes 13 to 97 milliseconds on average, and at size 12 between 35 and 320. The
slowest requests of both sizes are a master puzzle with many signs and one without a difficulty in
that style. Nearly every one of their calls is a single attempt. They take about 0.1 seconds on
average at size 10 and 0.3 for the slowest seed, and about 0.3 seconds on average at size 12 and 0.8
for the slowest seed. Every other request takes less than 60 milliseconds on average at size 10 and
about 120 or less at size 12. An easy or a medium puzzle is nearly always the first attempt there,
and then takes much the same time for every seed: 14 to 47 milliseconds on average at size 10, 36 to
about 120 at size 12, and about 0.14 seconds for the slowest seed. The slowest seed for an expert
puzzle of size 12 in the mixed style took 17 attempts and about 0.7 seconds.

A device that is a few times slower than a desktop machine takes a second or more for the slow
seeds of the sizes from 8 on, and a call cannot be cancelled, so a caller should show that it is
working. The README of `guchopa-generator` tells where the time goes.

With three hands, the slowest requests of both sizes are those two as well: a master puzzle with
many signs and one without a difficulty in that style. At size 6 they take 16 and 15 milliseconds on
average, every other request less than 11, and the slowest call took 53. At size 9 both take 0.14
seconds on average, nearly always in a single attempt, and 0.52 seconds for the slowest seed. A
master puzzle in the mixed style and one without a difficulty in that style take 54 and 52
milliseconds on average and 0.22 seconds for the slowest seed. An expert puzzle in the mixed style
takes 41 milliseconds on average, because it needs between four and five attempts; one of these
seeds needed 33 attempts and 0.29 seconds. An expert puzzle with many signs takes 33 milliseconds on
average, and a master puzzle without signs, which needs about five attempts, 23. Every other request
of that size takes less than 20. The first puzzle of size 9 that a module makes takes a little more
than a tenth of a second longer, for a table that it then keeps.

`solve` takes less than 0.3 milliseconds on average for the puzzles of every request.

## Layout

- `src/api.rs`: the requests and the answers as Rust types, the functions `generate`, `hint`,
  `solve` and `info` on them, and `serve_generate`, `serve_hint`, `serve_solve` and
  `serve_info`, which read a request from any data format of `serde` and write the answer to any.
  Nothing in it knows WebAssembly, so the tests run natively.
- `src/bindings.rs`, compiled for WebAssembly only: the four exports and nothing else. They
  check that a request has plain objects where objects belong and that it can be read without an
  exception, pass it to the `serve_` functions through `serde-wasm-bindgen`, and set the panic hook
  that reports a defect of the engine on the console.

```rust
use guchopa_core::{Hands, Rules};
use guchopa_generator::Style;
use guchopa_solver::logic::Difficulty;
use guchopa_wasm::api::{ErrorCode, GenerateRequest, generate};

let mut request = GenerateRequest {
    rules: Rules { hands: Hands::Two },
    size: 6,
    seed: 1,
    difficulty: Some(Difficulty::Hard),
    style: Style::Mixed,
};
let result = generate(&request).expect("the request is offered");
assert_eq!(result.difficulty, Difficulty::Hard);
assert_eq!(result.stats.attempts, 3);

request.size = 14;
assert_eq!(generate(&request).unwrap_err().code, ErrorCode::Unsupported);
```

## The contract file

`tests/fixtures/contract.json` holds named calls with their answers: `info` and, for each of the two
games, puzzles of every size, style and difficulty, a hint of every kind with a step of every
technique and of every kind of reason that they have, counts of groups and rectangles with every
kind of group and of side, chains with a move of each technique that a what-if follows and one of
more than twelve deductions, the solution of a puzzle of every size and of one that the techniques
do not solve, and an error of every code that a caller can provoke. For the three-hand game that
includes every reason why a cell cannot hold a hand, every way in which a what-if ends, steps that
fill cells, rule hands out and do both, boards whose notes a hint cites, one with a step that the
notes show already, and a hint of last resort. The names of the calls of that game have
`three-hands` in them. `tests/contract.rs` makes the calls natively and compares the answers with
the file.

After a change that is meant to move an answer, write the file anew and review the difference:

```bash
GUCHOPA_UPDATE_FIXTURES=1 cargo test -p guchopa-wasm --test contract
```

## The tests of the built module

The tests in `tests/node` run in Node.js, 22 or later, without any package. They need the module as
`wasm-pack` builds it:

```bash
wasm-pack build crates/guchopa-wasm --target web --release
node --test "crates/guchopa-wasm/tests/node/*.test.mjs"
```

`contract.test.mjs` replays the contract file on the module, which has to give the same results, and
errors with the same codes. `requests.test.mjs` has the requests that only JavaScript can make, such
as a list or a `Map` in the place of an object and a getter that throws: each has to come back as an
error with a code, and the module has to go on after thousands of them.
