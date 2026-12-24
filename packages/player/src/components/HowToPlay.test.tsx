import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { describe, expect, it, vi } from "vitest";
import { defaultMessages } from "../messages.js";
import { letterSymbols } from "../symbols/letters.js";
import { HowToPlay, type HowToPlayProps } from "./HowToPlay.js";

function setup(overrides: Partial<HowToPlayProps> = {}, strict = false) {
  const props = { rules: { hands: 2 } as const, onClose: vi.fn<() => void>(), ...overrides };
  const dialog = <HowToPlay {...props} />;
  const view = render(strict ? <StrictMode>{dialog}</StrictMode> : dialog);
  return { ...props, ...view };
}

function dialog(): HTMLDialogElement {
  return screen.getByRole<HTMLDialogElement>("dialog", { name: "How to play" });
}

describe("HowToPlay", () => {
  it("opens as a modal dialog with the goal of the game", () => {
    setup();
    expect(dialog().open).toBe(true);
    expect(
      within(dialog()).getByText(/^Fill every cell with rock or paper\. /),
    ).toBeInTheDocument();
  });

  it("lists the three rules, each with a picture of a board and a caption", () => {
    setup();
    const rules = within(dialog()).getAllByRole("listitem");
    expect(rules).toHaveLength(3);
    expect(rules[0]).toHaveTextContent("No more than two equal hands lie next to each other");
    expect(rules[1]).toHaveTextContent("holds rock and paper equally often");
    expect(rules[2]?.textContent).toContain("An =\u00a0sign joins two equal hands");
    // Every picture is named by what it shows, which is also its visible caption.
    const captions = [
      "Row 1 is fine. Row 3 holds paper three times in a row.",
      "Row 1 is fine. Row 3 holds rock in 3 cells, but it may hold it in 2 only.",
      "Equal hands around every =\u00a0sign, different hands around every ×\u00a0sign.",
    ];
    for (const [index, rule] of rules.entries()) {
      const picture = within(rule).getByRole("figure");
      const caption = captions[index] ?? "";
      expect(within(picture).getByRole("img", { name: caption })).toBeVisible();
      // The caption is read once, as the name of the picture.
      const visible = picture.querySelector("figcaption");
      expect(visible?.textContent).toBe(caption);
      expect(visible).toHaveAttribute("aria-hidden", "true");
    }
    expect(within(dialog()).queryByRole("img", { name: /^Puzzle board/ })).toBeNull();
  });

  it("draws the pictures as boards that take no input", () => {
    const { container } = setup();
    expect(screen.queryByRole("grid")).toBeNull();
    expect(screen.queryByRole("gridcell")).toBeNull();
    expect(container.querySelectorAll(".guchopa-board[data-static]")).toHaveLength(3);
    // The violations are marked as on the board of the player.
    expect(container.querySelectorAll(".guchopa-cell[data-conflict]")).toHaveLength(6);
    expect(container.querySelectorAll(".guchopa-sign")).toHaveLength(4);
    expect(container.querySelectorAll(".guchopa-sign[data-broken]")).toHaveLength(0);
  });

  it("explains the input and the buttons for help", () => {
    setup();
    const text = dialog().textContent;
    expect(text).toContain(
      "Tap or click a cell to change it: empty, rock, paper, and empty again.",
    );
    expect(text).toContain("1 or R for rock, 2 or P for paper");
    expect(text).toContain("Hands that break a rule are marked while you play.");
    expect(text).toContain("Check marks every entry that differs from the solution.");
    expect(text).toContain("Hint explains the next step");
  });

  it("leaves out what the player does not offer", () => {
    const { unmount } = setup({ hints: false, liveFeedback: false });
    let text = dialog().textContent;
    expect(text).not.toContain("Hint explains");
    expect(text).not.toContain("are marked while you play");
    expect(text).toContain("Check marks every entry");
    unmount();

    setup({ checks: false, hints: false });
    text = dialog().textContent;
    expect(text).not.toContain("Check marks every entry");
    expect(text).toContain("are marked while you play");
  });

  it("has no heading for help where there is none", () => {
    setup({ checks: false, hints: false, liveFeedback: false });
    const headings = within(dialog()).getAllByRole("heading");
    expect(headings.map((heading) => heading.textContent)).toEqual([
      "How to play",
      "Rules",
      "Playing",
    ]);
  });

  it("starts with the focus on its text, which the keyboard can scroll", () => {
    const { container } = setup();
    const body = container.querySelector(".guchopa-help-body");
    expect(body).toHaveFocus();
    expect(body).toHaveAttribute("tabindex", "0");
  });

  it("closes with its button", async () => {
    const user = userEvent.setup();
    const { onClose } = setup();
    await user.click(screen.getByRole("button", { name: "Got it" }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("closes when the browser closes it", () => {
    const { onClose } = setup();
    dialog().close();
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("closes on Escape, once, and marks the key as used", async () => {
    const user = userEvent.setup();
    const { onClose } = setup();
    const heard = vi.fn<(event: KeyboardEvent) => void>();
    document.addEventListener("keydown", heard);
    await user.keyboard("{Escape}");
    document.removeEventListener("keydown", heard);
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(heard.mock.lastCall?.[0].defaultPrevented).toBe(true);
  });

  it("closes on a click outside, but not on a click inside", () => {
    const { onClose } = setup();
    fireEvent.pointerDown(screen.getByText("Rules"));
    fireEvent.click(screen.getByText("Rules"));
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.pointerDown(dialog());
    fireEvent.click(dialog());
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("stays open in strict mode and closes once", async () => {
    const user = userEvent.setup();
    const { onClose } = setup({}, true);
    expect(dialog().open).toBe(true);
    expect(onClose).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Got it" }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("does not report a close when it is removed while open", () => {
    const { onClose, unmount } = setup();
    unmount();
    expect(onClose).not.toHaveBeenCalled();
  });

  it("uses the symbols and the messages it is given", () => {
    const messages = {
      ...defaultMessages,
      help: { ...defaultMessages.help, title: "Spielregeln", close: "Alles klar" },
    };
    const { container } = setup({ symbols: letterSymbols, messages });
    expect(screen.getByRole("dialog", { name: "Spielregeln" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Alles klar" })).toBeInTheDocument();
    const [rock, paper] = letterSymbols.hands;
    expect(container.querySelector(".guchopa-help-body")).toHaveTextContent(
      `Fill every cell with ${rock.label} or ${paper.label}.`,
    );
  });

  it("is a themed root of its own that takes no room", () => {
    const { container } = setup({ theme: "dark" });
    const root = container.firstElementChild;
    expect(root).toHaveClass("guchopa-player", "guchopa-help-root");
    expect(root).toHaveAttribute("data-theme", "dark");
  });
});

describe("the three-hand game", () => {
  const rules = { hands: 3 } as const;

  it("has its rules, with pictures of its own boards", () => {
    const { container } = setup({ rules });
    expect(dialog()).toHaveTextContent("Fill every cell with rock, paper or scissors.");
    const items = within(dialog()).getAllByRole("listitem");
    expect(items).toHaveLength(3);
    expect(items[2]).toHaveTextContent(
      "paper beats rock, scissors beats paper and rock beats scissors",
    );
    expect(within(dialog()).getAllByRole("img")).toHaveLength(3);
    expect(container.querySelectorAll(".guchopa-sign")).toHaveLength(5);
    expect(container.querySelectorAll(".guchopa-sign[data-broken]")).toHaveLength(0);
  });

  it("explains the palette, the notes, the automatic candidates and their keys", () => {
    setup({ rules });
    const text = dialog().textContent;
    expect(text).toContain("select it, then press a hand under the board");
    expect(text).not.toContain("to change it: empty");
    expect(text).toContain("rock on the left, paper in the middle and scissors on the right");
    // The names of the switches as the palette has them.
    const { palette } = defaultMessages;
    expect(text).toContain(`Turn ${palette.notes} on`);
    expect(text).toContain(`Turn ${palette.autoCandidates} on`);
    expect(text).toContain("1 or R for rock, 2 or P for paper, 3 or S for scissors");
    expect(text).toContain("N turns Notes on and off");
  });

  it("says what a hint does that rules a hand out", () => {
    setup({ rules });
    expect(dialog()).toHaveTextContent("Hint explains");
    expect(dialog()).toHaveTextContent("writes the hands that are left as a note");
  });

  it("does not speak of checks and hints without them", () => {
    const { unmount } = setup({ rules, hints: false });
    expect(dialog()).not.toHaveTextContent(/Hint explains|as a note/);
    expect(dialog()).toHaveTextContent("Check marks every entry");
    unmount();

    setup({ rules, checks: false, hints: false });
    expect(dialog()).not.toHaveTextContent(/Check marks|Hint explains|as a note/);
    expect(dialog()).toHaveTextContent("Turn Notes on");
  });

  it("leaves the palette out of the description of the two-hand game", () => {
    setup();
    expect(dialog()).not.toHaveTextContent(/Notes|as a note|candidates|under the board/);
  });
});
