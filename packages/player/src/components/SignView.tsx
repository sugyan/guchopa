import { memo } from "react";
import type { Edge, Sign } from "../engine/types.js";
import { customProperties } from "./root.js";

/**
 * The strokes of every sign in a 16 by 16 box. The win signs open towards the
 * winning cell, so they are drawn differently on the two kinds of edges.
 */
const STROKES: Record<Edge["dir"], Record<Sign, string>> = {
  right: {
    same: "M4.6 6.1h6.8M4.6 9.9h6.8",
    differ: "M5.1 5.1l5.8 5.8M10.9 5.1l-5.8 5.8",
    "first-wins": "M6.1 4.4 10.3 8l-4.2 3.6",
    "second-wins": "M9.9 4.4 5.7 8l4.2 3.6",
  },
  down: {
    same: "M4.6 6.1h6.8M4.6 9.9h6.8",
    differ: "M5.1 5.1l5.8 5.8M10.9 5.1l-5.8 5.8",
    "first-wins": "M4.4 6.1 8 10.3l3.6-4.2",
    "second-wins": "M4.4 9.9 8 5.7l3.6 4.2",
  },
};

/** The properties of `SignView`. */
export interface SignViewProps {
  /** The row of the first cell of the edge. */
  row: number;
  /** The column of the first cell of the edge. */
  col: number;
  dir: Edge["dir"];
  sign: Sign;
  /** Both ends are filled and break the sign. */
  broken: boolean;
  /** A hint points at the sign. */
  highlighted: boolean;
}

/**
 * A sign, drawn as a small badge that is centred on the border between the
 * two cells it joins. It is decoration for assistive technology: the labels
 * of the two cells describe it.
 */
export const SignView = memo(function SignView({
  row,
  col,
  dir,
  sign,
  broken,
  highlighted,
}: SignViewProps) {
  const position =
    dir === "right"
      ? { "--guchopa-x": col + 1, "--guchopa-y": row + 0.5 }
      : { "--guchopa-x": col + 0.5, "--guchopa-y": row + 1 };
  return (
    <span
      className="guchopa-sign"
      data-sign={sign}
      data-dir={dir}
      data-broken={broken || undefined}
      data-highlight={highlighted || undefined}
      style={customProperties(position)}
    >
      <svg viewBox="0 0 16 16">
        <path
          d={STROKES[dir][sign]}
          fill="none"
          stroke="currentColor"
          strokeWidth="2.1"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
    </span>
  );
});
