# CLAUDE.md

Guidance for coding agents and contributors working in this repository.

## Project overview

guchopa is a logic puzzle played with janken (rock-paper-scissors) hands. The repository holds the
puzzle engine in Rust and a demo page, which runs the engine through WebAssembly in a player that is
developed elsewhere.

Goals:

- generate puzzles of every supported size from a seed, reproducibly on every platform;
- guarantee a unique solution with an exact solver;
- rate the difficulty with a logic solver that only uses techniques a human can follow, and
  derive hints for the current board from the same solver;
- let anybody try the puzzles on a demo page.

Two games share the engine:

- **Two hands** (rock, paper): an n×n board with n even. No three equal hands are consecutive in
  a row or column, every row and column holds n/2 of each hand, `=` joins equal hands and `x`
  joins different hands. These are the rules of the puzzle known as Tango or Binairo+. The generator
  makes puzzles of 4x4 to 12x12 cells in up to five difficulties.
- **Three hands** (rock, paper, scissors): n is a multiple of three, every row and column holds n/3
  of each hand, ties are allowed, and the signs are `=` for a tie and `>` / `<` for "this side
  wins". Every layer from the core to the demo page serves this game too; the generator makes
  puzzles of 6x6 and 9x9 cells, in up to five difficulties as well. A cell without a hand can have a
  note of the hands that it can still take, and a step of the solver can rule a hand out instead of
  filling a cell.

A component that does not implement a part of a game must reject it with an explicit error and never
answer wrongly, as `generate` does with the three-hand boards of 12x12.

## Architecture

### Workspace structure

```
guchopa/
├── .github/workflows/      rust, web (checks), deploy-web (publishes the demo page)
├── Cargo.toml              Cargo workspace: shared package fields, lints, release profile
├── rust-toolchain.toml     stable Rust, rustfmt, clippy, wasm32-unknown-unknown
├── crates/
│   ├── guchopa-core/       hands, rules, geometry, signs, puzzles, rule checking, text format
│   ├── guchopa-solver/     line tables, exact solver, logic solver, hints
│   ├── guchopa-generator/  seeded generator: full boards, removal of clues, difficulty
│   ├── guchopa-wasm/       the engine as a WebAssembly module: generate, hint, info, solve
│   ├── guchopa-cli/        the command-line tool `guchopa`: generate, solve, rate, hint
│   └── guchopa-analysis/   the program that measures the difficulty tiers, for development only
├── docs/                   for players: the rules, the techniques; for contributors: the calibration
├── packages/
│   └── web/                guchopa-web: the demo page
└── scripts/
    └── check-hygiene.sh    checks the files and the history before publishing
```

### Dependency direction

```
guchopa-core  →  guchopa-solver  →  guchopa-generator  →  guchopa-wasm, guchopa-cli, guchopa-analysis
```

The arrows give the order of the layers. A crate may depend on every crate to its left and on no
crate to its right, so there are no cycles: the generator, for example, depends on both the solver
and the core. Every rule of the game is implemented once, in `guchopa-core`, and reused by the
layers above it.

### Core types (`guchopa-core`)

One module per concept; everything public is re-exported from the crate root.

- `hand.rs`: `Hand` (`Rock = 0`, `Paper = 1`, `Scissors = 2`; the hand `s + 1` beats the hand
  `s`), `HandSet` (a bit mask for candidates and notes) and `Hands` (`Two`, `Three`).
- `rules.rs`: `Rules { hands }` with `check_size`, `sizes` and `quota`. Two hands allow the even
  sizes from 4 to 16, three hands allow 6, 9 and 12.
- `geom.rs`: `Cell`, `Line` (`Row`, `Col`), `Dir` and `Edge { cell, dir }`. Each has a fixed
  enumeration order with `all`, `index` and `from_index`: cells in row-major order, lines as rows
  and then columns, edges as those that point right and then those that point down. The first
  cell of an edge is the left or the upper one.
- `sign.rs`: `Sign` (`Same`, `Differ`, `FirstWins`, `SecondWins`). With
  `d = (second - first) mod k` these mean `d = 0`, `d != 0`, `d = 2` and `d = 1`. The win signs
  exist only with three hands.
- `grid.rs`: `Grid` and `Signs`, dense storage without rules. `line(Line)` yields the contents
  of a row or column in the order of its positions.
- `puzzle.rs`, `solution.rs`, `board.rs`: `Puzzle` (rules, givens and signs that fit together),
  `Solution` (a full board that keeps every rule; `satisfies` compares it with a puzzle) and
  `Board` (the cells and notes of a game in progress). `Puzzle::from_solution` gives every hand
  and every sign of a solution, and `remove_given` and `remove_sign` take a clue away and return
  it; none of the three can fail.
- `check.rs`: `violations` lists the definite rule breaks among the filled cells in a fixed
  order, and `is_solved` tests a filled board against a puzzle.
- `text.rs`: `Display` and `FromStr` for `Puzzle` and `Display` for `Solution`. A `ParseError`
  carries the line and the column. The format is described in the README of the crate.
- `serde_impl.rs` (feature `serde`): the JSON shapes, also listed in the README of the crate.
  Reading goes through the validating constructors and is strict: a type with named fields is
  read with `from_map`, from a map only and with every unknown field rejected, and `Dir`,
  `Sign` and the kind of a `Violation` are read from their names only. A new type with named
  fields is read the same way; a derived `Deserialize` alone would also accept a list of the
  field values, and the number of a kind.
- `testing.rs`: example puzzles and helpers for the unit tests. `tests/examples.rs` solves the
  documented example puzzles by trying every hand, with `violations` as the only judge.

The crate lists itself as a dev-dependency with the `serde` feature, so `cargo test` and
`cargo clippy --all-targets` always cover the JSON shapes. `cargo clippy -p guchopa-core --lib`
checks the build without the feature.

### Solver (`guchopa-solver`)

Depends on `guchopa-core` only, and on `serde` with the feature `serde`; the search order of a
caller comes in as a callback, so the crate needs no random number generator.

- `patterns.rs`: `LineTable`, every valid line (a *pattern*) of one game and board size in
  lexicographic order, with a bit set of the patterns for every hand in every cell and for every
  sign between two cells. `LineTable::get` builds a table on first use and shares it for the rest
  of the process. `matching` returns the patterns that fit the candidates and the signs of a line
  as a `PatternSet`. Every rule of the game lives inside one line, so the solvers reason about
  lines through these tables and never re-implement a rule.
- `exact.rs`: `ExactSolver`, which implements the `Solver` trait (`solve(puzzle, limit)`) and adds
  `count`, the three-way answer `uniqueness` and `solve_with`, a search in an order that the
  caller chooses. It keeps the candidates of every cell and the live patterns of every line,
  revises lines until every candidate occurs in a live pattern of both of its lines, and branches
  on the cell whose lines have the fewest live patterns, weighted by how often those lines failed
  earlier in the search. The search keeps its own stack in a workspace that the solver reuses.
- `testing.rs`: helpers for the unit tests.
- `tests/exact/`: one test binary. `common.rs` has a solver by brute force on top of
  `guchopa_core::violations` and random puzzles; the other modules compare the two solvers and
  pin the known numbers of full boards. `golden.rs` pins the first boards of a few searches.
  The set of solutions of a puzzle never depends on the search order, but the first board of
  `solve_with` does. Nothing in the generator draws boards with `solve_with` yet; once
  something does, the choice of the branch cell is part of what a seed means, and a change
  that moves the boards of `golden.rs` also raises `GENERATOR_VERSION`.
- `examples/exact_timing.rs`: times the uniqueness check on the puzzles that a generator works
  with. Run it in release mode before and after a change to the search.
- `logic.rs` (the public module `logic`): `LogicSolver` with `solve_with_difficulty`, `solvable`,
  `count_steps`, `next_step` and `instances`, `LogicConfig` and `SolveResult`. The driver has three
  stages, each as far as the highest tier of the solver allows it (`Found`): the first instance of
  the cheapest technique that looks at one line; where there is none, the first `rectangle`; and
  where there is none of these either, the what-if with the shortest chain, however long that is. It
  applies what it finds and starts over; the difficulty is the highest tier among the steps. The
  three-hand game has no stage between the techniques of the board and the what-if. `instances`
  lists every instance of the techniques of a line on a board as steps, in the order of the driver,
  and neither a `rectangle` nor a what-if; its first entry is the step of `next_step` whenever it
  has one. `count_steps` counts the steps of a solution by their technique (`StepCounts`) without
  building one, `count_steps_up_to` gives up when a technique makes too many, which only
  `guchopa-analysis` asks for, and `solvable` is the count without the numbers. All of them go
  through the one driver, whose visitor can end the way; `tests/logic/counts.rs` holds the counts to
  the steps. These questions serve both games: `LogicSolver` hands a puzzle of the three-hand game
  to `logic/three.rs`. The other modules of `logic/` belong to the two-hand game, except for those
  that are described below as shared. `next_step_with_marks` and `instances_with_marks` take the
  eliminations of earlier steps as well, which only the three-hand game has. No question is refused
  for either game; the error `Unsupported` is in the signatures for a further one.
- `logic/comfort.rs`: `LogicSolver::comfortable(puzzle)`, the condition that the generator puts
  on a puzzle under the caps `easy` and `medium` (and under no other, whatever its rating turns
  out to be), for the techniques of a line up to the tier of the solver. A
  *place to look* is the set of cells that an instance fills. A puzzle is comfortable when its
  givens open at least three cells (all of them when fewer are empty) and two walks through it
  reach the full board without a bottleneck, which is a board with two or more empty cells on
  which every instance fills the same cells: the walk that always takes the first instance of
  the order of the driver, which is the path of the solver, and the walk that always takes the
  last one. The module does not list the instances of a board: it scans forwards or backwards
  until it knows the instance to take and whether a second place exists.
  `logic/comfort/tests.rs` holds that scan to the full list on many boards;
  `tests/logic/comfort.rs` compares the answer with the definition written out plainly on
  puzzles of the generator in every style and on puzzles with a clue less, and has a fixture
  for a comfortable puzzle and for one that fails on each part alone.
- `logic/hint.rs`: `LogicSolver::hint(puzzle, board)` with `Hint`, `HintError` and
  `InvalidBoard`. It solves the puzzle exactly first, which has to have one solution; then it
  lists the filled cells that differ from the solution, in row-major order, or says that the
  full board is solved, or returns the first step of the solver on the filled cells, or says
  that the solver is stuck. A configuration that sets `long_chain` limits a hint as it limits a
  rating: a longer what-if is no step and no hint. A board of another size or without a given of
  the puzzle is an error, checked before anything that would panic on it. Nothing is concluded
  from the notes of a board. With two hands they are not read; with three, `logic/three/hint.rs`
  finds the step. Where the solver has none, it takes a look of last resort before the answer is
  stuck; a rating and `next_step_with_marks` know nothing of that look. The documentation of
  `hint` says what the rating of a puzzle promises about its hints. A player who only follows them
  gets none that is harder. After right entries of their own, no hint of a higher tier than the
  rating is known up to expert, which is looked for in many games and not proven. No hint is above
  master, the last tier, but on a master puzzle a what-if can then have a longer chain than any step
  on the way of the solver. And on such a board there can be no hint at all: with the default
  configuration such boards of generated puzzles are known with three hands, and all of them lack
  notes that the hints up to there would have left. A document or a README that speaks of this says
  no more than that.
- `logic/step.rs`, shared by the two games: `Difficulty`, `Technique` with its name, its tier,
  `LADDER` for two hands, `THREE_HAND_LADDER`, `ALL` and the question whether a what-if follows it
  (`is_followed`, answered by the `IN_CHAIN` of either game), `Action`, `Step` and `Reason` with its
  parts (`Blocked`, `CappedPair`, `Witness`, `Side` with its `Relation` and its `Link`,
  `Implication`, `Contradiction`, and for three hands `Excluded`, `Exclusion`, `Unit`, `UnitState`
  and `UnitStatus`). The types follow the engine contract field by field, in both games. A new
  technique is declared where both ladders keep ascending. The tiers (`TIERS`), the defaults of
  `LogicConfig` (`SHORT_CHAIN`, `LONG_CHAIN`, which is `None` for no limit, `MAX_COMPLETIONS`,
  `MAX_LONG_COMPLETIONS` and `MAX_FITS`) and the reach that a technique of the medium tier and a
  what-if with three hands look at (`NEAR_REACH`, which is no setting) are constants at the top of
  this file and nowhere else. The compiler checks there that both ladders ascend and that the two
  what-ifs stand on one tier.
- `logic/marks.rs`: `Marks`, the hands that earlier steps have ruled out in cells that they left
  empty.
- `logic/serde_impl.rs` (feature `serde`), shared by the two games: the JSON shapes of `Difficulty`,
  `Technique`, `Action`, `Step`, `Reason` and its parts, and `Hint`, as the engine contract has them
  and as the README of the crate lists them. A tier and a technique are their names; the kind of a
  reason is the name of its technique, except that both what-if techniques have the kind `what-if`,
  a `long-line-fit` has the kind `line-fit`, and the `linked-` and `chained-` forms of `last-hand`
  and `last-place` have the kind of the plain form. Each type with named fields has a private copy
  of its declaration, its shape, from which the code that writes and reads the type itself is
  derived (`remote`), so a new field has to be added to the type and to its shape. A `UnitState` and
  a `Hint` have two shapes, one for writing and one for reading, because their JSON is built in
  another way than the type. Reading is strict as in the core crate: `from_map` and `from_name`.
  `logic/serde_impl/tests.rs` pins one document per kind of reason, witness, contradiction,
  violation and hint; nearly all of them are steps that the solver takes on a board of the test, so
  a change to a shape or to a step shows there. `serde_impl/tests/three.rs` does the same for the
  shapes of the three-hand game.
- `logic/state.rs`: `State`, the placed cells and the signs of every row and column as bit sets
  in fixed arrays, and `LineView`, the copy of one line that a technique reads. Copying a state
  and placing a cell allocate nothing.
- `logic/techniques.rs`: `IN_LINE`, the twelve techniques that look at one line, in the order
  of the ladder, and `IN_CHAIN`, the first nine of them, which a what-if follows. `scan_line`
  visits the instances of one technique in one line, and `scan` those of a whole board in the
  order of the solver: by technique, then by line with the rows first, then in the order of the
  technique. An `Instance` is a small value without a pointer that holds the line, the cells to
  fill and its *premises*, the placed cells that the conclusion relies on; the step and its
  reason are built from it on demand. A visitor that does not stop the scan sees every
  instance. `Completions` in `line_enumeration.rs` and `cross_pairs` answer what a `rectangle` asks
  of a single line.
- `logic/techniques/*.rs`: one module per technique with `scan`, `reason` and its tests: boards
  in the text format with the exact expected steps, positions where the premise just fails, and
  a comparison of the scan, which works on bit sets, with the definition of the technique
  written out cell by cell on every line of the sizes 4 and 6 and on random larger lines.
  `soundness.rs` checks every instance of every technique of `IN_LINE` against all completions
  of the line from the line table; a new technique joins the check by joining `IN_LINE`.
  `completeness.rs` checks the other direction, that the twelve techniques together find every
  cell that a line forces when a `line-enumeration` may list any number of completions, and pins
  how many of these cells only `line-enumeration` finds. Its last test keeps to the limit of the
  solver. It takes every line of eight cells without signs, and sampled lines of ten and of twelve
  cells with signs or without. Where one has a `group-count`, the test makes every entry that the
  line allows, one at a time, and asks that the techniques of a line still find each cell that the
  count fills. That is why the count takes any groups that share no cell: with fewer of them, such
  an entry could leave a cell to a harder tier than the rating.
- `logic/rectangle.rs`: the technique `rectangle`, the only one of the two-hand game that looks at
  more than one line without supposing a hand. The module documentation is the definition: the four
  kinds of a link between two cells of a line and the order in which they are tried, the rectangles,
  which of them are instances, and their order. The scan makes the ways and the links of every line
  once per board. The technique is no part of `IN_LINE`, of `instances`, of the comfort condition or
  of a chain. `logic/rectangle/tests.rs` has boards with their exact steps and boards on which one
  premise fails.
- `logic/chain.rs`: the what-if. The module documentation is the definition of the search:
  the order of the assumptions, the rounds with every instance that they keep, the
  contradictions and their order, and the chain, which is built from the contradiction
  backwards and whose length is the number of its deductions: an instance counts once,
  however many cells the chain takes from it. `Search::shortest` finds the what-if of a board
  and `Search::reason` its reason. The search rescans only the lines that changed, skips the
  assumptions that agree with a solution from the exact solver and gives an assumption up when
  it can no longer beat the best chain; the module documentation tells why each of these keeps
  the result. They rely on the premises of the instances and on the length being counted in
  deductions: a change to a technique of `IN_CHAIN`, to its premises or to the measure has to
  keep that argument true.
- `logic/chain/reference.rs` and `logic/chain/replay.rs` (tests): the definition written down
  plainly, with which the search has to agree for every assumption on many kinds of boards, and
  a reader who goes through the chain of every what-if round by round and accepts a move only
  if its own reason forces it on the board that the chain has built so far. The reader also
  holds the length of a chain to the number of its deductions and the order of its moves to
  the order of the solver.
- `logic/three.rs` and `logic/three/`: the solver of the three-hand game, which shares the types
  of a solution with the two-hand game and no scan, no state and no search. The module
  documentation says what is where. `cells.rs` has `Cells`, a set of cells of a whole board in
  three words, on which everything works. `state.rs` has `State`, what the solver carries from
  step to step: the placed cells and the marks. `table.rs` has the exclusion `Table` and is the
  place where its definition is written down: which hands an empty cell cannot hold, in rounds
  by the *reach*. The sets of a round are found for all cells at once; which of several
  derivations is the certificate is decided when a reason asks for it, in the order of the
  definition. A table belongs to one state and is made as far as the `Level` of a technique
  looks (`raise`). `techniques.rs` has `ON_BOARD`, the techniques that conclude from the board
  as it is, `scan`, which goes through the whole board for one technique, and `Instance`, a
  small value whose reason is written out from the state and the table that it was found on. An
  instance puts hands into cells and rules hands out; `actions` lists both in their order.
  `lines.rs` has `Lines`, a set of lines, and `Tally`, which counts the cells of a set in all
  lines at once; `Table::places` answers with it in which lines a hand has no place to spare.
  `three.rs` itself has the `Sheet`, a state with its table, and the `Driver`.
- `logic/three/what_if.rs`: the what-if of the three-hand game. As in `logic/chain.rs`, the module
  documentation is the definition of the search, and behind it stands why each shortcut keeps the
  result: the hands of a solution are skipped, an assumption is given up when it can no longer
  beat the best what-if, and a board without a `sign` need not be checked for a rule that the
  assumed hand breaks by itself. A round is a state with its table made for one look through a
  sign, and nothing else is carried from round to round. An `Instance` tells its premises, and
  `Table::named` the placed cells that a certificate names. A change to one of the first five
  techniques, to their premises or to the length has to keep the arguments true.
  `what_if/tests.rs` has a board for each point of the definition. `Search::shortest` finds the
  what-if of a board, and `Search::refutation` follows one assumption alone, which may be a hand
  that the table excludes already. The solver never asks for such a one, only the look of last
  resort does.
- `logic/three/comfort.rs`: the condition of `logic/comfort.rs` for the three-hand game, whose
  instances can rule a hand out: a place to look is the set of cells to which an instance does
  something. Its tests hold the search to the list of all instances, and
  `tests/logic/three/comfort.rs` the answer to the definition.
- `logic/three/hint.rs`: which step a player of the three-hand game sees, who has written the
  eliminations of earlier hints into the notes. A note *shows* the elimination of every hand that
  it does not hold. The eliminations of the rating that the notes show are marks from the start,
  and a step whose actions are all shown is applied and not returned. This keeps the hints of a
  game with hints alone equal to the steps of the rating, which a page relies on; the module
  documentation tells why the filled cells alone would not do. A note is read at these two points
  alone, so after an entry of the player a note of an earlier hint can stay unread; the record says
  what that costs. Where this leads to no step and the configuration allows a what-if,
  `hidden_elimination` takes the *look of last resort*, whose definition is the third point of the
  module documentation. The solver goes through the puzzle from the givens again, and the first
  elimination on its way that is *hidden* on the board and has a what-if there is the hint: the
  table excludes the hand (`Level::Full`), but not directly (`Level::Direct`). The hint is a
  `what-if-short` or a `what-if-long` like any other and does nothing but rule the hand out. It is
  sound, but it does not reach every board: one that lacks notes which earlier hints would have left
  can have no hint. `hint/tests.rs` has boards of rated puzzles on which the solver has no step:
  five with a hint of last resort, four of which it plays on to the solution by hints alone, and one
  that lacks notes, on which no hidden elimination has a what-if and the answer is stuck.
- `logic/three/techniques/*.rs`: `sign`, the two families `last_hand` and `last_place`, and the
  techniques of a whole line. `units.rs` has the units of a line with the states that are left
  for them and the rule that turns refuted states into actions, which `line_count.rs` and
  `hand_fit.rs` share. `line_fit.rs` has both `line-fit` and `long-line-fit`, which differ in the
  length of their lists alone. It finds the completions of a line with the line table and reads it
  only as far as it takes to see that there are too many. `soundness.rs` holds what the
  table and every technique of `ON_BOARD` say about a line to all completions of the line, and
  `three/oracle.rs` what they say about a board to all its solutions; a new technique joins both
  by joining `ON_BOARD`. `completeness.rs` checks the other direction: a line whose completions
  say something that the table does not has an instance, and the tests count the lines where the
  limits on the lists of a reason leave none and those where they leave nothing but a
  `long-line-fit`. The second count shows what an `x` costs; the README of the crate and the record
  of the calibration rest on it. `three/testing.rs` has the lines that these tests look at.
- `logic/verify.rs` (the public module `logic::verify`, which exists only with the feature
  `testing`; the tests of this crate always have it, through a dev-dependency of the crate on
  itself): `verify_reason` and `verify_step`, a reader who checks the reason of a step as a
  certificate on the board that the step was found on. The reader takes cells and signs from the
  puzzle and the grid, tries out the completions of a line one by one and replays a chain round
  by round on the board with the assumed hand and the moves of the earlier rounds only; the
  length of a chain is the number of its deductions, as `logic::deductions` splits it. It is
  the second opinion on the solver: it shares no code with the techniques, the search or the
  line tables, and has to stay that way. `logic/verify/rectangle.rs` is its part for a `rectangle`.
  The unit tests in `logic/verify/tests.rs` and `logic/verify/rectangle/tests.rs` show it
  certificates of every kind, built by hand, and copies of them that are wrong in one detail.
- `logic/verify/definition.rs`: `first_step`, the definition of the solver followed to the
  letter on top of the reader: every instance of every technique in the order of its scan, and
  every assumption round by round on a board that is read anew; `instances` is the list of
  all instances of the techniques of a line from the same definition, and `rectangles` that of a
  `rectangle`, which the two-hand game alone has. It is slow and exists to be compared with.
  `definition/group_count.rs` lists every family of groups of a line and takes the one that the
  definition names, and `definition/rectangle.rs` tries every line, every two of its cells and every
  line on the other side. `definition/tests.rs` holds `scan_line` to the definition on every line of
  four and of six cells, also on lines that break a rule, and `Search::explain` for every assumption
  on boards with and without mistakes and on boards full of signs, and
  `definition/rectangle/tests.rs` the links and the scan of the rectangles. `definition/lists.rs`
  pins the complete list of the instances of a few boards in the order of the solver, each written
  out by hand, for the scans and for the definition.
- `logic/verify/three.rs`, `logic/verify/three/definition.rs`: the same two for the three-hand
  game, behind the same functions of `logic::verify` and their forms with marks. The reader
  follows a certificate down to what it rests on and takes the technique of a step from the
  largest reach. `verify/three/units.rs` has what both know of a whole line: the units, the
  states that a count or the fits refute, the fits and the completions, all by trying out one
  possibility after the other. The definition makes the exclusion table cell by cell and hand by
  hand, and its tests hold the table of the solver with every certificate, and every instance in
  its order, to it. `verify/three/chain.rs` replays a what-if, and `definition/what_if.rs` follows
  every assumption to its end, with every round written down; its tests hold the search to it for
  every assumption, on the boards of a solver, on parts of a solution with right and wrong marks
  and on boards that make no sense. They do so as well for the hands that the table excludes, which
  no step assumes but a hint of last resort can. All of this has to stay free of the code of
  `logic/three/`.
- `tests/logic/`: one test binary. It follows the solver over whole boards and lets the exact solver
  judge every step; `examples.rs` holds the example puzzles of the documentation, a puzzle that
  needs a what-if of 13 deductions and one that has no rating, and `ratings.rs` two or more puzzles
  of every tier with their rating and their steps, with a step of every technique among them.
  `rectangle.rs` brings every rectangle of a board before the exact solver, and not only the one
  that the driver takes. `certificates.rs` follows the solver on puzzles of the generator in every
  style, from the givens and from boards with a part of the solution: every action has to agree with
  the solution, every step has to pass the reader, and the reader has to refuse every copy of a step
  with one wrong detail. `driver.rs` compares every step with `first_step`, under every cap on the
  tier and under other limits, and checks what a cap does to the steps, to the rating and to
  `solvable`. `hints.rs` plays generated puzzles from the givens to the end by following the hints,
  with the solution and the reader as judges of every step, and shows every board of a game with
  wrong entries and with notes as well. It also plays puzzles of `generate` from boards with right
  entries of the player and asks that hints alone lead on to the solution and that none is of a
  higher tier than the rating. It pins a master puzzle on which such an entry leaves a longer
  what-if than any of the rating, and a board whose step and whose hint have a chain of 49
  deductions; a limit of 48 takes both away. `comfort.rs` is described with the module above. The
  generator is a dev-dependency for these tests; it depends on this crate itself, which a
  dev-dependency may do. `three.rs` and `three/` test the three-hand game: `three/examples.txt` has
  a board for every technique of the ladder and for every kind of contradiction with its first step
  as JSON, `three/ratings.rs` has puzzles of every tier with their steps and one without a rating,
  `three/driver.rs` compares the solver with the definition under every cap and other limits on the
  completions and on a what-if, and `three/certificates.rs` brings every instance and every what-if
  of every board on the way through a puzzle before the solution, the reader and the definition, and
  copies of it that are wrong in one detail before the reader. `three/hints.txt` has boards with
  notes, each with its hint as JSON or with its error, a hint of last resort among them.
  `three/hints.rs` checks them, pins a chain of 49 deductions as `hints.rs` does, and plays games:
  with hints alone, where every hint has to be the step of the rating, and with entries and notes of
  the player, where it asks the same of the tiers. After a change to the solver, to the notes or to
  a hint, run the ignored tests of both files as well. Those whose names start with
  `hints_never_leave` play puzzles of every size that the two-hand game offers, with entries, and
  `no_game_with_right_entries_on_a_master_puzzle_ends_without_a_hint` plays master puzzles of 9x9,
  some of which are known to need a hint of last resort. `common.rs` makes the puzzles of a seed
  from the parts of the generator, `sample_solution` and `reduce`, and not with `generate`: they are
  minimal for the uniqueness alone, so some of them are beyond the techniques, which the tests need
  and which `generate` never returns.
- `examples/step_lines.rs`: prints the steps of every puzzle of a file as lines of JSON, or its
  hints for the boards of another file, or compares them with such lines of another
  implementation. After a change to the three-hand solver, compare it on many puzzles.

The solver applies all fifteen techniques of the two-hand game and all thirteen of the three-hand
game. A puzzle is rated expert when it needs the last technique before the what-ifs, a `rectangle`
or a `long-line-fit`, and master when it needs a what-if of any length, so every puzzle up to expert
is solved without supposing a hand. The solver takes as many what-ifs as a puzzle needs, one
assumption at a time, and a chain can have any length. A puzzle has no rating when the solver comes
to a board on which no technique has a step and no single assumption ends in a contradiction. The
limits of `LogicConfig` are at most 3 completions in a `line-enumeration`, in a `line-fit` and in
each list of a `rectangle`, at most 6 in a `long-line-fit`, and at most 3 fits in a `hand-fit`.
`long_chain` can set a limit on a what-if as well and has none by default: with one, a chain that is
longer than it and than `short_chain` makes no step. `short_chain`, which is 4, is the longest chain
of a `what-if-short`. It decides which of the two names a what-if has and moves no rating, since
both are master. `chain_length` in `logic/step.rs` is the length that these two fields are about:
the deductions of a chain, and one more for a what-if with three hands that ends in a cell without a
hand or in a line without enough places.

Like the core crate, this crate lists itself as a dev-dependency, with the features `serde` and
`testing`, so `cargo test` and `cargo clippy --all-targets` always cover the JSON shapes and the
reader.

### Generator (`guchopa-generator`)

Depends on the core, on the solver and on `rand_core` and `rand_chacha` without their default
features. It must keep building for `wasm32-unknown-unknown`, so it has no source of entropy:
never add `rand` or `getrandom` to it.

- `rng.rs`: `GameRng`, ChaCha with 20 rounds behind a `u64` seed (the seed fills the start of the
  key in little-endian order), and the trait `Draw` with `below(n)` and `shuffle`, implemented
  for every `rand_core::Rng`. `below` is unbiased (a multiplication with rejection) and both are
  defined on `next_u32` alone. Every random choice of the generator goes through these two;
  tests pin the start of the stream of a few seeds. `below_wide` puts a number below a bound of
  up to 64 bits together from calls of `below`, without a bias.
- `sample.rs`: `sample_solution` draws a random full board. At the `exact_sizes` the boards are
  exactly uniformly distributed. Two hands up to 8x8 and three hands at 6x6 are drawn row by row
  from the line table, starting over at the first row that breaks a column. Three hands at 9x9 are
  drawn from the squares of `squares.rs`, starting over when a line holds three equal hands; the
  boards of 6x6 stay with the rows, because seeds of that size are in use. The other
  `sampled_sizes`, two hands from 10x10 to 16x16 and three hands at 12x12, come from the chain of
  `chain.rs`: randomised, not proven uniform. Puzzles are made of its boards with two hands at 10x10
  and 12x12. Every other size is refused with `NotSampled`. `generate` offers fewer sizes than are
  drawn, so a loop over what can be generated goes over `supported_sizes` or `capabilities()`, not
  over `sampled_sizes`.
- `squares.rs`: `FrequencySquares`, the squares of 6x6 and of 9x9 that hold rock, paper and
  scissors equally often in every line. How such a square can go on depends only on how often the
  columns hold every hand, so the squares are counted case by case, from the last row upwards, and
  drawn with equal probability; those without three equal hands in a row are the full boards of
  the three-hand game. The table of the counts is built on first use and shared for the rest of
  the process (4.6 MB at 9x9). A test derives every count of the table again, and others pin the
  order of the choices and of the draws, which is part of what a seed means at 9x9: the puzzles of
  three hands at that size depend on it, so a change to it needs a new `GENERATOR_VERSION`.
- `chain.rs`: `SwitchChain`, a Markov chain on full boards, for both games. A move is refused when a
  line would then hold three equal hands. A switch move exchanges the two hands of a checkerboard at
  the crossings of two rows and two columns. With two hands one proposal in eight is a cycle move,
  which exchanges the hands of six cells that alternate along three rows and three columns. A sample
  is the board after `chain_proposals(n)` = n^5 proposals from the `diagonal_board`. The start, the
  moves, the order of the three draws of a proposal and the number of proposals are part of what a
  seed means: the two-hand puzzles of 10x10 and 12x12 depend on them, so a change to any of them
  needs a new `GENERATOR_VERSION`. Tests pin the draws and the boards of a few seeds, and compare
  short chains with their exact distribution. The README of the crate has the evidence behind the
  chain and what is not known about it.
- `chain/trade.rs`: the moves and the proposals of the three-hand game. One proposal in four is a
  *trade*, which exchanges two rows in three columns, or two columns in three rows, where one
  line holds `x y z` and the other `y z x`; the others are switch moves, which cannot leave the
  `diagonal_board` of this game. An ignored test shows by computation that the trades alone reach
  every board of 6x6. The sampler uses this chain at 12x12 only; at 9x9 it is the independent
  method that the boards from the squares are compared with. No puzzle depends on it.
- `reduce.rs`: the removal of clues. Both functions give every clue of a full board and try to
  remove each one in the order of the `Style` (`Mixed`, `SignHeavy`, `Classic`). `reduce` keeps a
  removal when the exact solver still counts one solution; it works for both games, and its puzzles
  can be beyond the techniques. `reduce_within` also asks the logic solver with the techniques up to
  a tier, the *cap*, whether it still solves the puzzle, after the cheaper test of the uniqueness,
  and repeats its passes over the clues until one removes nothing. That solver has the default
  limits (`solver_of`). Under the caps `easy` and `medium` the function asks for a comfortable
  puzzle as well (`LogicSolver::comfortable`); such a puzzle with one solution is solved by the
  solver, so the test under these caps is one solution and comfort. The caps `hard`, `expert` and
  `master` have no condition of their own. A puzzle made under `master` can therefore need any
  number of what-ifs of any length, and the unit tests look for puzzles with many and with long ones
  in both games. The passes are repeated for a result that is minimal under the cap, because a clue
  more can take a step of the solver or a place to look away. A sign can change the pairs that a
  side of a `rectangle` rests on. With three hands a sign can also rule a hand out through two signs
  or more: no step says so, since the board shows it, and a what-if, which looks through one sign at
  most, does not know of it and can miss its contradiction. So a clue that could not go at first can
  sometimes go once others are gone, rarely under the caps above `medium` and often under the two
  with comfort. `one_pass_under_a_cap_is_not_always_enough` has a board for each of the two reasons
  with a sign. Both functions share `Removal` and serve both games at every size; the test of
  `reduce_within` is the function `acceptable`, which the unit tests hold to its definition, and a
  further condition on a removal belongs there.
- `capability.rs`: `capabilities()`, the table of what `generate` offers: the difficulties for every
  game, size and style. The table is a decision, and a rule is its reason: at least 5 % of the
  attempts have to reach a difficulty, and a puzzle of it must take at most 400 ms on average, in
  both games alike. `docs/logic-solver-analysis.md` has the rule with the numbers of both games, and
  the README of the crate the rule with its margin and the shares of the three-hand game.
  `guchopa-analysis report yield --times`, with `--hands 3` for three hands, measures both parts of
  the rule. Nobody changes the table on the strength of a measurement alone: a line on which the
  rule and the table disagree is reported and decided first. The three-hand game holds the boards of
  12x12 back; the two-hand game offers 10x10 and 12x12 and holds 14x14 and 16x16 back. The table
  need not have every difficulty between the first and the last of a line: the rule decides on each
  of them alone.
- `lib.rs`: `generate(rng, params)` and `generate_seeded(seed, params)` with `GeneratorParams`,
  `Generated`, `Stats`, `GenerateError`, `MAX_ATTEMPTS` and `GENERATOR_VERSION`. A request that the
  table does not list is refused before a random number is drawn (`GeneratorParams::is_offered`),
  which includes the larger boards that `sample_solution` draws. `generate` makes attempts, each
  from where the random numbers of the one before stopped: a full board, the removal under the cap
  and the rating by the logic solver with its default limits. The cap is the difficulty of the
  request; without one it is `master` with two hands and the last difficulty of the line of the
  table with three (`GeneratorParams::cap`). Without a difficulty the first attempt is the puzzle;
  with one, the first attempt whose rating is that difficulty. After `MAX_ATTEMPTS` the error is
  `TargetNotReached` with the ratings that were seen. `supported_sizes` lists the sizes of a game
  that the table has.
- What a seed means is fixed in both games. For two hands it is made of the draws of the board (rows
  up to 8x8; at 10x10 and 12x12 the start of the chain, its moves, the order of its draws and the
  number of its proposals), the order of the removal and its test, which rests on the techniques of
  `LADDER`, the limits of `LogicConfig` and the comfort condition. For three hands it is made of the
  draws of the board (rows at 6x6, squares at 9x9), the order of the removal and its test, which
  rests on the techniques of `THREE_HAND_LADDER`, the limits of `LogicConfig` and the comfort
  condition. `short_chain` moves no puzzle: it decides between two names of the same tier. A change
  to any of the others needs a new `GENERATOR_VERSION`, and so does a new last difficulty of a
  three-hand line of the table, because it moves the puzzles without a difficulty. A request that
  was refused before needs none.
- `serde_impl.rs` (feature `serde`): `Style` as its name (`"mixed"`, `"sign-heavy"`, `"classic"`),
  read from the name only. `Stats` derives `Serialize` next to its definition. Like the core
  crate, this crate lists itself as a dev-dependency with the feature.
- `testing.rs`: helpers for the unit tests: full boards from text and as text, and random number
  generators, among them one that repeats its first numbers, so that no attempt of `generate`
  differs from the first.
- `tests/golden.rs`: the puzzles of a few seeds as text, with and without a difficulty, each with
  its rating, its numbers of clues and its number of attempts. For two hands there is one of every
  size and of every difficulty, and at 10x10 and at 12x12 one of every style; for three hands there
  is one for every request that the table offers, with and without a difficulty. Tests ask for all
  of these. They also ask that a pinned puzzle of each game has a what-if with a chain of more than
  40 deductions, so that a search which gives up on long chains shows here. A change that gives a
  seed another puzzle raises `GENERATOR_VERSION` and replaces these texts, and the long chains may
  then need another seed; any other change must leave the texts alone. A change to the ladder of the
  logic solver, to a technique, to a limit of `LogicConfig` or to the comfort condition moves the
  puzzles as well, because the removal asks the solver. A few seeds are a small sample: a change of
  that kind that leaves these texts alone can still move others, so compare a few thousand seeds of
  every request with the tool from before the change.
- `examples/sampler_stats/`: the measurements behind the large boards. `main.rs` has the sections
  for two hands: connectivity and exact mixing on the small boards, comparisons with all boards of
  8x8, the decay of the agreement with an earlier board, diagnostics at 10x10 to 16x16, the boards
  without a switch move and how long the chain stays on them. `three_hands.rs` has those for three
  hands: the same on all boards of 6x6, comparisons of the chain with the uniform boards that the
  sampler draws at 9x9, the number of squares that such a board takes, the decays with a bound on
  the proposals that are enough, a search for boards without a move, and boards that are led to the
  start; its unit tests, which `cargo test` runs, hold the rule by which that search turns back to
  the moves that the chain accepts. Run the example in release mode after a change to the chain or
  to the squares, together with the ignored tests of `chain.rs`, `chain/trade.rs` and `sample.rs`,
  and bring the numbers in the README up to date.

### WebAssembly module (`guchopa-wasm`)

The engine for web pages: a `cdylib` that wasm-pack (`--target web --release`, output in
`crates/guchopa-wasm/pkg`) turns into a module with the exports `generate`, `hint`, `info` and
`solve`. These functions and the JSON shapes of their values are the *engine contract*, on which
pages outside of this repository rely. The demo page never calls `solve`: it is for a page whose
puzzles come without their solutions. The crate depends on `wasm-bindgen`, `js-sys`,
`serde-wasm-bindgen` and `console_error_panic_hook` for the target `wasm32` only.

- `src/api.rs`: everything that can be tested natively. `GenerateRequest`, `GenerateResult`,
  `HintRequest`, `SolveRequest`, `EngineInfo` and its parts, `EngineError` with `ErrorCode`; the
  functions `generate`, `hint`, `solve` and `info` on these types; and `serve_generate`,
  `serve_hint`, `serve_solve` and `serve_info`, which read the request from any `serde`
  deserializer and write the answer to any serializer. Requests are read strictly with
  `from_map`, and an optional field is left out, never `null`. A seed is text in decimal digits.
  All of it serves both games. `info` is the capability table of the generator with the ladder of
  either game: that of the two-hand game at the top, that of the three-hand game in the entry of the
  game (`GameInfo::techniques`), so `generate` serves exactly what `info` lists. `hint` and `solve`
  take every size of a game. `hint` looks for hands that the game does not have before it calls the
  solver, which checks the rest of the board before it solves the puzzle; `solve` asks the exact
  solver. Every failure maps to one code of the contract, and `unsupported` comes from `generate`
  alone.
- `src/bindings.rs` (`wasm32` only): the four exports and no other, which pass JavaScript
  values through the `serve_` functions with `Serializer::json_compatible()` and throw an
  error as a plain object `{ code, message }`. `check` refuses a request that is no plain object
  (`is_plain`), which covers a list, a `Map` and a `Set`, all of which the reader would take for a
  map of pairs, and the same at every place inside it where an object belongs (`OBJECTS`): a request
  that gains an object gains a line there. It writes the request out with `JSON.stringify` once, so
  that an exception from a getter or a proxy comes back as a value: one that passes through the
  module leaves its stack where it was. Every export sets the panic hook first; a function marked `start`
  would be a fifth export. Keep the file this thin: only the tests of the built module see it.
- `tests/contract.rs` and `tests/fixtures/contract.json`: named calls with their answers, which the
  test compares with the file. For each game the calls cover every kind of hint, a step of every
  technique and kind of reason, a move of every technique that a chain follows, the solution of a
  puzzle of every size, and every error code that a caller can provoke. For the two-hand game they
  cover every kind of group of a `group-count`, with the cap of a pair beside it and between its
  cells, and for a `rectangle` every kind of link, both relations and lists of every length. A
  second test holds the file to all of that. The calls of the three-hand game are in
  `tests/contract/three_hands.rs`: they cover every kind of exclusion, of contradiction and of
  action as well, and the notes of a board, which a hint can cite and which can make the engine pass
  a step over. Both games have a what-if with more than twelve deductions, and three hands a hint of
  last resort; assertions where these calls are made hold them to that. The boards of the hints come
  from puzzles of fixed seeds, most of them by following a number of hints. Only the hint of last
  resort has its puzzle and its board written out in the source (`without_a_step`), because a game
  rarely comes to such a one. A change that moves puzzles or steps can leave a call without what it
  is there for; a test fails then, and another seed or another number of hints has to be looked for.
  `GUCHOPA_UPDATE_FIXTURES=1 cargo test -p guchopa-wasm --test contract` writes the file anew after
  a change that is meant to move an answer, such as a new `GENERATOR_VERSION`.
- `tests/node/`: the tests of the built module, which need Node.js and no package.
  `contract.test.mjs` replays `contract.json` on it, so the puzzle of a seed is the same natively and
  in a browser. `requests.test.mjs` has the requests that only JavaScript can make, on which `check`
  in `bindings.rs` is judged.

After a change to this crate or to a JSON shape, build the module and run its tests, which
`cargo test` does not do:

```bash
wasm-pack build crates/guchopa-wasm --target web --release
node --test "crates/guchopa-wasm/tests/node/*.test.mjs"
```

These tests say nothing about the player of the demo page, which reads the same shapes. The section
on the demo page below says what a change to them asks for there.

### Command-line tool (`guchopa-cli`)

The binary `guchopa`, built on `clap`; its README describes the commands. `generate` prints the
puzzle of a seed as text or JSON, with `--hands 3` one of the three-hand game and with
`--difficulty` one of a chosen rating; the rating goes to standard error in the text format, so that
the output stays a puzzle for the other commands, and into the field `difficulty` in JSON. A request
that is not offered fails with the list of what is offered for its game (`offered`). `solve` reads a
puzzle in the text format, prints its solution or, with `--count`, the number of its solutions.
`rate` prints the difficulty that the logic solver gives a puzzle, the number of its steps and the
count of each technique, and with `--steps` every step on a line; a puzzle that the techniques do
not solve is `unrated`, which is no failure, while a puzzle without exactly one solution is one.
`hint` prints the hint for a board, which is a second file in the text format and defaults to the
givens, in words or, with `--format json`, as the JSON of `Hint`. With `--notes` it reads the notes
of the player for the three-hand game, whose hints say what to write into them.

Every command serves both games: `generate` makes puzzles of the two-hand game unless `--hands` asks
for the other one, and `solve`, `rate` and `hint` go by the rules that the puzzle states. In the
three-hand game a step can rule a hand out in a cell: `rate --steps` writes `r2c3!=P` for it and
`r2c3=P` for a hand that goes into a cell. A failure is a message on standard error that starts with
`guchopa:` and the exit status 1; the program does not panic on bad input.

- `src/main.rs`: the command line, the commands and the error messages.
- `src/notes.rs`: reads the file of `--notes` into the notes of a board.
- `src/explain.rs`: every word that a hint shows, in this module and the ones below it. `hint_text`
  tells a step as a person would: the line, what is there and what follows, with rows and columns
  counted from 1. `step_line` is the short form of a step for `rate --steps`, with the length of a
  chain in deductions, and `technique_counts` counts by the ladder of the game. The unit tests pin
  the text for every kind of reason.
- `src/explain/words.rs`: the names of cells and lines, the marks of the signs and the small words.
- `src/explain/what_if.rs`: the frame of a what-if. It is headed with the number of its deductions
  and told round by round, each deduction once with all the cells that it fills; a round with
  several deductions is headed as made at the same time, because each of them speaks of the board
  before the round. Two hands for one cell are one statement with the reason of each hand. What a
  deduction rests on and what a broken rule looks like comes from the game, through the trait
  `Telling`.
- `src/explain/two_hands.rs`: the reasons of the two-hand game. A deduction is told with what it
  rests on itself (`link_premise`). Where the chain fills only one cell of an `=` pair, the text
  says what becomes of the other (`pair_rest`).
- `src/explain/two_hands/rectangle.rs`: the words for a `rectangle`: what holds for its two cells, a
  line for each of the other three sides with the link that shows it, and the ways to complete the
  line that are left. `rectangle/tests.rs` pins them for every kind of link and checks the counts in
  the texts of whole puzzles.
- `src/explain/three_hands.rs`: the reasons of the three-hand game. Its sentences speak of a
  `Scene`, the puzzle with the filled cells on which they are true. A sentence about a cell names
  the cell and never its line alone, because the line that crosses there may hold the very hand that
  the cell cannot. A step that rules a hand out ends with what to write into the notes.
- `src/explain/three_hands/lines.rs`: the reasons of a whole line. A `line-count` and a `hand-fit`
  name the groups of cells that signs tie together with the ways to fill them, then what is out from
  the start, then what the count or the choices rule out with the numbers, and what is left. The
  solver finds the choices of a `hand-fit` without a look at the `x` signs of the line, so the text
  says that the hand has to go into one of them, never that it can go into each, and names those
  that an `x` sign forbids. A `line-fit` and a `long-line-fit` list the ways to complete the line,
  after the hands that are out there and before the rules that leave no other way.
- `src/explain/three_hands/what_if.rs`: the what-if of this game. Each deduction is told on a `Scene`
  of its own, the board with the assumed hand and with what the chain took from the rounds before. A
  cell without a hand and a line without enough places are told with every certificate.
- `src/explain/three_hands/exclusions.rs`: why a cell cannot hold a hand, with the whole
  certificate: what the filled cells say, or the way along the signs, sign by sign, to the cell
  where the hand that a sign asks for is stopped. In a text about a line, cells of which the same
  can be said share a sentence, and what the way of one exclusion shows of another cell of the line
  is told with it.
- `src/explain/reader.rs` and `src/explain/reader/` (tests): a reader who takes the words of a
  three-hand step apart again and holds every number, cell, hand and sign in them to the board. It
  knows each sentence by its form, so a sentence that it does not know fails the test: a new wording
  goes in there together with what it claims. It uses nothing of the modules that write the words
  and has to stay that way. The tests read every step on the way through the puzzles of the solver
  crate and every pinned text, an ignored test reads those of many more puzzles, and a further one
  asks that a text with one wrong word is refused. A list of a text has to be the whole list, which
  the reader finds itself, and a text about a line has to tell everything that is out there. A
  what-if is read round by round on a board that grows with it, and its length is counted from the
  text.
- `tests/cli.rs` runs the built program.

### Analysis (`guchopa-analysis`)

A program for development that measures what the tiers are worth: the calibration of the
difficulty and its record. It depends on the core, the solver and the generator, and nothing
depends on it. Its README describes the commands. `report` prints tables in Markdown, or puts
them between two marker lines of a document; `puzzle` prints the same measurements for one
puzzle. Run it in release mode after a change to the removal, to a technique, to a limit of
`LogicConfig` or to the comfort condition: `report --quick` for a look, `report` for the
numbers. Before and after a change to a search of the logic solver, the part `times` shows what the
change does to the time of a rating.

A number about the tiers that a document or a README of the repository states comes from here, from
a test, or from a run outside the repository, as the section on the [documents](#documents-docs)
tells. `report` is about the two-hand game unless it gets `--hands 3`. Both games go through the
same modules: a table goes over the ladder of its game (`profile::ladder`), never over
`Technique::ALL`, and where the games differ the module has a text for each. A text must not say
anything about a three-hand puzzle that is only true of the other game. The part `hints` and some
tables of the other parts belong to the three-hand game alone; the README lists them. A change for
one game leaves the bytes of the other alone.

The report is the same on every machine and for any number of threads, but for its last part, the
times, which is only made with `--times`. Keep it so: a result is a function of its seed, sums are
sums of integers, and a division comes last. The sizes come from the capability table or from the
command line and are written down nowhere else, so a size that the table gets later shows up by
itself.

- `src/main.rs`: the command line and the error messages.
- `src/scope.rs`: `Scope`, the game and what a report covers of it, with `Amounts`, the sizes of the
  samples: the defaults of the full and of the quick report are its constants. A number of puzzles
  is a `PerSize`, one for the boards up to 6x6, one for 8x8 and one for larger ones.
- `src/parallel.rs`: `per_seed`, the threads. It gathers the results in the order of the seeds.
- `src/limits.rs`: `Limit`, a limit of the solver or of the removal with a value, and the other
  values of the limits that the minimal puzzles are rated with. A what-if has no limit, neither on
  its length nor on the number that a puzzle needs, so the tables show what one would do (`LENGTHS`
  and `NUMBERS`). A new limit joins the tables here and those on attempts in `src/samples.rs`, and
  its value stands in the text of the part `ladder` (`src/report/ladder.rs`).
- `src/making.rs`: the puzzles: attempts, minimal puzzles, and the removal with other limits of the
  solver, with a limit on the number of what-ifs, without the comfort condition or with it under a
  cap that does not ask for it (`Demands`). That removal is written a second time here, on the
  public parts of the generator, so that the generator needs no switch for a measurement; the tests
  hold it to `reduce_within` under every cap in both games.
- `src/profile.rs`, `src/orders.rs`: what the solver meets on its way through a puzzle, with the
  width of the boards, and random orders of play. Both go from board to board with `Position`,
  which carries the marks of the three-hand game along.
- `src/rungs.rs`: which puzzles of the three-hand game would have another rating if a technique
  stood on another rung of the ladder, found out with the instances of the solver.
- `src/games.rs`: games with hints on puzzles of the three-hand game, with the hints of the solver,
  which read the notes, and with hints that start from the filled cells alone, which nobody else
  needs. The way to a hint is written a second time here for the comparison, and a test holds the
  first kind to `LogicSolver::hint`. The look of last resort is not written again: where the way
  leads to no step, a game with the hints of the solver asks `LogicSolver::hint`, and a game from
  the filled cells alone ends (the column *Cells: stuck*). A hint counts as above the rating when
  its tier is higher, so no hint on a master puzzle does. A turn that does not bring a game further
  stops the program, and so do a step on the way to a hint that marks nothing new and a game with
  hints of the solver alone that ends without a hint (`src/report/hints.rs`).
- `src/samples.rs`: `Samples`, the puzzles behind the tables, each sample made when the first
  table asks for it, and the other limits with which attempts are made.
- `src/report.rs` and `src/report/*.rs`: one module per part of the report, with the texts and the
  tables. `changed.rs` has what the generator would make with other limits, and `rungs.rs` tables
  that only the three-hand game has. The texts state what was measured and how; what follows from it
  belongs in the document around them. `src/markdown.rs` lays out tables and numbers, and
  `src/document.rs` replaces what stands between the markers, of which each game has its own two.
- `src/rule.rs`: the rule of the capability table, which is one for both games: the share, the limit
  on the time with its margin and the share that decides within it. The sizes that a game holds back
  whatever the rule says are there as well (`is_held_back`). Two ignored tests, one for each game,
  hold the table to the part of the rule that does not depend on the machine and name the
  combinations that are left out for their time alone (`TOO_SLOW`), of which there are none. When
  one fails, the disagreement is reported and decided; the table is not changed to make it pass.
- `src/case.rs`: the text of `puzzle`.
- `tests/program.rs` runs the built program: the tables of the quick report of each game, the same
  bytes on one thread and on four, the document, the description of a puzzle, and the refusals.
- `tests/documents.rs` holds the documents to the engine; the next section describes it.

### Documents (`docs/`)

Three documents, each for one reader. What they say about the engine is checked by a test or comes
from the report, and a new claim needs one of the two. The record, the READMEs and `techniques.md`
have one more kind of statement: what only a run or a comparison outside the repository has shown,
such as the comparison of two versions of the generator. No test reads such a statement, and the
text tells it in words where the test would refuse its numbers.

- `rules.md` is for somebody who has never seen the puzzle and will not read code: short
  sentences, one worked example for each game, and nothing about the implementation. Either game has
  a part of its own with the board, the rules and the example, and the sections after them are about
  both. The part on three hands also shows a step that fills no cell, which is what the notes are for.
- `techniques.md` is read next to a board. It explains the fifteen techniques of the two-hand game
  and then the thirteen of the three-hand game, each in the order of its ladder, under the names
  that the hints on the demo page show. The headings of the sections name the game and the tier.
  Below every board of an example stand the first step or steps that the solver takes there, and
  below every what-if its chain. The part on three hands starts with the reasons why a cell cannot
  hold a hand, on one board with a line for each. A board is as small as it can be, and the step to
  show is the first one there. A sentence about a cell names the cell and not its line, because the
  line can well hold the hand that the cell cannot.
- `logic-solver-analysis.md` is the record of the calibration, for somebody who wants to change a
  tier, a limit or the capability table: every decision with the table that carries it, what was not
  adopted, and how far the method reaches. Where a table does not carry a decision, the text says
  so. Each game has its own part, and the headings of the sections name it. The text between the two
  markers of a game is generated by `guchopa-analysis report --times --write` and never edited by
  hand; the last section of the document has the command for each game with the samples that belong
  to it. Only its section *Times* may be replaced on its own, by that of a run of the parts `yield`
  and `times` with the same samples, because everything else in a report is the same in every run.
  The numbers in the text around the tables are taken from there by hand. The two reports have equal
  headings, so a link to a table of the three-hand game ends in `-1`.

`crates/guchopa-analysis/tests/documents.rs` reads the examples and the table of the difficulties
out of the Markdown files and compares them with the solver and the generator. It solves every board
by trying every hand, checks the steps, the chains, the reasons and the ratings of the examples
against the solver and what a step concludes against the solutions of its board, asks that no
example but that of the `last-pair` has a clue to spare, and holds the worked examples to the seeds
that the page names. In `techniques.md`, every way to complete a line that the reason of a step
lists has to stand in the text of its section, and so has every way to fill a group of three cells
or more of a `line-count` or a `hand-fit`; the places for the hand of a `hand-fit` and the ways of a
group of two cells are not looked up. Some more passages of the two pages have a test of their own,
among them these: in how many ways the row of a rectangle can be completed without it, below each of
its boards, that from 6x6 on these are usually more than three, and what the limit of three ways is
a limit of; that three techniques of the two-hand game count the hands of their row alone; that a
master puzzle has no upper limit; what both pages say of a hint that is harder than the difficulty;
that a master puzzle can have a board without any hint where notes are missing, shown on one from
the tests of the solver; what `rules.md` calls comfortable; and the version that it names. It
refuses the record when the tables of a game were made with another `GENERATOR_VERSION` or another
ladder, or when the table of decisions or the section *Which puzzles a seed gives* names another
version. Of the text on a game it takes every percentage, every number with a decimal point and
every whole number from 100 on, and asks that it stands somewhere in the tables of that game or
among the few others that the test lists; it does not know in which cell, and a wrong percentage is
often in there as well. The smaller counts that were measured are looked up in their cells, each
with its sentence, so such a sentence needs an entry in the test. No test reads the shares that the
text tells in words under *Which puzzles a seed gives* and, for three hands, under *A request
without a difficulty*, what only runs outside the repository have shown, the share of the lines that
only a `long-line-fit` reaches, which the record and the README of the solver take from a test of
the solver, or the shares of the random orders in `rules.md`. Of the two tables of decisions it asks
that every file in the column *Set in* is there in some crate, that each name in that column or in
the column *Decision*, of `A::b` only the `b`, stands in one of the files of its row, as it is or in
capitals, and that a name which is no technique is defined in one of them as a constant or as a
function. It does not read which crate a cell names, and it cannot tell whether the decision is made
there. It also follows every relative link of the documents and the READMEs, but none of this file.

Of the READMEs the test reads less. In two of them it looks up the numbers in the same way: in that
of the generator under *Comfort*, up to the paragraph on `reduce`, and under *The lists of three
hands*; in that of the solver under *Logic solver*, up to *What-if*, and under *Three hands*, up to
the first heading below it. Three passages have an entry: in the README of the generator the one for
each game by which the share alone decides the lists, and in that of the analysis the one on the
share that is close to the limit. The table of what is offered, which the READMEs of the generator,
of the module and of the tool have, is held to the generator, and the words for how many techniques
a game has, which this file has as well, are held to the ladders.

No test reads the other measurements in the READMEs. After a change to the solver or to the removal
they are checked by hand, above all these: in that of the generator *The lists of two hands*, how
often a later pass of the removal takes a clue, what a style leaves of the clues, and *Time*; in
that of the module the ratings that a list lacks, and *Time*; in that of the demo page which
requests are slow. Not all of them are in the tables: the times of the module, for one, were
measured with Node.js.

Most of what the prose says about a board is not read by any test, and no test here holds the names
of the techniques to those that the player shows. No test notices tables that were made with an
older engine of the same version and with the same ladder either. So a change that raises
`GENERATOR_VERSION`, or one to the engine before that version is published, also makes the tables of
the record anew, and the text around them has to be read again.

### Demo page (`packages/web`)

A page to play the puzzles in the browser. Keep it simple: `src/App.tsx` hands the WebAssembly module
to a ready-made player and keeps in the address what the puzzle was asked for with, so that a link
goes on leading to its puzzle, `src/url.ts` reads such an address, strictly, and `src/app.css` gives
the board its room.

The player is not in this repository. It comes from
[sugyan/rizume](https://github.com/sugyan/rizume/tree/main/web/players), which puts a build of it
under a Git tag for every change. `package.json` installs one of these, `puzzle-players`, straight
from GitHub. A change to how a puzzle looks or plays belongs there. Nothing else here depends on it,
and the crates know nothing about it.

The player has the texts of the hints, and the engine sends data only: a new technique or a new kind
of reason needs its texts there before the page can show it. After a change to a JSON shape, to a
technique or its tier, to the order of a list or to `GENERATOR_VERSION`:

1. Write the contract file anew, build the module and run `npm test` in `packages/web`. The tests of
   the module compare it with the new file and pass by themselves; the two checks of `npm test` are
   the only ones here that hold the player to the change.
2. Bring the change to the player. The repository sugyan/rizume pins this one by a commit in its
   `Cargo.toml`, which can be one of a branch, and when that pin moves, its own tests play a puzzle
   of every combination that `info` offers to the end by hints.
3. When the player there has learned the change, install a build that has it by its tag, in
   `packages/web`: `npm install github:sugyan/rizume#players-<8 digits>`. That moves `package.json`
   and the lock file. A plain `npm install` after an edit of `package.json` is not enough: the npm of
   Node.js 22 keeps the commit of the old tag in the lock file and installs the old player. That npm
   also takes the `libc` lines out of the lock file; put them back. In the end `npm ci` has to accept
   both files.

From the first step to the third `npm test` fails for every shape and every name that the installed
player does not know. The workflows `web` and `deploy-web` run it, so the page is not published with
such a change. Its checks are:

- `tests/contract/check.mjs`: the compiler holds the shape of every call of the contract file to the
  types that the player exports. The script writes each call into `generated.ts` as a literal that has
  to satisfy the type of its call in `types.ts`; a new function of the module gets its line there. A
  field that is missing, misspelt or unknown to the player, a name that the player does not have, such
  as a technique, a kind of reason or an error code, and a value of another type are errors at any
  depth. An optional field can be left out, and the parameters of a call that ends in
  `invalid-request` can be anything.
- `tests/player.test.mjs`: the installed player tells every hint step of the file without throwing and
  without a missing text, and its last frame shows the actions of the step. The steps cover both
  ladders, and every technique, difficulty and style of `info` has its text.

Neither of them holds what a field means or the order of a list: with a column in the place of a row
the shapes fit, and the player says something wrong without a gap. For that the repository of the
player has its own tests, against the commit that it pins.

The TypeScript types of the engine contract are the player's (`web/players/guchopa/engine/types.ts`
there). The declarations of the module have `any` for every value, so the type check of the page in
`npm run build` notices no change to them. Here the shapes are written down in the READMEs of
`guchopa-core`, `guchopa-solver` and `guchopa-wasm`. The fields of every kind of reason and the order
of their lists stand in the doc comments of `crates/guchopa-solver/src/logic/step.rs`, and the
contract file has an example of every kind.

The player used to be in this repository. The branch `player-dist` and the tags that start with
`player-dist-` hold its builds from that time. They stay, because the lock files of other projects
name these builds, and they get no new ones.

`src/app.css` sets nothing inside the player but `--guchopa-board-max`, one of the custom properties
that its package documents, and it does so on `.guchopa-player`. It selects nothing else of the
player's markup, which can change with every build. One rule gives the board its size in every window:
it gets the height that the rest of the game leaves. `--app-around` is the height of what stands in
the window with the board, from the top of the page to the lower edge of the line with "Solved!" and
"Next puzzle". With the installed player that is 256 pixels with two hands and 364 with three, which
have a palette under the board. It is the same for every size of a game and for every width of the
window from 320 pixels on. The value of each, 16.5rem and 23.25rem, is 8 pixels more, since the line
under the title is higher in some fonts. After a change to what stands over or under the board, on the
page or in the player, measure both again on a solved board. Which game is there, the page hears from
the player: `App` keeps what the game was asked for with and puts two things of it on its own element
for the stylesheet, the number of hands as `data-hands` and the number of cells per side as the
property `--app-size`.

So the cells are small where the window is low or narrow, and that is meant: the game in view comes
before large cells. How small they may get differs. For the sake of the window's height a board gives
way until its cells are 2rem, and from there on the page scrolls. For the sake of the width the
player's own least counts, 1.5rem, and then the board scrolls in its frame. That is because a board
that scrolls sideways hides a part of every row, while a page that is a little higher than its window
scrolls as any page does. The rule works out the least board from the size of the game, so a larger
game needs no change to it. The margin of the page belongs to a board of 12x12, the largest of today:
it leaves such a board just the room that it needs in a window of 360 pixels, with cells of 24. A
larger one scrolls there. Not every window has room for the whole game:

- In one that is narrower than 360 pixels a board of 12x12 scrolls in its frame. It is the only one
  that does in a window of 320 pixels and more; one of 10x10 scrolls in a window narrower than 304. A
  swipe that goes on past the end of the board is left to the browser, since a rule against that would
  have to select the frame of the player, for one board in one width.
- In one that is too low for the least board and what stands around it, the page scrolls to the line
  with "Solved!". With two hands that line is in view from 396 pixels of height on for 4x4 and from 72
  more for every larger size, which makes 684 for 12x12. With three hands it is in view from 576 on
  for 6x6 and from 684 on for 9x9. The buttons end 68 pixels above it, so they are in view in windows
  that are as much lower. These are the heights for cells of 2rem, for which the window has to be
  wide enough: 456 pixels for 12x12, 384 for 10x10, 348 for 9x9, and no more than 320 for a smaller
  board. In a narrower window the width makes the board smaller, and its line is in view in lower
  windows too.

The pictures in the rules ("How to play") take the same property: while a game of 4x4 is open in a
window lower than 471 pixels, or one of 6x6 with three hands in one lower than 684, their cells are
smaller than the 2rem that the player gives them, 21 pixels at the least.

The hands of the player are drawn after Noto Emoji and are under the Apache License 2.0, so the page
passes on the file `third-party-notices.txt` of its package. `src/App.tsx` imports the address of that
file from the installed package and links to it in the footer, which names that source and that
license, and the build puts the file beside the script of the page. There is no copy in git, so it
follows the player.

The script of the page holds React as well, without its license comments. With `build.license` in
`vite.config.ts` the build writes the licenses of the npm packages in the script into `licenses.txt`
beside `index.html`: React, its scheduler and the player. No link leads there.

`npm run test:build` (`tests/built-page.mjs`) fails when the built page lacks the notices of the
installed player, when its script lacks their address, or when `licenses.txt` lacks the license of
React or of its scheduler.

The workflow `deploy-web` builds the module and the page from `main`, runs the tests of the module, of
the player and of the built page and publishes the page on GitHub Pages; where the repository has no
site that is built by a workflow, or where `main` has gone on since the commit of the run, it ends
with a notice and is no failure.

## Development

Run all of these before every commit:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

A build of the whole workspace compiles every crate with the features that any other crate asks
for, so it does not show whether a crate builds on its own. After a change to a manifest or to
code behind a feature, check every crate you touched alone, and with its `serde` feature where it
has one:

```bash
cargo check -p <crate>
cargo check -p <crate> --features serde
```

The `serde` feature of a crate enables the `serde` feature of every guchopa crate it depends on.

After a change to the demo page or to what the module answers, run these in `packages/web`. The
WebAssembly module has to be built before `npm ci`:

```bash
npm ci
npm run lint
npm run format:check
npm test             # the player with the contract file of the engine
npm run build        # the types, then the page
npm run test:build   # the notices and licenses in that build
```

Run `scripts/check-hygiene.sh` before publishing commits.

Slow tests are marked `#[ignore]` with the reason. Run them in release mode after a change to the
code they cover:

```bash
cargo test --release --workspace -- --include-ignored
```

The documentation has to build without warnings:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```

### Changing a technique, a tier or a limit

Such a change moves the ratings, and with them the puzzles, the hints, the measurements and most of
the documents. It is done when every point of this list is. The sections above tell more about each
place, and the compiler and the tests point to many of them, but not to all. Many of these tests are
slow and ignored by default, so run those as well; the section on [development](#development) has
the command.

1. **Decide first.** Write the definition down before the code. `guchopa-analysis report limits`
   rates puzzles and makes attempts with other values of the limits, so a limit can be judged before
   it is set. The record gets the decision with the table that carries it and with what was not
   adopted. Build the command-line tool before the first change and keep it: point 6 compares with
   it.
2. **The solver.** `logic/step.rs` declares the technique with its name and its place in the ladder,
   the tier and the limits. A limit is also a field of `LogicConfig`. A reason with a new part needs
   its type there and its shape in `logic/serde_impl.rs`. A technique of a line joins `IN_LINE` or
   `ON_BOARD` and with it the tests on soundness and completeness. One that looks at more needs a
   stage of the driver, and a decision about `instances`, about comfort and about the chains of a
   what-if. A technique that a what-if follows (`IN_CHAIN`) has to keep the arguments of
   `logic/chain.rs` or `logic/three/what_if.rs` true.
3. **The second opinion.** The reader and the definition in `logic/verify/` follow the written
   definition and not the code of the solver, and `definition.rs` has an order of its own for each
   game. Both read the limits of `LogicConfig` themselves, so a limit that comes, goes or changes
   its meaning does so there as well. The tests of the reader get a certificate of every kind and
   copies of it that are wrong in one detail; `tests/logic/certificates.rs` and
   `three/certificates.rs` make such copies of real steps, and nothing there asks for those of a new
   part of a reason. The driver, the scans and the search are compared with the definition again.
4. **The pinned puzzles of the solver**: `tests/logic/ratings.rs`, `examples.rs`, `three/ratings.rs`
   and `three/examples.txt` with a step of every technique, and the documents of
   `logic/serde_impl/tests.rs`.
5. **The hints.** `tests/logic/hints.rs` and `three/hints.rs` play games with right entries of a
   player and ask that no hint is of a higher tier than the rating. The first also asks that none of
   these games ends without a hint, and in the second an ignored test asks it on master puzzles of
   9x9. An entry can take a technique its premise and leave the cell to a harder one, to a longer
   what-if or to no step at all, so their ignored tests, which play many more games, matter here.
   What they show decides what may be promised: that none is known, never that there is none. The
   promise stands in the documentation of `LogicSolver::hint`, in the entry on `logic/hint.rs`
   above, in the READMEs of the solver, of the module and of the tool, in both pages for players and
   in the record. The look of last resort rests on the exclusion table, on the way of the solver and
   on the what-if. `logic/three/hint/tests.rs` has boards on which the solver has no step; where a
   change gives it one, the test needs another board. The one without any hint is in
   `crates/guchopa-analysis/tests/documents.rs` as well. A new technique that can rule a hand out
   also gets a board with notes in `three/hints.txt`, as `long-line-fit` has.
6. **The generator.** Look at what each cap asks in `reduce.rs`: one solution, that the solver with
   its default limits finds it, and comfort under `easy` and `medium`. A technique or a limit of the
   solver therefore moves the puzzles without a new line in the generator. Then measure both parts
   of the rule with `report yield --times` for both games, and decide on every line of
   `capability.rs` on which the rule and the table disagree. The table comes before the pinned
   puzzles, because they depend on it: `tests/golden.rs` has a puzzle for everything that is offered
   with three hands, and a three-hand puzzle without a difficulty is made under the last difficulty
   of its line. When a seed gives another puzzle, raise `GENERATOR_VERSION` and replace the texts of
   `tests/golden.rs`. These few seeds do not show every such change, so compare the whole answers
   for a few thousand seeds of every request, also of those without a difficulty, with the answers
   of the tool from before. What the comparison shows goes into the section *Which puzzles a seed
   gives* of the record, which is written anew for every version: also which requests keep their
   puzzles.
7. **The tool.** `src/explain/` needs the words for a new reason and, with three hands, the reader
   in `src/explain/reader/` what they claim. The help of `--difficulty` in `src/main.rs` says what a
   tier means, and the tests in `src/main.rs` and `tests/cli.rs` have the list of what is offered.
   `tests/cli.rs` also has puzzles that are there for their rating or their steps, and one that
   loses them has to be replaced. So has a pinned seed in the unit tests of `reduce.rs` or, in the
   analysis, of `src/profile.rs`, when it no longer shows what its test is about.
8. **The module.** `tests/contract.rs` gets calls that show the new step in each of its forms and
   asks for them. The calls that are there can need another seed or another number of hints, or
   another name, where the name speaks of what has changed; no test shows that. Then write the
   contract file anew, build the module and run its tests. Measure the times of the module anew with
   Node.js, for every request that is offered: its README and that of the demo page tell them, and
   no table of the record has them.
9. **The analysis.** Its texts name techniques, limits and caps, so read what `report --quick`
   prints for both games. A new limit joins `src/limits.rs`, `src/samples.rs` and the text of
   `src/report/ladder.rs`, and what `reduce.rs` asks of a puzzle is asked a second time in
   `src/making.rs`. `src/games.rs` has the way to a hint a second time and says which hint is above
   the rating: one of a higher tier. The entries of `tests/program.rs` follow the output: how many
   tables a part has and how many lines, what some of the columns are and add up to, and which
   difficulties have a what-if to describe. The README of the crate says what every part shows and
   how long a report takes.
10. **The record.** Make the tables of both games anew, also when only one has changed, because both
    parts name the version; the last section of the record has the commands. Do that last, on the
    final engine and with nothing else running, since they hold times. Compare the new tables with
    those of before: a cell that has moved although the change should have left it alone is a
    finding. Then read the text around the tables, and the READMEs of the generator, of the solver,
    of the module and of the analysis, for numbers and for sentences that the new tables make
    untrue. `crates/guchopa-analysis/tests/documents.rs` has the sentences with small counts word
    for word, so its entries follow the text, and a new count needs one. An entry finds its cell by
    the names of the row and of the column. Where a table has got another shape, the entry needs
    another cell, and a sentence that no cell carries any more goes. The section on the
    [documents](#documents-docs) names shares and counts that no test reads. A count that only a run
    outside the repository has shown holds for the version of that run: count it again, or say in
    the text which version it was.
11. **The documents.** Each of them has its part:
    - `docs/techniques.md`: every technique in a section with an example.
    - `docs/rules.md`: what the difficulties mean, the table of what is offered with the reasons for
      what is not, and the version. Measured counts of both pages have their entries in
      `tests/documents.rs` too, but not the shares of the random orders under *What comfortable
      means*, which are checked by hand; tests hold what the word means there, the sentence on
      puzzles of an open difficulty and the exception.
    - The top README: the sizes and the difficulties of each game, and what only a master puzzle
      asks for.
    - The README of the solver: the definition of every technique and of every JSON shape, the
      limits, and how hard a hint can be.
    - Those of the generator, of the module and of the tool: the table of what is offered. That of
      the generator also says what each cap asks of a puzzle, that of the module has the version in
      its examples, how hard a hint can be, and times, and that of the tool shows what the program
      prints.
    - `packages/web/README.md`: which requests are slow.
    - This file: the modules and the tests, the limits and the caps, and what a seed means.

    How many techniques a game has is told in words in the top README, in those of the module and of
    the solver, in `docs/techniques.md`, in the record and here; `tests/documents.rs` holds these
    words to the ladders. The places on a ladder, as in *the techniques 1 to 12*, stand in the
    README of the solver and in the text of `docs/techniques.md`, where no test reads them. Several
    other counts of techniques are read by no test either, among them how many a tier has (the
    record), how many can rule a hand out (the README of the solver and `docs/techniques.md`), how
    many of a tier come again in the next one (`docs/techniques.md` and the record), and how many
    rest on a sign (the record). Run every example of a README that no test runs. The doc comments
    name tiers, limits and caps too: search the repository for the names of what has changed.
12. **The demo page.** The player of the other repository needs the names and the texts of what is
    new, and the page needs a build that has them; the section on the
    [demo page](#demo-page-packagesweb) has the order. Until then `npm test` in `packages/web`
    fails, and the page is not published.

## Conventions

- Rust edition 2024, minimum supported Rust version 1.85. Do not use language or library features
  that were stabilised later.
- No `unsafe` code, no `dbg!` or `todo!` (workspace lints), no TODO or FIXME comments, no dead
  code.
- Public items carry doc comments; the workspace lints warn about a missing one.
- No crate is published to a package registry. A new crate takes its package fields and its lints
  from the workspace, including `publish.workspace = true` and `[lints] workspace = true`.
- Constructors that take outside data validate it and return a typed error. Error types implement
  `Display` and `std::error::Error` by hand; there are no error-handling dependencies. A panic is
  reserved for a programming error, such as a coordinate outside the board, and is documented
  under a `# Panics` heading.
- Board sizes and coordinates are `u8`; every index computation is done in `usize`.
- Generation is deterministic: the same seed, parameters and generator version give the same
  puzzle natively and in WebAssembly. Nothing that feeds a result may depend on the iteration
  order of a `HashMap` or `HashSet`, on floating point, on `sort_unstable` with keys that can tie,
  on time, or on the width of `usize`. Histograms use arrays or `BTreeMap`. Random choices are
  made with `Draw::below` and `Draw::shuffle` of the generator crate and with nothing else.
- Tests are deterministic and live in inline `#[cfg(test)]` modules or in `tests/` directories.
- Code, comments, documentation and commit messages are written in English.
- Always spell the project name `guchopa`, `guchopa-` or `Guchopa`, so that it stays easy to search
  for and to replace.
- Documentation describes the project only, never the machine or the tools a change was made
  with.

## Commits

- Commit small and often: one logical step per commit.
- Write the message in English: an imperative subject of at most 72 characters, a blank line,
  and a body that explains what changed and why.
- A coding agent ends every commit message with exactly this trailer and nothing after it; a
  commit that a person writes needs no trailer:

  ```
  Co-Authored-By: Claude <noreply@anthropic.com>
  ```

- Never put any of the following into a commit message or a file: links to assistant sessions,
  session identifiers, names or versions of AI models, absolute paths of a local machine, e-mail
  addresses other than the one in the trailer and those under `users.noreply.github.com` (which
  GitHub gives to accounts and bots so that they name no mailbox), personal information, or
  remarks about how the code was produced. `scripts/check-hygiene.sh` searches the tracked
  files, the commit messages and the lines that every commit added for the mechanical part of
  this rule.
- Stage explicit paths rather than everything at once, and do not rewrite existing history.
