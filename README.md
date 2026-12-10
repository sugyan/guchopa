# guchopa

guchopa is a logic puzzle played with janken (rock-paper-scissors) hands, together with the
software around it: a seeded puzzle generator, an exact solver that proves that a puzzle has a
single solution, a logic solver that rates the difficulty and explains the next step, and a web
player that runs all of it in the browser through WebAssembly.

The project is at an early stage. The core crate is in place; the solvers, the generator and the
web player are being built on top of it.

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
| `crates/guchopa-solver` | *Planned.* Exact solver for uniqueness checks, and the logic solver behind difficulty ratings and hints. |
| `crates/guchopa-generator` | *Planned.* Seeded puzzle generator. |
| `crates/guchopa-wasm` | *Planned.* WebAssembly bindings. |
| `crates/guchopa-cli` | *Planned.* Command-line tool. |
| `crates/guchopa-analysis` | *Planned.* Development-only tools that calibrate the difficulty tiers. |
| `packages/player` | *Planned.* Reusable React components for playing a puzzle. |
| `packages/web` | *Planned.* Web app that runs the engine in a Web Worker. |
| [`scripts/check-hygiene.sh`](scripts/check-hygiene.sh) | Checks files and commit messages for content that must not be published. |

The crates depend on each other in one direction only: core, then solver, then generator, then
the WebAssembly bindings, the command-line tool and the analysis tools.

## Development

The Rust toolchain is selected by `rust-toolchain.toml` (stable, with the
`wasm32-unknown-unknown` target); the minimum supported Rust version is 1.85.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/check-hygiene.sh
```

## About the rules

The rules of the two-hand game are those of the puzzle commonly known as Tango or Binairo+.
guchopa is an independent implementation and is not affiliated with, or endorsed by, any publisher
of such puzzles.

## License

MIT. See [LICENSE](LICENSE).
