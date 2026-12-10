import type { ReactNode } from "react";
import type { SymbolSet } from "./types.js";

function glyph(shapes: ReactNode): ReactNode {
  return (
    <svg className="guchopa-glyph" viewBox="0 0 48 48" aria-hidden="true">
      {shapes}
    </svg>
  );
}

/**
 * The default symbols: bold silhouettes of a fist, an open hand and a
 * two-finger V. The three differ in shape, so they can be told apart without
 * colour and at small sizes.
 */
export const handSymbols: SymbolSet = {
  hands: [
    {
      label: "rock",
      render: () =>
        glyph(
          <g fill="currentColor">
            <path d="M6.9 23.5v-10a4 4 0 0 1 8 0v6h1.4V11a4 4 0 0 1 8 0v8.5h1.4v-8a4 4 0 0 1 8 0v8h1.4v-5a3.8 3.8 0 0 1 7.6 0v9Z" />
            <rect x="5.4" y="26.2" width="28.5" height="9.6" rx="4.8" />
            <path d="M36.6 26.2h6.1V32a9.8 9.8 0 0 1-9.8 9.8H17.4a6 6 0 0 1-4.6-3.3h16.3a7.5 7.5 0 0 0 7.5-7.5Z" />
          </g>,
        ),
    },
    {
      label: "paper",
      render: () =>
        glyph(
          <>
            <g fill="none" stroke="currentColor" strokeLinecap="round" strokeWidth="5.4">
              <path d="M18.1 27 15.9 9.5" />
              <path d="M24.5 26 23.9 6" />
              <path d="M30.9 26 32.1 7.5" />
              <path d="M37.1 28 39.9 12.5" />
              <path d="M16.5 36 8 26" strokeWidth="5.8" />
            </g>
            <path
              fill="currentColor"
              d="M14.5 25H40v9.5a8.5 8.5 0 0 1-8.5 8.5H24a9.5 9.5 0 0 1-9.5-9.5Z"
            />
          </>,
        ),
    },
    {
      label: "scissors",
      render: () =>
        glyph(
          <>
            <g fill="none" stroke="currentColor" strokeLinecap="round" strokeWidth="6.8">
              <path d="M19.5 29 12.6 8" />
              <path d="M28.5 29 35.4 8" />
            </g>
            <rect fill="currentColor" x="11" y="25.5" width="26" height="17.5" rx="8" />
          </>,
        ),
    },
  ],
};
