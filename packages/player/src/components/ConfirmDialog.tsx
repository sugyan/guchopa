import { useId, useRef } from "react";
import { Button } from "./Button.js";
import { Modal, type ModalHandle } from "./Modal.js";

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
export function ConfirmDialog({
  title,
  message,
  confirmLabel,
  cancelLabel,
  destructive = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const modal = useRef<ModalHandle>(null);
  // Answers go through `close()`, so the browser restores the focus and runs
  // the same steps as for the Escape key. This carries the answer across the
  // close event.
  const answer = useRef<"confirm" | "cancel">("cancel");
  const cancelButton = useRef<HTMLButtonElement>(null);
  const confirmButton = useRef<HTMLButtonElement>(null);
  const titleId = useId();
  const messageId = useId();

  const handleClose = () => {
    const given = answer.current;
    answer.current = "cancel";
    if (given === "confirm") onConfirm();
    else onCancel();
  };

  const close = (given: "confirm" | "cancel") => {
    answer.current = given;
    modal.current?.close();
  };

  return (
    <Modal
      ref={modal}
      labelledBy={titleId}
      describedBy={messageId}
      // The safe answer has the focus: Cancel when the action destroys something.
      initialFocus={destructive ? cancelButton : confirmButton}
      onClose={handleClose}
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
    </Modal>
  );
}
