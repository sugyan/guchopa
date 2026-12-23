# guchopa-wasm

The guchopa puzzle engine as a WebAssembly module: the generator, the hints of the logic solver
and the exact solver behind four functions that take and return plain JavaScript values. The web
app calls the first three of them, all but `solve`, from a Web Worker.

```bash
wasm-pack build crates/guchopa-wasm --target web --release
```

builds the module together with the JavaScript that loads it and with TypeScript declarations.
The module needs no source of entropy and no clock: a seed gives the same puzzle in a browser as
natively.

## The functions

| Function | Answer |
|---|---|
| `generate(request)` | The puzzle of a seed with its solution and its rating. |
| `hint({ puzzle, board })` | What a player should do next on a board. |
| `info()` | The versions, the ladder of techniques and what `generate` offers. |
| `solve({ puzzle })` | The solution of a puzzle that comes without it. |

The values are those of the engine contract, which the player package `guchopa-player` defines
as TypeScript types. Puzzles, boards and their parts have the JSON shapes of `guchopa-core`,
hints and steps those of `guchopa-solver`; both crates list them in their README.

### `generate`

```json
{ "rules": { "hands": 2 }, "size": 4, "seed": "0", "difficulty": "medium", "style": "mixed" }
```

- `seed` is a whole number from 0 to 18446744073709551615 as text, in decimal digits and in the
  one way to write it: without a sign, a space or a leading zero. It is text because a number of
  JavaScript cannot hold every seed.
- `difficulty` is `easy`, `medium`, `hard`, `expert` or `master`; without it the puzzle may have
  any rating.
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
one and any of the five otherwise. `seed` and `style` repeat the request, with the style that was used if the request named
none. `stats.attempts` counts the puzzles that the generator made until one had the difficulty.
`generatorVersion` tells for how long the seed keeps its puzzle: a generator with another
version may give another one.

### `hint`

The request holds a puzzle and a board of the player, which has the givens of the puzzle and
any number of entries. The answer is one of

- `{ "kind": "mistakes", "cells": [...] }`: the filled cells that do not hold the hand of the
  solution;
- `{ "kind": "step", "step": { "technique": ..., "actions": [...], "reason": ... } }`: the
  step that the logic solver takes first on the board, with the reason that makes it right;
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
deductions or more.

The notes of a board are checked like its cells and have no part in the hint.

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
    }
  ]
}
```

`techniques` is the whole ladder of the two-hand game, the cheapest technique first, and `games`
is the part of the capability table of the generator that the module serves, which is that game
alone: `generate` serves a request if and only if its game, its size and its style are listed and
its difficulty, if it has one, is among `difficulties`.

`difficulties` lists what a request can ask for, which is what the generator reaches often
enough. It does not list every rating that an answer can have: a puzzle that is made without a
difficulty keeps the rating that it happens to get, and now and then that is one that the list
of its size and style lacks. About 11 in a hundred classic puzzles of size 8 are rated above
medium, and so is about 1 in seventy of size 6; about 1 in a hundred sign-heavy puzzles of
size 4 and about 1 in 600 mixed puzzles of that size are master puzzles. The other lists have
every rating that their puzzles get. Do not look the `difficulty` of an answer up in the list
of `info`.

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
{ "code": "unsupported", "message": "puzzles of size 10 with 2 hands are not offered" }
```

| Code | Meaning |
|---|---|
| `invalid-request` | The request cannot be read or makes no sense: a field is missing, unknown or of another type, the seed is no number as described above, the game has no boards of the size, or the board is not one of the puzzle. |
| `unsupported` | The request is well-formed, but `generate` does not offer the game, the size, the style or the difficulty, or `hint` or `solve` got a puzzle of the three-hand game. |
| `target-not-reached` | None of the attempts of the generator gave a puzzle of the difficulty. |
| `no-solution`, `not-unique` | The puzzle of a hint, or the puzzle to solve, does not have exactly one solution. |
| `internal` | The engine failed without a fault of the request. |

The code is for the program and the message for a person. The message of a request that could
not be read comes from the reader of the data format and is not the same for JavaScript values
as for JSON; the module itself words the message for a request that is no object.

`target-not-reached` is rare by design: a difficulty is offered only where the generator all
but always reaches it, so no seed with this answer is known.

Requests are read strictly. A request is an object with exactly its fields: a list of the field
values, an unknown field such as a misspelt `difficulty`, and `null` or `undefined` in the
place of an optional field are all refused with `invalid-request`. Leave an optional field out
instead.

A request is plain data, as `postMessage` delivers it and as `JSON.parse` returns it. The
request itself has to be an object that cannot be iterated: a list, a `Map` and a `Set` are
refused, also when they hold pairs of field names and values. Further inside, only the shape
is checked, and a `Map` is still read like an object there. A request whose reading throws,
because of a getter or of a proxy, is refused with `invalid-request` as well, with the message
of the exception.

Every failure that a function knows of is thrown as the object above. If a call ever throws
anything else, such as a `RuntimeError` of WebAssembly, the instance of the module is broken
and must not be called again: load a new one, which in a browser means a new worker.

## Time

The module runs the same code as the native engine, about two times slower. The numbers of
this section were measured with Node.js on a desktop machine over 400 seeds per request. They
are what these seeds took and no bounds: a call makes attempts until one has the difficulty
that was asked for, the seed decides how many, and the time grows with their number.
`generate` gives up after 300 attempts and no sooner.

On boards of size 4 and 6, `generate` takes less than 10 milliseconds on average for every
request, and no call of these seeds took 20, except for a hard and a master puzzle in the
mixed style at size 6. These need 7 and 8.5 attempts on average, one master puzzle in twenty
took more than 20 milliseconds, and the slowest calls took 53 and 48 milliseconds, with 74
and 53 attempts. Over 10,000 seeds the number of their attempts falls off as it does for
independent attempts: one call in 450 and one in 135 makes more than 40 attempts, and the
most were 74 and 106, which took 53 and about 85 milliseconds.

At size 8 an attempt takes 12 to 27 milliseconds on average and `generate` 12 to 50. An easy
or a medium puzzle of that size takes 21 or less on average. With signs it is nearly always
the first attempt, and the slowest call of these seeds took 71 milliseconds. Without signs a
medium puzzle needs an attempt and a half on average, and one of these seeds needed seven
attempts and 0.13 seconds; no other easy or medium call took 0.1 seconds. The slowest
requests are a master and a hard puzzle in the mixed style at size 8, which take three
attempts on average: 49 and 41 milliseconds on average, more than 0.1 seconds for one seed in
ten and for one in fourteen, and 0.28 and 0.35 seconds for the slowest of these seeds, with
14 and 20 attempts. A device that is a few times slower than a desktop machine takes a second
or more for such a seed, and a call cannot be cancelled, so a caller should show that it is
working. The README of `guchopa-generator` tells where the time goes.

`solve` takes well below a millisecond for a puzzle of `generate`, at every size.

## Layout

- `src/api.rs`: the requests and the answers as Rust types, the functions `generate`, `hint`,
  `solve` and `info` on them, and `serve_generate`, `serve_hint`, `serve_solve` and
  `serve_info`, which read a request from any data format of `serde` and write the answer to any.
  Nothing in it knows WebAssembly, so the tests run natively.
- `src/bindings.rs`, compiled for WebAssembly only: the four exports and nothing else. They
  check that a request is an object and that it can be read without an exception, pass it to
  the `serve_` functions through `serde-wasm-bindgen`, and set the panic hook that reports a
  defect of the engine on the console.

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

request.size = 10;
assert_eq!(generate(&request).unwrap_err().code, ErrorCode::Unsupported);
```

## The contract file

`tests/fixtures/contract.json` holds named calls with their answers: `info`, puzzles of every
size, style and difficulty, a hint of every kind with a step of every technique of the two-hand
game and of every kind of reason that they have, chains with a move of each of the nine
techniques that a what-if follows there, the solution of a puzzle of every size and of one that
the techniques do not solve, and an error of every code that a caller can provoke.
`tests/contract.rs` makes the calls natively and compares the answers with the file. The file is
made for both sides of the boundary: a test of the web packages can check it against the types
of the contract and replay it on the built module, which has to give the same results and errors
with the same codes.

After a change that is meant to move an answer, write the file anew and review the difference:

```bash
GUCHOPA_UPDATE_FIXTURES=1 cargo test -p guchopa-wasm --test contract
```
