# guchopa demo page

A page to play [guchopa](../../README.md) in the browser. It makes a puzzle from the game, a size, the
kind of clues, a difficulty and a seed, and lets you play it, with hints from the logic solver.

The generator and the solver are the WebAssembly of
[`guchopa-wasm`](../../crates/guchopa-wasm/README.md). The board and everything around it come from
[`puzzle-players`](https://github.com/sugyan/rizume/tree/main/web/players), which `package.json`
installs from a Git tag of that repository. The page itself is `src/App.tsx`, which puts the two
together, `src/url.ts`, which reads the address, and `src/app.css`, which gives the board its room.

The address holds what the puzzle was asked for with, so a link leads to the same puzzle:

```
/?size=6&difficulty=hard&style=mixed&seed=123
/?hands=3&size=9&difficulty=expert&style=sign-heavy&seed=7
```

`size` and `seed` are required. Without `difficulty` the puzzle has whatever difficulty comes up,
without `style` its clues are mixed, and without `hands` it is one with two hands. An address with a
parameter that is repeated or has a value that cannot be right leads to the form for a new puzzle.

The hands in the player are drawn after Noto Emoji and are under the Apache License 2.0. Whoever
passes them on has to pass on the license and the notices as well, so the build copies the file
`third-party-notices.txt` from the installed player, and the page links to it at its foot. The build
also writes the licenses of the packages in the script of the page, such as React's, into
`licenses.txt`.

## Development

Build the WebAssembly before `npm ci`, which installs it:

```bash
wasm-pack build crates/guchopa-wasm --target web --release

cd packages/web
npm ci
npm run dev            # start the development server
npm test               # hold the player to the contract file of the engine
npm run build          # check the types and build the page
npm run test:build     # look for the notices and the licenses in that build
npm run preview        # serve that build
npm run lint           # ESLint
npm run format:check   # Prettier
```

`npm test` holds the installed player to the engine, in two parts. First the compiler holds every call
of the [contract file](../../crates/guchopa-wasm/README.md#the-contract-file) to the types of the
player (`tests/contract/`). Then the player has to tell every hint step of that file and to have a
text for every technique, difficulty and style (`tests/player.test.mjs`). When one of them fails after
a change to the engine, the player has to learn the change first; [CLAUDE.md](../../CLAUDE.md) has the
way from there to the page.

The engine runs on the thread of the page. The page says that it is generating a puzzle and then
stands still until the puzzle is there. In the [measured times of the
module](../../crates/guchopa-wasm/README.md#time) that takes less than a tenth of a second for most
requests. It takes longer where the generator needs many attempts, as for a master puzzle of 8x8
without signs, and where a single attempt takes long, as for a master puzzle of 12x12 with many
signs: about 0.2 and 0.3 seconds on average, and about 1.0 and 0.8 seconds for the slowest seeds. A
slower device, such as a phone, needs longer. The player offers "Cancel" when a puzzle takes longer
than a second, but on this page only while a link waits for the WebAssembly to arrive: once the
engine runs, it holds the thread, and no button could come up.
