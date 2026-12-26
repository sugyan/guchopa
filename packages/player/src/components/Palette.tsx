import type { ReactNode } from "react";
import type { Hand } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { handAt } from "../state/geometry.js";
import { maskOf, shownNote } from "../state/notes.js";
import { entryRefusal, type EntryRefusal } from "../state/reducer.js";
import { handsInPlay } from "../state/rules.js";
import type { GameState } from "../state/types.js";
import type { SymbolSet } from "../symbols/types.js";
import { Button } from "./Button.js";
import { NoteView } from "./NoteView.js";

/** The properties of `Palette`. */
export interface PaletteProps {
  /** The game, whose selected cell the buttons are about. */
  state: GameState;
  /** Whether the buttons of the hands write notes. */
  noting: boolean;
  symbols: SymbolSet;
  messages: Messages;
  /** A hand was pressed that `entryRefusal` has nothing against. */
  onHand: (hand: Hand) => void;
  onErase: () => void;
  /** A button was pressed that does nothing at the moment: that of a hand, or for `null` to erase. */
  onRefused: (reason: EntryRefusal, hand: Hand | null) => void;
  onNotingChange: (noting: boolean) => void;
  onAutoCandidatesChange: (on: boolean) => void;
}

function Eraser() {
  return (
    <svg className="guchopa-icon" viewBox="0 0 24 24" aria-hidden="true">
      <path
        d="M8.5 5.5H20a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1-1.5 1.5H8.5L2.5 12ZM11 9.2l5.6 5.6M16.6 9.2 11 14.8"
        fill="none"
        stroke="currentColor"
        strokeWidth="2.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** What a switch looks like: a track with a knob, which lies at its end while the switch is on. */
function Switch({ children }: { children: ReactNode }) {
  return (
    <span className="guchopa-switch">
      <span className="guchopa-switch-track" aria-hidden="true" />
      {children}
    </span>
  );
}

/**
 * The buttons with which the three-hand game is entered: one for every hand
 * and one to erase, for the selected cell, and under them two switches. One
 * turns the hands into parts of the note of an empty cell, the other one
 * turns automatic candidates on.
 *
 * A button of a hand is pressed in while the cell holds the hand or, for
 * notes, while the cell shows it. A button that would do nothing is disabled
 * and says why, to assistive technology in its description and to everybody
 * when it is pressed.
 */
export function Palette({
  state,
  noting,
  symbols,
  messages,
  onHand,
  onErase,
  onRefused,
  onNotingChange,
  onAutoCandidatesChange,
}: PaletteProps) {
  const { palette } = messages;
  const { selected } = state;
  const content = selected === null ? null : handAt(state.cells, selected);
  const shown = selected === null ? 0 : shownNote(state, selected);

  /** What is common to the buttons of the first row: whether they work, and what they say if not. */
  const access = (hand: Hand | null) => {
    const reason = entryRefusal(state, hand, noting);
    if (reason === null) return {};
    return {
      disabled: true,
      description: palette.refused({
        reason,
        hand: hand === null ? null : symbols.hands[hand].label,
      }),
      onRefused: () => {
        onRefused(reason, hand);
      },
    };
  };

  return (
    <div className="guchopa-palette" role="group" aria-label={palette.label}>
      <div className="guchopa-palette-hands">
        {handsInPlay(state.puzzle.rules).map((hand) => {
          const { label, render } = symbols.hands[hand];
          return (
            <Button
              key={hand}
              label={noting ? palette.noteHand(label) : palette.hand(label)}
              pressed={noting ? (shown & maskOf(hand)) !== 0 : content === hand}
              {...access(hand)}
              onPress={() => {
                onHand(hand);
              }}
            >
              <span className="guchopa-palette-cell">
                {noting ? (
                  <NoteView note={maskOf(hand)} symbols={symbols} />
                ) : (
                  <span className="guchopa-hand" data-hand={hand}>
                    {render()}
                  </span>
                )}
              </span>
            </Button>
          );
        })}
        <Button label={palette.erase} {...access(null)} onPress={onErase}>
          <Eraser />
        </Button>
      </div>
      <div className="guchopa-palette-switches">
        <Button
          checked={noting}
          onPress={() => {
            onNotingChange(!noting);
          }}
        >
          <Switch>{palette.notes}</Switch>
        </Button>
        <Button
          checked={state.autoCandidates}
          onPress={() => {
            onAutoCandidatesChange(!state.autoCandidates);
          }}
        >
          <Switch>{palette.autoCandidates}</Switch>
        </Button>
      </div>
    </div>
  );
}
