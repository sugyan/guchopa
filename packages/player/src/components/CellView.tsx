import { memo } from "react";
import type { Cell, Hand } from "../engine/types.js";
import type { SymbolSet } from "../symbols/types.js";
import { NoteView } from "./NoteView.js";
import { customProperties } from "./root.js";

/** How a hint emphasises a cell, strongest first. */
export type CellHighlight = "target" | "cell" | "line";

/** The properties of `CellView`. */
export interface CellViewProps {
  row: number;
  col: number;
  /** The hand in the cell, or `null` when it is empty. */
  hand: Hand | null;
  /** A hand to draw small, as a preview, while the cell is empty. */
  ghost: Hand | null;
  /**
   * The hands that the cell is seen to be able to take, as a mask. They are
   * drawn while the cell is empty and has no preview.
   */
  note: number;
  /** The hands to draw crossed out among them, whether the note holds them or not. */
  struck?: number | undefined;
  given: boolean;
  selected: boolean;
  /** Whether the cell is the one stop of the grid in the tab order. */
  tabbable: boolean;
  /** The last check found the entry to be wrong. */
  flagged: boolean;
  /** The cell takes part in a rule violation. */
  conflict: boolean;
  highlight: CellHighlight | null;
  /** The cell holds a hand that a hint only assumes. */
  assumed?: boolean | undefined;
  /**
   * The number of an empty cell along a line that a hint marks, counted from
   * one, drawn small in its corner. The name of the cell says where it is,
   * so the number is for the eye only.
   */
  ordinal?: number | null | undefined;
  /** The accessible name of the cell. */
  label: string;
  /**
   * A cell of a board that is only a picture: it takes no focus and has no
   * role or name of its own.
   */
  inert?: boolean | undefined;
  symbols: SymbolSet;
}

/** One cell of the board. */
export const CellView = memo(function CellView({
  row,
  col,
  hand,
  ghost,
  note,
  struck = 0,
  given,
  selected,
  tabbable,
  flagged,
  conflict,
  highlight,
  assumed = false,
  ordinal = null,
  label,
  inert = false,
  symbols,
}: CellViewProps) {
  const shown = hand ?? ghost;
  return (
    <div
      role={inert ? undefined : "gridcell"}
      className="guchopa-cell"
      tabIndex={inert ? undefined : tabbable ? 0 : -1}
      aria-label={inert ? undefined : label}
      aria-readonly={(!inert && given) || undefined}
      aria-invalid={(!inert && (flagged || (conflict && !given))) || undefined}
      data-row={row}
      data-col={col}
      data-given={given || undefined}
      data-selected={selected || undefined}
      data-flagged={flagged || undefined}
      data-conflict={conflict || undefined}
      data-highlight={highlight ?? undefined}
      data-assumed={assumed || undefined}
      style={customProperties({ "--guchopa-wave": row + col })}
    >
      {shown !== null && (
        <span
          key={shown}
          className="guchopa-hand"
          data-hand={shown}
          data-ghost={hand === null || undefined}
        >
          {symbols.hands[shown].render()}
        </span>
      )}
      {shown === null && (note | struck) !== 0 && (
        <NoteView note={note} struck={struck} symbols={symbols} />
      )}
      {ordinal !== null && (
        <span className="guchopa-cell-number" aria-hidden="true">
          {ordinal}
        </span>
      )}
      {assumed && (
        <span className="guchopa-cell-assumed" aria-hidden="true">
          <svg viewBox="0 0 16 16">
            <path
              d="M5.4 6.2a2.6 2.6 0 1 1 4 2.2c-.9.6-1.4 1-1.4 1.7M8 12.4v.1"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          </svg>
        </span>
      )}
      {flagged && (
        <span className="guchopa-cell-flag" aria-hidden="true">
          <svg viewBox="0 0 16 16">
            <path
              d="M8 3.6v5.2M8 11.9v.1"
              fill="none"
              stroke="currentColor"
              strokeWidth="2.2"
              strokeLinecap="round"
            />
          </svg>
        </span>
      )}
    </div>
  );
});

/** The cell that an element of the board belongs to, or `null` for any other element. */
export function cellOfElement(element: Element | null): Cell | null {
  const cell = element?.closest<HTMLElement>(".guchopa-cell");
  if (cell == null) return null;
  return { row: Number(cell.dataset.row), col: Number(cell.dataset.col) };
}

/** The element of a cell of the board that lies in a container. */
export function elementOfCell(container: Element, { row, col }: Cell): HTMLElement | null {
  return container.querySelector(`.guchopa-cell[data-row="${row}"][data-col="${col}"]`);
}
