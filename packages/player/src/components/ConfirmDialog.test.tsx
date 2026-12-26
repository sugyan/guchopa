import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ConfirmDialog, type ConfirmDialogProps } from "./ConfirmDialog.js";

function setup(overrides: Partial<ConfirmDialogProps> = {}, strict = false) {
  const props = {
    title: "Reset the puzzle?",
    message: "All your entries will be removed.",
    confirmLabel: "Reset",
    cancelLabel: "Cancel",
    onConfirm: vi.fn<() => void>(),
    onCancel: vi.fn<() => void>(),
    ...overrides,
  };
  const dialog = <ConfirmDialog {...props} />;
  render(strict ? <StrictMode>{dialog}</StrictMode> : dialog);
  return props;
}

describe("ConfirmDialog", () => {
  it("opens as a modal dialog that is named and described by its text", () => {
    setup();
    const dialog = screen.getByRole<HTMLDialogElement>("dialog", { name: "Reset the puzzle?" });
    expect(dialog.open).toBe(true);
    expect(dialog).toHaveAccessibleDescription("All your entries will be removed.");
  });

  it("confirms", async () => {
    const user = userEvent.setup();
    const props = setup();
    await user.click(screen.getByRole("button", { name: "Reset" }));
    expect(props.onConfirm).toHaveBeenCalledTimes(1);
    expect(props.onCancel).not.toHaveBeenCalled();
  });

  it("cancels with its button", async () => {
    const user = userEvent.setup();
    const props = setup();
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(props.onCancel).toHaveBeenCalledTimes(1);
    expect(props.onConfirm).not.toHaveBeenCalled();
  });

  it("cancels when the browser closes it", () => {
    const props = setup();
    screen.getByRole<HTMLDialogElement>("dialog").close();
    expect(props.onCancel).toHaveBeenCalledTimes(1);
    expect(props.onConfirm).not.toHaveBeenCalled();
  });

  /** Sends a key to an element. Returns whether it was marked as used. */
  function marks(target: Element, key: string): boolean {
    return !fireEvent.keyDown(target, { key });
  }

  it("cancels once on Escape and marks the key as used", () => {
    // Without a focus the browser sends the key to the body.
    for (const [strict, find] of [
      [false, () => screen.getByRole("button", { name: "Reset" })],
      [false, () => screen.getByRole("dialog")],
      [false, () => document.body],
      [true, () => screen.getByRole("dialog")],
      [true, () => document.body],
    ] as const) {
      const props = setup({}, strict);
      const dialog = screen.getByRole<HTMLDialogElement>("dialog");
      const target = find();
      expect(marks(target, "Escape")).toBe(true);
      expect(dialog.open).toBe(false);
      expect(props.onCancel).toHaveBeenCalledTimes(1);
      // A browser that closes the dialog in spite of the mark finds nothing left to do, and the
      // next key is not for a dialog that has closed.
      dialog.close();
      expect(marks(target, "Escape")).toBe(false);
      expect(props.onCancel).toHaveBeenCalledTimes(1);
      expect(props.onConfirm).not.toHaveBeenCalled();
      cleanup();
      expect(marks(document.body, "Escape")).toBe(false);
    }
  });

  it("leaves every other key alone, and an Escape that something else has used", () => {
    const props = setup();
    const dialog = screen.getByRole<HTMLDialogElement>("dialog");
    for (const key of ["Enter", "Tab", "a"]) expect(marks(dialog, key)).toBe(false);
    const use = (event: Event) => {
      event.preventDefault();
    };
    document.addEventListener("keydown", use, { capture: true });
    fireEvent.keyDown(dialog, { key: "Escape" });
    fireEvent.keyDown(document.body, { key: "Escape" });
    document.removeEventListener("keydown", use, { capture: true });
    // Nor is it for this dialog when an element beside it has the focus, as a dialog over it.
    const elsewhere = document.createElement("button");
    document.body.append(elsewhere);
    expect(marks(elsewhere, "Escape")).toBe(false);
    elsewhere.remove();
    expect(dialog.open).toBe(true);
    expect(props.onCancel).not.toHaveBeenCalled();
  });

  describe("while nothing has the focus and the host has a modal dialog as well", () => {
    /** The tests have no browser that tells which dialogs are modal. Here all that are open are. */
    function knowModals() {
      vi.spyOn(document, "querySelectorAll").mockImplementation((selector: string) =>
        document.documentElement.querySelectorAll(selector.replace(":modal", "[open]")),
      );
    }

    /** Opens a dialog of the host in an element of the page. */
    function openIn(parent: Element): HTMLDialogElement {
      const dialog = document.createElement("dialog");
      parent.append(dialog);
      dialog.showModal();
      return dialog;
    }

    afterEach(() => {
      vi.restoreAllMocks();
      cleanup();
      document.body.replaceChildren();
    });

    it("leaves the Escape key to a dialog that lies over it", () => {
      knowModals();
      const props = setup();
      const dialog = screen.getByRole<HTMLDialogElement>("dialog");
      const over = openIn(document.body);
      // The browser closes the dialog on top with a key that nobody has used.
      expect(marks(document.body, "Escape")).toBe(false);
      expect(dialog.open).toBe(true);
      expect(props.onCancel).not.toHaveBeenCalled();
      over.close();
      expect(marks(document.body, "Escape")).toBe(true);
      expect(dialog.open).toBe(false);
      expect(props.onCancel).toHaveBeenCalledTimes(1);
    });

    it("cancels on Escape in a dialog that holds it, also beyond a shadow root", () => {
      knowModals();
      for (const shadow of [false, true]) {
        const around = openIn(document.body);
        const host = document.createElement("div");
        around.append(host);
        const container = document.createElement("div");
        (shadow ? host.attachShadow({ mode: "open" }) : host).append(container);
        const onCancel = vi.fn<() => void>();
        render(
          <ConfirmDialog
            title="Title"
            message="Message"
            confirmLabel="OK"
            cancelLabel="Cancel"
            onConfirm={vi.fn<() => void>()}
            onCancel={onCancel}
          />,
          { container },
        );
        expect(marks(document.body, "Escape")).toBe(true);
        expect(onCancel).toHaveBeenCalledTimes(1);
        expect(around.open).toBe(true);
        cleanup();
        around.remove();
      }
    });

    it("cancels on Escape with a dialog in it", () => {
      knowModals();
      const props = setup();
      openIn(screen.getByRole("dialog"));
      expect(marks(document.body, "Escape")).toBe(true);
      expect(props.onCancel).toHaveBeenCalledTimes(1);
    });

    it("cancels on Escape in a browser that does not know which dialogs are modal", () => {
      const spy = vi.spyOn(document, "querySelectorAll").mockImplementation((selector: string) => {
        if (selector.includes(":modal")) throw new SyntaxError("not a valid selector");
        return document.documentElement.querySelectorAll(selector);
      });
      const props = setup();
      openIn(document.body);
      expect(marks(document.body, "Escape")).toBe(true);
      expect(props.onCancel).toHaveBeenCalledTimes(1);
      expect(spy).toHaveBeenCalledWith("dialog:modal");
    });
  });

  it("cancels on a click outside, but not on a click inside", () => {
    const props = setup();
    const inside = screen.getByText("All your entries will be removed.");
    fireEvent.pointerDown(inside);
    fireEvent.click(inside);
    expect(props.onCancel).not.toHaveBeenCalled();
    // A press on the backdrop reaches the dialog element itself.
    fireEvent.pointerDown(screen.getByRole("dialog"));
    fireEvent.click(screen.getByRole("dialog"));
    expect(props.onCancel).toHaveBeenCalledTimes(1);
  });

  it("stays open on a click whose press began before the dialog opened", () => {
    // A touch screen adds such a click to the tap on the button that opened the dialog.
    const props = setup();
    fireEvent.click(screen.getByRole("dialog"));
    expect(props.onCancel).not.toHaveBeenCalled();
    expect(screen.getByRole<HTMLDialogElement>("dialog").open).toBe(true);
  });

  it("stays open on a click whose press began inside", () => {
    const props = setup();
    // The pointer goes down on the text and is released over the backdrop.
    fireEvent.pointerDown(screen.getByText("All your entries will be removed."));
    fireEvent.click(screen.getByRole("dialog"));
    expect(props.onCancel).not.toHaveBeenCalled();
    // A press on the backdrop that is released inside does not count for a later click.
    fireEvent.pointerDown(screen.getByRole("dialog"));
    fireEvent.click(screen.getByText("All your entries will be removed."));
    fireEvent.click(screen.getByRole("dialog"));
    expect(props.onCancel).not.toHaveBeenCalled();
  });

  it("starts on the safe answer", () => {
    setup({ destructive: true });
    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
  });

  it("starts on the confirmation when nothing is at stake", () => {
    setup({ destructive: false });
    expect(screen.getByRole("button", { name: "Reset" })).toHaveFocus();
  });

  it("stays open and answers once in strict mode", async () => {
    const user = userEvent.setup();
    const props = setup({}, true);
    expect(screen.getByRole<HTMLDialogElement>("dialog").open).toBe(true);
    expect(props.onCancel).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Reset" }));
    expect(props.onConfirm).toHaveBeenCalledTimes(1);
    expect(props.onCancel).not.toHaveBeenCalled();
  });

  it("does not answer when it is removed while open", () => {
    const props = {
      title: "Title",
      message: "Message",
      confirmLabel: "OK",
      cancelLabel: "Cancel",
      onConfirm: vi.fn<() => void>(),
      onCancel: vi.fn<() => void>(),
    };
    const { unmount } = render(<ConfirmDialog {...props} />);
    unmount();
    expect(props.onConfirm).not.toHaveBeenCalled();
    expect(props.onCancel).not.toHaveBeenCalled();
  });
});
