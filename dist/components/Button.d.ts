import type { ReactNode, Ref } from "react";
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
export declare function Button({ children, onPress, disabled, busy, variant, label, ref, }: ButtonProps): import("react").JSX.Element;
