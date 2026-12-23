import type { Messages } from "../messages.js";
import { Button } from "./Button.js";

/** The properties of `Controls`. */
export interface ControlsProps {
  messages: Messages;
  canUndo: boolean;
  canRedo: boolean;
  canReset: boolean;
  canCheck: boolean;
  onUndo: () => void;
  onRedo: () => void;
  onReset: () => void;
  /** The Check button exists only when a handler is given. */
  onCheck?: (() => void) | undefined;
  /** The Hint button exists only when a handler is given. */
  onHint?: (() => void) | undefined;
  canHint?: boolean | undefined;
  /** A hint is being worked out: the Hint button is busy. */
  hintBusy?: boolean | undefined;
}

function Arrow({ mirrored = false }: { mirrored?: boolean }) {
  return (
    <svg className="guchopa-icon" viewBox="0 0 24 24" aria-hidden="true">
      <path
        d="M8.5 4.5 3.5 9.5l5 5M3.5 9.5H14a5.25 5.25 0 0 1 0 10.5h-3.5"
        transform={mirrored ? "matrix(-1 0 0 1 24 0)" : undefined}
        fill="none"
        stroke="currentColor"
        strokeWidth="2.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** The buttons under the board: undo, redo, reset and, if wanted, check and hint. */
export function Controls({
  messages,
  canUndo,
  canRedo,
  canReset,
  canCheck,
  onUndo,
  onRedo,
  onReset,
  onCheck,
  onHint,
  canHint = true,
  hintBusy = false,
}: ControlsProps) {
  return (
    <div className="guchopa-controls" role="group" aria-label={messages.controls}>
      <Button label={messages.undo} disabled={!canUndo} onPress={onUndo}>
        <Arrow />
      </Button>
      <Button label={messages.redo} disabled={!canRedo} onPress={onRedo}>
        <Arrow mirrored />
      </Button>
      <Button disabled={!canReset} onPress={onReset}>
        {messages.reset}
      </Button>
      {onCheck !== undefined && (
        <Button disabled={!canCheck} onPress={onCheck}>
          {messages.check}
        </Button>
      )}
      {onHint !== undefined && (
        <Button disabled={!canHint} busy={hintBusy} onPress={onHint}>
          {messages.hint}
        </Button>
      )}
    </div>
  );
}
