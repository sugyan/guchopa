import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { Activity, StrictMode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Engine, Hand, Hint } from "../engine/types.js";
import { createGame, gameReducer } from "../state/reducer.js";
import type { GameAction } from "../state/types.js";
import { fixtures, type Fixture } from "../testing/fixtures.js";
import { sampleSteps } from "../testing/steps.js";
import { Player, type PlayerProps, type SolveResult } from "./Player.js";

const { easy4, easy6, threeHands6 } = fixtures;

/** The first hint on the 6x6 puzzle. */
const step: Hint = { kind: "step", step: sampleSteps.pair.step };

/** An engine whose answers the test gives by hand, always to the latest request. */
function waiting() {
  let latest: { resolve: (hint: Hint) => void; reject: (error: Error) => void } | undefined;
  const hint = vi.fn<Engine["hint"]>(
    () =>
      new Promise((resolve, reject) => {
        latest = { resolve, reject };
      }),
  );
  const settle = (how: () => void) =>
    act(async () => {
      how();
      await Promise.resolve();
    });
  return {
    engine: { hint },
    answer: (answer: Hint) => settle(() => latest?.resolve(answer)),
    fail: () => settle(() => latest?.reject(new Error("the engine failed"))),
  };
}

/** A player in strict mode whose host writes down what it hears; "asked" is a request for a hint. */
function setup(fixture: Fixture, props: Partial<PlayerProps> = {}) {
  const heard: (GameAction | "asked")[] = [];
  const player = (changed: Partial<PlayerProps> = {}) => (
    <Player
      puzzle={fixture.puzzle}
      solution={fixture.solution}
      onAction={(action) => heard.push(action)}
      onHintRequest={() => heard.push("asked")}
      {...props}
      {...changed}
    />
  );
  const view = render(player(), { wrapper: StrictMode });
  /** What the host has heard since the last look. */
  const news = () => heard.splice(0);
  return { user: userEvent.setup(), player, news, ...view };
}

function cellAt(row: number, col: number): HTMLElement {
  const name = new RegExp(`^Row ${row + 1}, column ${col + 1},`);
  return screen.getByRole("gridcell", { name });
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

function hintIsOpen(): boolean {
  return screen.queryByRole("region", { name: "Hint" }) !== null;
}

/** The hands on the board, as the labels of its cells tell them. */
function handsOnShow(size: number): (Hand | null)[][] {
  const hands = screen.getAllByRole("gridcell").map((cell): Hand | null => {
    const [, , content] = (cell.getAttribute("aria-label") ?? "").split(/[,;] /);
    return content === "rock" ? 0 : content === "paper" ? 1 : null;
  });
  return Array.from({ length: size }, (_, row) => hands.slice(row * size, (row + 1) * size));
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("onAction", () => {
  it("hears of every action once and in order, also of one that changes nothing", async () => {
    const { user, news } = setup(easy4);
    await user.click(cellAt(0, 2));
    expect(news()).toEqual([
      { type: "select", cell: { row: 0, col: 2 } },
      { type: "cycle", cell: { row: 0, col: 2 }, at: expect.any(Number) as number },
    ]);
    // The cell holds rock already.
    await user.keyboard("1");
    await user.click(button("Undo"));
    await user.click(button("Check"));
    expect(news()).toEqual([{ type: "place", hand: 0 }, { type: "undo" }, { type: "check" }]);
  });

  it("hears of what the player sends on its own", async () => {
    const { engine, answer } = waiting();
    const { user, news } = setup(easy6, { engine });
    await user.click(cellAt(0, 0));
    await user.keyboard("2");
    news();
    // The entry is wrong: a check takes the place of the hint.
    await user.click(button("Hint"));
    await answer({ kind: "mistakes", cells: [{ row: 0, col: 0 }] });
    expect(news()).toEqual(["asked", { type: "check" }]);

    await user.keyboard("0");
    news();
    // A hint counts once it is shown, and only once for a board.
    await user.click(button("Hint"));
    expect(news()).toEqual(["asked"]);
    await answer(step);
    expect(news()).toEqual([{ type: "countHint" }]);
    await user.click(button("Close"));
    await user.click(button("Hint"));
    await answer(step);
    expect(news()).toEqual(["asked"]);
  });

  it("hears enough to play the same game again", async () => {
    const { puzzle, solution } = easy6;
    const { engine, answer } = waiting();
    const actions: GameAction[] = [];
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user } = setup(easy6, {
      engine,
      onAction: (action) => actions.push(action),
      onSolved,
    });
    const replay = () => actions.reduce(gameReducer, createGame(puzzle, solution));
    /** Holds the replayed game to the one on show. */
    const compare = () => {
      expect(replay().cells).toEqual(handsOnShow(puzzle.size));
    };
    const press = async (...names: string[]) => {
      for (const name of names) {
        await user.click(button(name));
        compare();
      }
    };

    // Two quick taps on a cell are one step for undo.
    await user.click(cellAt(0, 0));
    await user.click(cellAt(0, 0));
    await press("Undo", "Redo", "Check");
    for (const key of ["{ArrowRight}", "1", "{Backspace}", "{Escape}"]) {
      await user.keyboard(key);
      compare();
    }
    await press("Undo", "Reset");
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Reset" }));
    compare();
    // A step of the engine, and a cell that is revealed for want of one.
    await press("Hint");
    await answer(step);
    await press("Next", "Apply", "Undo", "Redo", "Hint");
    await answer({ kind: "stuck" });
    await press("Reveal the cell");
    for (const [row, hands] of solution.entries()) {
      for (const [col, hand] of hands.entries()) {
        if (handsOnShow(puzzle.size)[row]?.[col] !== null) continue;
        await user.click(cellAt(row, col));
        await user.keyboard(String(hand + 1));
        compare();
      }
    }

    const { status, assists } = replay();
    expect(status).toBe("solved");
    expect(assists).toEqual({ checks: 1, hints: 2 });
    expect(onSolved.mock.calls).toEqual([[{ assists }]]);
    // No kind of action is missing from this game.
    const kinds = new Set(actions.map(({ type }) => type));
    expect([...kinds].sort()).toEqual([
      "applyHint",
      "check",
      "clear",
      "countHint",
      "cycle",
      "move",
      "place",
      "redo",
      "reset",
      "reveal",
      "select",
      "undo",
    ]);
    // A whole game with a replay after every input takes a second or two, and
    // several times that on a busy machine.
  }, 30_000);
});

describe("onHintRequest", () => {
  it("hears of a request before the engine answers, whatever comes of it", async () => {
    const { engine, fail } = waiting();
    const { user, news } = setup(easy6, { engine });
    await user.click(button("Hint"));
    expect(news()).toEqual(["asked"]);
    // The button is busy: this press asks for nothing.
    await user.click(button("Hint"));
    await fail();
    expect(news()).toEqual([]);

    await user.click(cellAt(0, 0));
    news();
    await user.keyboard("h");
    expect(news()).toEqual(["asked"]);
    expect(engine.hint).toHaveBeenCalledTimes(2);
  });

  it("hears of a request in a game that has no hints", async () => {
    const { user, news } = setup(threeHands6, { engine: waiting().engine });
    await user.click(button("Hint"));
    expect(news()).toEqual(["asked"]);
  });
});

describe("assist", () => {
  const names = () =>
    within(screen.getByRole("group", { name: "Game controls" }))
      .getAllByRole("button")
      .map((control) => control.getAttribute("aria-label") ?? control.textContent);

  /** What the description of the game says about the help. */
  async function described(user: UserEvent) {
    await user.click(button("How to play"));
    const text = screen.getByRole("dialog").textContent;
    await user.click(button("Got it"));
    return { check: text.includes("Check marks"), hint: text.includes("Hint explains") };
  }

  it("offers checks and hints unless the host says otherwise", async () => {
    const { user } = setup(easy6, { engine: waiting().engine });
    expect(names()).toEqual(["Undo", "Redo", "Reset", "Check", "Hint"]);
    expect(await described(user)).toEqual({ check: true, hint: true });
  });

  it("can offer checks without hints", async () => {
    const { engine } = waiting();
    const { user, news } = setup(easy6, { engine, assist: "check" });
    expect(names()).toEqual(["Undo", "Redo", "Reset", "Check"]);
    expect(await described(user)).toEqual({ check: true, hint: false });
    await user.click(cellAt(0, 0));
    news();
    await user.keyboard("h");
    expect(news()).toEqual([]);
    expect(engine.hint).not.toHaveBeenCalled();
  });

  it("can offer neither, and then the banner does not speak of help", async () => {
    // Every cell is given but the last one, which takes rock.
    const givens = easy4.solution.map((row, r) =>
      row.map((hand, c) => (r === 3 && c === 3 ? null : hand)),
    );
    const { user } = setup(
      { ...easy4, puzzle: { ...easy4.puzzle, givens } },
      { engine: waiting().engine, assist: "none" },
    );
    expect(names()).toEqual(["Undo", "Redo", "Reset"]);
    expect(await described(user)).toEqual({ check: false, hint: false });
    await user.click(cellAt(3, 3));
    expect(screen.getByText("Solved!")).toBeInTheDocument();
    expect(screen.queryByText(/checks|hints/)).toBeNull();
  });

  it("can take the hints away during a game, and an open one with them", async () => {
    const { engine, answer } = waiting();
    const { user, player, rerender } = setup(easy6, { engine });
    await user.click(cellAt(0, 0));
    await user.click(button("Hint"));
    await answer(step);
    expect(hintIsOpen()).toBe(true);
    expect(cellAt(2, 0)).toHaveAttribute("data-highlight", "line");

    rerender(player({ assist: "none" }));
    expect(hintIsOpen()).toBe(false);
    expect(cellAt(2, 0)).not.toHaveAttribute("data-highlight");
    // It is closed, not hidden: Escape is for the selection again.
    await user.click(cellAt(0, 1));
    await user.keyboard("{Escape}");
    expect(cellAt(0, 1)).not.toHaveAttribute("data-selected");
    rerender(player());
    expect(hintIsOpen()).toBe(false);
    expect(handsOnShow(6)[0]?.slice(0, 2)).toEqual([0, 0]);
  });

  it("gives up a hint in the making when it takes the hints away", async () => {
    const { engine, answer } = waiting();
    const { user, player, news, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    rerender(player({ assist: "check" }));
    rerender(player());
    expect(button("Hint")).not.toHaveAttribute("aria-busy");
    news();
    await answer(step);
    expect(news()).toEqual([]);
    expect(hintIsOpen()).toBe(false);
  });
});

describe("a host", () => {
  it("is called by the functions that it passed last", async () => {
    const { engine, answer } = waiting();
    const { user, player, news, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    news();
    const later: string[] = [];
    rerender(
      player({
        onAction: ({ type }) => later.push(type),
        onHintRequest: () => later.push("asked"),
      }),
    );
    // The request is older than the functions that hear of its hint.
    await answer(step);
    await user.click(button("Close"));
    await user.click(button("Hint"));
    expect(later).toEqual(["countHint", "asked"]);
    expect(news()).toEqual([]);
  });

  it("hears nothing of a hint for a player that is gone", async () => {
    const { engine, answer } = waiting();
    const { user, news, unmount } = setup(easy6, { engine });
    await user.click(button("Hint"));
    unmount();
    news();
    await answer(step);
    expect(news()).toEqual([]);
  });

  it("hears nothing of a hint for a puzzle that has been replaced", async () => {
    const { engine, answer } = waiting();
    const { user, player, news, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    rerender(player({ puzzle: easy4.puzzle, solution: easy4.solution }));
    news();
    await answer(step);
    expect(news()).toEqual([]);
  });

  it("can hide the player, which then gives up the hint that it waits for", async () => {
    const { engine, answer, fail } = waiting();
    const { user, player, news, rerender } = setup(easy6, { engine });
    const show = (mode: "visible" | "hidden") => {
      rerender(<Activity mode={mode}>{player()}</Activity>);
    };
    show("visible");
    await user.click(cellAt(0, 0));
    for (const arrive of [() => answer(step), fail]) {
      await user.click(button("Hint"));
      show("hidden");
      news();
      await arrive();
      show("visible");
      expect(news()).toEqual([]);
      expect(hintIsOpen()).toBe(false);
      expect(screen.getByRole("status")).toBeEmptyDOMElement();
      // The game is as it was, and the button is ready for another request.
      expect(handsOnShow(6)[0]?.[0]).toBe(0);
      expect(button("Hint")).not.toHaveAttribute("aria-busy");
    }

    // The word that the player is still looking goes with the request.
    vi.useFakeTimers();
    fireEvent.click(button("Hint"));
    act(() => {
      vi.advanceTimersByTime(600);
    });
    expect(screen.getByRole("status")).toHaveTextContent("Looking for a hint");
    show("hidden");
    show("visible");
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
  });

  it("may fail without an effect on the game", async () => {
    const reported = vi.fn<(error: unknown) => void>();
    vi.stubGlobal("reportError", reported);
    const failure = new Error("no room to store the action");
    const fail = () => {
      throw failure;
    };
    const { engine } = waiting();
    const { user } = setup(easy6, { engine, onAction: fail, onHintRequest: fail });
    await user.click(cellAt(0, 0));
    expect(handsOnShow(6)[0]?.[0]).toBe(0);
    await user.click(button("Hint"));
    expect(engine.hint).toHaveBeenCalledTimes(1);
    // The selection, the hand and the request.
    expect(reported.mock.calls).toEqual([[failure], [failure], [failure]]);
  });
});
