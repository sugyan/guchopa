/** The properties of `ConfirmDialog`. */
export interface ConfirmDialogProps {
    title: string;
    message: string;
    confirmLabel: string;
    cancelLabel: string;
    /** The confirmed action cannot be taken back: the dialog starts on Cancel and warns with colour. */
    destructive?: boolean | undefined;
    onConfirm: () => void;
    /** The dialog was dismissed: by its Cancel button, the Escape key or a press outside. */
    onCancel: () => void;
}
/**
 * A modal question with two answers. Render it while the question is open
 * and remove it in `onConfirm` and `onCancel`.
 */
export declare function ConfirmDialog({ title, message, confirmLabel, cancelLabel, destructive, onConfirm, onCancel, }: ConfirmDialogProps): import("react").JSX.Element;
