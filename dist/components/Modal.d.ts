import { type ReactNode, type Ref, type RefObject } from "react";
/** What the owner of a modal can ask of it. */
export interface ModalHandle {
    /** Closes the dialog the way the Escape key does; `onClose` follows. */
    close(): void;
}
/** The properties of `Modal`. */
export interface ModalProps {
    /** The `id` of the element that names the dialog. */
    labelledBy: string;
    /** The `id` of the element that describes the dialog. */
    describedBy?: string | undefined;
    /** The element that has the focus when the dialog opens. Default: the choice of the browser. */
    initialFocus?: RefObject<HTMLElement | null> | undefined;
    /** The dialog has closed: through its handle, by the Escape key or by a press outside. */
    onClose: () => void;
    /** An additional class for the dialog element. */
    className?: string | undefined;
    children: ReactNode;
    ref?: Ref<ModalHandle> | undefined;
}
/**
 * A modal dialog, built on the native `<dialog>`: the browser keeps the
 * focus inside, closes it on Escape and gives the focus back afterwards.
 * Render it while the dialog is open and remove it in `onClose`.
 */
export declare function Modal({ labelledBy, describedBy, initialFocus, onClose, className, children, ref, }: ModalProps): import("react").JSX.Element;
