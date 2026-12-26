import { describe, expect, test } from "vitest";
import { deductionsOf } from "../engine/deductions.js";
import type { Action, Cell, Excluded, Exclusion, Reason, Step } from "../engine/types.js";
import { defaultMessages, type HintExclusion, type Messages } from "../messages.js";
import { cellKey, handAt } from "../state/geometry.js";
import { createGame, gameReducer } from "../state/reducer.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { falseClaims, sentencesOf, shownBoard } from "../testing/claims.js";
import { allFixtures } from "../testing/fixtures.js";
import { reordered } from "../testing/reorder.js";
import { sampleSteps, type SampleStep } from "../testing/steps.js";
import { threeHandSampleSteps } from "../testing/three-hand-samples.js";
import { verifyImplication } from "../testing/verify-step.js";
import type { HintFrame, HintPiece } from "./frame.js";
import { hintFrames } from "./frames.js";

const samples: readonly SampleStep[] = Object.values(threeHandSampleSteps);
const whatIfs = samples.filter(({ step }) => step.reason.kind === "what-if");
const simple = samples.filter((sample) => !whatIfs.includes(sample));
const games = allFixtures.filter(({ puzzle }) => puzzle.rules.hands === 3);

const at = (row: number, col: number): Cell => ({ row, col });

function framesOf(
  { fixture, cells, step }: SampleStep,
  other: { step?: Step; messages?: Messages; symbols?: SymbolSet } = {},
): HintFrame[] {
  return hintFrames(other.step ?? step, {
    puzzle: fixture.puzzle,
    cells,
    symbols: other.symbols ?? handSymbols,
    messages: other.messages ?? defaultMessages,
  });
}

function defined<T>(value: T | undefined): T {
  if (value === undefined) throw new Error("nothing there");
  return value;
}

type ReasonOf<Kind extends Reason["kind"]> = Extract<Reason, { kind: Kind }>;

function reasonOf<Kind extends Reason["kind"]>({ step }: SampleStep, kind: Kind): ReasonOf<Kind> {
  if (step.reason.kind !== kind) throw new Error(`the step is no ${kind}`);
  return step.reason as ReasonOf<Kind>;
}

/** The board of a fixture game before its first step with such a reason, and the frames of that step. */
function playedTo(
  name: string,
  wanted: (reason: Reason) => boolean,
): { cells: SampleStep["cells"]; frames: HintFrame[] } {
  const { puzzle, solution, steps = [] } = defined(games.find((game) => game.name === name));
  const index = steps.findIndex(({ reason }) => wanted(reason));
  const { cells } = steps
    .slice(0, index)
    .reduce(
      (state, { actions }) => gameReducer(state, { type: "applyHint", actions }),
      createGame(puzzle, solution),
    );
  const context = { puzzle, cells, symbols: handSymbols, messages: defaultMessages };
  return { cells, frames: hintFrames(defined(steps[index]), context) };
}

/** The hands that a frame draws in a cell, those crossed out with an x: "0 1x". */
function drawn(frame: HintFrame, cell: Cell): string {
  const found = frame.highlight.candidates?.find((item) => cellKey(item.cell) === cellKey(cell));
  return [
    ...(found?.hands ?? []).map((hand) => `${hand}`),
    ...(found?.struck ?? []).map((hand) => `${hand}x`),
  ]
    .sort()
    .join(" ");
}

/** Whether an exclusion looks through a sign. */
function isFar({ why }: Excluded): boolean {
  return ["pair-quota", "pair-capped", "linked"].includes(why.kind);
}

/** The exclusions that a reason or a contradiction lists. */
function excludedOf(
  value: Reason | Extract<ReasonOf<"what-if">["contradiction"], { kind: string }>,
): Excluded[] {
  switch (value.kind) {
    case "last-hand":
    case "line-fit":
    case "no-hand":
      return value.excluded;
    case "last-place":
    case "no-place":
      return value.blocked;
    case "line-count":
    case "hand-fit":
      return value.units.flatMap(({ states }) =>
        states.flatMap((state) => (state.status === "dead" ? [state.dead] : [])),
      );
    default:
      return [];
  }
}

/** Messages that write down every exclusion that they are asked to tell. */
function listening(): { messages: Messages; told: HintExclusion[] } {
  const told: HintExclusion[] = [];
  const { hints } = defaultMessages;
  const { threeHands: plain } = hints;
  const threeHands = {
    ...plain,
    excluded: (parts: HintExclusion) => {
      told.push(parts);
      return `#${told.length} ${plain.excluded(parts)}`;
    },
    excludedAlong: (parts: HintExclusion) => {
      told.push(parts);
      const [lead, ...others] = plain.excludedAlong(parts);
      return [`#${told.length} ${String(lead)}`, ...others];
    },
  };
  return { messages: { ...defaultMessages, hints: { ...hints, threeHands } }, told };
}

describe("every hint of the three-hand game", () => {
  test.each(samples)("$name starts with a nudge that keeps the answer back", (sample) => {
    const [nudge] = framesOf(sample);
    const { kind, title, pieces, highlight } = defined(nudge);
    const { name, description } = defaultMessages.hints.technique[sample.step.technique];
    expect(kind).toBe("nudge");
    expect(title).toBe(name);
    expect(pieces.map((piece) => piece.kind)).toEqual(["text", "text"]);
    expect(sentencesOf(defined(nudge))[0]).toBe(description);
    // It names a hand only where that is the question: how many places a line
    // has left for it, or how often it is to be counted.
    const hands =
      sentencesOf(defined(nudge))
        .join(" ")
        .match(/rock|paper|scissors/g) ?? [];
    const { reason } = sample.step;
    const asked = ["last-place", "line-count", "hand-fit"].includes(reason.kind) ? 1 : 0;
    expect(hands).toHaveLength(asked);
    expect(Object.keys(highlight).sort()).toEqual(
      reason.kind === "what-if"
        ? ["assumed", "cells"]
        : [reason.kind === "last-hand" ? "cells" : "lines"],
    );
  });

  test.each(samples)("$name ends with what the step does", (sample) => {
    const last = defined(framesOf(sample).at(-1));
    expect(last.highlight.ghosts).toEqual(sample.step.actions);
    expect(last.highlight.targets).toEqual(sample.step.actions.map(({ cell }) => cell));
    expect(last.pieces.at(-1)?.kind).toBe("conclusion");
    // No candidates hide the preview of a hand that is placed.
    for (const { kind, cell } of sample.step.actions) {
      if (kind === "place") expect(drawn(last, cell)).toBe("");
    }
  });

  test.each(samples)("$name is told in whole sentences, without a gap", (sample) => {
    for (const frame of framesOf(sample)) {
      expect(frame.title).not.toBe("");
      expect(frame.pieces.length).toBeGreaterThan(0);
      for (const text of sentencesOf(frame)) {
        expect(text).toMatch(/[.:?,]$/);
        expect(text).not.toMatch(/undefined|NaN|\bnull\b/);
      }
    }
  });

  test.each(samples)(
    "$name says the same in every order of its lists, and changes none",
    (sample) => {
      const before = structuredClone(sample.step);
      const said = (frames: HintFrame[]) => frames.map(({ title, pieces }) => ({ title, pieces }));
      expect(said(framesOf(sample, { step: reordered(sample.step) }))).toEqual(
        said(framesOf(sample)),
      );
      expect(sample.step).toEqual(before);
    },
  );

  test.each(samples)("$name names nothing twice in a list of a highlight", (sample) => {
    for (const { title, highlight } of framesOf(sample)) {
      for (const [list, entries] of Object.entries(highlight)) {
        if (!Array.isArray(entries)) continue;
        const keys = entries.map((entry) => JSON.stringify(entry));
        expect(new Set(keys).size, `${title}, ${list}`).toBe(keys.length);
      }
    }
  });
});

describe("what a frame says is true of the board that it is shown with", () => {
  test.each(samples)("$name", (sample) => {
    let read = 0;
    for (const frame of framesOf(sample)) {
      const claims = falseClaims(sample.fixture.puzzle, sample.cells, frame);
      expect(claims.wrong, frame.title).toEqual([]);
      read += claims.read;
    }
    expect(read).toBeGreaterThan(0);
  });

  test.each(games)("the whole game of $name", ({ puzzle, solution, steps = [] }) => {
    let game = createGame(puzzle, solution);
    for (const step of steps) {
      const { cells } = game;
      const context = { puzzle, cells, symbols: handSymbols, messages: defaultMessages };
      for (const frame of hintFrames(step, context)) {
        expect(falseClaims(puzzle, cells, frame).wrong, frame.title).toEqual([]);
      }
      game = gameReducer(game, { type: "applyHint", actions: step.actions });
    }
    expect(game.status).toBe("solved");
  });

  test("the check notices a board that a frame does not fit", () => {
    const sample = threeHandSampleSteps.threeLastHand;
    const frame = defined(framesOf(sample)[1]);
    const { puzzle } = sample.fixture;
    // Column 6 has lost one of its two rocks.
    const cells = sample.cells.map((row, r) =>
      row.map((hand, c) => (r === 1 && c === 5 ? null : hand)),
    );
    expect(falseClaims(puzzle, cells, frame).wrong).toEqual([
      "Not rock: column 6 already holds rock in 2 cells, as many as a column may hold.",
    ]);
    const unmarked = { ...frame, highlight: { ...frame.highlight, cells: [] } };
    expect(falseClaims(puzzle, sample.cells, unmarked).wrong).toHaveLength(2);
    const unstruck = { ...frame, highlight: { ...frame.highlight, candidates: [] } };
    expect(falseClaims(puzzle, sample.cells, unstruck).wrong).toHaveLength(2);
  });

  test("the check notices a sentence that is not true", () => {
    /** What the check says of a frame in whose texts one part is replaced. */
    const misread = (sample: SampleStep, index: number, part: string, other: string) => {
      const frame = defined(framesOf(sample).at(index));
      const said = JSON.stringify(frame.pieces);
      expect(said).toContain(part);
      const pieces = JSON.parse(said.replace(part, other)) as HintPiece[];
      return falseClaims(sample.fixture.puzzle, sample.cells, { ...frame, pieces }).wrong;
    };
    const { threeLinkedLastHand, threeLineCountMany } = threeHandSampleSteps;
    const beside = (part: string, other: string) => misread(threeLinkedLastHand, 2, part, other);
    expect(beside("scissors: if", "scissors: if")).toEqual([]);
    expect(beside("the cell below", "the cell above")).not.toEqual([]);
    expect(beside("have to beat it and be rock", "have to lose to it and be paper")).toHaveLength(
      1,
    );
    expect(beside("be rock.", "be scissors.")).toHaveLength(1);
    expect(misread(threeLineCountMany, 3, "column 3 cannot be", "column 1 cannot be")).not.toEqual(
      [],
    );
    const counted = (part: string, other: string) => misread(threeLineCountMany, -2, part, other);
    expect(counted("brings 1", "brings 1")).toEqual([]);
    expect(counted("brings 1", "brings 2")).not.toEqual([]);
    expect(counted("at least 1. That makes 2", "at least 2. That makes 3")).toHaveLength(1);
    expect(counted("at least 1", "at most 1")).toHaveLength(1);
    expect(counted("Paper in column 1", "Rock in column 1")).toHaveLength(1);
    const joined = (part: string, other: string) => misread(threeLineCountMany, 1, part, other);
    expect(joined("columns 3 and 4", "columns 2 and 3")).toHaveLength(1);
    expect(joined("An empty cell without such a sign is a group of its own. ", "")).toHaveLength(1);
    const { threeHandFitThree, threeLineFitBoth } = threeHandSampleSteps;
    const fitted = (part: string, other: string) => misread(threeHandFitThree, -2, part, other);
    expect(fitted("only 3 ways", "only 3 ways")).toEqual([]);
    expect(fitted("only 3 ways", "only 2 ways")).not.toEqual([]);
    expect(fitted("rock in row 9.", "rock in row 3.")).toHaveLength(1);
    const completed = (part: string, other: string) => misread(threeLineFitBoth, -1, part, other);
    expect(completed("in 3 ways", "in 2 ways")).toHaveLength(1);
    expect(completed("cell in row 4. A", "cells in rows 1 and 4. A")).not.toEqual([]);
  });

  test.each(simple)("$name crosses out no hand that the cell holds in the solution", (sample) => {
    for (const { highlight } of framesOf(sample)) {
      for (const { cell, struck = [] } of highlight.candidates ?? []) {
        expect(struck).not.toContain(handAt(sample.fixture.solution, cell));
        expect(handAt(sample.cells, cell)).toBeNull();
      }
    }
  });
});

describe("exclusions", () => {
  test.each(simple)("$name: each is told once, at most one through a sign in a frame", (sample) => {
    const { messages, told } = listening();
    const frames = framesOf(sample, { messages });
    const listed = excludedOf(sample.step.reason);
    // The exclusions of every frame, by the numbers that the messages gave them.
    const perFrame = frames.map((frame) =>
      sentencesOf(frame).flatMap((text) => {
        const number = /^#(\d+) /.exec(text)?.[1];
        return number === undefined ? [] : [defined(told[Number(number) - 1])];
      }),
    );
    const isFarTold = ({ links, bar }: HintExclusion) =>
      links.length > 0 || bar.kind === "pair-quota" || bar.kind === "pair-capped";
    for (const items of perFrame) {
      const far = items.filter(isFarTold);
      expect(far.length).toBeLessThanOrEqual(1);
      // One that looks through a sign has its frame to itself.
      if (far.length > 0) expect(items).toHaveLength(1);
    }
    expect(perFrame.filter((items) => items.length > 0 && !items.some(isFarTold)).length).toBe(
      listed.some((item) => !isFar(item)) ? 1 : 0,
    );
    const hands = perFrame
      .flat()
      .flatMap(({ cells, hand }) => cells.map((cell) => `${cellKey(cell)} ${hand}`));
    const wanted = listed.map(
      ({ cell, hand }) => `${cellKey(cell)} ${handSymbols.hands[hand].label}`,
    );
    expect(new Set(hands).size).toBe(hands.length);
    expect(wanted).toEqual(expect.arrayContaining(hands));
    // A line-fit tells an exclusion on the way of another one together with it.
    if (sample.step.reason.kind !== "line-fit") expect(hands).toHaveLength(wanted.length);
  });

  test("a hand of the cell itself is told by what stops it there", () => {
    const [, reasons, end] = framesOf(threeHandSampleSteps.threeLastHand);
    expect(defined(reasons).pieces).toEqual([
      { kind: "text", text: "What is left for the cell in row 6, column 6?" },
      {
        kind: "list",
        items: [
          "Not rock: column 6 already holds rock in 2 cells, as many as a column may hold.",
          "Not scissors: row 6 already holds scissors in 2 cells, as many as a row may hold.",
        ],
      },
    ]);
    expect(defined(reasons).highlight).toEqual({
      lines: [{ col: 5 }, { row: 5 }],
      cells: [at(5, 5), at(0, 5), at(1, 5), at(5, 2), at(5, 4)],
      targets: [at(5, 5)],
      candidates: [{ cell: at(5, 5), hands: [1], struck: [0, 2] }],
    });
    expect(sentencesOf(defined(end))).toEqual([
      "Rock and scissors are out, and one hand is left.",
      "So the cell in row 6, column 6 must be paper.",
    ]);
  });

  test("three in a row, a × sign and a hand that was struck out before have words of their own", () => {
    const { threeLastHandTriple, threeLastHandDiffer, threeLastHandNoted } = threeHandSampleSteps;
    expect(sentencesOf(defined(framesOf(threeLastHandTriple)[1]))).toContain(
      "Not rock: with the cells in columns 2 and 3 of row 2 that would be rock three times in a row.",
    );
    const cross = defined(framesOf(threeLastHandDiffer)[1]);
    expect(sentencesOf(cross)).toContain(
      "Not scissors: the cell on its right holds scissors, and the ×\u00a0sign between them " +
        "wants different hands.",
    );
    expect(cross.highlight.edges).toEqual([{ row: 2, col: 1, dir: "right" }]);
    const noted = defined(framesOf(threeLastHandNoted)[1]);
    expect(sentencesOf(noted)).toContain("Not scissors: it has been struck out there before.");
    expect(drawn(noted, at(0, 3))).toBe("0x 1 2x");
  });

  test("a hand that a sign rules out is followed to the cell behind it", () => {
    const [, near, far] = framesOf(threeHandSampleSteps.threeLinkedLastHand);
    expect(sentencesOf(defined(near))).toEqual([
      "What is left for the cell in row 2, column 6?",
      "Not paper: row 2 already holds paper in 2 cells, as many as a row may hold.",
    ]);
    expect(sentencesOf(defined(far))).toEqual([
      "Not scissors: if it were, the cell below would have to beat it and be rock. But row 3 " +
        "already holds rock in 2 cells, as many as a row may hold.",
    ]);
    // The hand of the other cell is out as well, and what the frame before found stays.
    expect(drawn(defined(far), at(1, 5))).toBe("0 1x 2x");
    expect(drawn(defined(far), at(2, 5))).toBe("0x");
    expect(defined(far).highlight.edges).toEqual([{ row: 1, col: 5, dir: "down" }]);
  });

  test("an = pair needs room for two, and no equal hand beside it", () => {
    const [, full] = framesOf(threeHandSampleSteps.threeLinkedLastHandPair);
    expect(sentencesOf(defined(full))[1]).toBe(
      "Not paper: if it were, the cell below would be paper as well (=\u00a0sign), and column 6 " +
        "has room for only one more paper.",
    );
    expect(drawn(defined(full), at(2, 5))).toBe("1x");
    const [, , capped] = framesOf(threeHandSampleSteps.threeLinkedLastHandCapped);
    expect(sentencesOf(defined(capped))).toEqual([
      "Not paper: if it were, the cell below would be paper as well (=\u00a0sign), and with the " +
        "cell in row 6 of column 5 that would be three in a row.",
    ]);
    expect(defined(capped).highlight.cells).toContainEqual(at(5, 4));
  });

  test("a longer chain of signs is a list from the cell outward", () => {
    const frame = defined(framesOf(threeHandSampleSteps.threeChainedLastHandFar)[2]);
    expect(frame.pieces).toEqual([
      { kind: "text", text: "Not paper. Suppose it were paper there, and follow the signs:" },
      {
        kind: "list",
        items: [
          "row 4, column 6 would be scissors, to beat paper,",
          "row 5, column 6 would be paper, to lose to scissors,",
          "row 5, column 7 would be scissors, to beat paper,",
          "row 6, column 7 would be paper, to lose to scissors,",
          "row 6, column 8 would be scissors, to beat paper,",
        ],
      },
      {
        kind: "text",
        text:
          "but row 7, column 8 would be scissors as well (=\u00a0sign), and column 8 has room for " +
          "only one more scissors.",
      },
    ]);
    // Every hand on the way is out in its cell, and every sign on it is marked.
    expect(frame.highlight.edges).toHaveLength(6);
    const way = ["3,5 2", "4,5 1", "4,6 2", "5,6 1", "5,7 2", "6,7 2"];
    const struck = (frame.highlight.candidates ?? []).flatMap(({ cell, struck: out = [] }) =>
      out.map((hand) => `${cellKey(cell)} ${hand}`),
    );
    expect(struck).toEqual(expect.arrayContaining(way));
  });

  test("the last hand of a chain can be one that was struck out before", () => {
    const frame = defined(framesOf(threeHandSampleSteps.threeChainedLastHandNoted)[2]);
    expect(sentencesOf(frame).at(-1)).toBe("but paper has been struck out there before.");
  });
});

describe("a sign with three hands", () => {
  test("says which side is open and which hand beats which", () => {
    const { threeSignWins, threeSignLoses, threeSignSame } = threeHandSampleSteps;
    expect(sentencesOf(defined(framesOf(threeSignWins)[1]))).toEqual([
      "In row 1, the sign between columns 4 and 5 is open towards column 4: that cell wins. " +
        "The cell in column 5 holds paper, and scissors beats paper.",
      "So the cell in column 4 must be scissors.",
    ]);
    expect(sentencesOf(defined(framesOf(threeSignLoses)[1]))).toEqual([
      "In column 4, the sign between rows 1 and 2 is open towards row 1: that cell wins. " +
        "The cell in row 1 holds scissors, and scissors beats paper.",
      "So the cell in row 2 must be paper.",
    ]);
    expect(sentencesOf(defined(framesOf(threeSignSame)[1]))[0]).toBe(
      "In column 1, an =\u00a0sign joins the cells in rows 5 and 6: they hold the same hand. " +
        "The cell in row 6 holds paper.",
    );
  });
});

describe("last places", () => {
  test("ask for the missing hands, rule cells out and show what is left", () => {
    const [nudge, blocked, end] = framesOf(threeHandSampleSteps.threeLastPlace);
    expect(sentencesOf(defined(nudge))[1]).toBe(
      "Row 3 needs rock in 2 more cells. Where can they go?",
    );
    expect(sentencesOf(defined(blocked))).toEqual([
      "Row 3 holds no rock yet and needs it in 2 cells.",
      "Not in column 4: column 4 already holds rock in 2 cells, as many as a column may hold.",
      "Not in column 6: column 6 already holds rock in 2 cells, as many as a column may hold.",
    ]);
    expect([0, 2, 3, 5].map((col) => drawn(defined(blocked), at(2, col)))).toEqual([
      "0",
      "0",
      "0x",
      "0x",
    ]);
    expect(sentencesOf(defined(end))).toEqual([
      "Only the cells in columns 1 and 3 are left for rock, as many as the row needs.",
      "So the cells in columns 1 and 3 must be rock.",
    ]);
  });

  test("tell each cell behind a sign in a frame of its own", () => {
    const frames = framesOf(threeHandSampleSteps.threeLinkedLastPlaceMany);
    expect(frames.map((frame) => sentencesOf(frame).at(-1))).toEqual([
      "Column 4 needs scissors in 1 more cell. Where can it go?",
      "Not in row 4: it has been struck out there before.",
      ...[
        ["row 2", "below"],
        ["row 3", "above"],
        ["row 5", "above"],
      ].map(
        ([row, side]) =>
          `Not in ${row}: if that cell were scissors, the cell ${side} would be scissors as well ` +
          `(=\u00a0sign), and column 4 has room for only one more scissors.`,
      ),
      "So the cell in row 6 must be scissors.",
    ]);
    // Cell after cell is crossed out.
    const outs = frames.map(
      ({ highlight }) => highlight.candidates?.filter(({ struck }) => struck?.length).length ?? 0,
    );
    expect(outs).toEqual([0, 1, 3, 3, 4, 4]);
  });
});

describe("the groups of a line", () => {
  const { threeLineCountMany, threeLineCountPlaces, threeHandFit, threeHandFitUnits } =
    threeHandSampleSteps;

  /** The ways of a piece in short: "02:1 refuted". */
  function waysOf(frame: HintFrame): string[][] {
    const piece = frame.pieces.find(
      (item): item is Extract<HintPiece, { kind: "units" }> => item.kind === "units",
    );
    return (piece?.units ?? []).map(({ ways }) =>
      ways.map(({ hands, count, status }) => `${hands.join("")}:${count} ${status}`),
    );
  }

  test("are outlined and listed with their ways and counts before anything is ruled out", () => {
    const intro = defined(framesOf(threeLineCountMany)[1]);
    expect(sentencesOf(intro)).toEqual([
      "Row 1 holds paper in 2 cells and needs it in 1 more.",
      "Signs join the empty cells in columns 3 and 4, and in columns 6 and 7: there, one hand " +
        "decides the others of its group. An empty cell without such a sign is a group of its own. " +
        "Every group can be filled in three ways, one for each hand of its first cell. The number " +
        "behind a way counts its paper.",
    ]);
    expect(waysOf(intro)).toEqual([
      ["0:0 possible", "1:1 possible", "2:0 possible"],
      ["0:0 possible", "1:1 possible", "2:0 possible"],
      ["02:0 possible", "10:1 possible", "21:1 possible"],
      ["01:1 possible", "12:1 possible", "20:0 possible"],
      ["0:0 possible", "1:1 possible", "2:0 possible"],
    ]);
    expect(intro.highlight.groups).toEqual(
      reasonOf(threeLineCountMany, "line-count").units.map(({ cells }) => cells),
    );
    expect(intro.highlight.edges).toEqual([
      { row: 0, col: 2, dir: "right" },
      { row: 0, col: 5, dir: "right" },
    ]);
  });

  test("lose the ways that are out from the start, whole ways with the hand of one cell", () => {
    const frames = framesOf(threeLineCountMany);
    expect(sentencesOf(defined(frames[2]))[0]).toBe("Some of these ways are out from the start:");
    const far = defined(frames[3]);
    expect(sentencesOf(far)).toEqual([
      "The cell in column 3 cannot be rock: if it were, the cell on its right would have to lose " +
        "to it and be scissors. But with the cells in rows 2 and 3 of column 4 that would be scissors three times in a row.",
      "So it is not rock-scissors in columns 3 and 4.",
    ]);
    expect([drawn(far, at(0, 2)), drawn(far, at(0, 3))]).toEqual(["0x 1 2", "0 1 2x"]);
  });

  test("are counted against what the line needs, with too many and with too few", () => {
    const many = defined(framesOf(threeLineCountMany).at(-2));
    expect(sentencesOf(many)).toEqual([
      "Row 1 needs paper in exactly 1 more cell. The framed ways do not add up to that:",
      "Paper in column 1 brings 1 paper, and the other empty cells at least 1. That makes 2, " +
        "too many.",
      "Rock-paper or paper-scissors in columns 6 and 7 brings 1 paper, and the other empty cells " +
        "at least 1. That makes 2, too many.",
      "Paper in column 8 brings 1 paper, and the other empty cells at least 1. That makes 2, " +
        "too many.",
    ]);
    expect(waysOf(many)).toEqual([
      ["0:0 possible", "1:1 refuted", "2:0 possible"],
      ["0:0 possible", "1:1 out", "2:0 possible"],
      ["02:0 out", "10:1 possible", "21:1 possible"],
      ["01:1 refuted", "12:1 refuted", "20:0 possible"],
      ["0:0 possible", "1:1 refuted", "2:0 out"],
    ]);
    const few = defined(framesOf(threeLineCountPlaces).at(-2));
    expect(sentencesOf(few)).toContain(
      "Rock-rock in columns 3 and 4 brings no scissors, and the other empty cells at most 1. " +
        "That makes 1, too few.",
    );
  });

  test("a count leaves out the cells that hold the hand already", () => {
    // Column 1 holds rock in row 9, which is no part of what the empty cells can bring.
    const { cells, frames } = playedTo(
      "9x9 three hands, hard",
      (reason) => reason.kind === "line-count" && "col" in reason.line && reason.line.col === 0,
    );
    expect(handAt(cells, at(8, 0))).toBe(0);
    const counts = defined(frames.at(-2));
    expect(sentencesOf(counts)).toEqual([
      "Column 1 needs rock in exactly 2 more cells. The framed ways do not add up to that:",
      "Scissors-paper in rows 4 and 5 brings no rock, and the other empty cells at most 1. " +
        "That makes 1, too few.",
      "Scissors in row 7 brings no rock, and the other empty cells at most 1. That makes 1, too few.",
    ]);
  });

  test("the numbers of a count are those of the reason", () => {
    for (const sample of simple.filter(({ step }) => step.reason.kind === "line-count")) {
      const { units, need } = reasonOf(sample, "line-count");
      const { hints } = defaultMessages;
      const told: { count: number; rest: number; excess: boolean; need: number }[] = [];
      framesOf(sample, {
        messages: {
          ...defaultMessages,
          hints: {
            ...hints,
            threeHands: {
              ...hints.threeHands,
              miscounted: (parts) => {
                told.push(parts);
                return hints.threeHands.miscounted(parts);
              },
            },
          },
        },
      });
      const refuted = units.flatMap(({ states }) => {
        const counts = states
          .filter(({ status }) => status === "refuted")
          .map(({ count }) => count);
        return [...new Set(counts)];
      });
      expect(told.map(({ count }) => count).sort()).toEqual(refuted.sort());
      for (const item of told) {
        expect(item.need).toBe(need);
        const sum = item.count + item.rest;
        expect(item.excess ? sum > need : sum < need).toBe(true);
      }
    }
  });

  test("end with what is left of a group and what its cells take or lose", () => {
    expect(sentencesOf(defined(framesOf(threeLineCountMany).at(-1)))).toEqual([
      "Only one way is left in columns 6 and 7: scissors-rock.",
      "Only rock is left for the cell in column 8.",
      "So the cell in column 6 must be scissors, the cells in columns 7 and 8 must be rock, " +
        "and the cell in column 1 cannot be paper.",
    ]);
    const one = framesOf(threeHandSampleSteps.threeLineCountOne);
    expect(one.map((frame) => sentencesOf(frame).at(-1)).slice(-2)).toEqual([
      "Rock in row 2 brings 1 rock, and the other empty cells at least 1. That makes 2, too many.",
      "So the cell in row 2 cannot be rock.",
    ]);
  });

  test("all ways to place a hand are listed, and what goes with none of them", () => {
    const fits = defined(framesOf(threeHandSampleSteps.threeHandFitThree).at(-2));
    expect(sentencesOf(fits)).toEqual([
      "Column 2 needs rock in 3 more cells. Without three in a row, there are only 3 ways:",
      "All of them have rock in row 9.",
    ]);
    const piece = fits.pieces.find((item) => item.kind === "fits");
    expect(piece).toEqual({
      kind: "fits",
      rows: [
        { hands: [2, 1, 0, 0, null, 2, 2, 1, 0], label: "rock in rows 3, 4 and 9" },
        { hands: [2, 1, 0, null, 0, 2, 2, 1, 0], label: "rock in rows 3, 5 and 9" },
        { hands: [2, 1, null, 0, 0, 2, 2, 1, 0], label: "rock in rows 4, 5 and 9" },
      ],
      placed: [0, 1, 5, 6, 7],
    });

    const groups = defined(framesOf(threeHandFitUnits).at(-2));
    expect(sentencesOf(groups)).toEqual([
      "Row 2 needs paper in 2 more cells. Without three in a row, and with the ways that are " +
        "left to its groups, there is only one way to place them:",
      "It does not go with rock-rock in columns 1 and 2.",
      "It has no paper in column 4 or column 5.",
    ]);
  });

  test("the ways to place a hand name the cells that are out for it before", () => {
    const reason = reasonOf(threeHandFit, "hand-fit");
    const { hand, fits } = reason;
    // An earlier hint has struck the hand out in one of the cells that it goes to in no way.
    const cell = defined(
      reason.units
        .flatMap(({ cells }) => cells)
        .find((item) => !fits.flat().some((fit) => cellKey(fit) === cellKey(item))),
    );
    const units = reason.units.map((unit): typeof unit => ({
      ...unit,
      states: unit.states.map((state, first) =>
        cellKey(defined(unit.cells[0])) === cellKey(cell) && first === hand
          ? { ...state, status: "dead", dead: { cell, hand, why: { kind: "noted" } } }
          : state,
      ) as typeof unit.states,
    }));
    const step: Step = { ...threeHandFit.step, reason: { ...reason, units } };
    const fitting = defined(framesOf(threeHandFit, { step }).at(-2));
    expect(sentencesOf(fitting)[0]).toBe(
      "Row 2 needs paper in 2 more cells. Without the cells where paper is out already and " +
        "without three in a row, there is only one way to place them:",
    );
    const { puzzle } = threeHandFit.fixture;
    expect(falseClaims(puzzle, threeHandFit.cells, fitting).wrong).toEqual([]);
  });

  test("a line without a group of several cells speaks of hands instead of ways", () => {
    const frames = framesOf(threeHandFit);
    expect(frames).toHaveLength(4);
    expect(frames.flatMap(({ pieces }) => pieces).map(({ kind }) => kind)).not.toContain("units");
    expect(sentencesOf(defined(frames[1]))).toEqual([
      "Row 2 holds paper in 1 cell and needs it in 2 more.",
      "Some hands are out in row 2 already:",
      // The same reason for three cells is given once.
      "The cells in columns 6, 7 and 9 cannot be scissors: row 2 already holds scissors in 3 " +
        "cells, as many as a row may hold.",
    ]);
  });
});

describe("the completions of a line", () => {
  test("come after the hands that are out, and say what they share and lack", () => {
    const frames = framesOf(threeHandSampleSteps.threeLineFitBoth);
    expect(frames).toHaveLength(3);
    const last = defined(frames[2]);
    expect(sentencesOf(last)).toEqual([
      "Column 3 needs 2 more rock, 2 more paper and 1 more scissors. Without the hands that are " +
        "crossed out and without three equal hands in a row, it can be completed in 3 ways only. " +
        "They agree on the cell in row 4. A hand that none of them has in a cell is out there.",
      "So the cell in row 4 must be paper, and the cells in rows 1 and 5 cannot be scissors.",
    ]);
    const piece = last.pieces.find((item) => item.kind === "completions");
    expect(piece).toMatchObject({ placed: [1, 2, 6, 8], agreeing: [3] });
    expect(piece?.rows.map(({ hands }) => hands)).toEqual(
      reasonOf(threeHandSampleSteps.threeLineFitBoth, "line-fit").completions,
    );
    // Every hand that the list leaves out is crossed out on the board.
    expect(drawn(last, at(5, 2))).toBe("0 1x 2");
  });

  test("name the signs of the line, which are marked", () => {
    const last = defined(framesOf(threeHandSampleSteps.threeLineFit).at(-1));
    expect(sentencesOf(last)[0]).toContain(
      "With the marked signs, without the hands that are crossed out and without three equal " +
        "hands in a row, it can be completed in 2 ways only.",
    );
    expect(last.highlight.edges).toEqual([
      { row: 0, col: 4, dir: "down" },
      { row: 2, col: 4, dir: "down" },
    ]);
  });

  test("tell an exclusion that lies on the way of another one together with it", () => {
    // In column 5 of this board, row 1 and row 2 are an = pair. Were paper out
    // in row 2 for a reason of its own, the pair would carry that to row 1.
    const sample = threeHandSampleSteps.threeLineFit;
    const reason = reasonOf(sample, "line-fit");
    const why: Exclusion = { kind: "noted" };
    const edge = { row: 0, col: 4, dir: "down" } as const;
    const step: Step = {
      ...sample.step,
      reason: {
        ...reason,
        excluded: [
          { cell: at(0, 4), hand: 1, why: { kind: "linked", edge, via: at(1, 4), hand: 1, why } },
          { cell: at(1, 4), hand: 1, why },
        ],
      },
    };
    const frames = framesOf(sample, { step });
    expect(frames).toHaveLength(3);
    expect(sentencesOf(defined(frames[1]))).toEqual([
      "Some hands are out in column 5 already:",
      "The cell in row 1 cannot be paper: if it were, the cell below would be paper as well " +
        "(=\u00a0sign). But paper has been struck out there before.",
      "That also rules out paper for the cell in row 2.",
    ]);
  });
});

describe("a what-if of the three-hand game", () => {
  test.each(whatIfs)("$name goes from the assumption to the conclusion", (sample) => {
    const { cell, assumed, chain, contradiction } = reasonOf(sample, "what-if");
    const frames = framesOf(sample);
    const moves = deductionsOf(chain);
    // One frame for a move, and one more for every further look through a sign.
    const framesFor = (excluded: readonly Excluded[]) => Math.max(1, excluded.filter(isFar).length);
    const counts = moves.map(([{ reason }]) => framesFor(excludedOf(reason)));
    expect(frames.map(({ kind }) => kind)).toEqual([
      "nudge",
      "assumption",
      ...counts.flatMap((count) => Array.from({ length: count }, () => "implication")),
      ...Array.from({ length: framesFor(excludedOf(contradiction)) }, () => "contradiction"),
      "conclusion",
    ]);
    expect(frames.filter(({ kind }) => kind === "implication").map(({ title }) => title)).toEqual(
      counts.flatMap((count, index) =>
        Array.from({ length: count }, () => `Then… (${index + 1} of ${moves.length})`),
      ),
    );
    for (const { highlight } of frames) expect(highlight.assumed).toEqual(cell);

    const assumption: Action = { kind: "place", cell, hand: assumed };
    expect(frames[1]?.highlight.ghosts).toEqual([assumption]);
    const hand = handSymbols.hands[assumed].label;
    expect(sentencesOf(defined(frames.at(-1)))).toEqual([
      `So the cell in row ${cell.row + 1}, column ${cell.col + 1} cannot be ${hand}.`,
    ]);
    // Until the contradiction every frame shows the assumed hand.
    for (const { kind, highlight } of frames) {
      if (["implication", "contradiction"].includes(kind)) {
        expect(highlight.ghosts).toContainEqual(assumption);
      }
    }
  });

  test.each(whatIfs)("$name: every move holds on the board of its frames", (sample) => {
    const { chain } = reasonOf(sample, "what-if");
    const { puzzle } = sample.fixture;
    const moves = deductionsOf(chain);
    const frames = framesOf(sample).filter(({ kind }) => kind === "implication");
    moves.forEach((implications, index) => {
      const own = frames.filter(({ title }) => title === `Then… (${index + 1} of ${moves.length})`);
      expect(own.length).toBeGreaterThan(0);
      own.forEach((frame, position) => {
        const { ghosts = [] } = frame.highlight;
        // The hands of the move come with its conclusion, in its last frame.
        const last = position === own.length - 1;
        for (const { action } of implications) {
          expect(ghosts.some((ghost) => JSON.stringify(ghost) === JSON.stringify(action))).toBe(
            last,
          );
        }
        expect(frame.pieces.some(({ kind }) => kind === "conclusion")).toBe(last);
        const board = shownBoard(sample.cells, frame);
        for (const implication of implications) {
          const { row, col } = implication.action.cell;
          defined(board[row])[col] = null;
          expect(() => {
            verifyImplication(puzzle, board, implication, sample.notes);
          }).not.toThrow();
        }
        // No cell is shown with two hands.
        const keys = ghosts.map(({ cell }) => cellKey(cell));
        expect(new Set(keys).size).toBe(keys.length);
      });
    });
  });

  test("a line that needs several of a hand says what becomes of the cells that the chain leaves", () => {
    const frame = defined(framesOf(threeHandSampleSteps.threeWhatIfTriple)[2]);
    expect(sentencesOf(frame)).toEqual([
      "Column 4 holds no scissors yet and needs it in 2 cells.",
      "Not in row 5: row 5 already holds scissors in 2 cells, as many as a row may hold.",
      "Only the cells in rows 2 and 6 are left for scissors, as many as the column needs.",
      "So the cell in row 2 must be scissors.",
      "The cell in row 6 takes scissors as well, but the chain does not need it.",
    ]);
    expect(frame.highlight.targets).toEqual([at(1, 3)]);
    expect(drawn(frame, at(5, 3))).toBe("2");
  });

  test("a cell of a move shows its hands with the two that are out", () => {
    const [, , , first, second] = framesOf(threeHandSampleSteps.threeWhatIfTriple);
    expect(drawn(defined(first), at(0, 1))).toBe("0x 1 2");
    expect(drawn(defined(second), at(0, 1))).toBe("0x 1 2x");
    expect(sentencesOf(defined(second)).at(-1)).toBe(
      "So the cell in row 1, column 2 must be paper.",
    );
  });

  test("a move that follows from the board before its round shows that board and says so", () => {
    const frames = framesOf(threeHandSampleSteps.threeWhatIfLong);
    const titled = (number: number) =>
      defined(frames.find(({ title }) => title === `Then… (${number} of 12)`));
    // The move before filled row 2, column 2, which this one calls empty.
    const hidden = titled(10);
    expect(sentencesOf(hidden)[0]).toBe(
      "The cell in row 2, column 2 is shown empty again: this step follows from the same board " +
        "as the step that filled it.",
    );
    const filled = (frame: HintFrame, cell: Cell) =>
      frame.highlight.ghosts?.some((ghost) => cellKey(ghost.cell) === cellKey(cell)) ?? false;
    expect(filled(titled(9), at(1, 1))).toBe(true);
    expect(filled(hidden, at(1, 1))).toBe(false);
    expect(filled(titled(11), at(1, 1))).toBe(true);
    // The last two moves want one cell.
    expect(sentencesOf(titled(12))[0]).toBe(
      "The cell in row 1, column 1 is still empty for this step, which follows from the same " +
        "board as the step that filled it.",
    );
    expect(sentencesOf(defined(frames.at(-2)))).toEqual([
      "Now the cell in row 1, column 1 would have to be paper and rock at once.",
    ]);
    expect(frames.at(-2)?.marks).toEqual({ cells: [at(0, 0)], edges: [] });
    // It stays empty and shows both hands.
    expect(filled(defined(frames.at(-2)), at(0, 0))).toBe(false);
    expect(drawn(defined(frames.at(-2)), at(0, 0))).toBe("0 1");
  });

  test("a cell without a hand is told hand by hand", () => {
    const frames = framesOf(threeHandSampleSteps.threeWhatIfNoHandAtOnce).slice(2, -1);
    expect(frames.flatMap(sentencesOf)).toEqual([
      "Now look at the cell in row 6, column 6: no hand is left for it.",
      "Not rock: if it were, the cell on its left would be rock as well (=\u00a0sign), and row 6 " +
        "has room for only one more rock.",
      "Not paper: if it were, the cell on its left would be paper as well (=\u00a0sign). But " +
        "column 5 already holds paper in 2 cells, as many as a column may hold.",
      "Not scissors: if it were, the cell above would have to lose to it and be paper. But row 5 " +
        "already holds paper in 2 cells, as many as a row may hold.",
      "That rules out all three hands, so the cell cannot be filled at all.",
    ]);
    expect(frames.map((frame) => drawn(frame, at(5, 5)))).toEqual([
      "0x 1 2",
      "0x 1x 2",
      "0x 1x 2x",
    ]);
    for (const { marks } of frames) expect(marks).toEqual({ cells: [at(5, 5)], edges: [] });
  });

  test("a line without the places for a hand is told cell by cell", () => {
    const sample = threeHandSampleSteps.threeWhatIfNoPlace;
    expect(sentencesOf(defined(framesOf(sample).at(-2)))).toEqual([
      "Row 2 holds paper in 1 cell and needs it in 1 more.",
      "Not in column 3: column 3 already holds paper in 2 cells, as many as a column may hold.",
      "Not in column 5: column 5 already holds paper in 2 cells, as many as a column may hold.",
      "That leaves no cell for paper, so the row cannot be completed at all.",
    ]);
    const { threeHands } = defaultMessages.hints;
    expect(threeHands.noPlace({ line: { col: 0 }, hand: "rock", need: 2, free: 1 })).toBe(
      "That leaves only 1 cell for rock, but the column needs it in 2. It cannot be completed at all.",
    );
  });

  test("a broken win sign says what it wants", () => {
    const frame = defined(framesOf(threeHandSampleSteps.threeWhatIfSign).at(-2));
    expect(sentencesOf(frame)).toEqual([
      "Now the sign between rows 4 and 5 of column 9 is broken: it is open towards row 5, " +
        "but paper does not beat scissors.",
    ]);
    expect(frame.marks).toEqual({
      cells: [at(3, 8), at(4, 8)],
      edges: [{ row: 3, col: 8, dir: "down" }],
    });
  });

  test("one too many of a hand counts the hands of the chain", () => {
    const frame = defined(framesOf(threeHandSampleSteps.threeWhatIfQuota).at(-2));
    expect(sentencesOf(frame)).toEqual([
      "Now row 8 holds scissors in 4 cells, but it may hold it in 3 only.",
    ]);
    expect(frame.marks?.cells).toHaveLength(4);
  });
});

describe("names and limits", () => {
  test("the hands are named by the symbol set and the texts come from the messages", () => {
    const labelled = (label: string) => ({ label, render: () => null });
    const symbols: SymbolSet = { hands: [labelled("stone"), labelled("sheet"), labelled("blade")] };
    const said = samples.flatMap((sample) =>
      framesOf(sample, { symbols })
        .slice(1)
        .flatMap((frame) => [
          ...sentencesOf(frame),
          ...frame.pieces.flatMap((piece) => {
            if (piece.kind === "units") {
              return piece.units.flatMap(({ ways }) => ways.map((way) => way.label));
            }
            return "rows" in piece ? piece.rows.map((row) => row.label) : [];
          }),
        ]),
    );
    expect(said.filter((text) => /\b(rock|paper|scissors)\b/i.test(text))).toEqual([]);
    const { hints } = defaultMessages;
    const threeHands = { ...hints.threeHands, mustBe: () => "Done." };
    const messages = { ...defaultMessages, hints: { ...hints, threeHands } };
    const last = framesOf(threeHandSampleSteps.threeLastHand, { messages }).at(-1);
    expect(last?.pieces.at(-1)).toEqual({ kind: "conclusion", text: "Done." });
  });

  test("a reason of the two-hand game is rejected, not explained wrongly", () => {
    const { pair, groupCount, lineEnumeration, equalPairQuota } = sampleSteps;
    for (const { step } of [pair, groupCount, lineEnumeration, equalPairQuota]) {
      expect(() => framesOf(threeHandSampleSteps.threeLastHand, { step })).toThrow(
        `guchopa: hints do not cover a ${step.reason.kind}`,
      );
    }
  });

  test("a move that no chain of the game follows is rejected", () => {
    const sample = threeHandSampleSteps.threeWhatIfConflict;
    const reason = reasonOf(sample, "what-if");
    const inner = threeHandSampleSteps.threeLineFit.step.reason;
    const chain = reason.chain.map((item) => ({ ...item, reason: inner }));
    expect(() =>
      framesOf(sample, { step: { ...sample.step, reason: { ...reason, chain } } }),
    ).toThrow("guchopa: hints do not cover a line-fit inside a what-if");
  });

  test("a sign that fixes no hand is rejected", () => {
    const sample = threeHandSampleSteps.threeSignWins;
    const step: Step = {
      ...sample.step,
      reason: { ...reasonOf(sample, "sign"), sign: "differ" },
    };
    expect(() => framesOf(sample, { step })).toThrow("guchopa: hints do not cover a × sign");
  });

  test("the names tell the two families apart by how far they look", () => {
    const { technique } = defaultMessages.hints;
    const hand = ["last-hand", "linked-last-hand", "chained-last-hand"] as const;
    const place = ["last-place", "linked-last-place", "chained-last-place"] as const;
    expect(hand.map((item) => technique[item].name)).toEqual([
      "Last hand",
      "Last hand through a sign",
      "Last hand along a chain of signs",
    ]);
    expect(place.map((item) => technique[item].name)).toEqual([
      "Last places",
      "Last places through a sign",
      "Last places along a chain of signs",
    ]);
  });
});
