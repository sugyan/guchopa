# guchopa-web

The web app of [guchopa](../../README.md): a page around `PuzzleApp` of
[guchopa-player](../player/README.md) that keeps the address bar in step with the puzzle on show.
The package is private; it is built as a static site.

## Links

The start page shows the form for a new puzzle. A generated puzzle has an address of its own:

```
/?size=6&difficulty=hard&style=mixed&seed=123
```

| Parameter    | Values                                        | Meaning                                                          |
| ------------ | --------------------------------------------- | ---------------------------------------------------------------- |
| `size`       | a whole number                                | The side of the board. Required.                                 |
| `seed`       | a whole number from 0 to 18446744073709551615 | The seed of the puzzle. Required.                                |
| `difficulty` | `easy`, `medium`, `hard`, `expert`, `master`  | Optional. Without it the puzzle has whatever difficulty came up. |
| `style`      | `mixed`, `sign-heavy`, `classic`              | Optional. The clue style; `mixed` unless stated.                 |
| `hands`      | `2`, `3`                                      | Optional. The game; `2` unless stated.                           |

The same link always leads to the same puzzle, because the address holds the seed that was
actually used, also when it was drawn at random. The game in progress is not part of a link: a
reload shows the puzzle as it was posed.

A link is read strictly. When a parameter of the table is missing where it is required, repeated,
or has a value that cannot be right, the page shows the form instead of a puzzle that was not
meant. Other parameters are ignored.

A link that reads well but asks for something the engine does not offer leads to the nearest
puzzle that it offers: the nearest size, mixed clues in place of a style that the size does not
have, and any difficulty in place of one that the size and style do not reach, always with the
seed of the link. The address is corrected in place, without a new entry of the history, so it
says what is on show.

Every generated puzzle and every return to the form is an entry of the history of the browser, so
the back and forward buttons move between them. A step through the history generates the puzzle
of the address again; it starts fresh.

## Structure

- `src/main.tsx` creates the engine and mounts the app.
- `src/engine/` is the engine of the app: the WebAssembly module of the Rust engine
  (`crates/guchopa-wasm`) in a Web Worker, behind the `Engine` interface of the player.
  - `index.ts` is the one place where the engine is made, and the only module that the rest of
    the app imports.
  - `wasm-engine.ts` is the page's side: it sends every call to the worker as a message and
    matches the answers by a number. A call that fails rejects with an `Error` that carries the
    error code of the engine. An engine that could not be loaded rejects every call until it is
    started anew, which the "Try again" button of the app does.
  - `worker.ts` loads the module, says once whether that worked, and answers the requests in
    their order with `serve.ts`. `protocol.ts` holds the messages of both sides.
  - `pkg/` is the built module, written by `npm run build:wasm` and not kept in git.
- `src/App.tsx` renders `PuzzleApp` and applies the address: it reads the request of a link,
  pushes history entries and follows the back and forward buttons.
- `src/url.ts` reads a request from the query of a link and writes it back, as pure functions.
- `src/gallery.tsx` is a development page, served as `/gallery.html` by the development server
  only. It shows the player and the app in states that are tedious to reach by hand: every
  fixture, both themes, a hint of every kind, and the form on engines that offer more than the
  fixtures, that are slow or that fail. It uses the fixture engine of `guchopa-player/testing`
  and needs no WebAssembly. Its query parameters are described at the top of the file.
- `e2e/` holds the browser tests, which run the built app with the real engine. `contract.ts`
  reads the puzzles they play from `crates/guchopa-wasm/tests/fixtures/contract.json`, the calls
  of the engine with their answers that the Rust side pins.

## Development

Run these from the root of the repository:

```bash
npm install
npm run build:wasm   # the WebAssembly engine, into packages/web/src/engine/pkg
npm run dev          # development server; reads the player from its sources
npm run check        # lint, formatting, types and unit tests of every package
npm run build        # the player library, then the app in packages/web/dist
npm run e2e          # browser tests, against the production build
```

`build:wasm` needs the Rust toolchain of the repository and
[wasm-pack](https://github.com/drager/wasm-pack). Run it once before the other scripts and again
after a change to the Rust crates. A script that needs the module and does not find it stops with
a line that says so.

The browser tests build the app and serve it on port 4173; they never use a server that is
already running, which could serve an older build. Set `E2E_PORT` when that port is taken:

```bash
E2E_PORT=4273 npm run e2e
```

The production build uses the built player package, as another app would. The bundler gives the
worker and the `.wasm` file addresses of their own and writes them into the code that loads
them. Set `BASE_PATH` for a host that does not serve the app from the root of its domain:

```bash
BASE_PATH=/guchopa/ npm run build
```
