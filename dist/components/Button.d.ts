import { type ReactNode, type Ref } from "react";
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
export declare function Button({ children, onPress, disabled, busy, description, onRefused, pressed, checked, variant, label, ref, }: ButtonProps): import("react").JSX.Element;
