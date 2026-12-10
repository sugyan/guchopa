import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { Hand } from "../engine/types.js";
import { handSymbols, letterSymbols, type SymbolSet } from "./index.js";

const HANDS: Hand[] = [0, 1, 2];

function markup(set: SymbolSet, hand: Hand): string {
  return render(<>{set.hands[hand].render()}</>).container.innerHTML;
}

describe.each([
  ["handSymbols", handSymbols],
  ["letterSymbols", letterSymbols],
])("%s", (_name, set) => {
  it("names the hands", () => {
    expect(set.hands.map((hand) => hand.label)).toEqual(["rock", "paper", "scissors"]);
  });

  it("draws every hand as one decorative, scalable picture", () => {
    for (const hand of HANDS) {
      const { container } = render(<>{set.hands[hand].render()}</>);
      const pictures = container.querySelectorAll("svg");
      expect(pictures).toHaveLength(1);
      expect(pictures[0]).toHaveClass("guchopa-glyph");
      expect(pictures[0]).toHaveAttribute("viewBox", "0 0 48 48");
      expect(pictures[0]).toHaveAttribute("aria-hidden", "true");
    }
  });

  it("draws three different pictures", () => {
    const drawings = HANDS.map((hand) => markup(set, hand));
    expect(new Set(drawings).size).toBe(3);
  });

  it("takes its colour from the surrounding text colour", () => {
    for (const hand of HANDS) {
      const html = markup(set, hand);
      expect(html).toContain("currentColor");
      expect(html).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(/i);
    }
  });
});

describe("letterSymbols", () => {
  it("shows the initials of the hands", () => {
    const letters = HANDS.map((hand) => render(<>{letterSymbols.hands[hand].render()}</>));
    expect(letters.map(({ container }) => container.textContent)).toEqual(["R", "P", "S"]);
  });
});
