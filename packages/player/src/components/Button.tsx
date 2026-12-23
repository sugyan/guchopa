import { useId, type ReactNode, type Ref } from "react";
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
  /** Says more about the button to assistive technology, for example why it is disabled. */
  description?: string | undefined;
  /** The button was pressed while it is disabled, for an owner that says why nothing happens. */
  onRefused?: (() => void) | undefined;
  /** Makes the button one that stays pressed in, and says whether it is. */
  pressed?: boolean | undefined;
  /** Makes the button a switch, and says whether it is on. */
  checked?: boolean | undefined;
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
  description,
  onRefused,
  pressed,
  checked,
  variant,
  label,
  ref,
}: ButtonProps) {
  const descriptionId = useId();
  const inert = disabled || busy;
  const taps = tapHandlers(
    (event) => event.currentTarget,
    () => {
      if (!inert) onPress();
      else if (disabled) onRefused?.();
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
      aria-describedby={description === undefined ? undefined : descriptionId}
      aria-pressed={pressed}
      role={checked === undefined ? undefined : "switch"}
      aria-checked={checked}
      title={label}
      {...taps}
    >
      {children}
      {description !== undefined && (
        <span id={descriptionId} hidden>
          {description}
        </span>
      )}
    </button>
  );
}
