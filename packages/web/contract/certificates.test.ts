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
 * With three hands a step can also take a hand out of a cell, which the game
 * state writes into the note of the cell and sends along with the next
 * question. The hints of a game that is played by its hints alone are then
 * the same whether the player shows automatic candidates or not.
 *
 * A failure here means that the Rust engine and the TypeScript player read
 * the engine contract differently. Nothing is expected of a particular
 * puzzle: what there is to play comes from `info()`, so the tests keep
 * their meaning when the generator changes.
 */
import {
  type BoardState,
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
  type GameOptions,
  type GameState,
  type GenerateRequest,
  type GenerateResult,
  type Hand,
  type HintFrame,
  type Implication,
  type Puzzle,
  type Rules,
  type Step,
} from "guchopa-player";
import { deductionsOf, verifyImplication, verifyStep } from "guchopa-player/testing";
import { beforeAll, describe, expect, it } from "vitest";
import { chainLength, RATED } from "./chains.js";
import { answered } from "./fixture.js";
import { hardest, ladderOf, techniquesOf } from "./ladder.js";
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { strays } from "./places.js";

/** How many puzzles are played for every size, style and difficulty. */
const PUZZLES = 4;
/** The largest board that is played here. */
const MAX_SIZE = 9;

const engine = loadEngine();
const info = engine.info();

/** The difficulties, easiest first. */
const TIERS: readonly Difficulty[] = ["easy", "medium", "hard", "expert", "master"];

/** The tiers that the ladder of a game reaches, easiest first. */
function tiersOf(rules: Rules): Difficulty[] {
  return [...new Set(ladderOf(info, rules).map(({ difficulty }) => difficulty))];
}

/** The seeds to try, in their order: the largest one, then the small ones. */
function seeds(count: number): string[] {
  return [MAX_SEED, ...Array.from({ length: count - 1 }, (_, index) => String(index))];
}

/** Everything that `generate` offers in either game: with every difficulty and without one. */
const kinds = info.games.flatMap(({ rules, sizes }) =>
  sizes
    .filter(({ size }) => size <= MAX_SIZE)
    .flatMap(({ size, styles }) =>
      styles.flatMap(({ style, difficulties }) =>
        [undefined, ...difficulties].map((difficulty) => ({
          name: `${rules.hands} hands, ${size} by ${size}, ${style}, ${difficulty ?? "any difficulty"}`,
          rules,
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

/** A hand that a cell does not hold in the solution. */
function wrongHand(game: GameState, cell: Cell): Hand {
  return handAt(game.solution, cell) === 0 ? 1 : 0;
}

/** The place of a cell as a text, to look cells up by it. */
function key({ row, col }: Cell): string {
  return `${row},${col}`;
}

/** A copy of the cells of a board with further hands in it. */
function withHands(
  cells: readonly (readonly (Hand | null)[])[],
  hands: readonly { cell: Cell; hand: Hand }[],
): (Hand | null)[][] {
  const copy = cells.map((row) => [...row]);
  for (const { cell, hand } of hands) {
    const row = copy[cell.row];
    if (row !== undefined) row[cell.col] = hand;
  }
  return copy;
}

/**
 * The frames that tell the chain of a what-if with two hands. The moves of
 * one round all follow from the board before that round, so a move can fill a
 * cell that a later move of its round calls empty. Whatever a frame leaves out for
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
  let told = 0;
  for (const [index, frame] of frames.entries()) {
    if (frame.kind !== "implication") continue;
    const at = `${where}, frame ${index + 1}`;
    const targets = new Set((frame.highlight.targets ?? []).map(key));
    // The board draws one hand per cell: the last one that is listed for it.
    const shown = new Map((frame.highlight.ghosts ?? []).map((ghost) => [key(ghost.cell), ghost]));
    const board = withHands(
      game.cells,
      [...shown.values()].filter(({ cell }) => !targets.has(key(cell))),
    );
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

/**
 * The frames that tell the chain of a what-if with three hands. A deduction
 * can have several of them, which share the number in their title; the last
 * one shows its hands. Whatever these frames leave out of the hands of the
 * round, the reason of each of its moves has to hold on the board that they
 * show, with the notes of the game, and the assumed hand is always there.
 */
function checkThreeHandChainFrames(
  game: GameState,
  { cell, assumed, chain }: Extract<Step["reason"], { kind: "what-if" }>,
  frames: readonly HintFrame[],
  where: string,
): void {
  const { notes } = toBoard(game);
  const deductions = deductionsOf(chain);
  const telling = frames.filter(({ kind }) => kind === "implication");
  let told = 0;
  for (const [index, moves] of deductions.entries()) {
    const at = `${where}, deduction ${index + 1}`;
    const title = defaultMessages.hints.implicationTitle(index + 1, deductions.length);
    const own = telling.filter((frame) => frame.title === title);
    expect(own.length, at).toBeGreaterThan(0);
    told += own.length;
    for (const [place, { highlight }] of own.entries()) {
      const ghosts = highlight.ghosts ?? [];
      expect(new Set(ghosts.map((ghost) => key(ghost.cell))).size, at).toBe(ghosts.length);
      expect(ghosts, at).toContainEqual({ kind: "place", cell, hand: assumed });
      const shown = moves.filter(({ action }) =>
        ghosts.some((ghost) => key(ghost.cell) === key(action.cell) && ghost.hand === action.hand),
      );
      expect(shown, at).toHaveLength(place === own.length - 1 ? moves.length : 0);
      const filled = new Set(moves.map(({ action }) => key(action.cell)));
      const board = withHands(
        game.cells,
        ghosts.filter((ghost) => !filled.has(key(ghost.cell))),
      );
      for (const move of moves) {
        try {
          verifyImplication(game.puzzle, board, move, notes);
        } catch (thrown) {
          const reason = thrown instanceof Error ? thrown.message : String(thrown);
          throw new Error(`${at}: ${reason}\n${JSON.stringify(move)}`, { cause: thrown });
        }
      }
    }
  }
  expect(told, where).toBe(telling.length);
}

/** The two cells that a sign joins. */
function endsOf({ row, col, dir }: Edge): [Cell, Cell] {
  return [{ row, col }, dir === "right" ? { row, col: col + 1 } : { row: row + 1, col }];
}

/**
 * The groups that a frame outlines: each is a few empty cells side by side
 * in the line of the frame, and no cell belongs to two of them.
 *
 * With two hands they are the two cells of a pair, three in a row or the four
 * of a block, and the hands that the frame is about to place lie outside,
 * except in a move of a what-if that fills one cell of an = pair: its argument
 * is about both cells. With three hands they are the cells that signs join, as
 * many as there are in a row, or single cells next to such groups.
 */
function checkGroups(game: GameState, { kind, highlight }: HintFrame, at: string): void {
  const cells = (highlight.groups ?? []).flat();
  if (cells.length === 0) return;
  const [line] = highlight.lines ?? [];
  if (line === undefined) throw new Error(`${at}: there are groups and no line`);
  const place = (cell: Cell) => ("row" in line ? cell.col : cell.row);
  const { hands } = game.puzzle.rules;
  for (const group of highlight.groups ?? []) {
    if (hands === 2) expect([2, 3, 4], at).toContain(group.length);
    const [first] = group.map(place);
    expect(group.map(place), at).toEqual(group.map((_, index) => (first ?? 0) + index));
    for (const cell of group) {
      expect("row" in line ? cell.row === line.row : cell.col === line.col, at).toBe(true);
      expect(handAt(game.cells, cell), at).toBeNull();
    }
  }
  expect(new Set(cells.map(place)).size, at).toBe(cells.length);
  if (hands === 3) return;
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
  // The last frame is the one that offers the step: it shows what the step does.
  expect(frames.at(-1)?.highlight.ghosts, where).toEqual(step.actions);
  if (step.reason.kind !== "what-if") return;
  if (puzzle.rules.hands === 3) checkThreeHandChainFrames(game, step.reason, frames, where);
  else checkChainFrames(puzzle, game, step.reason.chain, frames, where);
}

/** One step of the engine on the board of a game, before it is applied. */
function checkStep(game: GameState, step: Step, where: string): void {
  const { puzzle, solution } = game;
  expect(strays(puzzle.size, step), where).toEqual([]);
  const { notes } = toBoard(game);
  try {
    verifyStep(puzzle, game.cells, step, notes);
  } catch (thrown) {
    const reason = thrown instanceof Error ? thrown.message : String(thrown);
    throw new Error(`${where}: ${reason}\n${JSON.stringify(step)}`, { cause: thrown });
  }
  expect(orderFlaws(step, puzzle, techniquesOf(info, puzzle.rules)), where).toEqual([]);

  // A step is about empty cells. It fills one with the hand of the solution
  // or, with three hands, takes another hand away, and says each thing once.
  // Something of it is new to a player who has seen the notes.
  const said = new Set<string>();
  let isNew = false;
  for (const { kind, cell, hand } of step.actions) {
    expect(handAt(game.cells, cell), where).toBeNull();
    if (kind === "place") {
      expect(hand, where).toBe(handAt(solution, cell));
      isNew = true;
      said.add(key(cell));
    } else {
      expect(puzzle.rules.hands, where).toBe(3);
      expect(hand, where).not.toBe(handAt(solution, cell));
      const note = notes?.[cell.row]?.[cell.col] ?? [];
      isNew ||= note.length === 0 || note.includes(hand);
      said.add(`${key(cell)} ${hand}`);
    }
  }
  expect(said.size, where).toBe(step.actions.length);
  expect(isNew, where).toBe(true);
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

/** Plays a game to the end by following the hints and returns its steps. */
function play(start: GameState, where: string): Step[] {
  let game = start;
  const used: Step[] = [];
  // Every step fills a cell or, with three hands, takes a hand from one, which
  // can lose two before it is filled.
  const most = emptyCells(start).length * (start.puzzle.rules.hands === 3 ? 3 : 1);
  for (let turns = most; turns >= 0; turns -= 1) {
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
    used.push(hint.step);

    // A wrong entry in the middle of a game is found like one at its start.
    const [next] = emptyCells(game);
    if (used.length === 3 && next !== undefined) checkMistakes(game, [next], at);
  }
  throw new Error(`${where}: the hints do not come to an end`);
}

/** The tier of the hardest step of a game. */
function tierOf({ rules }: Puzzle, steps: readonly Step[]): Difficulty | undefined {
  return hardest(
    info,
    rules,
    steps.map(({ technique }) => technique),
  );
}

/** How many entries of a grid are filled. */
function count(grid: readonly (readonly unknown[])[]): number {
  return grid.flat().filter((item) => item !== null).length;
}

describe.each(info.games)("the ladder of the game with $rules.hands hands", (game) => {
  const { rules, sizes } = game;
  const ladder = techniquesOf(info, rules);

  it("names every technique once, the cheaper tiers first", () => {
    expect(new Set(ladder).size).toBe(ladder.length);
    expect(ladder.length).toBeGreaterThan(0);
    const reached = ladderOf(info, rules).map(({ difficulty }) => TIERS.indexOf(difficulty));
    expect(reached).toEqual([...reached].sort((a, b) => a - b));
  });

  it("has a name and a description in the player for every technique", () => {
    const known = Object.keys(defaultMessages.hints.technique);
    expect(ladder.filter((technique) => !known.includes(technique))).toEqual([]);
  });

  it("reaches every difficulty that a puzzle is offered with", () => {
    const offered = sizes.flatMap(({ styles }) =>
      styles.flatMap(({ difficulties }) => difficulties),
    );
    expect(offered.filter((difficulty) => !tiersOf(rules).includes(difficulty))).toEqual([]);
  });

  it("stands next to what is offered for three hands, and at the top of the answer for two", () => {
    // An optional field that has nothing to say is left out.
    expect(Object.hasOwn(game, "techniques")).toBe(rules.hands === 3);
  });
});

describe("a puzzle that is made without a difficulty", () => {
  /** How many seeds are tried for every style, with two hands and with three. */
  const SEEDS = 400;
  const THREE_HAND_SEEDS = 100;

  it("can have a rating that cannot be asked for, and is solved by its hints like any other", () => {
    // `difficulties` lists what a request may name. Without a difficulty the
    // first attempt of a seed is the puzzle, whatever its rating: nothing may
    // take the rating for a member of the list. The search stays on the
    // smallest board, where a seed costs least.
    // Only the two-hand game has such puzzles.
    const found: { where: string; result: GenerateResult }[] = [];
    for (const { rules, sizes } of info.games.filter((game) => game.rules.hands === 2)) {
      const [smallest] = sizes.toSorted((a, b) => a.size - b.size);
      if (smallest === undefined) continue;
      const { size, styles } = smallest;
      for (const { style, difficulties } of styles) {
        if (difficulties.length === 0) continue;
        for (let seed = 0; seed < SEEDS; seed += 1) {
          const result = engine.generate({ rules, size, seed: String(seed), style });
          expect(tiersOf(rules)).toContain(result.difficulty);
          if (difficulties.includes(result.difficulty)) continue;
          found.push({ where: `${size} by ${size}, ${style}, seed ${seed}`, result });
          break;
        }
      }
    }
    expect(found.length, "styles with a rating outside their list").toBeGreaterThan(0);

    for (const { where, result } of found) {
      const used = play(createGame(result.puzzle, result.solution), where);
      expect(tierOf(result.puzzle, used), where).toBe(result.difficulty);
      // Asked for by name, the same rating is refused for this size and style.
      const { rules, size } = result.puzzle;
      const { seed, style, difficulty } = result;
      expect(() => engine.generate({ rules, size, seed, style, difficulty }), where).toThrow(
        expect.objectContaining({ code: "unsupported" }),
      );
    }
  });

  it("is never harder than the last difficulty of its list in the game with three hands", () => {
    for (const { rules, sizes } of info.games.filter((game) => game.rules.hands === 3)) {
      const [smallest] = sizes.toSorted((a, b) => a.size - b.size);
      if (smallest === undefined) throw new Error("the game has no size");
      const { size, styles } = smallest;
      for (const { style, difficulties } of styles) {
        const last = Math.max(...difficulties.map((difficulty) => TIERS.indexOf(difficulty)));
        for (let seed = 0; seed < THREE_HAND_SEEDS; seed += 1) {
          const { difficulty } = engine.generate({ rules, size, seed: String(seed), style });
          expect(TIERS.indexOf(difficulty), `${style}, seed ${seed}`).toBeLessThanOrEqual(last);
        }
      }
    }
  }, 30_000);
});

describe("the hints of the contract file", () => {
  const steps = answered("hint").flatMap(([name, { params, result }]) =>
    result.kind === "step" ? [{ name, ...params, step: result.step }] : [],
  );

  /** The game of a call: the puzzle with its solution, and the entries and the notes of the board. */
  function gameOf(puzzle: Puzzle, { cells, notes }: BoardState): GameState {
    const game = cellsOf(puzzle.size).reduce(
      (state, cell) => {
        const hand = handAt(cells, cell);
        return hand === null || handAt(puzzle.givens, cell) !== null
          ? state
          : gameReducer(state, { type: "place", cell, hand });
      },
      createGame(puzzle, engine.solve(puzzle)),
    );
    if (notes === undefined) return game;
    const mask = (hands: readonly Hand[]) =>
      hands.reduce<number>((sum, hand) => sum | (1 << hand), 0);
    return { ...game, notes: notes.map((row) => row.map(mask)) };
  }

  it.each(info.games)("have a step of every technique with $rules.hands hands", ({ rules }) => {
    const own = steps.filter(({ puzzle }) => puzzle.rules.hands === rules.hands);
    expect(new Set(own.map(({ step }) => step.technique))).toEqual(
      new Set(techniquesOf(info, rules)),
    );
  });

  it("have one what-if in each game that is longer than any that a rating follows", () => {
    const beyond = steps.filter(({ step }) => chainLength(step) > RATED);
    expect(beyond.map(({ name, step }) => [name, step.technique])).toEqual([
      ["hint-what-if-beyond-the-limit-of-the-solver", "what-if-long"],
      ["hint-three-hands-what-if-beyond-the-limit-of-the-solver", "what-if-long"],
    ]);
  });

  it.each(steps)("$name is a certificate that the player can read and show", (call) => {
    const game = gameOf(call.puzzle, call.board);
    expect(game.cells).toEqual(call.board.cells);
    // The player sends the notes of the empty cells in the three-hand game, and no others.
    const { notes = [] } = toBoard(game);
    for (const { row, col } of call.puzzle.rules.hands === 3 ? emptyCells(game) : []) {
      expect(notes[row]?.[col]).toEqual(call.board.notes?.[row]?.[col] ?? []);
    }
    checkStep(game, call.step, call.name);
  });

  it.each(steps.filter(({ step }) => chainLength(step) > RATED))(
    "$name: the game goes on to its end after a chain that is longer than rated",
    (call) => {
      const game = gameOf(call.puzzle, call.board);
      const used = play(game, call.name);
      expect(used[0]?.technique).toBe("what-if-long");
      const { reason } = call.step;
      if (reason.kind !== "what-if") throw new Error("not a what-if");
      const frames = hintFrames(call.step, {
        puzzle: call.puzzle,
        cells: game.cells,
        symbols: handSymbols,
        messages: defaultMessages,
      });
      const told = frames.filter((frame) => frame.kind === "implication");
      const { length } = deductionsOf(reason.chain);
      expect(told.at(-1)?.title).toBe(defaultMessages.hints.implicationTitle(length, length));
      if (call.puzzle.rules.hands === 3) return;
      // With two hands every deduction of the chain has a frame, which shows
      // every cell that it fills.
      expect(told).toHaveLength(length);
      expect(told.flatMap((frame) => frame.highlight.targets ?? [])).toEqual(
        reason.chain.map(({ action }) => action.cell),
      );
    },
  );
});

describe("a game on the WebAssembly module", () => {
  it("is offered for both games on boards that are played here", () => {
    expect(new Set(kinds.map(({ rules }) => rules.hands))).toEqual(new Set([2, 3]));
  });

  describe.each(kinds)("$name", ({ rules, request }) => {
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
        expect(tierOf(result.puzzle, used), where).toBe(result.difficulty);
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

    // The two-hand game has no candidates.
    if (rules.hands === 3) {
      it("has the same hints with automatic candidates", () => {
        for (const { puzzle, solution, seed } of results) {
          const hints = (options: GameOptions) => {
            const steps: Step[] = [];
            let game = createGame(puzzle, solution, options);
            for (;;) {
              const hint = engine.hint(puzzle, toBoard(game));
              if (hint.kind !== "step") {
                expect(hint, `seed ${seed}`).toEqual({ kind: "solved" });
                return steps;
              }
              steps.push(hint.step);
              game = gameReducer(game, { type: "applyHint", actions: hint.step.actions });
            }
          };
          expect(hints({ autoCandidates: true }), `seed ${seed}`).toStrictEqual(hints({}));
        }
      });
    }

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
