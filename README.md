# guchopa

guchopa is a logic puzzle played with janken (rock-paper-scissors) hands, together with the
software around it: a seeded puzzle generator, an exact solver that proves that a puzzle has a
single solution, a logic solver that rates the difficulty and explains the next step, and a web
player that runs all of it in the browser through WebAssembly.

The project is at an early stage. The core crate, the exact solver, the logic solver that rates
a puzzle and gives hints, a generator of puzzles with a single solution and a chosen difficulty,
a command-line tool, the WebAssembly module of the engine and the web player are in place, and
the web app runs the engine as a WebAssembly module in a Web Worker.

## The two-hand game

The board is a square grid with an even number of rows and columns. Every cell takes a rock (`R`)
or a paper (`P`) such that

1. no three equal hands are next to each other in a row or in a column,
2. every row and every column holds as many rocks as papers,
3. two cells joined by `=` hold the same hand, and two cells joined by `x` hold different hands.

A puzzle shows a few hands and signs, has exactly one solution, and can be solved by reasoning
alone. Here is a small puzzle and its solution in the text format of the project, where `.` is an
empty cell:

```text
+---------+        +---------+
| .=. . . |        | R R P P |
|         |        |         |
| .xR . . |        | P R P R |
|         |        |         |
| . . . . |        | R P R P |
|       x |        |         |
| P . . . |        | P P R R |
+---------+        +---------+
```

The first steps: the `x` beside the rock in the second row makes the cell on its left a paper.
The first column then holds its two papers, so its other two cells are rocks. The `=` in the first
row copies the rock at its left end to the next cell, and two papers complete that row.

## The three-hand game

A planned second game adds scissors (`S`): every row and column holds each of the three hands
equally often, and a sign says either that two neighbours tie or which of them wins.

## Repository layout

| Path | Contents |
|---|---|
| [`crates/guchopa-core`](crates/guchopa-core) | Hands, rules, board geometry, signs, puzzles and solutions, rule checking and the text format. |
| [`crates/guchopa-solver`](crates/guchopa-solver) | Tables of all valid rows and columns, the exact solver for uniqueness checks, and the logic solver that rates the difficulty with techniques a person can follow and gives hints. |
| [`crates/guchopa-generator`](crates/guchopa-generator) | Seeded puzzle generator: a uniformly random solved board, from which clues are removed for as long as the solution stays the only one and the puzzle stays within the chosen difficulty; an easy or a medium puzzle also keeps the clues that give a player more than one place to look. It makes puzzles of the sizes 4x4, 6x6 and 8x8. *Planned:* puzzles larger than 8x8 and puzzles of the three-hand game. It already draws full boards for them, up to 16x16 with two hands and at 6x6, 9x9 and 12x12 with three. Those above 8x8 with two hands and those of 12x12 with three are random but not proven to be uniformly distributed. |
| [`crates/guchopa-wasm`](crates/guchopa-wasm) | The engine as a WebAssembly module with the functions `generate`, `hint` and `info`, and a file of calls with their answers, made for the tests on both sides of the boundary. |
| [`crates/guchopa-cli`](crates/guchopa-cli) | The command-line tool `guchopa`, which generates, solves and rates puzzles and gives hints. |
| `crates/guchopa-analysis` | *Planned.* Development-only tools that calibrate the difficulty tiers. |
| [`packages/player`](packages/player) | Reusable React components for playing a puzzle, and the interface between the player and a puzzle engine. |
| [`packages/web`](packages/web) | Web app around the player. It runs the engine as a WebAssembly module in a Web Worker, and starts a new worker when the module threw anything but a refusal of the engine, such as the trap of a panic; its tests replay the contract file of the engine on the built module and play whole games with the player as judge. |
| [`scripts/build-player-dist.sh`](scripts/build-player-dist.sh) | Builds the player and assembles the package that the branch `player-dist` holds, from which other projects install it. |
| [`scripts/check-hygiene.sh`](scripts/check-hygiene.sh) | Checks the files and the history for content that must not be published. |

The crates depend on each other in one direction only: core, then solver, then generator, then
the WebAssembly bindings, the command-line tool and the analysis tools.

## Command line

The tool `guchopa` generates a puzzle from a seed, if wanted of a chosen difficulty, solves and
rates a puzzle in the text format, and explains the next step on it:

```bash
cargo run --release -p guchopa-cli -- generate --size 6 --seed 1
cargo run --release -p guchopa-cli -- generate --size 8 --style sign-heavy --format json
cargo run --release -p guchopa-cli -- generate --size 6 --seed 1 --difficulty hard > puzzle.txt
cargo run --release -p guchopa-cli -- solve puzzle.txt
cargo run --release -p guchopa-cli -- rate puzzle.txt
cargo run --release -p guchopa-cli -- hint puzzle.txt
```

The same seed, size, style and difficulty always give the same puzzle. The
[README of the tool](crates/guchopa-cli) lists the commands and their options.

## Development

The Rust toolchain is selected by `rust-toolchain.toml` (stable, with the
`wasm32-unknown-unknown` target); the minimum supported Rust version is 1.85.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/check-hygiene.sh
```

The WebAssembly module is built with [wasm-pack](https://github.com/rustwasm/wasm-pack) 0.14.0
for the target `wasm32-unknown-unknown`: `npm run build:wasm` writes it to
`packages/web/src/engine/pkg`. Run it once after `npm install` and again after every change to
the crates; the scripts of the web app stop with one line when the module is missing or older
than the Rust sources.

The web packages form an npm workspace and need Node.js 22.13 or later:

```bash
npm install
npm run build:wasm   # the engine as a WebAssembly module, needed by everything below
npm run check        # lint, formatting, types and unit tests of every package
npm run build        # the player library, then the web app
npm run e2e          # browser tests of the web app, against the production build
npm run dev          # development server of the web app
```

The workflows `rust` and `web` in `.github/workflows/` run these checks for every push to `main`
and every pull request.

Other projects install the built player from the branch `player-dist`; see
[Installing](packages/player/README.md#installing) in the README of the player.
`scripts/build-player-dist.sh` assembles the same package locally.

## About the rules

The rules of the two-hand game are those of the puzzle commonly known as Tango or Binairo+.
guchopa is an independent implementation and is not affiliated with, or endorsed by, any publisher
of such puzzles.

## License

MIT. See [LICENSE](LICENSE).
