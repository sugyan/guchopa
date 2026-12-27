# guchopa-wasm

The guchopa puzzle engine as a WebAssembly module: the generator, the hints of the logic solver
and the exact solver behind four functions that take and return plain JavaScript values. The web
app calls the first three of them, all but `solve`, from a Web Worker.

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

The values are those of the engine contract, which the player package `guchopa-player` defines
as TypeScript types. Puzzles, boards and their parts have the JSON shapes of `guchopa-core`,
hints and steps those of `guchopa-solver`; both crates list them in their README.

### `generate`

```json
{ "rules": { "hands": 2 }, "size": 4, "seed": "0", "difficulty": "medium", "style": "mixed" }
```

- `rules.hands` names the game: `2` for rock and paper, `3` for the game with scissors.
- `seed` is a whole number from 0 to 18446744073709551615 as text, in decimal digits and in the
  one way to write it: without a sign, a space or a leading zero. It is text because a number of
  JavaScript cannot hold every seed.
- `difficulty` is `easy`, `medium`, `hard`, `expert` or `master`. Without it a two-hand puzzle may
  have any rating, and a three-hand puzzle any one up to the last difficulty that `info` lists for
  its size and style.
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
  "generatorVersion": 3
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
  step that the logic solver takes first on the board, with the reason that makes it right. An action
  puts a hand into a cell (`place`) or, in the three-hand game, says that a cell does not hold one
  (`eliminate`);
- `{ "kind": "solved" }`;
- `{ "kind": "stuck" }`: no technique applies, and no what-if of any length. This is the
  answer for puzzles that the solver does not rate. No board of a puzzle that `generate` made
  is known to have it, but nothing rules one out, so a caller needs an answer for it, such
  as revealing a cell.

The length of a chain is the number of its deductions: the runs of moves with the same round
and the same reason, which stand together in the chain. A step of `what-if-long` usually has a
chain of 5 to 12 deductions, which is as far as the solver goes when it rates a puzzle. Where
every what-if of a board is longer, which right entries of a player can bring about on a
puzzle rated master, the hint is the shortest of them all the same, with a chain of 13
deductions or more. With three hands, a cell that is left without a hand and a line that is left
without a place for one count as one deduction more, and entries of a player can, very rarely,
bring about a `what-if-long` on a puzzle rated expert.

The notes of a board are checked like its cells. In the two-hand game they have no part in the hint.
In the three-hand game `notes[row][col]` lists the hands that the player still holds possible in the
cell, and an empty list means that the cell has no note. A note shows that a hand is out when it is
not empty and does not hold the hand. The engine never believes a note and never calls one a
mistake; the notes only tell it which of its own eliminations the player has:

- An elimination of the way from the givens to the solution that the notes show is taken as known.
- A step that does nothing but rule out hands that the notes show is passed over, and the answer is
  the step after it.

So a page writes down what an accepted hint rules out: the note of the cell loses the hand, and a
note that was empty, or would become empty, becomes the two other hands. In a game that is played
by hints alone the hints are then the steps by which the puzzle is rated, one by one.

### `info`

```json
{
  "engineVersion": "0.1.0",
  "generatorVersion": 3,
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
| 2 | 4 | easy, medium, expert | easy, medium, expert | easy |
| 2 | 6 | easy to master | easy to master | easy, medium |
| 2 | 8 | easy to master | easy to master | easy, medium, expert |
| 2 | 10, 12 | easy to master | easy to master | easy to master |
| 3 | 6 | easy to expert | easy to expert | easy |
| 3 | 9 | easy to expert | easy to expert | easy, hard, expert |

`techniques` is the whole ladder of a game, the cheapest technique first. That of the two-hand
game, with fourteen techniques, stands at the top. That of the three-hand game, with twelve, stands
in the entry of the game, and the entry of the two-hand game has none. Ratings and hints go by the
ladder, so that of the three-hand game ends with a `master` technique although no style lists
`master`.

`difficulties` lists what a request can ask for, which is what the generator reaches often
enough. It does not list every rating that an answer can have: a puzzle that is made without a
difficulty keeps the rating that it happens to get, and now and then that is one that the list
of its size and style lacks. With two hands, about 3 in a hundred classic puzzles of size 8 are
rated hard or master, and about 1 in seventy of size 6 is rated above medium; about 1 in a
hundred sign-heavy puzzles of size 4 and about 1 in 600 mixed puzzles of that size are master
puzzles. The other lists of that game have every rating that their puzzles get. With three
hands no such puzzle is harder than the last difficulty of its list. Do not look the
`difficulty` of an answer up in the list of `info`.

### `solve`

The request holds a puzzle, and the answer is its solution as a list of rows, which is the form
that `solution` has in the answer of `generate`:

```json
[[1, 1, 0, 0], [0, 0, 1, 1], [0, 1, 1, 0], [1, 0, 0, 1]]
```

The player component needs the solution next to the puzzle. This function is for a host that has
only the puzzle, for example because its server does not send the solution. The player never
calls it, so it is no part of the engine contract. The answer comes from the exact solver, so a
puzzle that the techniques do not solve has one too.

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
and must not be called again: load a new one, which in a browser means a new worker.

## Time

The module runs the same code as the native engine, about two times slower. The numbers of this
section were measured with Node.js over 400 seeds per request, those of the two-hand game on a
desktop machine. The two-hand puzzles of size 10 and 12 and the expert puzzles of size 8
without signs were measured on another machine, over 100 seeds per request. The numbers are
what these seeds took and no bounds: a call makes attempts until one has the difficulty that
was asked for, the seed decides how many, and the time grows with their number. `generate`
gives up after 300 attempts and no sooner.

With two hands on boards of size 4 and 6, `generate` takes less than 10 milliseconds on average for
every request, and no call of these seeds took 20, except for a hard and a master puzzle in the
mixed style at size 6. These need 7 and 8.5 attempts on average, one master puzzle in twenty
took more than 20 milliseconds, and the slowest calls took 53 and 48 milliseconds, with 74
and 53 attempts. Over 10,000 seeds the number of their attempts falls off as it does for
independent attempts: one call in 450 and one in 135 makes more than 40 attempts, and the
most were 74 and 106, which took 53 and about 85 milliseconds.

At size 8 an attempt takes 12 to 27 milliseconds on average, and `generate` 12 to 50 for every
request but one: an expert puzzle without signs takes thirteen attempts and 0.17 seconds on
average, and the slowest of these seeds took 43 attempts and 0.56 seconds. An easy or a medium
puzzle of that size takes 21 or less on average. With signs it is nearly always the first
attempt, and the slowest call of these seeds took 71 milliseconds. Without signs a medium
puzzle needs an attempt and a half on average, and one of these seeds needed seven attempts and
0.13 seconds; no other easy or medium call took 0.1 seconds. The slowest of the other requests
are a master and a hard puzzle in the mixed style at size 8, which take three attempts on
average: 49 and 41 milliseconds on average, more than 0.1 seconds for one seed in ten and for
one in fourteen, and 0.28 and 0.35 seconds for the slowest of these seeds, with 14 and 20
attempts.

At size 10 `generate` takes 10 to 112 milliseconds on average, and at size 12 between 27 and 229.
An easy or a medium puzzle is nearly always the first attempt there and takes much the same time
for every seed: 38 milliseconds or less on average at size 10, 99 or less at size 12, and never
more than 0.12 seconds. The slowest requests are a master puzzle with many signs and one without
a difficulty in that style, with 0.1 seconds on average at size 10 and 0.23 at size 12. The
slowest of these seeds took 0.73 and 0.58 seconds, with one attempt each. A master puzzle of
size 10 without signs needs between ten and eleven attempts and 0.11 seconds on average, and up
to 61 attempts and 0.61 seconds.

A device that is a few times slower than a desktop machine takes a second or more for the slow
seeds of the sizes from 8 on, and a call cannot be cancelled, so a caller should show that it is
working. The README of `guchopa-generator` tells where the time goes.

With three hands, `generate` takes less than 10 milliseconds on average for every request at size 6,
and the slowest call took 35. At size 9 the slowest requests are an expert puzzle with many signs
and one without a difficulty in that style, with 38 and 35 milliseconds on average and 0.12 seconds
for the slowest seed. An expert puzzle without signs takes 20 milliseconds on average, because it
needs between seven and eight attempts; one of these seeds needed 56 attempts and 0.12 seconds.
Every other request of that size takes less than 18 milliseconds on average. The first puzzle of
size 9 that a module makes takes about a tenth of a second more, for a table that it then keeps.

`solve` takes well below a millisecond for a puzzle of `generate`, at every size.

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
technique and of every kind of reason that they have, chains with a move of each technique that a
what-if follows, the solution of a puzzle of every size and of one that the techniques do not
solve, and an error of every code that a caller can provoke. For the three-hand game that includes
every reason why a cell cannot hold a hand, every way in which a what-if ends, steps that fill
cells, rule hands out and do both, boards whose notes a hint cites, and one with a step that the
notes show already. The names of the calls of that game have `three-hands` in them.
`tests/contract.rs` makes the calls natively and compares the answers with the file.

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
