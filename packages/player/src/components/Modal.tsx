import {
  useEffect,
  useImperativeHandle,
  useRef,
  type MouseEvent,
  type PointerEvent,
  type ReactNode,
  type Ref,
  type RefObject,
} from "react";
import { classNames } from "./root.js";
import { liesIn } from "./view.js";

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
 * Closes a dialog on Escape. The browser would do that as well, but it does
 * not mark the key as used, and code of the host that closes something of its
 * own on Escape could not tell that this one was for the dialog.
 */
function closeOnEscape(
  dialog: HTMLDialogElement,
  event: Pick<KeyboardEvent, "key" | "defaultPrevented" | "preventDefault">,
) {
  if (event.key !== "Escape" || event.defaultPrevented || !dialog.open) return;
  event.preventDefault();
  dialog.close();
}

/**
 * Whether another modal dialog lies over this one: one that neither holds it
 * nor lies in it. The page does not tell which of the two was opened later,
 * and need not: where it was this one, the browser closes it on Escape.
 */
function isCovered(dialog: HTMLDialogElement): boolean {
  try {
    const modals = dialog.ownerDocument.querySelectorAll("dialog:modal");
    return [...modals].some((other) => !liesIn(dialog, other) && !liesIn(other, dialog));
  } catch {
    // Not every browser that has modal dialogs knows the selector.
    return false;
  }
}

/**
 * A modal dialog, built on the native `<dialog>`: the browser keeps the
 * focus inside and gives it back afterwards. The Escape key closes it.
 * Render it while the dialog is open and remove it in `onClose`.
 */
export function Modal({
  labelledBy,
  describedBy,
  initialFocus,
  onClose,
  className,
  children,
  ref,
}: ModalProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  // Closing the dialog from the effect cleanup fires a close event that the
  // owner did not ask for. Strict mode runs effects twice on mount; without
  // this flag the first cleanup would report the dialog as closed the moment
  // it opens.
  const closedByCleanup = useRef(false);

  useImperativeHandle(
    ref,
    () => ({
      close() {
        dialog.current?.close();
      },
    }),
    [],
  );

  useEffect(() => {
    const element = dialog.current;
    if (element === null) return;
    element.showModal();
    initialFocus?.current?.focus();
    // While nothing has the focus, a key belongs to the body, and the dialog still gets it, unless
    // it is for a dialog of the host that has been opened over this one.
    const { body } = element.ownerDocument;
    const handleBodyKey = (event: KeyboardEvent) => {
      if (event.target === body && !isCovered(element)) closeOnEscape(element, event);
    };
    body.addEventListener("keydown", handleBodyKey);
    return () => {
      body.removeEventListener("keydown", handleBodyKey);
      if (!element.open) return;
      closedByCleanup.current = true;
      element.close();
    };
  }, [initialFocus]);

  const handleClose = () => {
    if (closedByCleanup.current) {
      closedByCleanup.current = false;
      return;
    }
    onClose();
  };

  // Only the backdrop belongs to the dialog element itself. A click closes
  // the dialog when its press began there too. The click that a browser adds
  // to the tap that opened the dialog began before the dialog existed, and a
  // press that began inside the dialog was not aimed at the backdrop.
  const pressedBackdrop = useRef(false);

  const handlePointerDown = (event: PointerEvent) => {
    pressedBackdrop.current = event.target === event.currentTarget;
  };

  const handleClick = (event: MouseEvent) => {
    const began = pressedBackdrop.current;
    pressedBackdrop.current = false;
    if (began && event.target === event.currentTarget) dialog.current?.close();
  };

  return (
    <dialog
      ref={dialog}
      className={classNames("guchopa-dialog", className)}
      aria-labelledby={labelledBy}
      aria-describedby={describedBy}
      onClose={handleClose}
      onKeyDown={(event) => {
        closeOnEscape(event.currentTarget, event);
      }}
      onPointerDown={handlePointerDown}
      onClick={handleClick}
    >
      {children}
    </dialog>
  );
}
