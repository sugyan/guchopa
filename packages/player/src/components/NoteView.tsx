import { memo } from "react";
import { handsOf } from "../state/notes.js";
import type { SymbolSet } from "../symbols/types.js";

/** The properties of `NoteView`. */
export interface NoteViewProps {
  /** The hands to draw, as a mask. */
  note: number;
  symbols: SymbolSet;
}

/**
 * The hands that a cell can still take, drawn small. Every hand has a place
 * of its own, from the left rock, paper and scissors, so that the place alone
 * tells the hand where the drawing is too small to be sure of. It is
 * decoration for assistive technology: the label of the cell names the hands.
 */
export const NoteView = memo(function NoteView({ note, symbols }: NoteViewProps) {
  return (
    <span className="guchopa-note" aria-hidden="true">
      {handsOf(note).map((hand) => (
        <span key={hand} className="guchopa-hand" data-hand={hand}>
          {symbols.hands[hand].render()}
        </span>
      ))}
    </span>
  );
});
