# CLAUDE.md

Guidance for coding agents and contributors working in this repository.

## Project overview

guchopa is a logic puzzle played with janken (rock-paper-scissors) hands. The repository holds the
puzzle engine in Rust and, later, a web player that runs the engine through WebAssembly.

Goals:

- generate puzzles of every supported size from a seed, reproducibly on every platform;
- guarantee a unique solution with an exact solver;
- rate the difficulty with a logic solver that only uses techniques a human can follow, and
  derive hints for the current board from the same solver;
- ship reusable web components for playing the puzzles.

Two games share the engine:

- **Two hands** (rock, paper): an n×n board with n even. No three equal hands are consecutive in
  a row or column, every row and column holds n/2 of each hand, `=` joins equal hands and `x`
  joins different hands. These are the rules of the puzzle known as Tango or Binairo+.
- **Three hands** (rock, paper, scissors), planned: n is a multiple of three, every row and column
  holds n/3 of each hand, ties are allowed, and the signs are `=` for a tie and `>` / `<` for "this
  side wins". The core types support this game from the start; a component that does not
  implement it yet must reject it with an explicit error and never answer wrongly.

## Architecture

### Workspace structure

```
guchopa/
├── Cargo.toml              workspace root: shared package fields, lints, release profile
├── rust-toolchain.toml     stable Rust, rustfmt, clippy, wasm32-unknown-unknown
├── crates/
│   ├── guchopa-core/       hands, rules, geometry, signs, puzzles, rule checking, text format
│   ├── guchopa-solver/     (planned) exact solver; logic solver, difficulty, hints
│   ├── guchopa-generator/  (planned) seeded generator
│   ├── guchopa-wasm/       (planned) WebAssembly bindings
│   ├── guchopa-cli/        (planned) command-line tool
│   └── guchopa-analysis/   (planned) development-only calibration tools
├── packages/
│   ├── player/             (planned) reusable React player components
│   └── web/                (planned) web app; runs the engine in a Web Worker
└── scripts/
    └── check-hygiene.sh    checks files and commit messages before publishing
```

### Dependency direction

```
guchopa-core  →  guchopa-solver  →  guchopa-generator  →  guchopa-wasm, guchopa-cli, guchopa-analysis
```

There are no cycles and no shortcuts around a layer. Every rule of the game is implemented once,
in `guchopa-core`, and reused by the layers above it.

## Development

Run all of these before every commit:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Run `scripts/check-hygiene.sh` before publishing commits.

## Conventions

- Rust edition 2024, minimum supported Rust version 1.85. Do not use language or library features
  that were stabilised later.
- No `unsafe` code, no `dbg!` or `todo!` (workspace lints), no TODO or FIXME comments, no dead
  code.
- Public items carry doc comments.
- Constructors that take outside data validate it and return a typed error. Error types implement
  `Display` and `std::error::Error` by hand; there are no error-handling dependencies. A panic is
  reserved for a programming error, such as a coordinate outside the board, and is documented
  under a `# Panics` heading.
- Board sizes and coordinates are `u8`; every index computation is done in `usize`.
- Generation is deterministic: the same seed, parameters and generator version give the same
  puzzle natively and in WebAssembly. Nothing that feeds a result may depend on the iteration
  order of a `HashMap` or `HashSet`, on floating point, on `sort_unstable` with keys that can tie,
  on time, or on the width of `usize`. Histograms use arrays or `BTreeMap`.
- Tests are deterministic and live in inline `#[cfg(test)]` modules or in `tests/` directories.
- Code, comments, documentation and commit messages are written in English.
- Always spell the project name `guchopa`, `guchopa-` or `Guchopa` (CSS classes start with
  `guchopa-`, CSS custom properties with `--guchopa-`), so that it stays easy to search for and
  to replace.
- Documentation describes the project only, never the machine or the tools a change was made
  with.

## Commits

- Commit small and often: one logical step per commit.
- Write the message in English: an imperative subject of at most 72 characters, a blank line,
  and a body that explains what changed and why.
- End every commit message with exactly this trailer and nothing after it:

  ```
  Co-Authored-By: Claude <noreply@anthropic.com>
  ```

- Never put any of the following into a commit message or a file: links to assistant sessions,
  session identifiers, names or versions of AI models, absolute paths of a local machine, e-mail
  addresses other than the one in the trailer, personal information, or remarks about how the
  code was produced. `scripts/check-hygiene.sh` checks the mechanical part of this rule.
- Stage explicit paths rather than everything at once, and do not rewrite existing history.
