# guchopa-web

The web app of [guchopa](../../README.md): a page around `PuzzleApp` of
[guchopa-player](../player/README.md) that keeps the address bar in step with the puzzle on show.
The puzzles and the hints come from the Rust engine of the project, which the page runs as a
WebAssembly module in a Web Worker; nothing is asked of a server. The package is private; it is
built as a static site.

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
meant, with a line that says that the link does not lead to a puzzle. The address stays as it is,
so that the mistake can be seen and corrected. Other parameters are ignored.

A link that reads well but asks for something the engine does not offer leads to the nearest
puzzle that it offers: the nearest size, mixed clues in place of a style that the size does not
have, and the hardest difficulty below one that the size and style do not offer, or the easiest
one where none is below it, always with the seed of the link. The address is corrected in place,
without a new entry of the history, so it says what is on show.

A link without a difficulty leads to a puzzle of whatever rating came up for its seed. That can
be a rating that cannot be asked for with the size and style of the link: the engine lists the
difficulties that it can aim at, and with two hands a seed now and then gives a puzzle that is harder
than all of them. A three-hand puzzle is never harder than the last difficulty of its list. The badge
and the title of the page show the rating; the address stays without one. The form starts with the
easiest puzzles, so it makes such a link only for a visitor who chose "Any".

Every generated puzzle and every return to the form is an entry of the history of the browser, so
the back and forward buttons move between them. A step through the history generates the puzzle
of the address again; it starts fresh. The title of the page names the puzzle on show, for example
`6 × 6 Hard, seed 123 · guchopa` or `6 × 6 Hard with three hands, seed 123 · guchopa`, so the entries
can be told apart in the history and in the tabs of the browser.

## Room on the page

`src/app.css` fits the board to the height of the window (`--guchopa-board-max`), so that everything
from the board to the controls is in view on a desktop screen. The board of the three-hand game leaves
room for the palette under it as well. On a phone with a window of 360 by 740 pixels both games show
everything from the board to the controls without scrolling, and the form shows everything down to its
button.

The board has a least size, which keeps its cells large enough wherever the window is wide enough
for it: with three hands 44 pixels for a cell of 6 by 6 and 32 pixels for one of 9 by 9. With two hands
no cell is ever smaller than 32 pixels. The board of 10 by 10 cells is 356 pixels wide then and takes a
part of the margins of the page, so it is whole in a window of 360 pixels. The board of 12 by 12 cells
needs 428 pixels. In a narrower window it scrolls sideways inside its frame, which goes from edge to
edge of the window, while the page stays where it is. A hint scrolls it to the cells that it marks, and
a check to the wrong entries that it finds.

The line that answers a press stands under the controls, and the banner of a solved board, which is
higher, takes its place. A window of 740 pixels has room for the banner in both games; under the board of
12 by 12 cells the line that names the puzzle is then below the window. In a lower one, such as that of a
small laptop or of a phone that shows the bars of its browser, the page scrolls just far enough to show
the line or the banner when it appears, and the board stays in view with it down to a height of about 610
pixels.

## The engine

The app takes its puzzles and its hints through the `Engine` interface of the player. Its engine
is the WebAssembly module of `crates/guchopa-wasm`, of whose exports it uses `info`, `generate` and
`hint`. The module serves both games, so the form offers the three-hand game as well.

- `npm run build:wasm` builds the module with wasm-pack into `src/engine/pkg/`: a `.wasm` file
  and the JavaScript that loads it. The directory is not kept in git.
- `src/main.tsx` creates the engine once, before React renders. That starts a module worker,
  which loads the module while the page is drawn. The bundler builds the worker as a file of its
  own and gives the `.wasm` file an address next to it, so both are found under whatever path the
  app is served from.
- The worker posts one message that says whether the module could be loaded. From then on the
  page sends every call as a message with a number, and the worker answers the calls in their
  order with a message that carries the same number. Calls made before the module is ready wait
  for it.
- A call that the engine refuses rejects with an `Error` that carries the error code of the
  engine, which `engineErrorCode` of the player reads.
- When the module cannot be loaded, every call is rejected and the app says that the generator
  could not be started. Its "Try again" button starts a new worker. The app offers the same
  button when the module has not arrived after six seconds; the worker that still waits for it
  is then replaced. The reason of a failure is written to the console.
- A worker that dies after it has worked is replaced by the next call. When the replacement
  cannot load the module, that call fails and the call after it starts another worker.
- A module that throws anything but an error of the engine, the plain object with a code and a
  message, has broken: a trap after a panic, for example, leaves it in a state that nobody knows.
  The worker does not call such a module again. It marks the answer to that request as fatal and
  answers every request that is already on its way in the same way. The page rejects the call
  that met the failure and the calls that still wait, all with the code `internal`, stops the
  worker and starts a new one with the next call.
- The engine has no cancellation. A request that is no longer wanted is answered all the same,
  and the answer is dropped. The request that follows it waits that long: a few milliseconds for the
  sizes 4 and 6, and less than a tenth of a second for most puzzles of the sizes 8 to 12; the first
  puzzle of size 9 takes about a tenth of a second more. Two kinds of requests take longest in Chromium
  on a desktop machine. Master puzzles of 12 by 12 cells with mostly signs take 0.2 seconds on average,
  because every attempt is a long one. Expert puzzles of 8 by 8 cells without signs take 0.16 seconds,
  because the generator needs many attempts. Either takes up to 0.7 seconds for one seed in a hundred or
  two. The [README of the module](../../crates/guchopa-wasm/README.md) has the measurements.

## Structure

- `src/main.tsx` creates the engine and mounts the app.
- `src/engine/` is the engine of the app, behind the `Engine` interface of the player.
  - `index.ts` is the one place where the engine is made, and the only module that the rest of
    the app imports.
  - `wasm-engine.ts` is the page's side: it sends every call to the worker and matches the
    answers. An engine that could not be loaded rejects every call until it is started anew:
    by the visitor, or by the next call once an engine has worked on this page.
  - `worker.ts` loads the module, says once whether that worked, and answers the requests in
    their order with `serve.ts`, which also keeps a module that broke from being called again.
    `protocol.ts` holds the messages of both sides.
  - `pkg/` is the built module.
- `index.html` holds, inside the element that the app renders into, what the page shows until its
  script has run: the header and the line of an app that waits, in the places where the app shows
  them next, and a line for a browser without scripts. A test holds it to the header of the app.
  `public/favicon.svg` is the icon of the page.
- `src/App.tsx` renders `PuzzleApp` and applies the address: it reads the request of a link,
  pushes history entries, follows the back and forward buttons and sets the title of the page.
- `src/url.ts` reads a request from the query of a link and writes it back, as pure functions.
- `src/gallery.tsx` is a development page, served as `/gallery.html` by the development server only.
  It shows the player and the app in states that are tedious to reach by hand: every fixture of both
  games, with and without automatic candidates, both themes, a hint of every kind, and the form on
  engines that offer more than the fixtures, that are slow or that fail. It uses the fixture engine
  of `guchopa-player/testing` and needs no WebAssembly. Its query parameters are described at the
  top of the file.
- `contract/` holds the tests that put the Rust engine and the TypeScript player side by side;
  the next section describes them.
- `e2e/` holds the browser tests, which run the built app with the real engine. `contract.ts`
  reads the puzzles they play from the contract file of the engine. `smoke.spec.ts` plays one
  small puzzle by mouse, touch and keyboard, `app.spec.ts` covers the form, the links, the
  history, the hint panel and the board of every size on a phone, and `engine.spec.ts` shows every
  puzzle of the contract file, solves puzzles of the two-hand game by their hints alone and by the
  keyboard alone, and blocks the `.wasm` file to see the app report it and recover. The puzzles of
  10 by 10 and 12 by 12 cells are among those that hints solve on a phone, with every cell that a hint
  fills in view. It also lets the module of the first worker
  throw like a trap, to see that one hint fail and the next one come from a new worker.
  `three-hands.spec.ts` does the same for the other game: a puzzle of every size and style from the
  form, whole games by touch with the palette and with notes, by hints alone with and without
  automatic candidates, and by the keyboard alone, the way from one game to the other and back, and
  the room on the page. It also holds the hint panel of both games to its place from frame to frame.
  `hints.ts` reads the panel for both files and expects the board to change as the last frame of a
  hint says. A few tests need a puzzle that only some seeds give: a rating that cannot be asked for,
  a game with a hint of each of the two techniques that are explained in stages, a board whose hint
  is a chain of more than 12 deductions, three-hand games with few hints, and one with a hint that is
  much longer than its room. `contract.ts` names those seeds with the version of the generator
  that they were found with, and says how to find others.
- `scripts/require-wasm.js` stops a script that needs the module when it has not been built or is
  older than the Rust sources, which `scripts/wasm-state.js` finds out, and
  `scripts/generate-contract.js` writes the contract file as a TypeScript module.

## The engine and the player, held to each other

The engine is written in Rust and the player in TypeScript, and the contract between them, the
JSON shapes and the `Engine` interface, is written down twice. The file
`crates/guchopa-wasm/tests/fixtures/contract.json` holds named calls of the engine with their
answers; a test of the Rust side pins it against the native engine. The tests in `contract/` take
it from there. They run in Node on the module that `build:wasm` built, as a part of `npm test`.

- **The types.** `npm run generate:contract` writes the file as the TypeScript module
  `contract/generated/entries.ts`, every entry as a literal that has to satisfy the types of the
  player: the request of its call and its answer or its error. `npm run typecheck` compiles the
  module, so a field that the two sides name or type differently is a compile error that names
  the entry. The scripts `lint` and `typecheck` write the module anew before they run; it is not
  kept in git. `types.test.ts` shows that the check bites: it compiles copies of the module with
  one flaw each, such as a misspelt technique or a missing field, and expects each to be refused.
- **The answers.** `replay.test.ts` makes every call of the file on the module and compares the
  answer with the file, directly and through the function that answers the messages of the
  worker. The calls of `solve` are made directly only: the app does not use that function of the
  module. An error has to be a plain object with the code of the file. The message of an error
  is compared as well, except where the request could not be read at all: that message comes
  from the reader of the data and differs between JSON and JavaScript values.
- **Requests that only JavaScript can make.** `requests.test.ts` puts lists, a `Map` and a getter
  that throws into the places of a request where an object belongs. Each has to come back as an
  error with a code, and the module has to go on after thousands of them.
- **Whole games.** `certificates.test.ts` generates puzzles of both games in every size, every
  style and every difficulty that the engine says it offers, and plays each to the end by its hints,
  through the reducer of the player. Every step has to pass `verifyStep` of the player, which checks a
  step by its own reason without a solver, with three hands also by the notes of the game; every list
  of a step has to be in the order that the contract fixes (`order.ts`), which goes down to the order
  of the deductions inside a round of a what-if, and inside the board (`places.ts`); `hintFrames` has to turn the step into frames
  that point at cells of the board, and the reason of every move of a what-if has to hold on
  the board that its frame shows; the game has to end in the solution of the engine, and the
  hardest technique among the steps has to have the difficulty that the engine gave the puzzle. A
  three-hand game has to have the same hints with automatic candidates and without.
  Wrong entries have to come back as exactly the cells that `findMistakes` of the player finds.
  One more test looks, on the smallest board, for a two-hand puzzle without a wanted difficulty
  whose rating is not among the difficulties that the engine lists for its size and style, and plays
  it like the others: the list says what can be asked for, not what a rating can be. With three hands
  no such puzzle may be harder than the last difficulty of its list.
  The hints of the contract file go through the same checks on the boards of their calls. One in each
  game is a what-if of more than 12 deductions, which no rating follows and which the engine gives
  where nothing shorter is left; their games are played on to the end.
- **The canned data of the player.** `player-data.test.ts` shows the fixtures and the sample steps
  of `guchopa-player/testing` to the engine: the fixture engine has to list the techniques of the
  real one with their tiers and to have a three-hand puzzle for everything that the real one offers
  in that game, and every fixture has to have the solution that the engine finds and to be solved by
  the hints of the engine with the difficulty that the fixture states. Every sample step has to stand
  on a board that the engine finds no mistake on, and to keep the order and the places of the
  contract. The hand-built samples of a `last-pair` and of a `group-count` are compared with what the
  engine gives: some with the shape of an answer in the contract file, some with a step that the
  engine takes in a game on the same fixture. The two sample steps of the two-hand game that are
  answers of the engine, the chain that is longer than a rating follows and the chain that ends in a
  line that cannot be completed, have to be its hints for their boards to the letter. No step of the
  three-hand game is built by hand: the steps of its fixtures and all of its sample steps have to be
  the hints of the engine.

A change to a shape, to a technique or to an order of the contract has to be made on both sides,
and these tests fail until it is. After a change to the Rust crates, run `npm run build:wasm`
again before them; the scripts refuse a module that is older than the sources.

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
[wasm-pack](https://github.com/drager/wasm-pack) 0.14.0. Run it once before the other scripts and
again after a change to the Rust crates, also one that came with a merge or a change of the
branch. A script that needs the module stops with one line that names `npm run build:wasm` when
it does not find the module, and when a source of the engine was changed after the module was
built: the manifests and the `src` directories of `crates/guchopa-wasm` and of the crates it
depends on, `Cargo.toml`, `Cargo.lock` and `rust-toolchain.toml`. The check compares the times of
the last change, so a file that was only touched asks for a build as well.

The package has these scripts of its own, which the scripts at the root call:

| Script              | What it does                                                        |
| ------------------- | ------------------------------------------------------------------- |
| `dev`               | The development server.                                             |
| `build`             | Checks the types of the sources and builds the app into `dist/`.    |
| `preview`           | Serves a build.                                                     |
| `typecheck`         | Checks the types of the sources, the tests and the contract module. |
| `test`              | The unit tests and the tests of `contract/`.                        |
| `e2e`               | The browser tests.                                                  |
| `generate:contract` | Writes the contract file of the engine as `contract/generated/`.    |
| `require:wasm`      | Fails with one line when the WebAssembly module is missing or old.  |

The browser tests need Chromium as Playwright installs it (`npx playwright install chromium`).
They build the app twice and serve both builds themselves: the build in `dist/` on port 4173,
and a build for the path `/guchopa/` in `dist-subpath/` on port 4174, against which the smoke
test runs once more, so that a host that does not serve the app from the root of its domain is
covered. The tests never use a server that is already running, which could serve an older
build. Set `E2E_PORT` when the ports are taken; the second server takes the next port:

```bash
E2E_PORT=4273 npm run e2e
```

The page is drawn in the font of the system, whichever that is, so its layout may not depend on
the width of the letters. The tests that measure it, where things are, how large they are and
whether they fit, carry the tag `@layout` (`e2e/layout.ts`) and run a second time in the project
`chromium-wide-font`, in DejaVu Sans, whose letters are among the widest. The other tests ask what
the page does, which no font changes, and run once. A new test that measures a box takes the tag.
The font comes from `e2e/wide-font.conf`, a configuration for fontconfig, which chooses the fonts
of the browser on Linux. On a machine without fontconfig or without DejaVu Sans (the package
`fonts-dejavu-core` of Debian and Ubuntu), or with a `FONTCONFIG_FILE` of its own, the second run
repeats the first one in the same font, and the test in `wide-font.spec.ts` that looks for the
wide font is skipped. To run every test in the wide font:

```bash
FONTCONFIG_FILE="$PWD/packages/web/e2e/wide-font.conf" npm run e2e
```

The production build uses the built player package, as another app would. The bundler gives the
worker and the `.wasm` file addresses of their own and writes them into the code that loads
them. Set `BASE_PATH` for a host that does not serve the app from the root of its domain:

```bash
BASE_PATH=/guchopa/ npm run build
```

The workflow `web` in `.github/workflows/` runs `build:wasm`, `check`, `build` and `e2e` in this
order for every push to `main` and every pull request. It installs DejaVu Sans for the browser
tests.

The workflow `deploy-web` publishes the app on GitHub Pages with every push to `main`. It takes
`BASE_PATH` from the address of the site and cuts the paths of the build machine out of the module.
A repository without a site gets a notice and nothing else; the
[README of the project](../../README.md#playing) says how to turn the site on.
