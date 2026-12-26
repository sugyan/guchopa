import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { Activity, StrictMode } from "react";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import { createEngineError } from "../engine/errors.js";
import type { Engine, Hand, Hint } from "../engine/types.js";
import { defaultMessages, type Messages } from "../messages.js";
import { handsOf, shownNotes } from "../state/notes.js";
import { createGame, gameReducer } from "../state/reducer.js";
import type { GameAction } from "../state/types.js";
import { handSymbols } from "../symbols/hands.js";
import { createFixtureEngine } from "../testing/fixture-engine.js";
import { fixtures, type Fixture } from "../testing/fixtures.js";
import { sampleSteps } from "../testing/steps.js";
import { Player, type PlayerProps, type SolveResult } from "./Player.js";

const { easy4, easy6, threeHands6, threeSignsHard6 } = fixtures;

/** The first hint on the 6x6 puzzle. */
const step: Hint = { kind: "step", step: sampleSteps.pair.step };

/** The games, by the number of their hands, in which the player sends each kind of action. */
const SENT_IN = {
  applyHint: [2, 3],
  check: [2, 3],
  clear: [2, 3],
  countHint: [2, 3],
  cycle: [2, 3],
  move: [2, 3],
  place: [2],
  redo: [2, 3],
  reset: [2, 3],
  reveal: [2, 3],
  select: [2, 3],
  setAutoCandidates: [3],
  toggleHand: [3],
  toggleNote: [3],
  undo: [2, 3],
} satisfies Record<GameAction["type"], readonly (2 | 3)[]>;

/** Holds the actions of a game to those kinds: none of them is missing from it. */
function expectEveryKind(actions: readonly GameAction[], hands: 2 | 3) {
  const kinds = Object.entries<readonly number[]>(SENT_IN).flatMap(([kind, games]) =>
    games.includes(hands) ? [kind] : [],
  );
  expect([...new Set(actions.map(({ type }) => type))].sort()).toEqual(kinds);
}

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

function toggle(name: string): HTMLElement {
  return screen.getByRole("switch", { name });
}

/** The names of the dialogs of the player that are open. */
function openDialogs(): (string | null)[] {
  return [...document.querySelectorAll<HTMLDialogElement>(".guchopa-dialog")]
    .filter(({ open }) => open)
    .map((dialog) => dialog.querySelector("h2")?.textContent ?? null);
}

function hintIsOpen(): boolean {
  return screen.queryByRole("region", { name: "Hint" }) !== null;
}

/**
 * Reads something out of the label of every cell, in the shape of the board.
 * A recorded game does this after every input, which is too often for a
 * search by role through the whole page.
 */
function readCells<T>(size: number, read: (label: string) => T): T[][] {
  const cells = document.querySelectorAll('[role="gridcell"]');
  const found = Array.from(cells, (cell) => read(cell.getAttribute("aria-label") ?? ""));
  return Array.from({ length: size }, (_, row) => found.slice(row * size, (row + 1) * size));
}

const NAMES = ["rock", "paper", "scissors"] as const;

/** The hands on the board, as the labels of its cells tell them. */
function handsOnShow(size: number): (Hand | null)[][] {
  return readCells(size, (label) => {
    const [, , content] = label.split(/[,;] /);
    const hand = NAMES.findIndex((name) => name === content);
    return hand === -1 ? null : (hand as Hand);
  });
}

/** The candidates of the empty cells, as their labels tell them. */
function candidatesOnShow(size: number): Hand[][][] {
  return readCells(size, (label) => {
    const [, listed = ""] = /, candidates? ([^;]*)/.exec(label) ?? [];
    return NAMES.flatMap((name, hand) => (listed.includes(name) ? [hand as Hand] : []));
  });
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
    expectEveryKind(actions, 2);
    // A whole game with a replay after every input takes a second or two, and
    // several times that on a busy machine.
  }, 30_000);

  it("hears enough to play the same three-hand game again", async () => {
    const { puzzle, solution, steps = [] } = threeSignsHard6;
    const actions: GameAction[] = [];
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user } = setup(threeSignsHard6, {
      engine: createFixtureEngine(),
      autoCandidates: true,
      onAction: (action) => actions.push(action),
      onSolved,
    });
    const replay = () =>
      actions.reduce(gameReducer, createGame(puzzle, solution, { autoCandidates: true }));
    /** Holds the replayed game to the one on show: its hands, its candidates and the switch. */
    const compare = () => {
      const game = replay();
      expect({
        cells: game.cells,
        candidates: shownNotes(game).map((row) => row.map(handsOf)),
        automatic: String(game.autoCandidates),
      }).toEqual({
        cells: handsOnShow(puzzle.size),
        candidates: candidatesOnShow(puzzle.size),
        automatic: toggle("Auto candidates").getAttribute("aria-checked"),
      });
    };
    const press = async (...names: string[]) => {
      for (const name of names) {
        await user.click(button(name));
        compare();
      }
    };
    const switchOver = async (name: string) => {
      await user.click(toggle(name));
      compare();
    };
    const type = async (...keys: string[]) => {
      for (const key of keys) {
        await user.keyboard(key);
        compare();
      }
    };
    const tap = async (row: number, col: number) => {
      await user.click(cellAt(row, col));
      compare();
    };
    /** Asks for a hint and goes through it up to its last frame. */
    const openHint = async () => {
      await press("Hint");
      await screen.findByRole("region", { name: "Hint" });
      compare();
      while (screen.queryByRole("button", { name: "Next" }) !== null) await press("Next");
    };

    // The first steps of the engine rule hands out and fill no cell. The next hint needs the notes
    // that they leave, with and without automatic candidates.
    const kinds = steps.slice(0, 2).flatMap(({ actions }) => actions.map(({ kind }) => kind));
    expect(new Set(kinds)).toEqual(new Set(["eliminate"]));
    compare();
    await openHint();
    await press("Apply", "Undo", "Redo");
    await switchOver("Auto candidates");
    await openHint();
    await press("Apply");
    expect(replay().cells).toEqual(puzzle.givens);
    expect(
      shownNotes(replay())
        .flat()
        .some((note) => note !== 0),
    ).toBe(true);

    // Notes by the palette and by the keys, and hands in their place.
    await tap(0, 0);
    await switchOver("Notes");
    await press("Note rock", "Note scissors", "Note rock", "Erase", "Undo");
    await switchOver("Auto candidates");
    await type("{ArrowRight}", "2", "n", "3", "{Backspace}", " ", "{Escape}", "{ArrowDown}");
    await press("Undo", "Redo", "Check", "Reset");
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Reset" }));
    compare();
    expect(toggle("Auto candidates")).toHaveAttribute("aria-checked", "true");

    // The cell is paper. A wrong hand turns the request into a check.
    await tap(0, 0);
    await press("Rock", "Hint");
    await screen.findByText(/^1 entry is incorrect/);
    compare();
    expect(actions.at(-1)).toEqual({ type: "check" });
    // A right hand that its steps have not placed yet: the engine finds nothing on this board.
    await press("Rock", "Paper", "Hint");
    await screen.findByRole("region", { name: "Hint" });
    await press("Reveal the cell");
    for (const [row, hands] of solution.entries()) {
      for (const [col, hand] of hands.entries()) {
        if (handsOnShow(puzzle.size)[row]?.[col] !== null) continue;
        await tap(row, col);
        await press(["Rock", "Paper", "Scissors"][hand] ?? "");
      }
    }

    const { status, assists } = replay();
    expect(status).toBe("solved");
    expect(assists).toEqual({ checks: 2, hints: 3 });
    expect(onSolved.mock.calls).toEqual([[{ assists }]]);
    expectEveryKind(actions, 3);
  }, 60_000);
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

  it("hears of a request that the engine turns down for the game", async () => {
    const hint = vi.fn<Engine["hint"]>(() =>
      Promise.reject(createEngineError("unsupported", "two hands only")),
    );
    const { user, news } = setup(threeHands6, { engine: { hint } });
    await user.click(button("Hint"));
    expect(await screen.findByText("Hints are not available for this puzzle.")).toBeInTheDocument();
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

  it.each([
    ["hint", ["Undo", "Redo", "Reset", "Check", "Hint"]],
    ["check", ["Undo", "Redo", "Reset", "Check"]],
    ["none", ["Undo", "Redo", "Reset"]],
  ] as const)("leaves the three-hand game its palette and its notes: %s", async (assist, left) => {
    const { user } = setup(threeHands6, { engine: waiting().engine, assist });
    expect(names()).toEqual(left);
    expect(await described(user)).toEqual({ check: assist !== "none", hint: assist === "hint" });

    await user.click(cellAt(0, 1));
    await user.click(button("Paper"));
    expect(handsOnShow(6)[0]?.[1]).toBe(1);
    await user.click(button("Erase"));
    await user.click(toggle("Auto candidates"));
    await user.click(toggle("Notes"));
    await user.click(button("Note rock"));
    expect(candidatesOnShow(6)[0]?.[1]).toEqual([1, 2]);
  });

  it("can take the hints of the three-hand game away with all that they draw", async () => {
    const engine = createFixtureEngine();
    const { user, player, rerender, container } = setup(threeSignsHard6, { engine });
    const struck = () => container.querySelectorAll(".guchopa-hand[data-struck]").length;
    const drawn = () => container.querySelectorAll(".guchopa-note").length;
    await user.click(button("Hint"));
    await screen.findByRole("region", { name: "Hint" });
    while (screen.queryByRole("button", { name: "Next" }) !== null) {
      await user.click(button("Next"));
    }
    expect(struck()).toBeGreaterThan(0);

    rerender(player({ assist: "check" }));
    expect(hintIsOpen()).toBe(false);
    expect(struck()).toBe(0);
    expect(drawn()).toBe(0);
    expect(container.querySelector("[data-highlight]")).toBeNull();
    // Nothing of the step has reached the game.
    rerender(player());
    expect(hintIsOpen()).toBe(false);
    expect(candidatesOnShow(6).flat(2)).toEqual([]);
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

describe("messages and symbols", () => {
  /** The default texts, each between two marks that tell it from a text that is not a message. */
  function marked<Texts>(texts: Texts): Texts {
    const mark = (value: unknown): unknown => {
      if (typeof value === "function") {
        return (...parts: unknown[]) => mark((value as (...parts: unknown[]) => unknown)(...parts));
      }
      if (Array.isArray(value)) return value.map(mark);
      if (typeof value === "object" && value !== null) {
        return Object.fromEntries(Object.entries(value).map(([key, text]) => [key, mark(text)]));
      }
      return `⟦${String(value)}⟧`;
    };
    return mark(texts) as Texts;
  }

  const [rock, paper, scissors] = handSymbols.hands;
  const other = {
    messages: marked(defaultMessages),
    symbols: {
      hands: [
        { ...rock, label: "ROCK" },
        { ...paper, label: "PAPER" },
        { ...scissors, label: "SCISSORS" },
      ],
    },
  } satisfies Partial<PlayerProps>;

  function unmarked(element: HTMLElement): string {
    return element.textContent.replace(/⟦[^⟧]*⟧/g, "");
  }

  function status(): HTMLElement {
    return screen.getByRole("status");
  }

  it("can change while a hint is open, which stays at its frame", async () => {
    const engine = createFixtureEngine({ steps: [sampleSteps.pair] });
    const { user, player, news, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    const panel = await screen.findByRole("region", { name: "Hint" });
    await user.click(button("Next"));
    expect(panel).toHaveTextContent("So the cells in columns 3 and 6 must be rock.");
    news();
    rerender(player(other));
    expect(panel).toHaveAccessibleName("⟦Hint⟧");
    expect(panel).toHaveTextContent("So the cells in columns 3 and 6 must be ROCK.");
    expect(unmarked(panel)).not.toMatch(/[a-z]/i);
    expect(news()).toEqual([]);
    await user.click(button("⟦Apply⟧"));
    expect(news().map((action) => action !== "asked" && action.type)).toEqual(["applyHint"]);
  });

  it("may be written anew at every render of the host, which leaves an open hint as it is", async () => {
    const engine = createFixtureEngine({ steps: [sampleSteps.pair] });
    const { user, player, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    const panel = await screen.findByRole("region", { name: "Hint" });
    await user.click(button("Next"));
    // What a reader has of an open hint: a place in its text, and the height that the panel keeps.
    const text = panel.querySelector<HTMLElement>(".guchopa-hint-text");
    if (text === null) throw new Error("the panel has no text");
    const read = () => [text.scrollTop, panel.style.getPropertyValue("--guchopa-hint-kept")];
    text.scrollTop = 46;
    panel.style.setProperty("--guchopa-hint-kept", "384px");
    const anew = () =>
      ({
        messages: { ...defaultMessages, hints: { ...defaultMessages.hints } },
        symbols: { hands: [{ ...rock }, { ...paper }, { ...scissors }] },
      }) satisfies Partial<PlayerProps>;
    for (const props of [
      anew(),
      anew(),
      { messages: anew().messages },
      { symbols: anew().symbols },
    ]) {
      rerender(player(props));
      expect(read()).toEqual([46, "384px"]);
    }
    // Other words make another text: it starts at its top, and the panel is measured anew.
    rerender(player(other));
    expect(panel).toHaveTextContent("So the cells in columns 3 and 6 must be ROCK.");
    expect(read()).toEqual([0, ""]);
  });

  it("may lack what stands between two sentences, and then nothing does", async () => {
    // TypeScript asks for the member; a host in plain JavaScript can have a set without it.
    const messages = { ...defaultMessages, sentenceGap: undefined } as unknown as Messages;
    const { user } = setup(threeHands6, { messages, engine: createFixtureEngine() });
    const joined = [/empty the cell\.Press N/, /move back\.N turns/, /yourself\.A step/];
    await user.click(button("How to play"));
    for (const text of joined) expect(document.body).toHaveTextContent(text);
    expect(document.body).not.toHaveTextContent("undefined");
  });

  it("can change while a cell is offered that no step fills", async () => {
    const engine = { hint: () => Promise.resolve<Hint>({ kind: "stuck" }) };
    const { user, player, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    const panel = await screen.findByRole("region", { name: "Hint" });
    rerender(player(other));
    expect(panel).toHaveAccessibleName("⟦Hint⟧");
    expect(unmarked(panel)).not.toMatch(/[a-z]/i);
    await user.click(button("⟦Reveal the cell⟧"));
    expect(status()).toHaveTextContent("⟦Revealed: the cell in row 1, column 1 is ROCK.⟧");
    rerender(player());
    expect(status()).toHaveTextContent("Revealed: the cell in row 1, column 1 is rock.");
  });

  it("can change what the player has just said", async () => {
    const { user, player, rerender } = setup(threeSignsHard6);
    const said: string[] = [];
    const both = () => {
      for (const props of [{}, other]) {
        rerender(player(props));
        said.push(status().textContent);
      }
      rerender(player());
    };
    await user.click(button("Rock"));
    both();
    await user.click(toggle("Notes"));
    await user.keyboard("n");
    both();
    await user.click(button("Check"));
    both();
    expect(said).toEqual([
      "Select a cell first.",
      "⟦Select a cell first.⟧",
      "Notes are off: a hand fills the cell.",
      "⟦Notes are off: a hand fills the cell.⟧",
      "No mistakes so far.",
      "⟦No mistakes so far.⟧",
    ]);
  });

  it("can change while the player looks for a hint", async () => {
    vi.useFakeTimers();
    const { engine, answer } = waiting();
    const { player, rerender } = setup(easy6, { engine });
    fireEvent.click(button("Hint"));
    act(() => {
      vi.advanceTimersByTime(1000);
    });
    expect(status()).toHaveTextContent("Looking for a hint…");
    rerender(player(other));
    expect(status()).toHaveTextContent("⟦Looking for a hint…⟧");
    await answer(step);
    expect(status()).toBeEmptyDOMElement();
    expect(screen.getByRole("region", { name: "⟦Hint⟧" })).toBeInTheDocument();
  });
});

describe("completionBanner", () => {
  /** The 4x4 puzzle with every cell given but the last one, which a click fills with its hand. */
  const lastCell: Fixture = {
    ...easy4,
    puzzle: {
      ...easy4.puzzle,
      givens: easy4.solution.map((row, r) =>
        row.map((hand, c) => (r === 3 && c === 3 ? null : hand)),
      ),
    },
  };

  /** Such a player, with what the page has scrolled to since the last look, each by its class. */
  function setupLastCell(
    completionBanner: PlayerProps["completionBanner"],
    props: Partial<PlayerProps> = {},
  ) {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    onTestFinished(() => {
      scroll.mockRestore();
    });
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const view = setup(lastCell, { completionBanner, onSolved, ...props });
    return {
      ...view,
      onSolved,
      change: (value: PlayerProps["completionBanner"]) => {
        view.rerender(view.player({ completionBanner: value }));
      },
      scrolled: () =>
        scroll.mock.instances.splice(0).map((element) => (element as Element).className),
    };
  }

  function bannerIsThere(): boolean {
    return screen.queryByText("Solved!") !== null;
  }

  it("comes and goes with the property on a solved board, and nothing scrolls", async () => {
    const { user, onSolved, change, scrolled, container } = setupLastCell("none");
    await user.click(cellAt(3, 3));
    expect(container.querySelector(".guchopa-board")).toHaveAttribute("data-solved");
    expect(bannerIsThere()).toBe(false);
    for (const value of ["show", "none", "scroll", "none", undefined, "show"] as const) {
      change(value);
      expect(bannerIsThere()).toBe(value !== "none");
      const status = screen.getByRole("status");
      expect(status).toHaveTextContent(/^Puzzle solved\.$/);
      // Without the banner the line has its room, and only what it says is hidden.
      expect(status.classList.contains("guchopa-visually-hidden")).toBe(value !== "none");
      expect(status.querySelectorAll(".guchopa-visually-hidden")).toHaveLength(
        value === "none" ? 1 : 0,
      );
    }
    expect(scrolled()).toEqual([]);
    expect(onSolved).toHaveBeenCalledTimes(1);
  });

  it("goes away when it was scrolled to and the host does without it after all", async () => {
    const { user, onSolved, change, scrolled } = setupLastCell("scroll");
    await user.click(cellAt(3, 3));
    expect(bannerIsThere()).toBe(true);
    expect(scrolled()).toEqual(["guchopa-outcome"]);
    change("none");
    expect(bannerIsThere()).toBe(false);
    expect(scrolled()).toEqual([]);
    expect(onSolved).toHaveBeenCalledTimes(1);
  });

  it("is not scrolled to later for the line about a cell that was revealed", async () => {
    const { engine, answer } = waiting();
    const { user, change, scrolled } = setupLastCell("none", { engine });
    await user.click(button("Hint"));
    await answer({ kind: "stuck" });
    await user.click(button("Reveal the cell"));
    expect(handsOnShow(4)).toEqual(easy4.solution);
    scrolled();
    change("scroll");
    expect(bannerIsThere()).toBe(true);
    expect(scrolled()).toEqual([]);
  });

  it("is scrolled to by the value of the moment at which the board becomes solved", async () => {
    const { user, onSolved, change, scrolled } = setupLastCell("none");
    change("scroll");
    await user.click(cellAt(3, 3));
    expect(scrolled()).toEqual(["guchopa-outcome"]);
    await user.click(button("Undo"));
    change("show");
    await user.click(button("Redo"));
    expect(bannerIsThere()).toBe(true);
    expect(scrolled()).toEqual([]);
    await user.click(button("Undo"));
    change(undefined);
    await user.click(button("Redo"));
    expect(scrolled()).toEqual(["guchopa-outcome"]);
    expect(onSolved).toHaveBeenCalledTimes(3);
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

  it("does not scroll to an old line once more when it shows the player again", async () => {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    const { user, player, rerender } = setup(easy6);
    const show = (mode: "visible" | "hidden") => {
      rerender(<Activity mode={mode}>{player()}</Activity>);
    };
    show("visible");
    await user.click(button("Check"));
    expect(scroll).toHaveBeenCalled();
    scroll.mockClear();
    show("hidden");
    show("visible");
    expect(screen.getByRole("status")).toHaveTextContent("No mistakes so far.");
    expect(scroll).not.toHaveBeenCalled();
    await user.click(button("Check"));
    expect(scroll).toHaveBeenCalled();
    scroll.mockRestore();
  });

  it("can close a dialog of its own on every Escape that the player has not used", async () => {
    const { engine, answer } = waiting();
    const onNewPuzzle = vi.fn<() => void>();
    const { user, player, rerender } = setup(easy6, { engine });
    // Both listeners run after the player: a handler that React calls around it, and one on the
    // document while the event bubbles.
    const closed = { around: vi.fn<() => void>(), document: vi.fn<() => void>() };
    const closeOn =
      (close: () => void) => (event: Pick<KeyboardEvent, "key" | "defaultPrevented">) => {
        if (event.key === "Escape" && !event.defaultPrevented) close();
      };
    rerender(<div onKeyDown={closeOn(closed.around)}>{player({ onNewPuzzle })}</div>);
    const listen = closeOn(closed.document);
    document.addEventListener("keydown", listen);
    const escape = () => user.keyboard("{Escape}");

    await user.click(cellAt(0, 0));
    for (const [opener, title] of [
      ["How to play", "How to play"],
      ["Reset", "Reset the puzzle?"],
      ["New puzzle", "Leave this puzzle?"],
    ] as const) {
      await user.click(button(opener));
      expect(openDialogs()).toEqual([title]);
      await escape();
      expect(openDialogs()).toEqual([]);
    }
    await user.click(button("Hint"));
    await answer(step);
    expect(hintIsOpen()).toBe(true);
    await escape();
    expect(hintIsOpen()).toBe(false);
    cellAt(0, 0).focus();
    expect(cellAt(0, 0)).toHaveAttribute("data-selected");
    await escape();
    expect(cellAt(0, 0)).not.toHaveAttribute("data-selected");
    expect(closed.around).not.toHaveBeenCalled();
    expect(closed.document).not.toHaveBeenCalled();
    // Nothing is left that the player could close.
    await escape();
    expect(closed.around).toHaveBeenCalledTimes(1);
    expect(closed.document).toHaveBeenCalledTimes(1);
    document.removeEventListener("keydown", listen);
    expect(onNewPuzzle).not.toHaveBeenCalled();
    expect(handsOnShow(6)[0]?.[0]).toBe(0);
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

  it.each([
    { name: "left out", props: {}, banner: true },
    { name: "show", props: { completionBanner: "show" }, banner: true },
    { name: "none", props: { completionBanner: "none" }, banner: false },
  ] as const)(
    "may fail to celebrate a solved board, which stays on the page: the banner $name",
    async (ending) => {
      const reported = vi.fn<(error: unknown) => void>();
      vi.stubGlobal("reportError", reported);
      const failure = new Error("no confetti");
      const onSolved = vi.fn<(result: SolveResult) => void>(() => {
        throw failure;
      });
      const { user, container } = setup(easy4, { onSolved, ...ending.props });
      for (const [row, hands] of easy4.solution.entries()) {
        for (const [col, hand] of hands.entries()) {
          if (easy4.puzzle.givens[row]?.[col] !== null) continue;
          await user.click(cellAt(row, col));
          await user.keyboard(hand === 0 ? "r" : "p");
        }
      }
      expect(onSolved.mock.calls).toEqual([[{ assists: { checks: 0, hints: 0 } }]]);
      expect(reported.mock.calls).toEqual([[failure]]);
      // The mistake of the host took nothing from the page.
      const board = container.querySelector(".guchopa-board");
      expect(board).toHaveAttribute("data-solved");
      expect(screen.queryAllByText("Solved!")).toHaveLength(ending.banner ? 1 : 0);
      expect(screen.getByRole("status")).toHaveTextContent("Puzzle solved.");
      expect(handsOnShow(4)).toEqual(easy4.solution);
      await user.click(button("Undo"));
      expect(board).not.toHaveAttribute("data-solved");
      expect(screen.queryByText("Solved!")).toBeNull();
    },
  );
});
