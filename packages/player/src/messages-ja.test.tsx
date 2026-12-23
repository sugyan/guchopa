import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { Player } from "./components/Player.js";
import { PuzzleApp } from "./components/PuzzleApp.js";
import type { Cell } from "./engine/types.js";
import type { HintPiece } from "./hint/frame.js";
import { hintFrames, stuckFrame } from "./hint/frames.js";
import { japaneseMessages } from "./messages-ja.js";
import { defaultMessages, type CellDescription, type Messages } from "./messages.js";
import { handSymbols, japaneseHandSymbols } from "./symbols/hands.js";
import type { SymbolSet } from "./symbols/types.js";
import { createFixtureEngine } from "./testing/fixture-engine.js";
import { fixtures } from "./testing/fixtures.js";
import { allSampleSteps } from "./testing/steps.js";
import { threeHandSampleSteps } from "./testing/three-hand-samples.js";

const english = { messages: defaultMessages, symbols: handSymbols };
const japanese = { messages: japaneseMessages, symbols: japaneseHandSymbols };

const samples = [...allSampleSteps, ...Object.values(threeHandSampleSteps)];

/** The names of the three hands in both languages. */
const HANDS = handSymbols.hands.map(({ label }, hand) => ({
  english: label,
  japanese: japaneseHandSymbols.hands[hand]?.label ?? "",
}));

/** A row, a column or a list of them: "columns 2, 3 and 5", "rows 2 to 4", "2・3・5列目", "2〜4行目". */
const ENGLISH_PLACES = /\b(row|column)s? (\d+(?:(?:, | and | to |–)\d+)*)/gi;
const JAPANESE_PLACES = /(\d+(?:[・〜]\d+)*)(行|列)目/g;
const JAPANESE_CELL = /(\d+)行(\d+)列/g;

/** The rows, the columns and the hands that a text of either language names. */
function named(text: string): string[] {
  const all = (noun: string, list: string) =>
    [...list.matchAll(/\d+/g)].map(([number]) => `${noun} ${number}`);
  return [
    ...new Set([
      ...[...text.matchAll(ENGLISH_PLACES)].flatMap(([, noun = "", list = ""]) =>
        all(noun.toLowerCase(), list),
      ),
      ...[...text.matchAll(JAPANESE_PLACES)].flatMap(([, list = "", noun]) =>
        all(noun === "行" ? "row" : "column", list),
      ),
      ...[...text.matchAll(JAPANESE_CELL)].flatMap(([, row = "", col = ""]) => [
        ...all("row", row),
        ...all("column", col),
      ]),
      ...HANDS.filter(
        (hand) => text.toLowerCase().includes(hand.english) || text.includes(hand.japanese),
      ).map((hand) => hand.english),
    ]),
  ].sort();
}

/** The numbers of a text that are no places. */
function counted(text: string): string[] {
  const rest = [ENGLISH_PLACES, JAPANESE_PLACES, JAPANESE_CELL].reduce(
    (left, places) => left.replaceAll(places, ""),
    text,
  );
  return [...rest.matchAll(/\d+/g)].map(([number]) => number);
}

/** Holds a Japanese text to the English one: the same places and hands, and none of its numbers lost. */
function expectSame(translated: string, original: string): void {
  expect(named(translated), `${original}\n${translated}`).toEqual(named(original));
  expect(counted(translated), `${original}\n${translated}`).toEqual(
    expect.arrayContaining(counted(original)),
  );
}

/** Holds a text to the rules at the top of `messages-ja.ts`. */
function expectJapanese(text: string): void {
  // Only the keys of a keyboard have Latin names.
  expect(text.replaceAll(/Ctrl\+Z|Backspace|\b[NRPS]\b/g, "")).not.toMatch(/[a-z]/i);
  expect(text).not.toMatch(/\s/);
  // "もう2つ" would be two more.
  expect(text).not.toMatch(/もう\d/);
}

/** Everything a piece of a frame says. */
function textsOf(piece: HintPiece): string[] {
  switch (piece.kind) {
    case "text":
    case "conclusion":
      return [piece.text];
    case "list":
      return piece.items;
    case "completions":
    case "fits":
      return piece.rows.map(({ label }) => label);
    case "units":
      return piece.units.flatMap(({ name, ways }) => [name, ...ways.map(({ label }) => label)]);
  }
}

describe("the Japanese hints", () => {
  it.each(samples)("say of $name what the English ones say", ({ fixture, cells, step }) => {
    const { puzzle } = fixture;
    const originals = hintFrames(step, { puzzle, cells, ...english });
    const frames = hintFrames(step, { puzzle, cells, ...japanese });
    expect(frames).toHaveLength(originals.length);
    for (const [index, { title, pieces }] of frames.entries()) {
      expectJapanese(title);
      const texts = pieces.flatMap(textsOf);
      const expected = originals[index]?.pieces.flatMap(textsOf) ?? [];
      expect(texts).toHaveLength(expected.length);
      for (const [at, text] of texts.entries()) {
        expectJapanese(text);
        expectSame(text, expected[at] ?? "");
      }
    }
  });

  it("are sentences, but for the names", () => {
    for (const { name, description } of Object.values(japaneseMessages.hints.technique)) {
      expectJapanese(name);
      expect(name).not.toMatch(/。/);
      expectJapanese(description);
      expect(description).toMatch(/。$/);
    }
    const names = Object.values(japaneseMessages.hints.technique).map(({ name }) => name);
    expect(new Set(names).size).toBe(names.length);
    for (const text of stuckFrame({ row: 0, col: 1 }, japaneseMessages).pieces.flatMap(textsOf)) {
      expectJapanese(text);
      expect(text).toMatch(/。$/);
    }
  });
});

const row = { row: 0 };
const col = { col: 5 };

function at(r: number, c: number): Cell {
  return { row: r, col: c };
}

/** Cells of the first row by their columns, counted from one. */
function inRow(...columns: number[]): Cell[] {
  return columns.map((column) => at(0, column - 1));
}

/** Cells of the sixth column by their rows, counted from one. */
function inCol(...rows: number[]): Cell[] {
  return rows.map((number) => at(number - 1, 5));
}

/** Two cells of the first row by their columns, counted from one. */
function pair(first: number, second: number): readonly [Cell, Cell] {
  return [at(0, first - 1), at(0, second - 1)];
}

type Say = (messages: Messages, hands: readonly [string, string, string]) => string;

/** What the texts say where the sample steps do not lead, with the Japanese text of each. */
const cases: [Say, string][] = [
  [
    ({ hints }, [rock]) =>
      hints.crossPairs({ line: row, pairs: [pair(1, 2), pair(4, 5)], hand: rock }),
    "1行目では、1・2列目と4・5列目の空きマスが、それぞれ「×」でつながっています。どの組にも、グーはちょうど1つ入ります。",
  ],
  [
    ({ hints }, [rock]) =>
      hints.crossPairs({ line: row, pairs: [pair(1, 2), pair(4, 5), pair(7, 8)], hand: rock }),
    "1行目では、1・2列目、4・5列目、7・8列目の空きマスが、それぞれ「×」でつながっています。どの組にも、グーはちょうど1つ入ります。",
  ],
  [
    ({ hints }, [rock]) =>
      hints.blocks({ line: col, blocks: [inCol(1, 2, 3, 4), inCol(5, 6, 7, 8)], hand: rock }),
    "6列目では、1〜4行目と5〜8行目がそれぞれ空いていて、どの組も真ん中の2マスが「=」でつながっています。この2マスがどちらの手でも、その両どなりはもう片方の手になるので、どの組にもグーはちょうど2つ入ります。",
  ],
  [
    ({ hints }, [, paper]) => hints.usedUp({ line: row, hand: paper, count: 0, quota: 3 }),
    "これで3つになり、この行に入る数をすべて使い切ります。",
  ],
  [
    ({ hints }, [, paper]) =>
      hints.lastPair({ line: col, hand: paper, count: 0, quota: 2, pair: [at(2, 5), at(3, 5)] }),
    "6列目に入るパーは2つで、まだ1つもありません。残りはちょうど2つです。3・4行目の空きマスは「=」でつながっているので、同じ手が入ります。",
  ],
  [
    ({ hints }, [rock, paper]) =>
      hints.lastPairTrial({
        line: row,
        hand: rock,
        other: paper,
        rest: 1,
        flaw: { kind: "triple", cells: inRow(3, 4, 5), hand: paper },
      }),
    "どちらもグーだとすると、この行のグーはそれで全部です。残りの空きマスはパーになり、3〜5列目にパーが3つ続いてしまいます。",
  ],
  [
    ({ hints }, [rock, paper]) =>
      hints.lastPairTrial({
        line: row,
        hand: rock,
        other: paper,
        rest: 0,
        flaw: { kind: "triple", cells: inRow(3, 4, 5), hand: rock },
      }),
    "どちらもグーだとすると、3〜5列目にグーが3つ続いてしまいます。",
  ],
  [
    ({ hints }, [rock, paper]) =>
      hints.lastPairTrial({
        line: row,
        hand: rock,
        other: paper,
        rest: 2,
        flaw: { kind: "sign", sign: "same", pair: pair(4, 5) },
      }),
    "どちらもグーだとすると、この行のグーはそれで全部です。残りの空きマスはすべてパーになり、「=」でつながった4・5列目が違う手になってしまいます。",
  ],
  [
    ({ hints }, [rock, paper]) =>
      hints.emptyTriples({
        line: col,
        triples: [inCol(1, 2, 3), inCol(5, 6, 7)],
        hand: paper,
        other: rock,
      }),
    "6列目では、1〜3行目と5〜7行目に、それぞれ空きマスが3つ続いています。3つともグーにすると続いてしまうので、どの組にもパーが少なくとも1つ入ります。",
  ],
  [
    ({ hints }, [, paper]) =>
      hints.groupCount({ line: row, hand: paper, count: 3, quota: 4, groups: [inRow(5, 6, 7)] }),
    "1行目には、すでにパーが3つあります。5〜7列目の空きマスにも少なくとも1つ入ります。合わせると4つになり、この行に入る数をすべて使い切ります。つまり、そのマスに入るパーはちょうど1つで、この行のほかのマスにパーは入りません。",
  ],
  [
    ({ hints }, [rock]) =>
      hints.groupCount({
        line: col,
        hand: rock,
        count: 0,
        quota: 2,
        groups: [inCol(1, 2), inCol(4, 5, 6)],
      }),
    "6列目には、まだグーがありません。次の組に、それぞれ少なくとも1つ入ります：1・2行目、4〜6行目。これだけで2つになり、この列に入る数をすべて使い切ります。つまり、どの組にもグーはちょうど1つ入り、この列のほかのマスにグーは入りません。",
  ],
  [
    ({ hints }, [rock, paper]) =>
      hints.lineEnumeration({
        line: col,
        total: 1,
        needs: [
          { hand: rock, count: 2 },
          { hand: paper, count: 1 },
        ],
        signs: [],
        agreeing: 3,
      }),
    "6列目に入るのは、あとグー2つとパー1つです。同じ手が3つ続かない埋め方は、1通りしかありません。",
  ],
  [
    ({ hints }, [rock, paper]) =>
      hints.lineEnumeration({
        line: row,
        total: 2,
        needs: [
          { hand: rock, count: 2 },
          { hand: paper, count: 1 },
        ],
        signs: [
          { sign: "same", pair: pair(1, 2) },
          { sign: "differ", pair: pair(4, 5) },
        ],
        agreeing: 1,
      }),
    "1行目に入るのは、あとグー2つとパー1つです。1・2列目の間の「=」と4・5列目の間の「×」に合い、同じ手が3つ続かない埋め方は、2通りしかありません。印のついたマスの手は、どの埋め方でも変わりません。",
  ],
  [
    ({ hints }) => hints.sameBoard({ line: row, cells: inRow(2, 5), steps: 2 }),
    "2・5列目のマスは、いったん空きに戻してあります。ここで使うのは、そのマスが埋まる前の盤面だからです。",
  ],
  // From ten on the counter is another one.
  [
    ({ hints }, [rock]) => hints.brokenQuota({ line: row, hand: rock, count: 10, quota: 8 }),
    "すると、1行目のグーが10個になってしまいます。入るのは8つまでです。",
  ],
  [
    ({ hints }) => hints.brokenSign({ line: row, sign: "same", pair: pair(3, 4) }),
    "すると、1行目の「=」でつながった3・4列目が、違う手になってしまいます。",
  ],
  [
    ({ hints: { threeHands } }, [rock]) =>
      threeHands.excluded({
        cells: inRow(2, 4),
        hand: rock,
        about: { kind: "both", line: row },
        links: [],
        bar: {
          kind: "differ",
          neighbour: { cell: at(0, 2), side: "right" },
          hand: rock,
        },
      }),
    "2・4列目のマスにグーは入りません。右のマスがグーなので、間の「×」に合わなくなります。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.excluded({
        cells: inRow(2),
        hand: paper,
        about: { kind: "place", line: row },
        links: [{ cell: at(1, 1), side: "below", relation: "loses", before: paper, hand: rock }],
        bar: { kind: "differ", neighbour: { cell: at(1, 2), side: "right" }, hand: rock },
      }),
    "2列目には入りません。入れると、下のマスはパーに負けるグーになります。でも、2行3列のマスがグーなので、間の「×」に合わなくなります。",
  ],
  [
    ({ hints: { threeHands } }, [rock, , scissors]) =>
      threeHands.excluded({
        cells: inRow(2),
        hand: scissors,
        about: { kind: "place", line: row },
        links: [{ cell: at(1, 1), side: "below", relation: "beats", before: scissors, hand: rock }],
        bar: {
          kind: "pair-capped",
          neighbour: { cell: at(2, 1), side: "below" },
          line: { col: 1 },
          cap: at(3, 1),
          hand: rock,
        },
      }),
    "2列目には入りません。入れると、下のマスはチョキに勝つグーになります。でも、「=」でつながった3行2列のマスもグーになり、2列目の4行目と合わせて3つ続いてしまいます。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.excludedToo({
        line: row,
        items: [
          { cell: at(0, 1), hand: rock },
          { cell: at(0, 3), hand: paper },
        ],
      }),
    "これで、2列目のマスのグーと4列目のマスのパーも消えます。",
  ],
  [
    ({ hints: { threeHands } }, [rock]) =>
      threeHands.groups({
        line: row,
        hand: rock,
        groups: [inRow(1, 2), inRow(4, 5, 6)],
        singles: false,
      }),
    "1・2列目と4〜6列目の空きマスは、それぞれ記号でつながった組です。組の中では、1マスの手が決まれば、残りも決まります。どの組にも、はじめのマスの手によって3通りの埋め方があります。埋め方の横の数字は、そこに入るグーの数です。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.miscounted({
        line: row,
        cells: inRow(2, 3),
        ways: [[rock, rock]],
        hand: rock,
        count: 2,
        rest: 0,
        need: 1,
        excess: true,
        alone: false,
      }) + threeHands.wayOut({ line: row, cells: inRow(2, 3), hands: [paper, rock] }),
    "2・3列目が「グー・グー」だと、グーは2つ入ります。それだけで多すぎます。だから、2・3列目の「パー・グー」は使えません。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.miscounted({
        line: row,
        cells: inRow(2, 3, 4),
        ways: [
          [paper, rock, paper],
          [paper, paper, rock],
        ],
        hand: rock,
        count: 1,
        rest: 0,
        need: 2,
        excess: false,
        alone: true,
      }),
    "2〜4列目が「パー・グー・パー」か「パー・パー・グー」だと、グーは1つだけで、ほかに空きマスはありません。足りません。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.miscounted({
        line: col,
        cells: inCol(2),
        ways: [[paper]],
        hand: rock,
        count: 0,
        rest: 0,
        need: 1,
        excess: false,
        alone: false,
      }),
    "2行目のマスがパーだと、グーは1つも入らず、ほかの空きマスには入りません。足りません。",
  ],
  [
    ({ hints: { threeHands } }, [rock]) =>
      threeHands.fits({ line: row, hand: rock, need: 2, total: 3, grouped: false, out: true }),
    "1行目には、グーがあと2つ必要です。すでにグーが入らないとわかったマスを除いて、3つ続かないように入れる方法は、3通りしかありません：",
  ],
  [
    ({ hints: { threeHands } }, [rock]) =>
      threeHands.neverThere({ line: row, cells: inRow(2, 4, 5), hand: rock, total: 3 }),
    "どの入れ方でも、2・4・5列目にグーは入りません。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.unfitting({
        line: row,
        cells: inRow(2, 3),
        ways: [
          [rock, paper],
          [paper, rock],
        ],
        total: 3,
      }),
    "2・3列目の「グー・パー」か「パー・グー」に合う入れ方は、この中にありません。",
  ],
  [
    ({ hints: { threeHands } }, [rock, paper]) =>
      threeHands.lineFit({
        line: row,
        total: 1,
        needs: [
          { hand: rock, count: 1 },
          { hand: paper, count: 2 },
        ],
        signs: true,
        out: false,
        agreeing: inRow(2, 3),
        losing: 0,
      }),
    "1行目に入るのは、あとグー1つとパー2つです。印のついた記号に合わせ、同じ手が3つ続かないようにすると、埋め方は1通りしかありません。",
  ],
  [
    ({ hints: { threeHands } }) => threeHands.shownEmpty({ cells: [at(0, 1), at(2, 3)], steps: 1 }),
    "1行2列・3行4列のマスは、いったん空きに戻してあります。ここで使うのは、そのマスが埋まる前の盤面だからです。",
  ],
  [
    ({ hints: { threeHands } }, [rock]) =>
      threeHands.noPlace({ line: row, hand: rock, need: 2, free: 1 }),
    "これでグーの入るマスは1つしか残りませんが、あと2つ必要です。この行は埋められません。",
  ],
  [
    ({ help }, [rock, , scissors]) =>
      help.winSignsExample([
        { line: row, winner: rock },
        { line: col, winner: scissors },
      ]),
    "開いているほうが勝つ手です：1行目はグー、6列目はチョキ。",
  ],
];

function handsOf({ hands: [rock, paper, scissors] }: SymbolSet): readonly [string, string, string] {
  return [rock.label, paper.label, scissors.label];
}

describe("Japanese texts", () => {
  it.each(cases)("%# say what the English ones say", (say, expected) => {
    const text = say(japaneseMessages, handsOf(japaneseHandSymbols));
    expect(text).toBe(expected);
    expectJapanese(text);
    expectSame(text, say(defaultMessages, handsOf(handSymbols)));
  });

  it("describe a cell with everything that belongs to it", () => {
    const cell: CellDescription = {
      row: 1,
      col: 2,
      hand: null,
      candidates: [],
      given: false,
      flagged: false,
      conflict: false,
      signs: [],
    };
    expect(japaneseMessages.cellLabel(cell)).toBe("2行3列、空き");
    expect(
      japaneseMessages.cellLabel({
        ...cell,
        hand: "グー",
        given: true,
        conflict: true,
        signs: [{ relation: "same", neighbour: "right" }],
      }),
    ).toBe("2行3列、グー、はじめからある手、ルール違反。右のマスと同じ手");
    expect(
      japaneseMessages.cellLabel({
        ...cell,
        candidates: ["グー", "チョキ"],
        signs: [
          { relation: "differ", neighbour: "left" },
          { relation: "wins", neighbour: "above" },
          { relation: "loses", neighbour: "below" },
        ],
      }),
    ).toBe(
      "2行3列、空き、候補はグーとチョキ。左のマスと違う手、上のマスに勝つ手、下のマスに負ける手",
    );
    expect(japaneseMessages.cellLabel({ ...cell, hand: "パー", flagged: true })).toBe(
      "2行3列、パー、間違い",
    );
  });

  it("count checks, hints and mistakes", () => {
    expect(japaneseMessages.checkResult(0)).toBe("いまのところ、間違いはありません。");
    expect(japaneseMessages.checkResult(12)).toBe("間違っている手が12か所あります。");
    expect(japaneseMessages.solvedDetail({ checks: 0, hints: 0 })).toBe(
      "チェックもヒントも使わずに解きました。",
    );
    expect(japaneseMessages.solvedDetail({ checks: 0, hints: 2 })).toBe("ヒントを2回使いました。");
    expect(japaneseMessages.solvedDetail({ checks: 1, hints: 2 })).toBe(
      "チェックを1回、ヒントを2回使いました。",
    );
  });

  it("name the settings of a puzzle and say when none was found", () => {
    const { app, difficulty } = japaneseMessages;
    const parts = { size: 6, style: "sign-heavy" } as const;
    expect(app.summary({ ...parts, difficulty: difficulty.expert })).toEqual([
      "6×6",
      "記号多め",
      "激ムズ",
    ]);
    expect(app.shownLabel({ ...parts, difficulty: null, seed: "42" })).toBe(
      "問題：6×6、記号多め、難易度の指定なし、シード42",
    );
    const missing = { difficulty: difficulty.master, seed: "42" };
    expect(app.targetNotReached({ ...missing, fixed: true })).toMatch(
      /^シード42では、「極限」の問題が見つかりませんでした。/,
    );
    expect(app.targetNotReached({ ...missing, fixed: false })).toMatch(/^このシードでは、/);
  });
});

describe("the Japanese hands", () => {
  it("are drawn like the default ones", () => {
    expect(handsOf(japaneseHandSymbols)).toEqual(["グー", "パー", "チョキ"]);
    expect(japaneseHandSymbols.hands.map(({ render }) => render)).toEqual(
      handSymbols.hands.map(({ render }) => render),
    );
  });
});

/** Every text on the page, together with the names that only assistive technology hears. */
function pageTexts(): string[] {
  return [document.body, ...document.body.querySelectorAll("*")].flatMap((element) => [
    ...["aria-label", "placeholder", "title"].flatMap((name) => element.getAttribute(name) ?? []),
    ...[...element.childNodes].flatMap((node) =>
      node.nodeType === Node.TEXT_NODE ? (node.textContent ?? "").trim() : [],
    ),
  ]);
}

function expectJapanesePage(): void {
  const texts = pageTexts().filter((text) => text !== "");
  expect(texts.length).toBeGreaterThan(0);
  texts.forEach(expectJapanese);
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

describe("the components in Japanese", () => {
  it("leave no English in the form", async () => {
    const user = userEvent.setup();
    render(<PuzzleApp engine={createFixtureEngine({ randomSeed: () => "0" })} {...japanese} />);
    const form = await screen.findByRole("form", { name: "新しい問題" });
    const games = within(form).getByRole("group", { name: "使う手" });
    expect(within(games).getByRole("radio", { name: "グー・パー・チョキ" })).toBeVisible();
    expectJapanesePage();
    await user.type(within(form).getByLabelText("シード"), "-1");
    await user.click(button("問題を作る"));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      /^シードは0から\d+までの整数です。$/,
    );
    expectJapanesePage();
  });

  it.each([
    ["two", fixtures.easy6],
    ["three", fixtures.threeMixedEasy6],
  ])("leave no English in a game with %s hands", async (_, { puzzle, solution }) => {
    const user = userEvent.setup();
    render(
      <Player
        puzzle={puzzle}
        solution={solution}
        difficulty="expert"
        engine={createFixtureEngine()}
        onNewPuzzle={() => undefined}
        {...japanese}
      />,
    );
    expect(screen.getByRole("grid", { name: "盤面（6×6）" })).toBeVisible();
    expect(screen.getByText("難易度：激ムズ")).toBeInTheDocument();
    expectJapanesePage();

    await user.click(button("ヒント"));
    await screen.findByRole("region", { name: "ヒント" });
    while (screen.queryByRole("button", { name: "次へ" }) !== null) {
      expectJapanesePage();
      await user.click(button("次へ"));
    }
    expectJapanesePage();
    await user.click(button("反映"));
    await user.click(button("チェック"));
    expect(screen.getByText("いまのところ、間違いはありません。")).toBeInTheDocument();
    expectJapanesePage();

    await user.click(button("リセット"));
    const dialog = screen.getByRole("dialog", { name: "リセットしますか？" });
    expectJapanesePage();
    await user.click(within(dialog).getByRole("button", { name: "キャンセル" }));
    await user.click(button("新しい問題"));
    expect(screen.getByRole("dialog", { name: "新しい問題に移りますか？" })).toBeVisible();
    expectJapanesePage();
    await user.click(button("キャンセル"));

    await user.click(button("遊び方"));
    expect(screen.getByRole("dialog", { name: "遊び方" })).toBeVisible();
    expectJapanesePage();
  });
});
