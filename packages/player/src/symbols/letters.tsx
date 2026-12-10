import type { ReactNode } from "react";
import type { SymbolSet } from "./types.js";

function letter(character: string): ReactNode {
  return (
    <svg className="guchopa-glyph" viewBox="0 0 48 48" aria-hidden="true">
      <text
        x="24"
        y="25"
        fill="currentColor"
        fontSize="36"
        fontWeight="700"
        textAnchor="middle"
        dominantBaseline="central"
      >
        {character}
      </text>
    </svg>
  );
}

/** Plain letters: R, P and S. */
export const letterSymbols: SymbolSet = {
  hands: [
    { label: "rock", render: () => letter("R") },
    { label: "paper", render: () => letter("P") },
    { label: "scissors", render: () => letter("S") },
  ],
};
