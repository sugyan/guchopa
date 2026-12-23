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
          <path
            fill="currentColor"
            d="M4.7 13.9A4.6 4.6 0 0 1 12.35 10.6A4.6 4.6 0 0 1 20.85 9.4A4.6 4.6 0 0 1 29.35 9.8A4.6 4.6 0 0 1 36.68 8.08C39.95 11.03 43.5 14.6 43.5 21.5V30.6A11 11 0 0 1 32.5 41.6H14.35A4.15 4.15 0 0 1 14.35 33.3H34.3A4.4 4.4 0 0 0 38.7 28.9V23.2A1 1 0 0 0 36.7 23.2V29.1A2.2 2.2 0 0 1 34.5 31.3H32.4A2.2 2.2 0 0 1 30.2 29.1V23.2A1 1 0 0 0 28.2 23.2V29.1A2.2 2.2 0 0 1 26 31.3H23.9A2.2 2.2 0 0 1 21.7 29.1V23.2A1 1 0 0 0 19.7 23.2V29.1A2.2 2.2 0 0 1 17.5 31.3H15.4A2.2 2.2 0 0 1 13.2 29.1V23.2A1 1 0 0 0 11.2 23.2V29.1A2.2 2.2 0 0 1 9 31.3H9.2A4.5 4.5 0 0 1 4.7 26.8Z"
          />,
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

const [rock, paper, scissors] = handSymbols.hands;

/** The default symbols with the Japanese names of the hands, for `japaneseMessages`. */
export const japaneseHandSymbols: SymbolSet = {
  hands: [
    { ...rock, label: "グー" },
    { ...paper, label: "パー" },
    { ...scissors, label: "チョキ" },
  ],
};
