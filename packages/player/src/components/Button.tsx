import type { ReactNode, Ref } from "react";
import { tapHandlers } from "./tap.js";

/** The properties of `Button`. */
export interface ButtonProps {
  children: ReactNode;
  /** The button was pressed with a pointer, the keyboard or assistive technology. */
  onPress: () => void;
  /**
   * A disabled button stays in the tab order and keeps the focus, so that
   * the keyboard focus is not lost when an action runs out, for example
   * after the last undo.
   */
  disabled?: boolean | undefined;
  /** The button waits for the result of its last press; it ignores presses, as when disabled. */
  busy?: boolean | undefined;
  variant?: "primary" | "danger" | "quiet" | undefined;
  /** The accessible name of a button that shows only an icon; also its tooltip. */
  label?: string | undefined;
  ref?: Ref<HTMLButtonElement> | undefined;
}

/** A button of the player. */
export function Button({
  children,
  onPress,
  disabled = false,
  busy = false,
  variant,
  label,
  ref,
}: ButtonProps) {
  const inert = disabled || busy;
  const taps = tapHandlers(
    (event) => event.currentTarget,
    () => {
      if (!inert) onPress();
    },
  );
  return (
    <button
      ref={ref}
      type="button"
      className="guchopa-button"
      data-variant={variant}
      data-icon={label === undefined ? undefined : true}
      aria-disabled={inert || undefined}
      aria-busy={busy || undefined}
      aria-label={label}
      title={label}
      {...taps}
    >
      {children}
    </button>
  );
}
