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
  variant?: "primary" | "danger" | "quiet" | undefined;
  /** The accessible name of a button that shows only an icon; also its tooltip. */
  label?: string | undefined;
  ref?: Ref<HTMLButtonElement> | undefined;
}

/** A button of the player. */
export function Button({ children, onPress, disabled = false, variant, label, ref }: ButtonProps) {
  const taps = tapHandlers(
    (event) => event.currentTarget,
    () => {
      if (!disabled) onPress();
    },
  );
  return (
    <button
      ref={ref}
      type="button"
      className="guchopa-button"
      data-variant={variant}
      data-icon={label === undefined ? undefined : true}
      aria-disabled={disabled || undefined}
      aria-label={label}
      title={label}
      {...taps}
    >
      {children}
    </button>
  );
}
