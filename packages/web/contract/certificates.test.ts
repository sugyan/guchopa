// @vitest-environment node
/*
 * Whole games on the built WebAssembly module, judged by the player. For
 * everything that the engine says it offers, a few puzzles are generated
 * and played to the end by following the hints, and at every step the
 * TypeScript side has its say:
 *
 * - `verifyStep` reads the reason of the step as a certificate on the board
 *   of the game, without any code of a solver;
 * - `hintFrames` turns the step into what the hint panel shows, and what a
 *   frame of a what-if says has to be true of the board that it shows;
 * - the game state of the player applies the step and compares the board
 *   with the solution.
 *
 * A failure here means that the Rust engine and the TypeScript player read
 * the engine contract differently. Nothing is expected of a particular
 * puzzle: what there is to play comes from `info()`, so the tests keep
 * their meaning when the generator changes.
 */
import {
  createGame,
  defaultMessages,
  findMistakes,
  gameReducer,
  handSymbols,
  hintFrames,
  MAX_SEED,
  toBoard,
  type Cell,
  type Difficulty,
  type Edge,
  type GameState,
  type GenerateRequest,
  type GenerateResult,
  type Hand,
  type HintFrame,
  type Implication,
  type Puzzle,
  type Step,
  type Technique,
} from "guchopa-player";
import { verifyImplication, verifyStep } from "guchopa-player/testing";
import { beforeAll, describe, expect, it } from "vitest";
import { chainLength, RATED } from "./chains.js";
import { answered } from "./fixture.js";
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { strays } from "./places.js";

/** How many puzzles are played for every size, style and difficulty. */
const PUZZLES = 4;
/** The largest board that is played here. */
const MAX_SIZE = 8;

const engine = loadEngine();
const info = engine.info();
const ladder = info.techniques.map(({ technique }) => technique);
/** The tiers that the ladder reaches, easiest first. */
const tiers = info.techniques.reduce<Difficulty[]>(
  (found, { difficulty }) => (found.includes(difficulty) ? found : [...found, difficulty]),
  [],
);

/** The seeds to try, in their order: the largest one, then the small ones. */
function seeds(count: number): string[] {
  return [MAX_SEED, ...Array.from({ length: count - 1 }, (_, index) => String(index))];
}

/**
 * Everything that `generate` offers for the two-hand game: with every
 * difficulty and without one.
 */
const kinds = info.games
  .filter(({ rules }) => rules.hands === 2)
  .flatMap(({ rules, sizes }) =>
    sizes
      .filter(({ size }) => size <= MAX_SIZE)
      .flatMap(({ size, styles }) =>
        styles.flatMap(({ style, difficulties }) =>
          [undefined, ...difficulties].map((difficulty) => ({
            name: `${size} by ${size}, ${style}, ${difficulty ?? "any difficulty"}`,
            request: (seed: string): GenerateRequest => ({
              rules,
              size,
              seed,
              style,
              ...(difficulty === undefined ? {} : { difficulty }),
            }),
          })),
        ),
      ),
  );

/** The puzzles of the first seeds that the engine has a puzzle for. */
function puzzlesOf(request: (seed: string) => GenerateRequest): GenerateResult[] {
  const found: GenerateResult[] = [];
  for (const seed of seeds(3 * PUZZLES)) {
    if (found.length === PUZZLES) break;
    try {
      found.push(engine.generate(request(seed)));
    } catch (thrown) {
      // A seed may have no puzzle of a difficulty; every other failure is one.
      expect(thrown).toMatchObject({ code: "target-not-reached" });
    }
  }
  expect(found, "the seeds with a puzzle").toHaveLength(PUZZLES);
  return found;
}

function cellsOf(size: number): Cell[] {
  return Array.from({ length: size * size }, (_, index) => ({
    row: Math.floor(index / size),
    col: index % size,
  }));
}

function handAt(grid: readonly (readonly (Hand | null)[])[], { row, col }: Cell): Hand | null {
  return grid[row]?.[col] ?? null;
}

function emptyCells(game: GameState): Cell[] {
  return cellsOf(game.puzzle.size).filter((cell) => handAt(game.cells, cell) === null);
}

/** The hand that a cell does not hold in the solution. */
function wrongHand(game: GameState, cell: Cell): Hand {
  return handAt(game.solution, cell) === 0 ? 1 : 0;
}

/**
 * The frames that tell the chain of a what-if. The moves of one round all
 * follow from the board before that round, so a move can fill a cell that a
 * later move of its round calls empty. Whatever a frame leaves out for
 * that, the reason of each move that it tells has to hold on the board that
 * it shows: the board of the game with the ghost hands, apart from the
 * cells that the frame fills itself. The hands of the earlier rounds are
 * always shown, and every move of the chain is told by one frame. A frame
 * says that a line cannot be completed exactly when the last hand of its
 * move fits no cell, and then it names what stops the hand in every one.
 */
function checkChainFrames(
  puzzle: Puzzle,
  game: GameState,
  chain: readonly Implication[],
  frames: readonly HintFrame[],
  where: string,
): void {
  const key = ({ row, col }: Cell) => `${row},${col}`;
  let told = 0;
  for (const [index, frame] of frames.entries()) {
    if (frame.kind !== "implication") continue;
    const at = `${where}, frame ${index + 1}`;
    const targets = new Set((frame.highlight.targets ?? []).map(key));
    // The board draws one hand per cell: the last one that is listed for it.
    const shown = new Map((frame.highlight.ghosts ?? []).map((ghost) => [key(ghost.cell), ghost]));
    const board = game.cells.map((row) => [...row]);
    for (const [place, { cell, hand }] of shown) {
      const row = board[cell.row];
      if (row !== undefined && !targets.has(place)) row[cell.col] = hand;
    }
    const moves = chain.filter(
      ({ action }) =>
        targets.has(key(action.cell)) && shown.get(key(action.cell))?.hand === action.hand,
    );
    expect(moves.length, at).toBeGreaterThan(0);
    expect(new Set(moves.map(({ round }) => round)).size, at).toBe(1);
    told += moves.length;
    for (const move of moves) {
      try {
        verifyImplication(puzzle, board, move);
      } catch (thrown) {
        const reason = thrown instanceof Error ? thrown.message : String(thrown);
        throw new Error(`${at}: ${reason}\n${JSON.stringify(move)}`, { cause: thrown });
      }
    }
    // A frame that calls a line beyond help speaks of every empty cell of
    // it, and has to show for each of them what stops the hand there.
    const listed = frame.pieces.flatMap((piece) => (piece.kind === "list" ? piece.items : []));
    const said = frame.pieces.some(
      (piece) => piece.kind === "text" && piece.text.includes("cannot be completed"),
    );
    for (const { reason } of moves) {
      const beyondHelp = reason.kind === "last-one" && reason.free.length === 0;
      expect(said, at).toBe(beyondHelp);
      if (beyondHelp) expect(listed, at).toHaveLength(reason.blocked.length);
    }
    // The argument of an = pair names both of its cells. Where the move
    // fills one of them, the frame outlines the pair, and it says what
    // becomes of the other cell unless a move of the chain fills that one.
    const [reason] = moves.map((move) => move.reason);
    const ends =
      reason?.kind === "equal-pair-capped" ||
      reason?.kind === "equal-pair-quota" ||
      reason?.kind === "last-pair"
        ? endsOf(reason.edge)
        : [];
    const open = ends.filter((cell) => !targets.has(key(cell)));
    if (ends.length > 0) {
      expect(frame.highlight.groups ?? [], at).toEqual(open.length > 0 ? [ends] : []);
    }
    const unfilled = open.filter(
      (cell) => !chain.some(({ action }) => key(action.cell) === key(cell)),
    );
    const remarked = frame.pieces.some(
      (piece) => piece.kind === "text" && piece.text.includes("the chain does not need it"),
    );
    expect(remarked, at).toBe(unfilled.length > 0);
    const before = chain.filter(({ round }) => round < (moves[0]?.round ?? 0));
    for (const { action } of before) {
      expect(shown.get(key(action.cell))?.hand, at).toBe(action.hand);
    }
  }
  expect(told, where).toBe(chain.length);
}

/** The two cells that a sign joins. */
function endsOf({ row, col, dir }: Edge): [Cell, Cell] {
  return [{ row, col }, dir === "right" ? { row, col: col + 1 } : { row: row + 1, col }];
}

/**
 * The groups that a frame outlines: each is a few empty cells side by side
 * in the line of the frame, and no cell belongs to two of them: two cells of
 * a pair, three in a row or the four of a block. The hands that the frame is
 * about to place lie outside, except in a move of a what-if that fills one
 * cell of an = pair: its argument is about both cells.
 */
function checkGroups(game: GameState, { kind, highlight }: HintFrame, at: string): void {
  const cells = (highlight.groups ?? []).flat();
  if (cells.length === 0) return;
  const [line] = highlight.lines ?? [];
  if (line === undefined) throw new Error(`${at}: there are groups and no line`);
  const place = (cell: Cell) => ("row" in line ? cell.col : cell.row);
  for (const group of highlight.groups ?? []) {
    expect([2, 3, 4], at).toContain(group.length);
    const [first] = group.map(place);
    expect(group.map(place), at).toEqual(group.map((_, index) => (first ?? 0) + index));
    for (const cell of group) {
      expect("row" in line ? cell.row === line.row : cell.col === line.col, at).toBe(true);
      expect(handAt(game.cells, cell), at).toBeNull();
    }
  }
  expect(new Set(cells.map(place)).size, at).toBe(cells.length);
  const targets = new Set((highlight.targets ?? []).map(place));
  for (const group of highlight.groups ?? []) {
    const filled = group.filter((cell) => targets.has(place(cell))).length;
    if (filled === 0) continue;
    const [first] = group;
    const dir = "row" in line ? "right" : "down";
    expect([kind, group.length, filled], at).toEqual(["implication", 2, 1]);
    expect(first && game.puzzle.signs[dir][first.row]?.[first.col], at).toBe("same");
  }
}

/** What a step shows in the hint panel, checked as far as it concerns the board. */
function checkFrames(puzzle: Puzzle, game: GameState, step: Step, where: string): void {
  const frames = hintFrames(step, {
    puzzle,
    cells: game.cells,
    symbols: handSymbols,
    messages: defaultMessages,
  });
  expect(frames.length, where).toBeGreaterThanOrEqual(2);
  expect(frames[0]?.kind, where).toBe("nudge");
  for (const [index, frame] of frames.entries()) {
    const at = `${where}, frame ${index + 1} (${frame.kind})`;
    expect(
      strays(puzzle.size, { highlight: frame.highlight, marks: frame.marks }, "frame"),
      at,
    ).toEqual([]);
    // An edge is shown by its sign, so an edge without one would show nothing.
    const edges = [...(frame.highlight.edges ?? []), ...(frame.marks?.edges ?? [])];
    for (const { row, col, dir } of edges) {
      expect(puzzle.signs[dir][row]?.[col], at).not.toBeNull();
    }
    checkGroups(game, frame, at);
    const texts = [
      frame.title,
      ...frame.pieces.flatMap((piece) => {
        switch (piece.kind) {
          case "list":
            return piece.items;
          case "completions":
          case "fits":
            return piece.rows.map((row) => row.label);
          case "units":
            return piece.units.flatMap(({ name, ways }) => [name, ...ways.map((way) => way.label)]);
          default:
            return [piece.text];
        }
      }),
    ];
    for (const text of texts) {
      expect(text, at).not.toBe("");
      expect(text, at).not.toMatch(/undefined|NaN|\[object/);
    }
  }
  // The last frame is the one that offers the step: it shows what the step places.
  expect(frames.at(-1)?.highlight.ghosts, where).toEqual(step.actions);
  if (step.reason.kind === "what-if") {
    checkChainFrames(puzzle, game, step.reason.chain, frames, where);
  }
}

/** One step of the engine on the board of a game, before it is applied. */
function checkStep(game: GameState, step: Step, where: string): void {
  const { puzzle, solution } = game;
  expect(strays(puzzle.size, step), where).toEqual([]);
  try {
    verifyStep(puzzle, game.cells, step);
  } catch (thrown) {
    const reason = thrown instanceof Error ? thrown.message : String(thrown);
    throw new Error(`${where}: ${reason}\n${JSON.stringify(step)}`, { cause: thrown });
  }
  expect(orderFlaws(step, ladder, puzzle.size), where).toEqual([]);

  // A step fills empty cells, each one once, with the hands of the solution.
  const filled = new Set<string>();
  for (const action of step.actions) {
    expect(action.kind, where).toBe("place");
    expect(handAt(game.cells, action.cell), where).toBeNull();
    expect(action.hand, where).toBe(handAt(solution, action.cell));
    filled.add(`${action.cell.row},${action.cell.col}`);
  }
  expect(filled.size, where).toBe(step.actions.length);
  checkFrames(puzzle, game, step, where);
}

/** The hint for a board with wrong entries names exactly those entries. */
function checkMistakes(game: GameState, wrong: readonly Cell[], where: string): void {
  const spoilt = wrong.reduce(
    (state, cell) => gameReducer(state, { type: "place", cell, hand: wrongHand(state, cell) }),
    game,
  );
  expect(findMistakes(spoilt), where).toEqual(wrong);
  expect(engine.hint(game.puzzle, toBoard(spoilt)), where).toStrictEqual({
    kind: "mistakes",
    cells: wrong,
  });
}

/**
 * Plays a game to the end by following the hints and returns the
 * techniques of its steps.
 */
function play(start: GameState, where: string): Technique[] {
  let game = start;
  const used: Technique[] = [];
  // Every step fills a cell, so there are no more steps than empty cells.
  for (let turns = emptyCells(start).length; turns >= 0; turns -= 1) {
    const hint = engine.hint(game.puzzle, toBoard(game));
    const at = `${where}, step ${used.length + 1}`;
    if (hint.kind === "solved") {
      expect(game.status, at).toBe("solved");
      expect(game.cells, at).toEqual(game.solution);
      return used;
    }
    if (hint.kind !== "step") throw new Error(`${at}: the hint is ${JSON.stringify(hint)}`);
    checkStep(game, hint.step, `${at} (${hint.step.technique})`);
    game = gameReducer(game, { type: "applyHint", actions: hint.step.actions });
    expect(findMistakes(game), at).toEqual([]);
    used.push(hint.step.technique);

    // A wrong entry in the middle of a game is found like one at its start.
    const [next] = emptyCells(game);
    if (used.length === 3 && next !== undefined) checkMistakes(game, [next], at);
  }
  throw new Error(`${where}: the hints do not come to an end`);
}

/** The tier of the hardest technique among the steps of a game. */
function hardest(used: readonly Technique[]): Difficulty | undefined {
  const reached = used.map((technique) =>
    tiers.indexOf(
      info.techniques.find((rung) => rung.technique === technique)?.difficulty ?? "easy",
    ),
  );
  return tiers[Math.max(...reached)];
}

/** How many entries of a grid are filled. */
function count(grid: readonly (readonly unknown[])[]): number {
  return grid.flat().filter((item) => item !== null).length;
}

describe("the ladder of the engine", () => {
  it("names every technique once, the cheaper tiers first", () => {
    expect(new Set(ladder).size).toBe(ladder.length);
    expect(ladder.length).toBeGreaterThan(0);
    const reached = info.techniques.map(({ difficulty }) => tiers.indexOf(difficulty));
    expect(reached).toEqual([...reached].sort((a, b) => a - b));
  });

  it("has a name and a description in the player for every technique", () => {
    const known = Object.keys(defaultMessages.hints.technique);
    expect(ladder.filter((technique) => !known.includes(technique))).toEqual([]);
  });

  it("reaches every difficulty that a puzzle is offered with", () => {
    const offered = info.games.flatMap(({ sizes }) =>
      sizes.flatMap(({ styles }) => styles.flatMap(({ difficulties }) => difficulties)),
    );
    expect(offered.filter((difficulty) => !tiers.includes(difficulty))).toEqual([]);
  });
});

describe("a puzzle that is made without a difficulty", () => {
  /** How many seeds are tried for every style. */
  const SEEDS = 400;

  it("can have a rating that cannot be asked for, and is solved by its hints like any other", () => {
    // `difficulties` lists what a request may name. Without a difficulty the
    // first attempt of a seed is the puzzle, whatever its rating: nothing may
    // take the rating for a member of the list. The search stays on the
    // smallest board, where a seed costs least.
    const found: { where: string; result: GenerateResult }[] = [];
    for (const { rules, sizes } of info.games.filter((game) => game.rules.hands === 2)) {
      const [smallest] = sizes.toSorted((a, b) => a.size - b.size);
      if (smallest === undefined) continue;
      const { size, styles } = smallest;
      for (const { style, difficulties } of styles) {
        if (difficulties.length === 0) continue;
        for (let seed = 0; seed < SEEDS; seed += 1) {
          const result = engine.generate({ rules, size, seed: String(seed), style });
          expect(tiers).toContain(result.difficulty);
          if (difficulties.includes(result.difficulty)) continue;
          found.push({ where: `${size} by ${size}, ${style}, seed ${seed}`, result });
          break;
        }
      }
    }
    expect(found.length, "styles with a rating outside their list").toBeGreaterThan(0);

    for (const { where, result } of found) {
      const used = play(createGame(result.puzzle, result.solution), where);
      expect(hardest(used), where).toBe(result.difficulty);
      // Asked for by name, the same rating is refused for this size and style.
      const { rules, size } = result.puzzle;
      const { seed, style, difficulty } = result;
      expect(() => engine.generate({ rules, size, seed, style, difficulty }), where).toThrow(
        expect.objectContaining({ code: "unsupported" }),
      );
    }
  });
});

describe("the hints of the contract file", () => {
  // The steps of the three-hand game are not looked at here.
  const steps = answered("hint").flatMap(([name, { params, result }]) =>
    result.kind === "step" && params.puzzle.rules.hands === 2
      ? [{ name, ...params, step: result.step }]
      : [],
  );

  /** The solution of a puzzle, as the hints of the engine reach it from the givens. */
  function solutionOf(puzzle: Puzzle): Hand[][] {
    const cells = puzzle.givens.map((row) => [...row]);
    for (let turns = puzzle.size ** 2; turns >= 0; turns -= 1) {
      const hint = engine.hint(puzzle, { cells });
      if (hint.kind !== "step") break;
      for (const { cell, hand } of hint.step.actions) {
        const row = cells[cell.row];
        if (row !== undefined) row[cell.col] = hand;
      }
    }
    expect(engine.hint(puzzle, { cells })).toEqual({ kind: "solved" });
    return cells.map((row) => row.map((hand) => hand ?? 0));
  }

  /** The game of a call: the puzzle with its solution and the entries of the board. */
  function gameOf(puzzle: Puzzle, cells: readonly (readonly (Hand | null)[])[]): GameState {
    return cellsOf(puzzle.size).reduce(
      (game, cell) => {
        const hand = handAt(cells, cell);
        return hand === null || handAt(puzzle.givens, cell) !== null
          ? game
          : gameReducer(game, { type: "place", cell, hand });
      },
      createGame(puzzle, solutionOf(puzzle)),
    );
  }

  it("have a step of every technique, and one chain that no rating follows", () => {
    expect(new Set(steps.map(({ step }) => step.technique))).toEqual(new Set(ladder));
    const beyond = steps.filter(({ step }) => chainLength(step) > RATED);
    expect(beyond.map(({ name, step }) => [name, step.technique])).toEqual([
      ["hint-what-if-beyond-the-limit-of-the-solver", "what-if-long"],
    ]);
  });

  it.each(steps)("$name is a certificate that the player can read and show", (call) => {
    const game = gameOf(call.puzzle, call.board.cells);
    expect(game.cells).toEqual(call.board.cells);
    checkStep(game, call.step, call.name);
  });

  it.each(steps.filter(({ step }) => chainLength(step) > RATED))(
    "$name: the game goes on to its end after a chain that is longer than rated",
    (call) => {
      const game = gameOf(call.puzzle, call.board.cells);
      const used = play(game, call.name);
      expect(used[0]).toBe("what-if-long");
      // Every deduction of the chain has a frame, which shows every cell that it fills.
      const { reason } = call.step;
      if (reason.kind !== "what-if") throw new Error("not a what-if");
      const frames = hintFrames(call.step, {
        puzzle: call.puzzle,
        cells: game.cells,
        symbols: handSymbols,
        messages: defaultMessages,
      });
      const told = frames.filter((frame) => frame.kind === "implication");
      expect(told).toHaveLength(chainLength(call.step));
      expect(told.flatMap((frame) => frame.highlight.targets ?? [])).toEqual(
        reason.chain.map(({ action }) => action.cell),
      );
      expect(told.at(-1)?.title).toBe(
        defaultMessages.hints.implicationTitle(told.length, told.length),
      );
    },
  );
});

describe("a game on the WebAssembly module", () => {
  it("is offered for a board of 8 cells a side or fewer", () => {
    expect(kinds.length).toBeGreaterThan(0);
  });

  describe.each(kinds)("$name", ({ request }) => {
    let results: GenerateResult[] = [];

    beforeAll(() => {
      results = puzzlesOf(request);
    });

    it("is the puzzle that was asked for", () => {
      for (const result of results) {
        const asked = request(result.seed);
        const { puzzle, stats } = result;
        expect(puzzle.rules).toEqual(asked.rules);
        expect(puzzle.size).toBe(asked.size);
        expect(result.style).toBe(asked.style);
        if (asked.difficulty !== undefined) expect(result.difficulty).toBe(asked.difficulty);
        expect(result.generatorVersion).toBe(info.generatorVersion);
        expect(stats.givens).toBe(count(puzzle.givens));
        expect(stats.signs).toBe(count(puzzle.signs.right) + count(puzzle.signs.down));
        expect(stats.attempts).toBeGreaterThanOrEqual(1);
        // The same request gives the same puzzle.
        expect(engine.generate(asked)).toStrictEqual(result);
      }
    });

    it("is solved by its hints, each one a certificate, with the difficulty of the rating", () => {
      for (const result of results) {
        const where = `seed ${result.seed}`;
        // The player refuses a solution that breaks a rule or a given.
        const game = createGame(result.puzzle, result.solution);
        const used = play(game, where);
        expect(used.length, where).toBeGreaterThan(0);
        expect(hardest(used), where).toBe(result.difficulty);
      }
    });

    it("is solved by its hints from a board with a part of the solution", () => {
      for (const [index, result] of results.entries()) {
        const start = createGame(result.puzzle, result.solution);
        // Every third empty cell, another third for every puzzle.
        const known = emptyCells(start).filter((_, at) => at % 3 === index % 3);
        const game = known.reduce(
          (state, cell) =>
            gameReducer(state, {
              type: "place",
              cell,
              hand: result.solution[cell.row]?.[cell.col] ?? 0,
            }),
          start,
        );
        play(game, `seed ${result.seed} with ${known.length} cells filled in`);
      }
    });

    it("answers a wrong entry with exactly its cell", () => {
      for (const result of results) {
        const where = `seed ${result.seed}`;
        const game = createGame(result.puzzle, result.solution);
        const empty = emptyCells(game);
        const [first, last] = [empty[0], empty.at(-1)];
        if (first === undefined || last === undefined) {
          throw new Error(`${where}: the puzzle has no empty cell`);
        }
        checkMistakes(game, [first], where);
        if (last === first) continue;
        checkMistakes(game, [last], where);
        checkMistakes(game, [first, last], where);
      }
    });
  });
});
