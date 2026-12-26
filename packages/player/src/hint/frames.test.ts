import { describe, expect, test } from "vitest";
import { deductionsOf } from "../engine/deductions.js";
import type {
  Action,
  Cell,
  Contradiction,
  Excluded,
  Hand,
  Implication,
  Line,
  Reason,
  Step,
  TwoHandTechnique,
} from "../engine/types.js";
import { sameValue } from "../engine/equal.js";
import { defaultMessages } from "../messages.js";
import { cellKey, edgeEnds, handAt, lineCells } from "../state/geometry.js";
import { quota, signAt } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { fixtures } from "../testing/fixtures.js";
import { reordered } from "../testing/reorder.js";
import { allSampleSteps, sampleSteps, type SampleStep } from "../testing/steps.js";
import { parseGrid } from "../testing/text.js";
import { verifyImplication } from "../testing/verify-step.js";
import type { HintFrame, HintPiece } from "./frame.js";
import { hintFrames, stuckFrame } from "./frames.js";

function framesOf(sample: SampleStep, step: Step = sample.step): HintFrame[] {
  return hintFrames(step, {
    puzzle: sample.fixture.puzzle,
    cells: sample.cells,
    symbols: handSymbols,
    messages: defaultMessages,
  });
}

/** Everything a frame says, one string per paragraph, list item or row of hands. */
function texts(frame: HintFrame): string[] {
  return frame.pieces.flatMap((piece: HintPiece) => {
    switch (piece.kind) {
      case "text":
      case "conclusion":
        return [piece.text];
      case "list":
        return piece.items;
      case "completions":
      case "fits":
        return piece.rows.map((row) => row.label);
      case "units":
        return piece.units.flatMap(({ ways }) => ways.map((way) => way.label));
    }
  });
}

function defined<T>(value: T | undefined): T {
  if (value === undefined) throw new Error("nothing there");
  return value;
}

function at(row: number, col: number): Cell {
  return { row, col };
}

const simple = allSampleSteps.filter((sample) => sample.step.reason.kind !== "what-if");
const whatIfs = allSampleSteps.filter((sample) => sample.step.reason.kind === "what-if");
/** The simple steps whose argument has stages: they are explained in several frames. */
const staged = simple.filter(({ step }) => ["last-pair", "group-count"].includes(step.reason.kind));
const plain = simple.filter((sample) => !staged.includes(sample));

/**
 * The cells of a line that a text names, in the words of the default
 * messages: "column 4", "rows 1, 2 and 6" or "columns 3 to 5". With `before`
 * only the cells that this word comes right before, as in "empty cells in".
 */
function cellsNamed(line: Line, size: number, text: string, before = ""): Cell[] {
  const noun = "row" in line ? "column" : "row";
  const pattern = new RegExp(`${before}${noun}s? (\\d+(?:, \\d+)*(?: (?:and|to) \\d+)?)`, "g");
  const cells = lineCells(line, size);
  return [...text.matchAll(pattern)].flatMap(([, list = ""]) => {
    const numbers = (list.match(/\d+/g) ?? []).map(Number);
    const [first = 0, last = 0] = numbers;
    const positions = list.includes(" to ")
      ? Array.from({ length: last - first + 1 }, (_, index) => first + index)
      : numbers;
    return positions.map((position) => defined(cells[position - 1]));
  });
}

/** Every cell that a frame marks on the board in some way. */
function marked(frame: HintFrame): Set<string> {
  const { highlight, marks } = frame;
  return new Set(
    [
      ...(highlight.cells ?? []),
      ...(highlight.targets ?? []),
      ...(highlight.ghosts ?? []).map((ghost) => ghost.cell),
      ...(marks?.cells ?? []),
    ].map(cellKey),
  );
}

/** The line that a sample of a simple step is about. */
function lineOfSample(sample: SampleStep): Line {
  const { reason } = sample.step;
  if (!("line" in reason)) throw new Error("the step has no line");
  return reason.line;
}

/** The board of a sample with the tentative hands of a frame on it. */
function shown(sample: SampleStep, frame: HintFrame): (Hand | null)[][] {
  const board = sample.cells.map((row) => [...row]);
  for (const { cell, hand } of frame.highlight.ghosts ?? []) {
    const row = defined(board[cell.row]);
    row[cell.col] = hand;
  }
  return board;
}

describe("every hint", () => {
  test.each(allSampleSteps)("$name starts with a nudge that keeps the answer back", (sample) => {
    const [nudge] = framesOf(sample);
    const technique = sample.step.technique as TwoHandTechnique;
    const { name, description } = defaultMessages.hints.technique[technique];
    expect(nudge?.kind).toBe("nudge");
    expect(nudge?.title).toBe(name);
    expect(texts(defined(nudge))[0]).toBe(description);
    expect(texts(defined(nudge))).toHaveLength(2);
    expect(texts(defined(nudge)).join(" ")).not.toMatch(/rock|paper/);
    expect(nudge?.highlight.targets).toBeUndefined();
    expect(nudge?.highlight.ghosts).toBeUndefined();
    expect(nudge?.highlight.edges).toBeUndefined();
  });

  test.each(allSampleSteps)("$name ends with the actions of the step as ghosts", (sample) => {
    const last = framesOf(sample).at(-1);
    expect(last?.highlight.ghosts).toEqual(sample.step.actions);
    expect(last?.highlight.targets).toEqual(sample.step.actions.map((action) => action.cell));
    expect(last?.pieces.at(-1)?.kind).toBe("conclusion");
  });

  test.each(allSampleSteps)("$name has a title and text in every frame", (sample) => {
    for (const frame of framesOf(sample)) {
      expect(frame.title).not.toBe("");
      expect(texts(frame).length).toBeGreaterThan(0);
      for (const text of texts(frame)) expect(text).toMatch(/\S/);
    }
  });

  test.each(allSampleSteps)("$name is built without touching the step", (sample) => {
    const before = structuredClone(sample.step);
    const first = framesOf(sample);
    expect(framesOf(sample)).toEqual(first);
    expect(sample.step).toEqual(before);
  });
});

describe("simple steps", () => {
  test.each(plain)("$name has a nudge and one explanation", (sample) => {
    const frames = framesOf(sample);
    expect(frames.map((frame) => frame.kind)).toEqual(["nudge", "explanation"]);
    const [nudge, explanation] = frames;
    expect(explanation?.title).toBe(nudge?.title);
    expect(explanation?.highlight.lines).toEqual(nudge?.highlight.lines);
    expect(nudge?.highlight.lines).toHaveLength(1);
  });

  test.each(staged)("$name has a nudge and an explanation in several frames", (sample) => {
    const frames = framesOf(sample);
    expect(frames.length).toBeGreaterThan(2);
    expect(frames.map((frame) => frame.kind)).toEqual([
      "nudge",
      ...frames.slice(1).map(() => "explanation"),
    ]);
    const [nudge] = frames;
    expect(nudge?.highlight.lines).toHaveLength(1);
    for (const frame of frames) {
      expect(frame.title).toBe(nudge?.title);
      expect(frame.highlight.lines).toEqual(nudge?.highlight.lines);
    }
  });

  test.each(plain)(
    "$name highlights a premise of filled cells and groups of empty ones, and targets of empty ones",
    (sample) => {
      const { highlight } = defined(framesOf(sample)[1]);
      const grouped = new Set((highlight.groups ?? []).flat().map(cellKey));
      for (const cell of highlight.cells ?? []) {
        expect(handAt(sample.cells, cell) === null).toBe(grouped.has(cellKey(cell)));
      }
      for (const cell of highlight.targets ?? []) {
        expect(handAt(sample.cells, cell)).toBeNull();
        expect(grouped).not.toContain(cellKey(cell));
      }
    },
  );

  test("a count of pairs and of blocks outlines each of them", () => {
    const pairs = defined(framesOf(sampleSteps.crossPairCount)[1]).highlight;
    expect(pairs.groups).toEqual([[at(2, 2), at(2, 3)]]);
    expect(pairs.cells).toEqual([at(2, 1), at(2, 5), at(2, 2), at(2, 3)]);
    expect(pairs.edges).toEqual([{ row: 2, col: 2, dir: "right" }]);
    // The block of four and the pair lie side by side.
    const blocks = defined(framesOf(sampleSteps.balancedBlock)[1]).highlight;
    expect(blocks.groups).toEqual([
      [at(2, 4), at(3, 4), at(4, 4), at(5, 4)],
      [at(6, 4), at(7, 4)],
    ]);
    expect(blocks.edges).toEqual([
      { row: 3, col: 4, dir: "down" },
      { row: 6, col: 4, dir: "down" },
    ]);
  });

  test("a pair names its cells by column in a row", () => {
    const [nudge, explanation] = framesOf(sampleSteps.pair);
    expect(texts(defined(nudge))).toEqual([
      "Two equal hands side by side cannot get a third one next to them.",
      "Look at row 3.",
    ]);
    expect(explanation?.pieces).toEqual([
      {
        kind: "text",
        text:
          "In row 3, the cells in columns 4 and 5 both hold paper. " +
          "A third paper next to them would make three in a row.",
      },
      { kind: "conclusion", text: "So the cells in columns 3 and 6 must be rock." },
    ]);
    expect(explanation?.highlight).toEqual({
      lines: [{ row: 2 }],
      cells: [at(2, 3), at(2, 4)],
      targets: [at(2, 2), at(2, 5)],
      ghosts: sampleSteps.pair.step.actions,
    });
  });

  test("a sandwich names its cells by row in a column", () => {
    expect(texts(defined(framesOf(sampleSteps.sandwich)[1]))).toEqual([
      "In column 3, the empty cell in row 5 lies between two cells that hold paper. " +
        "A third paper there would make three in a row.",
      "So the cell in row 5 must be rock.",
    ]);
  });

  test("a sign lies in the row or the column of its edge", () => {
    const [nudge, explanation] = framesOf(sampleSteps.sign);
    expect(nudge?.highlight).toEqual({ lines: [{ col: 1 }] });
    expect(texts(defined(explanation))).toEqual([
      "In column 2, a ×\u00a0sign joins the cells in rows 4 and 5: they hold different hands. " +
        "The cell in row 5 holds paper.",
      "So the cell in row 4 must be rock.",
    ]);
    expect(explanation?.highlight).toMatchObject({
      cells: [at(4, 1)],
      edges: [{ row: 3, col: 1, dir: "down" }],
    });

    const same = framesOf(sampleSteps.signSame);
    expect(same[0]?.highlight).toEqual({ lines: [{ row: 3 }] });
    expect(texts(defined(same[1]))).toEqual([
      "In row 4, an =\u00a0sign joins the cells in columns 2 and 3: they hold the same hand. " +
        "The cell in column 3 holds paper.",
      "So the cell in column 2 must be paper.",
    ]);
  });

  test("a full count gives the quota of the board", () => {
    expect(texts(defined(framesOf(sampleSteps.quotaFull)[1]))).toEqual([
      "Row 1 already holds rock in 2 cells, as many as a row may hold.",
      "So the cell in column 4 must be paper.",
    ]);
  });

  test("the = pairs point at their sign", () => {
    const capped = defined(framesOf(sampleSteps.equalPairCapped)[1]);
    expect(texts(capped)).toEqual([
      "In column 2, an =\u00a0sign joins the empty cells in rows 2 and 3: they hold the same hand. " +
        "Next to them, the cell in row 4 holds rock, so rock in both would make three in a row.",
      "So the cells in rows 2 and 3 must be paper.",
    ]);
    expect(capped.highlight).toMatchObject({
      cells: [at(3, 1)],
      edges: [{ row: 1, col: 1, dir: "down" }],
    });

    const quota = defined(framesOf(sampleSteps.equalPairQuota)[1]);
    expect(texts(quota)).toEqual([
      "In column 2, an =\u00a0sign joins the empty cells in rows 3 and 4: they hold the same hand. " +
        "The column may hold paper in 4 cells and already does in 3, " +
        "so there is no room for two more.",
      "So the cells in rows 3 and 4 must be rock.",
    ]);
    expect(quota.highlight.cells).toEqual([at(1, 1), at(4, 1), at(7, 1)]);
  });

  test("counting pairs adds up to the quota", () => {
    const frame = defined(framesOf(sampleSteps.crossPairCount)[1]);
    expect(texts(frame)).toEqual([
      "In row 3, a ×\u00a0sign joins the empty cells in columns 3 and 4: exactly one of them is paper.",
      "With the 2 cells that already hold paper, that makes 3, as many as the row may hold.",
      "So the cells in columns 1 and 5 must be rock.",
    ]);
    expect(frame.highlight.edges).toEqual([{ row: 2, col: 2, dir: "right" }]);
  });

  test("a balanced block names its four cells and the pairs beside it", () => {
    const frame = defined(framesOf(sampleSteps.balancedBlock)[1]);
    expect(texts(frame)).toEqual([
      "In column 5, rows 3 to 6 are empty and an =\u00a0sign joins the middle two. Whatever those " +
        "two hold, the cells beside them hold the other hand, so the four cells hold paper " +
        "exactly twice.",
      "In column 5, a ×\u00a0sign joins the empty cells in rows 7 and 8: exactly one of them is paper.",
      "With the 2 cells that already hold paper, that makes 5, as many as the column may hold.",
      "So the cells in rows 1 and 2 must be rock.",
    ]);
    expect(frame.highlight.edges).toEqual([
      { row: 3, col: 4, dir: "down" },
      { row: 6, col: 4, dir: "down" },
    ]);
  });

  test("the last one lists every blocked cell with what would break, then the conclusion", () => {
    const frame = defined(framesOf(sampleSteps.lastOne)[1]);
    expect(frame.pieces).toEqual([
      {
        kind: "text",
        text: "Column 2 needs exactly one more paper; its other empty cells will be rock.",
      },
      {
        kind: "list",
        items: [
          "Not in row 1: that would break the =\u00a0sign between rows 2 and 3.",
          "Not in row 4: rows 3 to 5 would then be paper three times in a row.",
          "Not in row 6: that would break the =\u00a0sign between rows 2 and 3.",
        ],
      },
      {
        kind: "conclusion",
        text: "So the cells in rows 1, 4 and 6 must be rock, and the cell in row 2 must be paper.",
      },
    ]);
    // Rows 1 and 6 are blocked by the same sign, which is marked once.
    expect(frame.highlight.edges).toEqual([{ row: 1, col: 1, dir: "down" }]);

    expect(texts(defined(framesOf(sampleSteps.lastOneOpen)[1]))).toEqual([
      "Row 4 needs exactly one more rock; its other empty cells will be paper.",
      "Not in column 1: columns 3 to 5 would then be paper three times in a row.",
      "Not in column 3: that would break the ×\u00a0sign between columns 2 and 3.",
      "So the cells in columns 1 and 3 must be paper.",
    ]);
  });

  test("the last one explains a single blocked cell with its own witness only", () => {
    const { step } = sampleSteps.lastOne;
    const one = { ...step, actions: step.actions.filter((action) => action.cell.row === 3) };
    expect(texts(defined(framesOf(sampleSteps.lastOne, one)[1]))).toEqual([
      "Column 2 needs exactly one more paper; its other empty cells will be rock.",
      "Not in row 4: rows 3 to 5 would then be paper three times in a row.",
      "So the cell in row 4 must be rock.",
    ]);
    // The sign that stops the hand in rows 1 and 6 is not spoken of.
    expect(defined(framesOf(sampleSteps.lastOne, one)[1]).highlight.edges).toEqual([]);
  });

  test.each(allSampleSteps)("$name names nothing twice in a list of a highlight", (sample) => {
    for (const frame of framesOf(sample)) {
      for (const [list, entries] of Object.entries(frame.highlight)) {
        // The assumed cell is one cell and no list.
        if (!Array.isArray(entries)) continue;
        const keys = (entries as readonly unknown[]).map((entry) => JSON.stringify(entry));
        expect(new Set(keys).size, `${frame.title}, ${list}`).toBe(keys.length);
      }
    }
  });

  test("an enumeration shows every completion and marks where they agree", () => {
    const frame = defined(framesOf(sampleSteps.lineEnumeration)[1]);
    const [intro, completions, conclusion] = frame.pieces;
    expect(intro).toEqual({
      kind: "text",
      text:
        "Row 7 needs 2 more rock and 4 more paper. With the =\u00a0sign between columns 2 and 3, " +
        "and without three equal hands in a row, it can be completed in 3 ways only. " +
        "They agree in the marked cells.",
    });
    if (completions?.kind !== "completions") throw new Error("no completions");
    const { reason } = sampleSteps.lineEnumeration.step;
    if (reason.kind !== "line-enumeration") throw new Error("not an enumeration");
    expect(completions.rows.map((row) => row.hands)).toEqual(reason.completions);
    expect(completions.rows[0]?.label).toBe("paper, rock, rock, paper, rock, rock, paper, paper");
    expect(completions.placed).toEqual([1, 4]);
    expect(completions.agreeing).toEqual([0, 2, 3]);
    expect(conclusion).toEqual({
      kind: "conclusion",
      text: "So the cells in columns 1 and 4 must be paper, and the cell in column 3 must be rock.",
    });
    expect(frame.highlight.cells).toBeUndefined();
    // The sign that the text names is marked on the board.
    expect(frame.highlight.edges).toEqual([{ row: 6, col: 1, dir: "right" }]);
  });

  test("an enumeration that settles one cell speaks of one marked cell", () => {
    const step = structuredClone(sampleSteps.lineEnumeration.step);
    step.actions = step.actions.slice(0, 1);
    const frame = defined(framesOf(sampleSteps.lineEnumeration, step)[1]);
    expect(texts(frame)[0]).toMatch(/ways only\. They agree in the marked cell\.$/);
    expect(texts(frame).at(-1)).toBe("So the cell in column 1 must be paper.");
    expect(frame.highlight.targets).toHaveLength(1);
  });

  test("an enumeration names and marks the signs of its line that have an empty end, and no other", () => {
    // Row 8 of the fixture has an = sign and an × sign. A sign with both of
    // its ends filled says nothing more about the row. The frame tells what
    // a step says, so the steps here need not be right about the row.
    const { easy8 } = fixtures;
    const line = { row: 7 };
    const enumerated = (cells: string) => {
      const board = parseGrid(cells);
      const hands = defined(easy8.solution[7]);
      const empty = hands.flatMap((_, col) => (board[7]?.[col] === null ? [col] : []));
      const step: Step = {
        technique: "line-enumeration",
        actions: empty.map((col) => ({ kind: "place", cell: at(7, col), hand: hands[col] ?? 0 })),
        reason: { kind: "line-enumeration", line, total: 1, completions: [hands] },
      };
      const frame = defined(
        hintFrames(step, {
          puzzle: easy8.puzzle,
          cells: board,
          symbols: handSymbols,
          messages: defaultMessages,
        })[1],
      );
      return { text: texts(frame)[0], edges: frame.highlight.edges };
    };
    const rest = "...R.... / ........ / ........ / ........ / ........ / ........ / ........ / ";
    expect(enumerated(`${rest}.PP.P...`)).toEqual({
      text:
        "Row 8 needs 4 more rock and 1 more paper. With the ×\u00a0sign between columns 6 and 7, " +
        "and without three equal hands in a row, it can be completed in one way only.",
      edges: [{ row: 7, col: 5, dir: "right" }],
    });
    expect(enumerated(`${rest}..P.PRP.`)).toEqual({
      text:
        "Row 8 needs 3 more rock and 1 more paper. With the =\u00a0sign between columns 2 and 3, " +
        "and without three equal hands in a row, it can be completed in one way only.",
      edges: [{ row: 7, col: 1, dir: "right" }],
    });
  });
});

describe("what-if steps", () => {
  test.each(whatIfs)(
    "$name walks from the assumption through the chain to the conclusion",
    (sample) => {
      const { reason } = sample.step;
      if (reason.kind !== "what-if") throw new Error("not a what-if");
      // The implications of one deduction are told in one frame.
      const moves = deductionsOf(reason.chain);

      const frames = framesOf(sample);
      expect(frames.map((frame) => frame.kind)).toEqual([
        "nudge",
        "assumption",
        ...moves.map(() => "implication"),
        "contradiction",
        "conclusion",
      ]);
      // The assumed cell is told from the cells that the chain fills, in every frame.
      const assumed = reason.cell;
      for (const frame of frames) expect(frame.highlight.assumed).toEqual(assumed);
      expect(frames[0]?.highlight).toEqual({ cells: [reason.cell], assumed });

      const assumption: Action = { kind: "place", cell: reason.cell, hand: reason.assumed };
      expect(frames[1]?.highlight).toEqual({
        targets: [reason.cell],
        ghosts: [assumption],
        assumed,
      });

      moves.forEach((implications, index) => {
        const frame = defined(frames[index + 2]);
        const actions = implications.map((implication) => implication.action);
        const [{ round }] = implications;
        expect(frame.title).toBe(`Then… (${index + 1} of ${moves.length})`);
        expect(frame.highlight.targets).toEqual(actions.map((action) => action.cell));
        expect(frame.highlight.lines).toHaveLength(1);
        // The conclusion closes the frame; only the remark on a line that
        // is beyond help or on the other cell of an = pair comes after it.
        const closing = frame.pieces.map((piece) => piece.kind).lastIndexOf("conclusion");
        expect(closing).toBeGreaterThan(0);
        const after = frame.pieces.slice(closing + 1);
        expect(after.length).toBeLessThanOrEqual(1);
        for (const piece of after) {
          expect(piece.kind === "text" && piece.text).toMatch(
            /cannot be completed at all|the chain does not need it/,
          );
        }

        // The ghost hands accumulate along the chain: the assumed hand, the
        // hands of the earlier rounds and those of the frame itself are
        // always there, in the order of the chain.
        const earlier = moves.slice(0, index).flat();
        const settled = earlier.filter((implication) => implication.round !== round);
        const ghosts = defined(frame.highlight.ghosts);
        const all = [assumption, ...earlier.map((implication) => implication.action), ...actions];
        const shown = (action: Action) => ghosts.some((ghost) => sameValue(ghost, action));
        expect(all.filter(shown)).toEqual(ghosts);
        expect(ghosts).toEqual(
          expect.arrayContaining([
            assumption,
            ...settled.map((implication) => implication.action),
            ...actions,
          ]),
        );

        // A hand of the same round is left out only together with a sentence
        // that says so: one for the cells that the frame shows empty, and
        // one for the cells that it fills itself.
        const missing = all.filter((action) => !shown(action));
        const line = defined(defined(frame.highlight.lines)[0]);
        const place = (cell: Cell) => ("row" in line ? cell.col : cell.row);
        const fills = (cell: Cell) => actions.some((action) => sameValue(action.cell, cell));
        const cellsOf = (wanted: (cell: Cell) => boolean) =>
          missing
            .map((action) => action.cell)
            .filter(wanted)
            .filter((cell, at, cells) => cells.findIndex((item) => sameValue(item, cell)) === at)
            .sort((a, b) => place(a) - place(b));
        const hidden = cellsOf((cell) => !fills(cell));
        const refilled = cellsOf(fills);
        // The frames before this one that filled such cells: one frame can
        // have filled several of them.
        const stepsOf = (cells: Cell[]) =>
          moves
            .slice(0, index)
            .filter((move) =>
              move.some(
                (implication) =>
                  implication.round === round &&
                  cells.some((cell) => sameValue(cell, implication.action.cell)),
              ),
            ).length;
        const { hints } = defaultMessages;
        expect(
          texts(frame).includes(hints.sameBoard({ line, cells: hidden, steps: stepsOf(hidden) })),
        ).toBe(hidden.length > 0);
        expect(texts(frame).filter((text) => text.includes("shown empty again"))).toHaveLength(
          hidden.length > 0 ? 1 : 0,
        );
        expect(
          texts(frame).includes(
            hints.sameCell({ line, cells: refilled, steps: stepsOf(refilled) }),
          ),
        ).toBe(refilled.length > 0);
        expect(texts(frame).filter((text) => text.includes("still empty for this"))).toHaveLength(
          refilled.length > 0 ? 1 : 0,
        );
        // No cell is shown with two hands.
        expect(new Set(ghosts.map((ghost) => cellKey(ghost.cell))).size).toBe(ghosts.length);

        // What the frame says is true of what it shows: its reason holds on
        // the board with the ghost hands, apart from the cells that it fills
        // itself.
        const board = sample.cells.map((row) => [...row]);
        for (const ghost of ghosts) {
          const own = actions.some((action) => sameValue(action.cell, ghost.cell));
          if (!own) defined(board[ghost.cell.row])[ghost.cell.col] = ghost.hand;
        }
        for (const implication of implications) {
          expect(() => {
            verifyImplication(sample.fixture.puzzle, board, implication);
          }).not.toThrow();
        }
      });

      const contradiction = frames.at(-2);
      expect(contradiction?.title).toBe("Contradiction");
      expect(contradiction?.marks?.cells.length).toBeGreaterThan(0);
      const conclusion = frames.at(-1);
      expect(conclusion?.title).toBe("Conclusion");
      expect(conclusion?.highlight).toEqual({
        targets: [reason.cell],
        ghosts: sample.step.actions,
        assumed,
      });
    },
  );

  test("a conflict is told frame by frame", () => {
    const frames = framesOf(sampleSteps.whatIfConflict);
    expect(frames.slice(1).map((frame) => [frame.title, ...texts(frame)])).toEqual([
      ["Suppose…", "Suppose the cell in row 2, column 2 holds rock, and follow what that forces."],
      [
        "Then… (1 of 2)",
        "In column 2, the empty cell in row 3 lies between two cells that hold rock. " +
          "A third rock there would make three in a row.",
        "So the cell in row 3 must be paper.",
      ],
      [
        "Then… (2 of 2)",
        "The cell in row 3 is still empty for this step, which follows from the same board as " +
          "the step that filled it.",
        "In column 2, an =\u00a0sign joins the cells in rows 2 and 3: they hold the same hand. " +
          "The cell in row 2 holds rock.",
        "So the cell in row 3 must be rock.",
      ],
      ["Contradiction", "Now the cell in row 3, column 2 would have to be paper and rock at once."],
      ["Conclusion", "The cell in row 2, column 2 cannot hold rock, so it must be paper."],
    ]);
  });

  test("a move into a cell that its round has filled says so and shows its own hand", () => {
    // The two moves of the conflict the other way round: the sandwich now
    // calls a cell empty that the frame before it has filled.
    const step = structuredClone(sampleSteps.whatIfConflict.step);
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    step.reason.chain.reverse();
    const [, , sign, sandwich] = framesOf(sampleSteps.whatIfConflict, step);
    expect(texts(defined(sign)).join(" ")).not.toContain("still empty");
    expect(texts(defined(sandwich))).toEqual([
      "The cell in row 3 is still empty for this step, which follows from the same board as " +
        "the step that filled it.",
      "In column 2, the empty cell in row 3 lies between two cells that hold rock. " +
        "A third rock there would make three in a row.",
      "So the cell in row 3 must be paper.",
    ]);
    expect(defined(sign).highlight.ghosts).toEqual([
      { kind: "place", cell: at(1, 1), hand: 0 },
      { kind: "place", cell: at(2, 1), hand: 0 },
    ]);
    expect(defined(sandwich).highlight.ghosts).toEqual([
      { kind: "place", cell: at(1, 1), hand: 0 },
      { kind: "place", cell: at(2, 1), hand: 1 },
    ]);
  });

  test("the last two moves of the longest chain want one cell, and the second one says so", () => {
    const last = defined(framesOf(sampleSteps.whatIfBeyond).at(-3));
    expect([last.title, ...texts(last)]).toEqual([
      "Then… (13 of 13)",
      "The cell in row 4 is still empty for this step, which follows from the same board as " +
        "the step that filled it.",
      "Column 1 already holds rock in 3 cells, as many as a column may hold.",
      "So the cell in row 4 must be paper.",
    ]);
    expect(last.highlight.ghosts?.filter((ghost) => cellKey(ghost.cell) === "3,0")).toEqual([
      { kind: "place", cell: at(3, 0), hand: 1 },
    ]);
  });

  test("a chain of any length has a frame for every deduction", () => {
    const { reason } = sampleSteps.whatIfBeyond.step;
    if (reason.kind !== "what-if") throw new Error("not a what-if");
    const deductions = deductionsOf(reason.chain);
    expect(deductions.length).toBeGreaterThan(12);
    expect(reason.chain.length).toBeGreaterThan(deductions.length);
    const frames = framesOf(sampleSteps.whatIfBeyond);
    expect(frames.map((frame) => frame.title)).toEqual([
      "What if? Long chain",
      "Suppose…",
      ...deductions.map((_, index) => `Then… (${index + 1} of ${deductions.length})`),
      "Contradiction",
      "Conclusion",
    ]);
    // Every cell of the chain is on the board when the contradiction is shown,
    // but for the one that two deductions want.
    expect(frames.at(-2)?.highlight.ghosts).toHaveLength(reason.chain.length + 1 - 2);
    expect(texts(defined(frames.at(-2)))).toEqual([
      "Now the cell in row 4, column 1 would have to be rock and paper at once.",
    ]);
  });

  test("a reason that forces two cells is told once, for both", () => {
    const { reason } = sampleSteps.whatIfTriple.step;
    if (reason.kind !== "what-if") throw new Error("not a what-if");
    expect(reason.chain).toHaveLength(3);
    const frames = framesOf(sampleSteps.whatIfTriple);
    expect(frames.slice(2, -2).map((frame) => [frame.title, ...texts(frame)])).toEqual([
      [
        "Then… (1 of 2)",
        "In row 4, the cells in columns 1 and 2 both hold rock. " +
          "A third rock next to them would make three in a row.",
        "So the cell in column 3 must be paper.",
      ],
      [
        "Then… (2 of 2)",
        "Row 4 already holds rock in 3 cells, as many as a row may hold.",
        "So the cells in columns 4 and 5 must be paper.",
      ],
    ]);
    expect(frames[3]?.highlight.targets).toEqual([at(3, 3), at(3, 4)]);
    expect(frames[3]?.highlight.ghosts).toHaveLength(4);
  });

  test("a frame leaves out a hand of its round that lies where its reason sees an empty cell", () => {
    // The pair fills column 2 of row 1, and the = pair of the same round calls that cell empty.
    const [, , pair, capped, contradiction] = framesOf(sampleSteps.whatIfQuota);
    const assumption = { kind: "place", cell: at(0, 2), hand: 0 };
    expect(defined(pair).highlight.ghosts).toEqual([
      assumption,
      { kind: "place", cell: at(0, 1), hand: 1 },
      { kind: "place", cell: at(0, 4), hand: 1 },
    ]);
    expect(texts(defined(capped))).toEqual([
      "The cell in column 2 is shown empty again: this step follows from the same board as " +
        "the step that filled it.",
      "In row 1, an =\u00a0sign joins the empty cells in columns 1 and 2: they hold the same hand. " +
        "Next to them, the cell in column 3 holds rock, so rock in both would make three in a row.",
      "So the cell in column 1 must be paper.",
    ]);
    expect(defined(capped).highlight.ghosts).toEqual([
      assumption,
      { kind: "place", cell: at(0, 4), hand: 1 },
      { kind: "place", cell: at(0, 0), hand: 1 },
    ]);
    // At the end of the chain every hand is back.
    expect(defined(contradiction).highlight.ghosts).toHaveLength(4);
  });

  test("a frame keeps the hands of its round that its reason does not look at", () => {
    // The pair of the same round put paper into the row whose rocks the second frame counts.
    const [, , pair, full] = framesOf(sampleSteps.whatIfTriple);
    expect(texts(defined(full)).join(" ")).not.toContain("shown empty again");
    expect(defined(full).highlight.ghosts).toEqual([
      ...defined(defined(pair).highlight.ghosts),
      { kind: "place", cell: at(3, 3), hand: 1 },
      { kind: "place", cell: at(3, 4), hand: 1 },
    ]);
  });

  test("a frame leaves out a hand of its round that its reason counts", () => {
    const step = structuredClone(sampleSteps.whatIfTriple.step);
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    const [, first, second] = step.reason.chain;
    if (first === undefined || second === undefined) throw new Error("the chain is too short");
    // Another move of the round puts a fourth rock into the row whose three rocks fill it.
    const rock: Implication = {
      round: 1,
      action: { kind: "place", cell: at(3, 2), hand: 0 },
      reason: {
        kind: "sign",
        edge: { row: 2, col: 2, dir: "down" },
        sign: "differ",
        from: at(2, 2),
        hand: 1,
      },
    };
    step.reason.chain = [rock, first, second];
    const full = defined(framesOf(sampleSteps.whatIfTriple, step)[3]);
    expect(texts(full)).toEqual([
      "The cell in column 3 is shown empty again: this step follows from the same board as " +
        "the step that filled it.",
      "Row 4 already holds rock in 3 cells, as many as a row may hold.",
      "So the cells in columns 4 and 5 must be paper.",
    ]);
    expect(full.highlight.ghosts?.map((ghost) => cellKey(ghost.cell))).toEqual([
      "3,0",
      "3,3",
      "3,4",
    ]);
  });

  test("the hands of a round are back when the next round starts", () => {
    const step = structuredClone(sampleSteps.whatIfQuota.step);
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    const [first, second, capped] = step.reason.chain;
    if (first === undefined || second === undefined || capped === undefined) {
      throw new Error("the chain is too short");
    }
    // The same moves, with the = pair found a round later: by then column 2 is filled for it.
    step.reason.chain = [first, second, { ...capped, round: 2 }];
    const frame = defined(framesOf(sampleSteps.whatIfQuota, step)[3]);
    expect(texts(frame).join(" ")).not.toContain("shown empty again");
    expect(frame.highlight.ghosts).toHaveLength(4);
  });

  test("the same reason in another round, or after another reason, gets a frame of its own", () => {
    const step = structuredClone(sampleSteps.whatIfTriple.step);
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    const [pair, first, second] = step.reason.chain;
    if (pair === undefined || first === undefined || second === undefined) {
      throw new Error("the chain is too short");
    }
    step.reason.chain = [first, pair, second];
    const titles = (changed: Step) =>
      framesOf(sampleSteps.whatIfTriple, changed)
        .filter((frame) => frame.kind === "implication")
        .map((frame) => frame.title);
    expect(titles(step)).toEqual(["Then… (1 of 3)", "Then… (2 of 3)", "Then… (3 of 3)"]);

    step.reason.chain = [pair, first, { ...second, round: 2 }];
    expect(titles(step)).toEqual(["Then… (1 of 3)", "Then… (2 of 3)", "Then… (3 of 3)"]);
  });

  test("a conflict marks its cell and leaves it empty", () => {
    const contradiction = framesOf(sampleSteps.whatIfConflict).at(-2);
    expect(contradiction?.marks).toEqual({ cells: [at(2, 1)], edges: [] });
    expect(contradiction?.highlight).toEqual({
      ghosts: [{ kind: "place", cell: at(1, 1), hand: 0 }],
      assumed: at(1, 1),
    });
  });

  test("three in a row marks its three cells", () => {
    const contradiction = defined(framesOf(sampleSteps.whatIfTriple).at(-2));
    expect(texts(contradiction)).toEqual([
      "Now row 4 holds paper three times in a row, in columns 3 to 5.",
    ]);
    expect(contradiction.marks).toEqual({ cells: [at(3, 2), at(3, 3), at(3, 4)], edges: [] });
    expect(contradiction.highlight.ghosts).toHaveLength(4);
  });

  test("an exceeded quota marks every cell that holds the hand, placed or assumed", () => {
    const contradiction = defined(framesOf(sampleSteps.whatIfQuota).at(-2));
    expect(texts(contradiction)).toEqual([
      "Now row 1 holds paper in 4 cells, but it may hold it in 3 only.",
    ]);
    expect(contradiction.marks).toEqual({
      cells: [at(0, 0), at(0, 1), at(0, 4), at(0, 5)],
      edges: [],
    });
    expect(contradiction.highlight.lines).toEqual([{ row: 0 }]);
  });

  test("a broken sign marks the sign and its two cells", () => {
    const contradiction = defined(framesOf(sampleSteps.whatIfSign).at(-2));
    expect(texts(contradiction)).toEqual([
      "Now the ×\u00a0sign in row 6 joins two equal hands, in columns 4 and 5.",
    ]);
    expect(contradiction.marks).toEqual({
      cells: [at(5, 3), at(5, 4)],
      edges: [{ row: 5, col: 3, dir: "right" }],
    });
  });

  test("an implication that places the last hand lists everything that blocks the others", () => {
    const frame = defined(framesOf(sampleSteps.whatIfLastOne)[3]);
    expect([frame.title, ...texts(frame)]).toEqual([
      "Then… (2 of 4)",
      "Row 4 needs exactly one more rock; its other empty cells will be paper.",
      "Not in column 2: that would break the =\u00a0sign between columns 2 and 3.",
      "Not in column 3: that would break the =\u00a0sign between columns 2 and 3.",
      "Not in column 6: columns 2 to 4 would then be paper three times in a row.",
      "So the cell in column 4 must be rock.",
    ]);
    // Its premise includes the assumed cell, which the board shows as a ghost.
    expect(frame.highlight.cells).toEqual([at(3, 0), at(3, 4)]);
    expect(frame.highlight.ghosts?.map((ghost) => cellKey(ghost.cell))).toContain("3,4");
  });

  test("a move that fills a blocked cell is told with what blocks that cell", () => {
    // The last paper of row 3 still has two cells to go to, and it is
    // stopped in column 4 as well; the chain needs the rock in column 1.
    const frame = defined(framesOf(sampleSteps.whatIfNoRoom)[3]);
    expect([frame.title, ...texts(frame)]).toEqual([
      "Then… (2 of 4)",
      "Row 3 needs exactly one more paper; its other empty cells will be rock.",
      "Not in column 1: columns 2 to 4 would then be rock three times in a row.",
      "So the cell in column 1 must be rock.",
    ]);
  });

  test("a last-pair of which a chain needs one cell concludes with that cell alone", () => {
    const frame = defined(framesOf(sampleSteps.whatIfNoRoom)[4]);
    expect([frame.title, ...texts(frame)]).toEqual([
      "Then… (3 of 4)",
      "Row 2 may hold paper in 3 cells and holds it in 1, so it needs exactly two more. " +
        "An =\u00a0sign joins the empty cells in columns 1 and 2: they hold the same hand.",
      "If both were paper, the row would have all its paper: every other empty cell would be " +
        "rock, and columns 3 to 5 would hold rock three times in a row.",
      "So the cell in column 1 must be rock.",
      "The cell in column 2 takes rock as well, but the chain does not need it.",
    ]);
    expect(frame.highlight.targets).toEqual([at(1, 0)]);
    expect(frame.highlight.groups).toEqual([[at(1, 0), at(1, 1)]]);
  });

  describe("an = pair of which a move fills one cell", () => {
    /** The frame of a capped = pair, the first move of the sample, that fills `rows`. */
    function capped(...rows: number[]): HintFrame {
      const step = structuredClone(sampleSteps.whatIfLastOne.step);
      if (step.reason.kind !== "what-if") throw new Error("not a what-if");
      step.reason.chain = step.reason.chain.filter(
        ({ action, reason }) =>
          reason.kind !== "equal-pair-capped" || rows.includes(action.cell.row),
      );
      return defined(framesOf(sampleSteps.whatIfLastOne, step)[2]);
    }
    const argument =
      "In column 5, an =\u00a0sign joins the empty cells in rows 5 and 6: they hold the same " +
      "hand. Next to them, the cell in row 4 holds rock, so rock in both would make three in a row.";

    test("is marked as a whole, and the frame says what becomes of the other cell", () => {
      const first = capped(4);
      expect(texts(first)).toEqual([
        argument,
        "So the cell in row 5 must be paper.",
        "The cell in row 6 takes paper as well, but the chain does not need it.",
      ]);
      const second = capped(5);
      expect(texts(second)).toEqual([
        argument,
        "So the cell in row 6 must be paper.",
        "The cell in row 5 takes paper as well, but the chain does not need it.",
      ]);
      for (const frame of [first, second]) {
        expect(frame.highlight.groups).toEqual([[at(4, 4), at(5, 4)]]);
        expect(frame.highlight.cells).toEqual([at(3, 4)]);
        expect(frame.highlight.targets).toHaveLength(1);
      }
    });

    test("needs neither when the move fills both", () => {
      const frame = capped(4, 5);
      expect(texts(frame)).toEqual([argument, "So the cells in rows 5 and 6 must be paper."]);
      expect(frame.highlight.groups).toBeUndefined();
    });

    test("is marked, and nothing is said, when another move fills the other cell", () => {
      // The pair of the same round fills column 2 of row 1, which the frame shows empty again.
      const frame = defined(framesOf(sampleSteps.whatIfQuota)[3]);
      expect(frame.highlight.groups).toEqual([[at(0, 0), at(0, 1)]]);
      expect(texts(frame)[0]).toContain("The cell in column 2 is shown empty again");
      expect(texts(frame).join(" ")).not.toContain("does not need it");
    });

    test("is told the same way where the line has no room for two more of a hand", () => {
      const { fixture, cells, step } = sampleSteps.equalPairQuota;
      const [, second] = step.actions;
      const chained: Step = {
        technique: "what-if-short",
        actions: [{ kind: "place", cell: at(0, 0), hand: 0 }],
        reason: {
          kind: "what-if",
          cell: at(0, 0),
          assumed: 1,
          // Only the frame of the move is read: the chain around it proves nothing.
          chain: [{ round: 1, action: defined(second), reason: step.reason }],
          contradiction: {
            kind: "rule",
            violation: { kind: "quota", line: { row: 0 }, hand: 1, count: 5 },
          },
        },
      };
      const frame = defined(
        hintFrames(chained, {
          puzzle: fixture.puzzle,
          cells,
          symbols: handSymbols,
          messages: defaultMessages,
        })[2],
      );
      expect(texts(frame).slice(1)).toEqual([
        "So the cell in row 4 must be rock.",
        "The cell in row 3 takes rock as well, but the chain does not need it.",
      ]);
      expect(frame.highlight.groups).toEqual([[at(2, 1), at(3, 1)]]);
    });
  });

  test("a line whose last hand fits no cell is said to be beyond help", () => {
    const frames = framesOf(sampleSteps.whatIfNoRoom);
    const frame = defined(frames.at(-3));
    // The move fills three cells, but the frame claims something about every
    // empty cell of the column, so it shows what stops the rock in each.
    expect([frame.title, ...texts(frame)]).toEqual([
      "Then… (4 of 4)",
      "Column 1 needs exactly one more rock; its other empty cells will be paper.",
      "Not in row 1: rows 1 to 3 would then be rock three times in a row.",
      "Not in row 4: rows 2 to 4 would then be rock three times in a row.",
      "Not in row 5: that would break the =\u00a0sign between rows 1 and 2.",
      "Not in row 6: that would break the =\u00a0sign between rows 1 and 2.",
      "So the cells in rows 4, 5 and 6 must be paper.",
      "That leaves no cell for the last rock, so the column cannot be completed at all.",
    ]);
    expect(frame.pieces.map((piece) => piece.kind)).toEqual(["text", "list", "conclusion", "text"]);
    expect(frame.highlight.targets).toEqual([at(3, 0), at(4, 0), at(5, 0)]);
    expect(frame.highlight.edges).toEqual([{ row: 0, col: 0, dir: "down" }]);
    expect(texts(defined(frames.at(-2)))).toEqual([
      "Now column 1 holds paper three times in a row, in rows 4 to 6.",
    ]);
  });

  test.each(whatIfs)("$name claims nothing about a cell without what stops the hand", (sample) => {
    const { reason } = sample.step;
    if (reason.kind !== "what-if") throw new Error("not a what-if");
    const frames = framesOf(sample).filter((frame) => frame.kind === "implication");
    for (const { action, reason: why } of reason.chain) {
      if (why.kind !== "last-one") continue;
      const frame = defined(
        frames.find((item) => item.highlight.targets?.some((cell) => sameValue(cell, action.cell))),
      );
      const listed = frame.pieces.flatMap((piece) => (piece.kind === "list" ? piece.items : []));
      const fills = defined(frame.highlight.targets);
      const placesTheHand = why.free.some((cell) => fills.some((item) => sameValue(item, cell)));
      const beyondHelp = why.free.length === 0;
      // The whole line is spoken of when the hand is placed and when no
      // cell is left for it; otherwise only the cells that the move fills.
      expect(listed).toHaveLength(placesTheHand || beyondHelp ? why.blocked.length : fills.length);
      expect(texts(frame).join(" ").includes("cannot be completed")).toBe(beyondHelp);
      expect(texts(frame).join(" ")).not.toMatch(/[Nn]o other empty cell/);
      // The signs of the frame are those of the cells that it lists.
      const signs = why.blocked.flatMap(({ cell, witness }) =>
        witness.kind === "sign" &&
        (placesTheHand || beyondHelp || fills.some((item) => sameValue(item, cell)))
          ? [JSON.stringify(witness.edge)]
          : [],
      );
      expect(new Set(frame.highlight.edges?.map((edge) => JSON.stringify(edge)))).toEqual(
        new Set(signs),
      );
    }
  });

  test("a last one in a chain marks only the signs of the cells that its move fills", () => {
    // The last-one of the sample as a move of a chain that fills row 4 of
    // its column alone: the hand is stopped there by three in a row, and the
    // sign that stops it in rows 1 and 6 has no part in the frame. Only
    // the frame of that move is read: the chain around it proves nothing.
    const { fixture, cells, step } = sampleSteps.lastOne;
    const [target] = step.actions.filter((action) => action.cell.row === 3);
    const chained: Step = {
      technique: "what-if-short",
      actions: [{ kind: "place", cell: at(0, 0), hand: 0 }],
      reason: {
        kind: "what-if",
        cell: at(0, 0),
        assumed: 1,
        chain: [{ round: 1, action: defined(target), reason: step.reason }],
        contradiction: {
          kind: "rule",
          violation: { kind: "quota", line: { row: 0 }, hand: 1, count: 4 },
        },
      },
    };
    const whole = defined(framesOf(sampleSteps.lastOne)[1]);
    expect(whole.highlight.edges).toEqual([{ row: 1, col: 1, dir: "down" }]);
    const [frame] = hintFrames(chained, {
      puzzle: fixture.puzzle,
      cells,
      symbols: handSymbols,
      messages: defaultMessages,
    }).filter((item) => item.kind === "implication");
    expect(texts(defined(frame))).toEqual([
      "Column 2 needs exactly one more paper; its other empty cells will be rock.",
      "Not in row 4: rows 3 to 5 would then be paper three times in a row.",
      "So the cell in row 4 must be rock.",
    ]);
    expect(defined(frame).highlight.edges).toEqual([]);
    expect(defined(frame).highlight.cells).toEqual(whole.highlight.cells);
  });

  describe("a deduction from a line beyond help after others of its round", () => {
    // The last round of the sample is one deduction. Here its cells are
    // told as moves of their own, with a move by the sign of the column
    // before or between them. Each of them follows from the board before
    // the round.
    const sample = sampleSteps.whatIfNoRoom;
    if (sample.step.reason.kind !== "what-if") throw new Error("not a what-if");
    const { chain, cell, assumed } = sample.step.reason;
    const last = defined(chain.at(-1));
    if (last.reason.kind !== "last-one") throw new Error("not a last-one");
    const earlier = chain.filter((item) => item.round < last.round);
    const fills = (row: number): Implication => ({
      ...last,
      action: { kind: "place", cell: at(row, 0), hand: 1 },
    });
    /** The = sign of the column, which wants rock in row 1. */
    const sign: Implication = {
      round: last.round,
      action: { kind: "place", cell: at(0, 0), hand: 0 },
      reason: {
        kind: "sign",
        edge: { row: 0, col: 0, dir: "down" },
        sign: "same",
        from: at(1, 0),
        hand: 0,
      },
    };

    /** The frames of a last round that is told as the given moves, each of which has to follow. */
    function told(...round: Implication[]): HintFrame[] {
      const board = sample.cells.map((row) => [...row]);
      for (const { cell: place, hand } of [
        { cell, hand: assumed },
        ...earlier.map((item) => item.action),
      ]) {
        defined(board[place.row])[place.col] = hand;
      }
      for (const implication of round) {
        expect(() => {
          verifyImplication(sample.fixture.puzzle, board, implication);
        }).not.toThrow();
      }
      const step = structuredClone(sample.step);
      if (step.reason.kind !== "what-if") throw new Error("not a what-if");
      step.reason.chain = [...earlier, ...round];
      return framesOf(sample, step)
        .filter((frame) => frame.kind === "implication")
        .slice(deductionsOf(earlier).length);
    }

    const intro = "Column 1 needs exactly one more rock; its other empty cells will be paper.";
    const blocked = [
      "Not in row 1: rows 1 to 3 would then be rock three times in a row.",
      "Not in row 4: rows 2 to 4 would then be rock three times in a row.",
      "Not in row 5: that would break the =\u00a0sign between rows 1 and 2.",
      "Not in row 6: that would break the =\u00a0sign between rows 1 and 2.",
    ];
    const beyondHelp =
      "That leaves no cell for the last rock, so the column cannot be completed at all.";

    test("shows the cell of one step empty again", () => {
      const frame = defined(told(sign, fills(3)).at(-1));
      expect(texts(frame)).toEqual([
        "The cell in row 1 is shown empty again: this step follows from the same board as " +
          "the step that filled it.",
        intro,
        ...blocked,
        "So the cell in row 4 must be paper.",
        beyondHelp,
      ]);
      expect(frame.pieces.map((piece) => piece.kind)).toEqual([
        "text",
        "text",
        "list",
        "conclusion",
        "text",
      ]);
    });

    test("speaks of the steps when several of them filled the cells", () => {
      const frames = told(fills(3), sign, fills(4));
      expect(frames.map((frame) => frame.highlight.targets)).toEqual([
        [at(3, 0)],
        [at(0, 0)],
        [at(4, 0)],
      ]);
      expect(texts(defined(frames[0]))[0]).toBe(intro);
      // A sign speaks of its two cells only and needs no other cell to be empty.
      expect(texts(defined(frames[1])).join(" ")).not.toContain("shown empty again");
      expect(texts(defined(frames[2]))[0]).toBe(
        "The cells in rows 1 and 4 are shown empty again: this step follows from the same " +
          "board as the steps that filled them.",
      );
    });

    test("lists the same cells when it fills all of them", () => {
      const [frame] = told(fills(0), fills(3), fills(4), fills(5));
      expect(texts(defined(frame))).toEqual([
        intro,
        ...blocked,
        "So the cells in rows 1, 4, 5 and 6 must be paper.",
        beyondHelp,
      ]);
    });
  });

  test("a last one that has a cell for its hand says nothing about a line beyond help", () => {
    for (const sample of allSampleSteps) {
      const said = framesOf(sample).flatMap(texts).join(" ").includes("cannot be completed");
      expect(said, sample.name).toBe(sample === sampleSteps.whatIfNoRoom);
    }
  });

  test("the long chain is named as such", () => {
    expect(framesOf(sampleSteps.whatIfBeyond)[0]?.title).toBe("What if? Long chain");
    expect(framesOf(sampleSteps.whatIfTriple)[0]?.title).toBe("What if?");
    expect(framesOf(sampleSteps.whatIfLastOne)[0]?.title).toBe("What if?");
  });
});

describe("the order of the lists of a step", () => {
  test("a sandwich names the cell between its two cells, whichever is listed first", () => {
    const { sandwich } = sampleSteps;
    const { reason } = reordered(sandwich.step);
    expect(reason.kind === "sandwich" && reason.cells).toEqual([at(5, 2), at(3, 2)]);
    expect(texts(defined(framesOf(sandwich, reordered(sandwich.step))[1]))).toEqual([
      "In column 3, the empty cell in row 5 lies between two cells that hold paper. " +
        "A third paper there would make three in a row.",
      "So the cell in row 5 must be rock.",
    ]);
  });

  test.each(allSampleSteps)("$name says the same in every order", (sample) => {
    const said = (frames: HintFrame[]) =>
      frames.map((frame) => [frame.kind, frame.title, ...texts(frame)]);
    expect(said(framesOf(sample, reordered(sample.step)))).toEqual(said(framesOf(sample)));
  });
});

describe("names and limits", () => {
  test("the hands are named by the symbol set and the texts come from the messages", () => {
    const labelled = (label: string) => ({ label, render: () => null });
    const symbols: SymbolSet = { hands: [labelled("stone"), labelled("sheet"), labelled("blade")] };
    const messages = {
      ...defaultMessages,
      hints: { ...defaultMessages.hints, lookAtLine: () => "Over here." },
    };
    const { fixture, cells, step } = sampleSteps.pair;
    const frames = hintFrames(step, { puzzle: fixture.puzzle, cells, symbols, messages });
    expect(texts(defined(frames[0]))[1]).toBe("Over here.");
    expect(texts(defined(frames[1]))).toEqual([
      "In row 3, the cells in columns 4 and 5 both hold sheet. " +
        "A third sheet next to them would make three in a row.",
      "So the cells in columns 3 and 6 must be stone.",
    ]);
  });

  test("eliminations and win signs are rejected, not explained wrongly", () => {
    const { pair, sign } = sampleSteps;
    const eliminating: Step = {
      ...pair.step,
      actions: [{ kind: "eliminate", cell: at(2, 2), hand: 1 }],
    };
    expect(() => framesOf(pair, eliminating)).toThrow("guchopa: hints do not cover eliminations");

    if (sign.step.reason.kind !== "sign") throw new Error("not a sign");
    const winning: Step = { ...sign.step, reason: { ...sign.step.reason, sign: "first-wins" } };
    expect(() => framesOf(sign, winning)).toThrow("guchopa: hints do not cover win signs");
  });

  describe("what belongs to the three-hand game is rejected, not explained wrongly", () => {
    const { pair, whatIfTriple } = sampleSteps;
    const line = { row: 2 };
    const out = (hand: Hand): Excluded => ({ cell: at(2, 2), hand, why: { kind: "noted" } });
    const reasons: Reason[] = [
      { kind: "last-hand", cell: at(2, 2), hand: 0, excluded: [out(1), out(2)] },
      { kind: "last-place", line, hand: 0, cells: [], blocked: [out(0)] },
      { kind: "line-count", line, hand: 0, need: 1, cells: [], units: [] },
      { kind: "hand-fit", line, hand: 0, need: 1, cells: [], units: [], fits: [] },
      { kind: "line-fit", line, total: 0, completions: [], excluded: [] },
    ];

    test.each(reasons)("the reason $kind", (reason) => {
      expect(() => framesOf(pair, { ...pair.step, reason })).toThrow(
        `guchopa: hints do not cover the reason ${reason.kind}`,
      );
    });

    test("such a reason inside a what-if", () => {
      const step = structuredClone(whatIfTriple.step);
      if (step.reason.kind !== "what-if") throw new Error("not a what-if");
      defined(step.reason.chain[0]).reason = defined(reasons[0]);
      expect(() => framesOf(whatIfTriple, step)).toThrow(
        "guchopa: hints do not cover the reason last-hand",
      );
    });

    test.each([
      { kind: "no-hand", cell: at(2, 2), excluded: [out(0), out(1), out(2)] },
      { kind: "no-place", line, hand: 0, cells: [], blocked: [out(0)] },
    ] satisfies Contradiction[])("the contradiction $kind", (contradiction) => {
      const step = structuredClone(whatIfTriple.step);
      if (step.reason.kind !== "what-if") throw new Error("not a what-if");
      step.reason.contradiction = contradiction;
      expect(() => framesOf(whatIfTriple, step)).toThrow(
        `guchopa: hints do not cover the contradiction ${contradiction.kind}`,
      );
    });

    test("a technique without a name in the messages", () => {
      const named: Partial<typeof defaultMessages.hints.technique> = {
        ...defaultMessages.hints.technique,
      };
      delete named.pair;
      const technique = named as typeof defaultMessages.hints.technique;
      expect(() =>
        hintFrames(pair.step, {
          puzzle: pair.fixture.puzzle,
          cells: pair.cells,
          symbols: handSymbols,
          messages: { ...defaultMessages, hints: { ...defaultMessages.hints, technique } },
        }),
      ).toThrow("guchopa: hints do not cover the technique pair");
    });
  });

  describe("a reason of a kind that this version does not know is rejected", () => {
    const { pair, whatIfTriple } = sampleSteps;
    // What an engine of a later version can send: a kind that has no text here.
    const unheard = (fields: object) => ({ kind: "unheard-of", ...fields }) as unknown as Reason;

    test.each([
      { told: "with a line", reason: unheard({ line: { row: 2 }, hand: 0, cells: [] }) },
      { told: "without one", reason: unheard({}) },
    ])("$told", ({ reason }) => {
      expect(() => framesOf(pair, { ...pair.step, reason })).toThrow(
        "guchopa: hints do not cover the reason unheard-of",
      );
    });

    test("inside a what-if", () => {
      const step = structuredClone(whatIfTriple.step);
      if (step.reason.kind !== "what-if") throw new Error("not a what-if");
      defined(step.reason.chain[0]).reason = unheard({ line: { row: 2 }, hand: 0, cells: [] });
      expect(() => framesOf(whatIfTriple, step)).toThrow(
        "guchopa: hints do not cover the reason unheard-of",
      );
    });
  });
});

describe("the steps that are explained in stages", () => {
  test.each(staged)("$name marks every cell of its line that a sentence names", (sample) => {
    const line = lineOfSample(sample);
    const { size } = sample.fixture.puzzle;
    for (const frame of framesOf(sample).slice(1)) {
      const named = texts(frame).flatMap((text) => cellsNamed(line, size, text));
      expect(named.length).toBeGreaterThan(0);
      expect(named.filter((cell) => !marked(frame).has(cellKey(cell)))).toEqual([]);
    }
  });

  /** The cells that the frames of a sample call empty, each with its frame. */
  function calledEmpty(sample: SampleStep): { frame: HintFrame; cell: Cell }[] {
    const line = lineOfSample(sample);
    const { size } = sample.fixture.puzzle;
    return framesOf(sample).flatMap((frame) =>
      texts(frame).flatMap((text) =>
        cellsNamed(line, size, text, "empty cells? in ").map((cell) => ({ frame, cell })),
      ),
    );
  }

  test.each(staged)("$name calls no cell empty that its frame shows with a hand", (sample) => {
    for (const { frame, cell } of calledEmpty(sample)) {
      expect(handAt(shown(sample, frame), cell)).toBeNull();
    }
  });

  // The sentence about two pairs that each lie next to a filled cell names them in a list of
  // its own, in the last two samples; its frame shows no tentative hand at all, which the
  // tests of a group-count hold it to.
  test("the check of the cells that are called empty has cells to look at", () => {
    expect(staged.map((sample) => calledEmpty(sample).length)).toEqual([2, 2, 2, 4, 2, 0, 0]);
  });

  test.each(staged)("$name shows tentative hands in empty cells of its line only", (sample) => {
    const inLine = new Set(
      lineCells(lineOfSample(sample), sample.fixture.puzzle.size).map(cellKey),
    );
    for (const { highlight, marks } of framesOf(sample)) {
      for (const { cell } of highlight.ghosts ?? []) {
        expect(handAt(sample.cells, cell)).toBeNull();
        expect(inLine.has(cellKey(cell))).toBe(true);
      }
      for (const cell of [...(highlight.cells ?? []), ...(marks?.cells ?? [])]) {
        expect(inLine.has(cellKey(cell))).toBe(true);
      }
      for (const cell of highlight.targets ?? []) expect(handAt(sample.cells, cell)).toBeNull();
    }
  });

  test.each(staged)("$name ends by naming the cells that the step fills", (sample) => {
    const last = defined(framesOf(sample).at(-1));
    const conclusion = defined(last.pieces.at(-1));
    if (conclusion.kind !== "conclusion") throw new Error("not a conclusion");
    expect(cellsNamed(lineOfSample(sample), sample.fixture.puzzle.size, conclusion.text)).toEqual(
      sample.step.actions.map((action) => action.cell),
    );
    // Only the last frame gives the answer away.
    for (const frame of framesOf(sample).slice(0, -1)) {
      expect(frame.pieces.map((piece) => piece.kind)).not.toContain("conclusion");
      expect(frame.highlight.ghosts ?? []).not.toEqual(sample.step.actions);
    }
  });
});

describe("a last-pair", () => {
  const { lastPair, lastPairColumn, lastPairSign } = sampleSteps;

  test("is told in three frames: what the line needs, the trial and what is left", () => {
    const frames = framesOf(lastPair);
    expect(frames.map((frame) => texts(frame))).toEqual([
      ["When a line needs two more of a hand, try both in an empty = pair.", "Look at row 5."],
      [
        "Row 5 may hold rock in 3 cells and holds it in 1, so it needs exactly two more. " +
          "An = sign joins the empty cells in columns 1 and 2: they hold the same hand.",
      ],
      [
        "If both were rock, the row would have all its rock: every other empty cell would be " +
          "paper, and columns 3 to 5 would hold paper three times in a row.",
      ],
      [
        "The two cells hold the same hand, and it cannot be rock.",
        "So the cells in columns 1 and 2 must be paper.",
      ],
    ]);
  });

  test("shows the cells that hold the hand and the = pair before it tries anything", () => {
    const [, need] = framesOf(lastPair);
    expect(need?.highlight).toEqual({
      lines: [{ row: 4 }],
      cells: [at(4, 5)],
      edges: [{ row: 4, col: 0, dir: "right" }],
      targets: [at(4, 0), at(4, 1)],
    });
    expect(need?.marks).toBeUndefined();
  });

  test("shows the tried filling as tentative hands and marks the three equal hands", () => {
    const trial = defined(framesOf(lastPair)[2]);
    expect(trial.highlight).toEqual({
      lines: [{ row: 4 }],
      cells: [at(4, 5)],
      edges: [{ row: 4, col: 0, dir: "right" }],
      targets: [at(4, 0), at(4, 1)],
      ghosts: [
        { kind: "place", cell: at(4, 0), hand: 0 },
        { kind: "place", cell: at(4, 1), hand: 0 },
        { kind: "place", cell: at(4, 2), hand: 1 },
        { kind: "place", cell: at(4, 3), hand: 1 },
      ],
    });
    // The third paper of the three is an entry of the board.
    expect(trial.marks).toEqual({ cells: [at(4, 2), at(4, 3), at(4, 4)], edges: [] });
  });

  test.each([lastPair, lastPairColumn, lastPairSign])(
    "$name: the tried filling is the whole line, and what is marked in it breaks a rule",
    (sample) => {
      const { reason } = sample.step;
      if (reason.kind !== "last-pair") throw new Error("not a last-pair");
      const { puzzle } = sample.fixture;
      const trial = defined(framesOf(sample)[2]);
      const board = shown(sample, trial);
      const hands = lineCells(reason.line, puzzle.size).map((cell) => handAt(board, cell));
      expect(hands).not.toContain(null);
      expect(hands.filter((hand) => hand === reason.hand)).toHaveLength(
        quota(puzzle.rules, puzzle.size),
      );
      for (const cell of edgeEnds(reason.edge)) expect(handAt(board, cell)).toBe(reason.hand);

      const { cells, edges } = defined(trial.marks);
      const markedHands = cells.map((cell) => handAt(board, cell));
      if (reason.witness.kind === "triple") {
        expect(edges).toEqual([]);
        expect(cells).toEqual(reason.witness.cells);
        expect(markedHands).toEqual([
          reason.witness.hand,
          reason.witness.hand,
          reason.witness.hand,
        ]);
      } else {
        expect(edges).toEqual([reason.witness.edge]);
        expect(cells).toEqual(edgeEnds(reason.witness.edge));
        const equal = markedHands[0] === markedHands[1];
        expect(equal).toBe(signAt(puzzle, reason.witness.edge) === "differ");
      }
    },
  );

  test("names its cells by row in a column", () => {
    const frames = framesOf(lastPairColumn);
    expect(frames.slice(1).map((frame) => texts(frame))).toEqual([
      [
        "Column 4 may hold paper in 3 cells and holds it in 1, so it needs exactly two more. " +
          "An = sign joins the empty cells in rows 5 and 6: they hold the same hand.",
      ],
      [
        "If both were paper, the column would have all its paper: every other empty cell would " +
          "be rock, and rows 2 to 4 would hold rock three times in a row.",
      ],
      [
        "The two cells hold the same hand, and it cannot be paper.",
        "So the cells in rows 5 and 6 must be rock.",
      ],
    ]);
    expect(frames[2]?.marks).toEqual({ cells: [at(1, 3), at(2, 3), at(3, 3)], edges: [] });
  });

  test("says which sign the tried filling breaks, and marks the sign and its two cells", () => {
    const trial = defined(framesOf(lastPairSign)[2]);
    expect(texts(trial)).toEqual([
      "If both were rock, the row would have all its rock: every other empty cell would be " +
        "paper, and the × sign between columns 4 and 5 would join two equal hands.",
    ]);
    expect(trial.marks).toEqual({
      cells: [at(1, 3), at(1, 4)],
      edges: [{ row: 1, col: 3, dir: "right" }],
    });
    // The = sign of the pair is pointed at; the broken sign is marked as broken.
    expect(trial.highlight.edges).toEqual([{ row: 1, col: 1, dir: "right" }]);
  });

  test("as a move of a what-if is told in one frame, for both of its cells", () => {
    const sample = sampleSteps.whatIfLastPair;
    const frames = framesOf(sample);
    expect(frames.map((frame) => frame.kind)).toEqual([
      "nudge",
      "assumption",
      "implication",
      "implication",
      "implication",
      "contradiction",
      "conclusion",
    ]);
    const move = defined(frames[2]);
    expect([move.title, ...texts(move)]).toEqual([
      "Then… (1 of 3)",
      "Column 1 may hold paper in 3 cells and holds it in 1, so it needs exactly two more. " +
        "An = sign joins the empty cells in rows 5 and 6: they hold the same hand.",
      "If both were paper, the column would have all its paper: every other empty cell would " +
        "be rock, and rows 2 to 4 would hold rock three times in a row.",
      "So the cells in rows 5 and 6 must be rock.",
    ]);
    // The paper that the column holds is the assumed one; the three cells of the trial are marked.
    expect(move.highlight).toEqual({
      lines: [{ col: 0 }],
      cells: [at(0, 0), at(1, 0), at(2, 0), at(3, 0)],
      edges: [{ row: 4, col: 0, dir: "down" }],
      targets: [at(4, 0), at(5, 0)],
      ghosts: [
        { kind: "place", cell: at(0, 0), hand: 1 },
        { kind: "place", cell: at(4, 0), hand: 0 },
        { kind: "place", cell: at(5, 0), hand: 0 },
      ],
      assumed: at(0, 0),
    });
    expect(move.marks).toBeUndefined();
    const named = texts(move).flatMap((text) => cellsNamed({ col: 0 }, 6, text));
    expect(named.filter((cell) => !marked(move).has(cellKey(cell)))).toEqual([]);
    expect(texts(defined(frames[5]))).toEqual([
      "Now column 2 holds rock three times in a row, in rows 4 to 6.",
    ]);
  });

  describe("as a move of a what-if after another one of its round in its line", () => {
    const { fixture, cells, step } = sampleSteps.whatIfLastPair;

    /** The frame of the last-pair in column 1 after a move of its round that fills `cell`. */
    function after(cell: Cell, hand: Hand): HintFrame {
      const early = structuredClone(step);
      if (early.reason.kind !== "what-if") throw new Error("not a what-if");
      const pair = early.reason.chain.slice(0, 2);
      early.reason.chain = [
        {
          round: 1,
          action: { kind: "place", cell, hand },
          // Whatever gives the hand: the frame of the last-pair does not read it.
          reason: { kind: "pair", line: { col: 0 }, cells: [at(1, 0), at(2, 0)], hand: 1 },
        },
        ...pair,
      ];
      const frames = hintFrames(early, {
        puzzle: fixture.puzzle,
        cells,
        symbols: handSymbols,
        messages: defaultMessages,
      });
      return defined(frames[3]);
    }
    const ghosts = (frame: HintFrame) =>
      frame.highlight.ghosts?.map((ghost) => cellKey(ghost.cell));

    test("keeps a hand that its trial puts there as well, and counts the cells around it", () => {
      const frame = after(at(3, 0), 0);
      expect(ghosts(frame)).toEqual(["0,0", "3,0", "4,0", "5,0"]);
      expect(texts(frame)).toEqual([
        "Column 1 may hold paper in 3 cells and holds it in 1, so it needs exactly two more. " +
          "An =\u00a0sign joins the empty cells in rows 5 and 6: they hold the same hand.",
        "If both were paper, the column would have all its paper: the other empty cell would " +
          "be rock, and rows 2 to 4 would hold rock three times in a row.",
        "So the cells in rows 5 and 6 must be rock.",
      ]);
      // The pair still follows on the board that the frame shows.
      const board = cells.map((row) => [...row]);
      defined(board[0])[0] = 1;
      defined(board[3])[0] = 0;
      if (step.reason.kind !== "what-if") throw new Error("not a what-if");
      for (const implication of step.reason.chain.slice(0, 2)) {
        expect(() => {
          verifyImplication(fixture.puzzle, board, implication);
        }).not.toThrow();
      }
    });

    test("leaves out one more of the hand that it counts", () => {
      const frame = after(at(3, 0), 1);
      expect(ghosts(frame)).toEqual(["0,0", "4,0", "5,0"]);
      expect(texts(frame)[0]).toBe(
        "The cell in row 4 is shown empty again: this step follows from the same board as the " +
          "step that filled it.",
      );
      expect(texts(frame)[2]).toMatch(/every other empty cell would be rock/);
    });
  });
});

describe("a group-count", () => {
  const { groupCount, groupCountTriple, groupCountSharedCap, groupCountAdjacent } = sampleSteps;

  test("tells every kind of group in a frame of its own, then the count", () => {
    expect(framesOf(groupCount).map((frame) => texts(frame))).toEqual([
      [
        "Some groups of empty cells need a hand at least once each. When they use up all that " +
          "the line may still take, its other cells get none.",
        "Look at column 4.",
      ],
      [
        "In column 4, a × sign joins the empty cells in rows 1 and 2: " +
          "exactly one of them is paper.",
      ],
      [
        "In column 4, the empty cells in rows 6 and 7 lie next to the cell in row 5, which " +
          "holds rock. Rock in both would make three in a row, so at least one of them is paper.",
      ],
      [
        "Column 4 already holds paper in 2 cells, and each of these groups holds at least one " +
          "more: rows 1 and 2, rows 6 and 7. That is 4 already, as many as a column may hold. " +
          "Each group therefore holds paper exactly once, and no other cell of the column can " +
          "be paper.",
        "So the cell in row 3 must be rock.",
      ],
    ]);
  });

  test("marks the cells of a group with its sign or with the cell that caps it", () => {
    const [, pairs, capped, count] = framesOf(groupCount);
    expect(pairs?.highlight).toEqual({
      lines: [{ col: 3 }],
      cells: [at(0, 3), at(1, 3)],
      edges: [{ row: 0, col: 3, dir: "down" }],
      groups: [[at(0, 3), at(1, 3)]],
    });
    // The two empty cells and the rock next to them, which is the one filled cell among the
    // three and no part of the group.
    expect(capped?.highlight).toEqual({
      lines: [{ col: 3 }],
      cells: [at(5, 3), at(6, 3), at(4, 3)],
      groups: [[at(5, 3), at(6, 3)]],
    });
    expect(count?.highlight).toEqual({
      lines: [{ col: 3 }],
      cells: [at(3, 3), at(7, 3), at(0, 3), at(1, 3), at(5, 3), at(6, 3)],
      edges: [{ row: 0, col: 3, dir: "down" }],
      groups: [
        [at(0, 3), at(1, 3)],
        [at(5, 3), at(6, 3)],
      ],
      targets: [at(2, 3)],
      ghosts: groupCount.step.actions,
    });
  });

  test("tells three empty cells in a row", () => {
    const frames = framesOf(groupCountTriple);
    expect(frames.slice(1).map((frame) => texts(frame))).toEqual([
      [
        "In row 2, a × sign joins the empty cells in columns 2 and 3: " +
          "exactly one of them is paper.",
      ],
      [
        "In row 2, the cells in columns 5 to 7 are empty. Rock in all three would make three " +
          "in a row, so at least one of them is paper.",
      ],
      [
        "Row 2 already holds paper in 2 cells, and each of these groups holds at least one " +
          "more: columns 2 and 3, columns 5 to 7. That is 4 already, as many as a row may hold. " +
          "Each group therefore holds paper exactly once, and no other cell of the row can " +
          "be paper.",
        "So the cell in column 8 must be rock.",
      ],
    ]);
    expect(frames[2]?.highlight).toEqual({
      lines: [{ row: 1 }],
      cells: [at(1, 4), at(1, 5), at(1, 6)],
      groups: [[at(1, 4), at(1, 5), at(1, 6)]],
    });
  });

  test("tells two pairs of one kind in one sentence, each with the cell that caps it", () => {
    const frames = framesOf(groupCountSharedCap);
    expect(frames.slice(1).map((frame) => texts(frame))).toEqual([
      [
        "In row 5, each of these pairs of empty cells lies next to a cell that holds rock: " +
          "columns 2 and 3 (next to column 4), columns 5 and 6 (next to column 4). Rock in both " +
          "cells of a pair would make three in a row, so each pair holds paper at least once.",
      ],
      [
        "Row 5 already holds paper in 2 cells, and each of these groups holds at least one " +
          "more: columns 2 and 3, columns 5 and 6. That is 4 already, as many as a row may hold. " +
          "Each group therefore holds paper exactly once, and no other cell of the row can " +
          "be paper.",
        "So the cell in column 8 must be rock.",
      ],
    ]);
    // The cap of both pairs is marked once.
    expect(frames[1]?.highlight.cells).toEqual([at(4, 1), at(4, 2), at(4, 3), at(4, 4), at(4, 5)]);
  });

  test("keeps two pairs side by side apart: each is a group of its own", () => {
    // Four empty cells in a run between two rocks. Their marks are the same, so only
    // the groups of the highlight, which the board outlines one by one, say where one
    // pair ends and the next one begins.
    const frames = framesOf(groupCountAdjacent);
    expect(frames.slice(1).map((frame) => texts(frame))).toEqual([
      [
        "In row 1, each of these pairs of empty cells lies next to a cell that holds rock: " +
          "columns 3 and 4 (next to column 2), columns 5 and 6 (next to column 7). Rock in both " +
          "cells of a pair would make three in a row, so each pair holds paper at least once.",
      ],
      [
        "Row 1 already holds paper in 3 cells, and each of these groups holds at least one " +
          "more: columns 3 and 4, columns 5 and 6. That is 5 already, as many as a row may hold. " +
          "Each group therefore holds paper exactly once, and no other cell of the row can " +
          "be paper.",
        "So the cell in column 10 must be rock.",
      ],
    ]);
    const pairs = [
      [at(0, 2), at(0, 3)],
      [at(0, 4), at(0, 5)],
    ];
    expect(frames[1]?.highlight).toEqual({
      lines: [{ row: 0 }],
      cells: [at(0, 2), at(0, 3), at(0, 1), at(0, 4), at(0, 5), at(0, 6)],
      groups: pairs,
    });
    expect(frames[2]?.highlight).toEqual({
      lines: [{ row: 0 }],
      cells: [at(0, 0), at(0, 7), at(0, 8), at(0, 2), at(0, 3), at(0, 4), at(0, 5)],
      groups: pairs,
      targets: [at(0, 9)],
      ghosts: groupCountAdjacent.step.actions,
    });
  });

  test("told in one frame, it lists all its groups with their signs and the cells that cap them", () => {
    // An engine never uses a group-count in a chain and the reader of hints
    // refuses one; the frames tell what they are given. Only the frame of the
    // move is read: the chain around it proves nothing.
    const { fixture, cells, step } = groupCount;
    const chained: Step = {
      technique: "what-if-short",
      actions: [{ kind: "place", cell: at(0, 0), hand: 0 }],
      reason: {
        kind: "what-if",
        cell: at(0, 0),
        assumed: 1,
        chain: [{ round: 1, action: defined(step.actions[0]), reason: step.reason }],
        contradiction: {
          kind: "rule",
          violation: { kind: "quota", line: { row: 0 }, hand: 1, count: 5 },
        },
      },
    };
    const [frame] = hintFrames(chained, {
      puzzle: fixture.puzzle,
      cells,
      symbols: handSymbols,
      messages: defaultMessages,
    }).filter((item) => item.kind === "implication");
    expect(texts(defined(frame))).toEqual(
      framesOf(groupCount)
        .slice(1)
        .flatMap((stage) => texts(stage)),
    );
    expect(defined(frame).highlight).toEqual({
      lines: [{ col: 3 }],
      cells: [at(3, 3), at(7, 3), at(0, 3), at(1, 3), at(5, 3), at(6, 3), at(4, 3)],
      edges: [{ row: 0, col: 3, dir: "down" }],
      groups: [
        [at(0, 3), at(1, 3)],
        [at(5, 3), at(6, 3)],
      ],
      targets: [at(2, 3)],
      ghosts: [
        { kind: "place", cell: at(0, 0), hand: 1 },
        { kind: "place", cell: at(2, 3), hand: 0 },
      ],
      assumed: at(0, 0),
    });
  });

  test.each([groupCount, groupCountTriple, groupCountSharedCap, groupCountAdjacent])(
    "$name lists the groups of each kind in the frame of that kind, and all of them with the count",
    (sample) => {
      const { reason } = sample.step;
      if (reason.kind !== "group-count") throw new Error("not a group-count");
      const { line } = reason;
      const position = (cell: Cell) => ("row" in line ? cell.col : cell.row);
      const frames = framesOf(sample).slice(1);
      const keys = (groups: readonly (readonly Cell[])[] | undefined) =>
        (groups ?? []).map((cells) => cells.map(cellKey).join(" "));
      const kinds = [
        reason.pairs.map((edge) => edgeEnds(edge)),
        reason.capped.map(({ cells }) => cells),
        reason.triples,
      ].filter((list) => list.length > 0);
      frames.slice(0, -1).forEach((frame, index) => {
        expect(keys(frame.highlight.groups)).toEqual(keys(kinds[index]));
      });
      // With the count: every group, from the start of the line to its end.
      const all = defined(frames.at(-1)).highlight.groups ?? [];
      expect(new Set(keys(all))).toEqual(new Set(keys(kinds.flat())));
      const starts = all.map((cells) => position(defined(cells[0])));
      expect(starts).toEqual([...starts].sort((a, b) => a - b));
      for (const frame of frames) {
        for (const cells of frame.highlight.groups ?? []) {
          // Two or three empty cells next to each other, all of them marked as cells too.
          const places = cells.map(position);
          expect(places).toEqual(places.map((_, offset) => defined(places[0]) + offset));
          for (const cell of cells) {
            expect(handAt(sample.cells, cell)).toBeNull();
            expect((frame.highlight.cells ?? []).map(cellKey)).toContain(cellKey(cell));
          }
        }
        // No cell lies in two groups.
        const inGroups = (frame.highlight.groups ?? []).flat().map(cellKey);
        expect(new Set(inGroups).size).toBe(inGroups.length);
      }
    },
  );

  test.each([groupCount, groupCountTriple, groupCountSharedCap, groupCountAdjacent])(
    "$name says exactly once of a pair without a sign or of a triple only after the count",
    (sample) => {
      const { reason } = sample.step;
      if (reason.kind !== "group-count") throw new Error("not a group-count");
      const frames = framesOf(sample).slice(1);
      const kinds = frames.slice(0, -1);
      // One frame for every kind of group that the line has, the x pairs first.
      const present = [reason.pairs, reason.capped, reason.triples].filter(
        (list) => list.length > 0,
      );
      expect(kinds).toHaveLength(present.length);
      kinds.forEach((frame, index) => {
        const said = texts(frame).join(" ");
        const signed = present[index] === reason.pairs;
        expect(said.includes("exactly on")).toBe(signed);
        expect(said.includes("at least on")).toBe(!signed);
        expect(frame.highlight.targets).toBeUndefined();
        expect(frame.highlight.ghosts).toBeUndefined();
      });
      expect(texts(defined(frames.at(-1)))[0]).toMatch(/at least one more.*exactly once/);
    },
  );

  test.each([groupCount, groupCountTriple, groupCountSharedCap, groupCountAdjacent])(
    "$name marks empty cells as groups and filled cells as what holds the hand or caps a pair",
    (sample) => {
      const { reason } = sample.step;
      if (reason.kind !== "group-count") throw new Error("not a group-count");
      const frames = framesOf(sample).slice(1);
      const caps = new Set(reason.capped.map(({ cap }) => cellKey(cap)));
      for (const frame of frames.slice(0, -1)) {
        for (const cell of frame.highlight.cells ?? []) {
          expect(handAt(sample.cells, cell) !== null).toBe(caps.has(cellKey(cell)));
        }
      }
      const counted = new Set(reason.cells.map(cellKey));
      for (const cell of defined(frames.at(-1)).highlight.cells ?? []) {
        expect(handAt(sample.cells, cell) !== null).toBe(counted.has(cellKey(cell)));
      }
    },
  );
});

describe("stuckFrame", () => {
  test("offers to reveal the cell it is given", () => {
    expect(stuckFrame(at(1, 2), defaultMessages)).toEqual({
      kind: "stuck",
      title: "No hint available",
      pieces: [
        {
          kind: "text",
          text:
            "No technique finds the next step on this board. " +
            "You can reveal the marked cell instead.",
        },
      ],
      highlight: { targets: [at(1, 2)] },
    });
  });
});
