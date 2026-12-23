import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { defaultMessages } from "../messages.js";
import { Controls, type ControlsProps } from "./Controls.js";

function setup(overrides: Partial<ControlsProps> = {}) {
  const props = {
    messages: defaultMessages,
    canUndo: true,
    canRedo: true,
    canReset: true,
    canCheck: true,
    onUndo: vi.fn<() => void>(),
    onRedo: vi.fn<() => void>(),
    onReset: vi.fn<() => void>(),
    onCheck: vi.fn<() => void>(),
    ...overrides,
  };
  render(<Controls {...props} />);
  return props;
}

describe("Controls", () => {
  it("offers undo, redo, reset and check as named buttons in a group", () => {
    setup();
    expect(screen.getByRole("group", { name: "Game controls" })).toBeInTheDocument();
    const names = screen.getAllByRole("button").map((button) => button.getAttribute("aria-label"));
    expect(names).toEqual(["Undo", "Redo", null, null]);
    expect(screen.getByRole("button", { name: "Reset" })).toHaveTextContent("Reset");
    expect(screen.getByRole("button", { name: "Check" })).toHaveTextContent("Check");
  });

  it("reports every button", async () => {
    const user = userEvent.setup();
    const props = setup();
    await user.click(screen.getByRole("button", { name: "Undo" }));
    expect(props.onUndo).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Redo" }));
    expect(props.onRedo).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Reset" }));
    expect(props.onReset).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Check" }));
    expect(props.onCheck).toHaveBeenCalledTimes(1);
  });

  it("works from the keyboard", async () => {
    const user = userEvent.setup();
    const props = setup();
    screen.getByRole("button", { name: "Check" }).focus();
    await user.keyboard("{Enter}");
    await user.keyboard(" ");
    expect(props.onCheck).toHaveBeenCalledTimes(2);
  });

  it("keeps unavailable buttons focusable but inert", async () => {
    const user = userEvent.setup();
    const props = setup({ canUndo: false, canRedo: false, canReset: false, canCheck: false });
    for (const name of ["Undo", "Redo", "Reset", "Check"]) {
      const button = screen.getByRole("button", { name });
      expect(button).toHaveAttribute("aria-disabled", "true");
      expect(button).not.toBeDisabled();
      await user.click(button);
      expect(button).toHaveFocus();
    }
    expect(props.onUndo).not.toHaveBeenCalled();
    expect(props.onRedo).not.toHaveBeenCalled();
    expect(props.onReset).not.toHaveBeenCalled();
    expect(props.onCheck).not.toHaveBeenCalled();
  });

  it("shows the check button only when checks are handled", () => {
    setup({ onCheck: undefined });
    expect(screen.queryByRole("button", { name: "Check" })).toBeNull();
    expect(screen.getByRole("button", { name: "Reset" })).toBeInTheDocument();
  });

  it("shows the hint button only when hints are handled", async () => {
    const user = userEvent.setup();
    setup();
    expect(screen.queryByRole("button", { name: "Hint" })).toBeNull();

    const onHint = vi.fn<() => void>();
    setup({ onHint });
    await user.click(screen.getByRole("button", { name: "Hint" }));
    expect(onHint).toHaveBeenCalledTimes(1);
  });

  it("can disable the hint button", async () => {
    const user = userEvent.setup();
    const onHint = vi.fn<() => void>();
    setup({ onHint, canHint: false });
    const hint = screen.getByRole("button", { name: "Hint" });
    expect(hint).toHaveAttribute("aria-disabled", "true");
    await user.click(hint);
    expect(onHint).not.toHaveBeenCalled();
  });

  it("shows a hint in the making as a busy button that ignores presses", async () => {
    const user = userEvent.setup();
    const onHint = vi.fn<() => void>();
    setup({ onHint, hintBusy: true });
    const hint = screen.getByRole("button", { name: "Hint" });
    expect(hint).toHaveAttribute("aria-busy", "true");
    expect(hint).toHaveAttribute("aria-disabled", "true");
    await user.click(hint);
    hint.focus();
    await user.keyboard("{Enter}");
    expect(onHint).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: "Check" })).not.toHaveAttribute("aria-busy");
  });

  it("uses the messages it is given", () => {
    setup({ messages: { ...defaultMessages, undo: "Zurück", check: "Prüfen" } });
    expect(screen.getByRole("button", { name: "Zurück" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Prüfen" })).toBeInTheDocument();
  });
});
