import { render } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it } from "vitest";
import { defaultMessages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import { isMarked, markedMessages, markedSymbols, unmarkedNames, unmarkedTexts } from "./marked.js";

const { app, hints, undo } = markedMessages(defaultMessages);

describe("the marked messages", () => {
  it("have their marks around every text, wherever it stands in the set", () => {
    expect(undo).toBe("⟦Undo⟧");
    expect(hints.technique.pair.name).toBe("⟦Pair⟧");
    expect(hints.progress(1, 2)).toBe("⟦Step 1 of 2⟧");
    expect(app.summary({ hands: 2, size: 6, style: "mixed", difficulty: null })).toEqual([
      "⟦6\u00a0×\u00a06⟧",
      "⟦Mixed⟧",
      "⟦Any difficulty⟧",
    ]);
    const parts = {
      cells: [{ row: 0, col: 0 }],
      hand: "rock",
      about: { kind: "cell" },
      links: [
        { cell: { row: 0, col: 1 }, side: "right", relation: "same", before: "rock", hand: "rock" },
      ],
      bar: { kind: "noted", hand: "rock" },
    } as const;
    const [lead, links, end] = hints.threeHands.excludedAlong(parts);
    for (const text of [lead, links?.[0], end]) expect(text).toMatch(/^⟦[^⟦⟧]+⟧$/);
  });

  it("have the names of the hands between marks of their own", () => {
    const { hands } = markedSymbols(handSymbols);
    expect(hands.map(({ label }) => label)).toEqual(["⟪rock⟫", "⟪paper⟫", "⟪scissors⟫"]);
    expect(hands.map(({ render: draw }) => draw)).toEqual(
      handSymbols.hands.map(({ render: draw }) => draw),
    );
  });
});

describe("a text that is marked as a whole", () => {
  it.each(["⟦Undo⟧", "⟪rock⟫", "⟦⟪rock⟫ or ⟪paper⟫⟧", "⟦Undo ↶⟧", "⟦⟧"])("is %s", (text) => {
    expect(isMarked(text)).toBe(true);
  });

  it.each([
    "",
    " ",
    "rock",
    "⟪rock⟫ and ⟪paper⟫",
    "⟪rock⟫⟪paper⟫",
    "⟪rock⟫,",
    "a ⟪rock⟫",
    "⟦Undo",
    "Undo⟧",
    "⟧Undo⟦",
  ])("is not “%s”", (text) => {
    expect(isMarked(text)).toBe(false);
  });
});

/** Renders something and returns the element around it. */
function outer(content: ReactNode): Element {
  const { container } = render(<div className="outer">{content}</div>);
  const element = container.firstElementChild;
  if (element === null) throw new Error("nothing was rendered");
  return element;
}

describe("the texts without marks", () => {
  const found = (content: ReactNode) => unmarkedTexts(outer(content));

  it("are none where all that is said has its marks, nor for a number and white space", () => {
    const content = (
      <>
        <p title="⟦Undo⟧">⟦Fill every cell with ⟪rock⟫ or ⟪paper⟫.⟧</p>
        <p>
          {"⟦one⟧"}
          {"⟦ ⟧"}
          {"⟦two⟧"}
        </p>
        <p>
          {"⟦Seed "}
          <b>12</b>
          {"⟧"}
        </p>
        <span aria-label="3">12</span> <img alt="" />
        <style>{".rock {}"}</style>
      </>
    );
    expect(found(content)).toEqual([]);
  });

  it.each([
    ["a word", <b key="">Undo</b>, "Undo", "b"],
    ["a sign", <b key="">?</b>, "?", "b"],
    ["a word beside a marked one", <b key="">Undo ⟦Undo⟧</b>, "Undo ⟦Undo⟧", "b"],
    ["a space between two texts", <b key="">⟦one⟧ ⟦two⟧</b>, "⟦one⟧ ⟦two⟧", "b"],
    ["a number beside a text", <b key="">⟦Seed⟧5</b>, "⟦Seed⟧5", "b"],
    ["a name that no message tells", <b key="">⟦Note⟧: ⟪rock⟫</b>, "⟦Note⟧: ⟪rock⟫", "b"],
    ["a text that is cut off", <b key="">⟦Undo</b>, "⟦Undo", "b"],
    ["a label", <b key="" aria-label="Undo" />, "Undo", "b [aria-label]"],
    ["a label of two texts", <b key="" aria-label="⟦a⟧, ⟦b⟧" />, "⟦a⟧, ⟦b⟧", "b [aria-label]"],
    ["a tooltip", <b key="" title="Undo" />, "Undo", "b [title]"],
    ["a hint in a field", <input key="" placeholder="any" />, "any", "input [placeholder]"],
    ["a text for a picture", <img key="" alt="a hand" />, "a hand", "img [alt]"],
    ["a separator", <b key="" data-separator="·" />, "·", "b [data-separator]"],
  ])("name %s with its place", (_, content, text, place) => {
    expect(found(<p className="inner one">{content}</p>)).toEqual([
      { text, place: `div.outer > p.inner.one > ${place}` },
    ]);
  });

  it("are looked for in what is hidden or drawn as well", () => {
    const content = (
      <>
        <span hidden>why</span>
        <svg>
          <title>a hand</title>
          <text>R</text>
        </svg>
      </>
    );
    expect(found(content)).toEqual([
      { text: "why", place: "div.outer > span" },
      { text: "a hand", place: "div.outer > svg > title" },
      { text: "R", place: "div.outer > svg > text" },
    ]);
  });
});

describe("the names of hands without marks", () => {
  const found = (content: ReactNode) => unmarkedNames(outer(content), handSymbols);

  it("are none where every name is one of the marked symbols", () => {
    const content = (
      <>
        <p title="⟦⟪rock⟫ or ⟪Paper⟫⟧">⟦Fill every cell with ⟪rock⟫, ⟪paper⟫ or ⟪scissors⟫.⟧</p>
        <p>⟦Undo⟧ and a hand</p>
      </>
    );
    expect(found(content)).toEqual([]);
  });

  it("are found with their place, also inside a marked text and in capitals", () => {
    const content = (
      <>
        <p className="inner">⟦Rock, ⟪paper⟫ and ⟪scissors⟫⟧</p>
        <button aria-label="⟦Note paper⟧">⟪paper⟫</button>
        <p>
          ⟦<b>SCISSORS</b>⟧
        </p>
      </>
    );
    expect(found(content)).toEqual([
      { text: "⟦Rock, ⟪paper⟫ and ⟪scissors⟫⟧", place: "div.outer > p.inner" },
      { text: "⟦Note paper⟧", place: "div.outer > button [aria-label]" },
      { text: "SCISSORS", place: "div.outer > p > b" },
    ]);
  });
});
