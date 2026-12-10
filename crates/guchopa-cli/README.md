# guchopa-cli

The command-line tool `guchopa`: it generates guchopa logic puzzles and solves them.

```bash
cargo build --release -p guchopa-cli    # builds target/release/guchopa
cargo run -p guchopa-cli -- --help      # or run it through cargo
```

## `guchopa generate`

```text
guchopa generate --size <N> [--seed <U64>] [--style <STYLE>] [--format <FORMAT>]
```

Prints a puzzle of the two-hand game with exactly one solution.

| Option | Values | Meaning |
|---|---|---|
| `--size` | `4`, `6`, `8` | The number of rows and columns of the board. |
| `--seed` | 0 to 18446744073709551615 | The same seed, size and style give the same puzzle. Without the option, a seed is taken from the clock and printed to standard error as `seed: <number>`. |
| `--style` | `mixed` (default), `sign-heavy`, `classic` | Which clues the puzzle keeps: given hands and signs, a single given hand and many signs, or given hands only. |
| `--format` | `text` (default), `json` | How the puzzle is printed. |

The text format is the one of `guchopa-core`, where `.` is an empty cell, `R` and `P` are rock and
paper, and `=` and `x` join equal and different hands:

```text
$ guchopa generate --size 6 --seed 1
+-------------+
| . . . . . . |
|             |
| . R . . . . |
|             |
| P . . . .=. |
|             |
| . . . R R . |
|             |
| P . . . . . |
|     =       |
| . R . . P . |
+-------------+
```

With `--format json`, the output is one line with one object:

| Field | Contents |
|---|---|
| `puzzle` | The puzzle: `{ "rules": { "hands": 2 }, "size": 6, "givens": ..., "signs": ... }`, as `guchopa-core` describes it. |
| `solution` | The rows of the solution, each a list of hands: `0` for rock and `1` for paper. |
| `seed` | The seed in decimal digits, as text, because a JSON number cannot hold every seed. |
| `style` | The name of the style. |
| `stats` | `{ "givens": 7, "signs": 2, "attempts": 1 }`: the numbers of given hands and of signs, and how many puzzles were made to get this one. |
| `generatorVersion` | The version of the generator. A seed gives the same puzzle for as long as it stays the same. |

## `guchopa solve`

```text
guchopa solve [--count <LIMIT>] [FILE]
```

Reads a puzzle in the text format from the file, or from standard input when no file is named or
the file is `-`, and prints its solution as a board. Puzzles of the two-hand game are solved on
every board size. The tool does not support the three-hand game yet: a puzzle of that game, which
starts with the line `hands=3`, is refused with a message that says so.

```text
$ guchopa generate --size 6 --seed 1 | guchopa solve
+-------------+
| R P P R R P |
|             |
| R R P R P P |
|             |
| P P R P R R |
|             |
| R P P R R P |
|             |
| P R R P P R |
|             |
| P R R P P R |
+-------------+
```

A puzzle must have exactly one solution. Otherwise nothing is printed, a message on standard
error says whether the puzzle has no solution or more than one, and the exit status is 1.

With `--count <LIMIT>`, the command prints the number of solutions instead and succeeds whatever
that number is. The search stops at the limit, so a result that equals the limit means "at
least that many":

```text
$ guchopa solve --count 1000 blank-4x4.txt
90
```

## Exit status

| Status | Meaning |
|---|---|
| 0 | Success. |
| 1 | The command failed: a size that is not offered, a file that cannot be read, a text that is not a puzzle (reported with its line and column), a puzzle of the three-hand game, or a puzzle without exactly one solution. The message on standard error starts with `guchopa:`. |
| 2 | The command line is malformed. |
