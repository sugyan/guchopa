import { useEffect, useId, useRef, type MouseEvent } from "react";
import { Button } from "./Button.js";

/** The properties of `ConfirmDialog`. */
export interface ConfirmDialogProps {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  /** The confirmed action cannot be taken back: the dialog starts on Cancel and warns with colour. */
  destructive?: boolean | undefined;
  onConfirm: () => void;
  /** The dialog was dismissed: by its Cancel button, the Escape key or a click outside. */
  onCancel: () => void;
}

/**
 * A modal question with two answers, built on the native `<dialog>`. Render
 * it while the question is open and remove it in `onConfirm` and `onCancel`.
 */
export function ConfirmDialog({
  title,
  message,
  confirmLabel,
  cancelLabel,
  destructive = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  // Closing the dialog from the effect cleanup fires a close event that is
  // not an answer. Strict mode runs effects twice on mount; without this flag
  // the first cleanup would cancel the dialog the moment it opens.
  const closedByCleanup = useRef(false);
  // Answers go through `close()`, so the browser restores the focus and runs
  // the same steps as for the Escape key. This carries the answer across the
  // close event.
  const answer = useRef<"confirm" | "cancel">("cancel");
  const cancelButton = useRef<HTMLButtonElement>(null);
  const confirmButton = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  const messageId = useId();

  useEffect(() => {
    const element = dialog.current;
    if (element === null) return;
    element.showModal();
    // The safe answer has the focus: Cancel when the action destroys something.
    (destructive ? cancelButton : confirmButton).current?.focus();
    return () => {
      if (!element.open) return;
      closedByCleanup.current = true;
      element.close();
    };
  }, [destructive]);

  const handleClose = () => {
    if (closedByCleanup.current) {
      closedByCleanup.current = false;
      return;
    }
    const given = answer.current;
    answer.current = "cancel";
    if (given === "confirm") onConfirm();
    else onCancel();
  };

  const close = (given: "confirm" | "cancel") => {
    answer.current = given;
    dialog.current?.close();
  };

  const handleClick = (event: MouseEvent) => {
    // Only the backdrop belongs to the dialog element itself.
    if (event.target === event.currentTarget) close("cancel");
  };

  return (
    <dialog
      ref={dialog}
      className="guchopa-dialog"
      aria-labelledby={titleId}
      aria-describedby={messageId}
      onClose={handleClose}
      onClick={handleClick}
    >
      <div className="guchopa-dialog-body">
        <h2 id={titleId} className="guchopa-dialog-title">
          {title}
        </h2>
        <p id={messageId} className="guchopa-dialog-message">
          {message}
        </p>
        <div className="guchopa-dialog-actions">
          <Button
            ref={cancelButton}
            onPress={() => {
              close("cancel");
            }}
          >
            {cancelLabel}
          </Button>
          <Button
            ref={confirmButton}
            variant={destructive ? "danger" : "primary"}
            onPress={() => {
              close("confirm");
            }}
          >
            {confirmLabel}
          </Button>
        </div>
      </div>
    </dialog>
  );
}
