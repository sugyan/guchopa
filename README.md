# guchopa

guchopa is a logic puzzle played with janken (rock-paper-scissors) hands, together with the
software around it: a seeded puzzle generator, an exact solver that proves that a puzzle has a
single solution, a logic solver that rates the difficulty and explains the next step, and a demo
page that runs all of it in the browser through WebAssembly.

There are two games. The one with two hands, rock and paper, has puzzles of 4x4, 6x6, 8x8, 10x10 and
12x12 cells. The [one with three hands](#the-three-hand-game) has scissors as well, and puzzles of
6x6 and 9x9 cells. The puzzles of both come in up to five difficulties, from easy to master, with
hints that explain every step. All but the master puzzles can be solved without ever supposing a hand
to see where it leads. A master puzzle asks for that, and nothing limits how often it does or how far
such a hand has to be followed.

| To read | What it is about |
|---|---|
| [How to play](docs/rules.md) | The rules of both games, each with a puzzle from start to end, what every puzzle promises, and what the difficulties mean. For players. |
| [The techniques](docs/techniques.md) | The ways of reasoning that the puzzles are made for, fifteen with two hands and thirteen with three, each with a board to follow. For players who are stuck, or curious about a hint. |
| [How the difficulty tiers were calibrated](docs/logic-solver-analysis.md) | The measurements behind the difficulties of both games, and why every limit is where it is. For contributors. |

## Playing

The demo page runs in the browser alone; there is no server behind it. To play on your own machine
you need [Rust](https://rustup.rs), [wasm-pack](https://github.com/rustwasm/wasm-pack) 0.14.0 and
Node.js 22.13 or later:

```bash
wasm-pack build crates/guchopa-wasm --target web --release   # the engine, as a WebAssembly module
cd packages/web
npm ci
npm run dev   # serves the page and prints its address
```

The [command-line tool](#command-line) makes the same puzzles as text, to print or to solve on
paper.

The workflow `deploy-web` publishes the page on GitHub Pages with every push to `main`, as soon as
the repository has a site for it. To turn that on in a fork, enable its workflows under Actions and
choose the source "GitHub Actions" under Settings, Pages; until then the workflow ends with a
notice and publishes nothing.

## The two-hand game

The board is a square grid with an even number of rows and columns. Every cell takes a rock (`R`)
or a paper (`P`) such that

1. no three equal hands are next to each other in a row or in a column,
2. every row and every column holds as many rocks as papers,
3. two cells joined by `=` hold the same hand, and two cells joined by `x` hold different hands.

A puzzle shows a few hands and signs, has exactly one solution, and can be solved by reasoning
alone. [How to play](docs/rules.md) tells more. Here is a small puzzle and its solution in the text
format of the project, where `.` is an empty cell:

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

The second game adds the scissors (`S`), and with them the question who wins: paper beats rock,
scissors beat paper, and rock beats scissors. The side of the board is a multiple of three, and every
cell takes one of the three hands such that

1. no three equal hands are next to each other in a row or in a column,
2. every row and every column holds each of the three hands equally often,
3. two cells joined by `=` hold the same hand, and any other sign points from the hand that wins to
   the one that loses: `<` and `>` in a row, `^` and `v` in a column.

A small puzzle and its solution:

```text
+-------------+        +-------------+
| . . .>. . P |        | P R R S S P |
|             |        |             |
| . . . .<. . |        | S P P S R R |
|             |        |             |
| R .>. . . . |        | R S P R P S |
|       ^     |        |             |
| . . . P>. . |        | S P R P R S |
|             |        |             |
| .>. . R>. . |        | P R S R S P |
|     =   v   |        |             |
| . S S . . . |        | R S S P P R |
+-------------+        +-------------+
```

The first steps: the paper in the fourth row wins against the cell on its right, which is therefore a
rock. The rock in the fifth row wins against its neighbour as well, which makes that one scissors. The
`=` in the third column copies the scissors of the last row to the cell above.

The harder puzzles ask for a list of the hands that a cell can still take, so the demo page has notes
for this game, and on request it shows such a list in every empty cell. Its form has a choice of the
game, and the command-line tool makes these puzzles with `generate --hands 3`.

## Repository layout

| Path | Contents |
|---|---|
| [`crates/guchopa-core`](crates/guchopa-core) | Hands, rules, board geometry, signs, puzzles and solutions, rule checking and the text format. |
| [`crates/guchopa-solver`](crates/guchopa-solver) | Tables of all valid rows and columns, the exact solver for uniqueness checks, and the logic solver that rates the difficulty with techniques a person can follow and gives hints. |
| [`crates/guchopa-generator`](crates/guchopa-generator) | Seeded puzzle generator: a random solved board, from which clues are removed for as long as the solution stays the only one and the puzzle stays within the chosen difficulty; a puzzle that is asked for as easy or medium also keeps the clues that give a player more than one place to look. It makes puzzles of the sizes 4x4 to 12x12 with two hands and of 6x6 and 9x9 with three. The solved boards up to 9x9 are exactly uniformly distributed; those of 10x10 and 12x12 are random but not proven to be. It also draws solved boards of 14x14 and 16x16 with two hands and of 12x12 with three, of which it makes no puzzles. |
| [`crates/guchopa-wasm`](crates/guchopa-wasm) | The engine as a WebAssembly module with the functions `generate`, `hint`, `info` and `solve`, and a file of calls with their answers, to which the tests hold both the native engine and the built module. |
| [`crates/guchopa-cli`](crates/guchopa-cli) | The command-line tool `guchopa`, which generates, solves and rates puzzles and gives hints. |
| [`crates/guchopa-analysis`](crates/guchopa-analysis) | A program for the development of the engine that measures the difficulty tiers: how often each is reached, what the techniques do, and what a puzzle of it is like. It writes the tables of [`docs/logic-solver-analysis.md`](docs/logic-solver-analysis.md), and its tests hold the documents to the engine. |
| [`docs`](docs) | The documents for players and contributors that are listed above. |
| [`packages/web`](packages/web) | The demo page: the engine as a WebAssembly module in a ready-made player. |
| [`scripts/check-hygiene.sh`](scripts/check-hygiene.sh) | Checks the files and the history for content that must not be published. |

The crates depend on each other in one direction only: core, then solver, then generator, then
the WebAssembly bindings, the command-line tool and the analysis program.

## Command line

The tool `guchopa` generates a puzzle from a seed, if wanted of a chosen difficulty, solves and
rates a puzzle in the text format, and explains the next step on it. `hint` starts from the givens,
or from a board in progress when it gets one with `--board`:

```bash
cargo run --release -p guchopa-cli -- generate --size 6 --seed 1
cargo run --release -p guchopa-cli -- generate --size 8 --style sign-heavy --format json
cargo run --release -p guchopa-cli -- generate --hands 3 --size 9 --seed 1 --difficulty easy
cargo run --release -p guchopa-cli -- generate --size 6 --seed 1 --difficulty hard > puzzle.txt
cargo run --release -p guchopa-cli -- solve puzzle.txt
cargo run --release -p guchopa-cli -- rate puzzle.txt
cargo run --release -p guchopa-cli -- hint puzzle.txt
cargo run --release -p guchopa-cli -- hint --board my-board.txt puzzle.txt
```

The same seed, game, size, style and difficulty always give the same puzzle. The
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
for the target `wasm32-unknown-unknown`, and its tests and the demo page need Node.js 22.13 or
later. Build the module before `npm ci` and again after every change to the crates:

```bash
wasm-pack build crates/guchopa-wasm --target web --release
node --test "crates/guchopa-wasm/tests/node/*.test.mjs"

cd packages/web
npm ci
npm run lint
npm run format:check
npm test             # the player with the contract file of the engine
npm run build        # the types, then the page in packages/web/dist
npm run test:build   # the notices and licenses in that build
```

The workflows `rust` and `web` in `.github/workflows/` run these checks for every push to `main`
and every pull request. `deploy-web` publishes the page of `main`.

## About the rules

The rules of the two-hand game are those of the puzzle commonly known as Tango or Binairo+.
guchopa is an unofficial, independent implementation and is not affiliated with, or endorsed by, any
publisher of such puzzles.

## License

MIT. See [LICENSE](LICENSE).
