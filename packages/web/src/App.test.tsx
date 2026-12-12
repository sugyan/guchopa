import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Engine, GenerateResult } from "guchopa-player";
import { createFixtureEngine, fixtures } from "guchopa-player/testing";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App.js";

/** An engine that hands out the given seeds, one after the other. */
function engineWithSeeds(...seeds: string[]): Engine {
  const upcoming = [...seeds];
  return createFixtureEngine({ randomSeed: () => upcoming.shift() ?? "0" });
}

/** Opens the app at an address, as a visitor who follows a link does. */
function visit(address: string, engine: Engine = engineWithSeeds()) {
  window.history.replaceState(null, "", address);
  const user = userEvent.setup();
  const entries = window.history.length;
  render(
    <StrictMode>
      <App engine={engine} />
    </StrictMode>,
  );
  return {
    user,
    engine,
    /** How many entries the history has gained since the visit began. */
    added: () => window.history.length - entries,
  };
}

function address(): string {
  return window.location.pathname + window.location.search;
}

/** Goes back or forward in the history and waits for the address to follow. */
async function travel(direction: "back" | "forward") {
  const before = window.location.href;
  act(() => {
    window.history[direction]();
  });
  await waitFor(() => {
    expect(window.location.href).not.toBe(before);
  });
}

function form(): Promise<HTMLElement> {
  return screen.findByRole("form", { name: "New puzzle" });
}

function board(size: number): Promise<HTMLElement> {
  return screen.findByRole("grid", { name: `Puzzle board, ${size} by ${size} cells` });
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

function givens(): number {
  return screen.getAllByRole("gridcell", { name: /, given/ }).length;
}

function count(grid: readonly (readonly unknown[])[]): number {
  return grid.flat().filter((item) => item !== null).length;
}

beforeEach(() => {
  window.history.replaceState(null, "", "/");
});

describe("the start", () => {
  it("shows the title and the form at an address without a request", async () => {
    const { added } = visit("/");
    expect(screen.getByRole("heading", { level: 1, name: "guchopa" })).toBeInTheDocument();
    await form();
    expect(screen.queryByRole("grid")).toBeNull();
    expect(address()).toBe("/");
    expect(added()).toBe(0);
  });

  it("shows the puzzle of a link at once", async () => {
    const engine = engineWithSeeds();
    const generate = vi.spyOn(engine, "generate");
    const { added } = visit("/?size=6&difficulty=medium&style=mixed&seed=123", engine);
    await board(6);
    expect(screen.queryByRole("form")).toBeNull();
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith({
      rules: { hands: 2 },
      size: 6,
      seed: "123",
      difficulty: "medium",
      style: "mixed",
    });
    expect(givens()).toBe(count(fixtures.medium6.puzzle.givens));
    // The address already says what is on show.
    expect(address()).toBe("/?size=6&difficulty=medium&style=mixed&seed=123");
    expect(added()).toBe(0);
  });

  it("tidies an address that asks for a puzzle in other words", async () => {
    const { added } = visit("/?seed=007&utm_source=somewhere&size=4");
    await board(4);
    expect(address()).toBe("/?size=4&seed=7");
    expect(added()).toBe(0);
  });

  it.each(["/?size=6", "/?size=six&seed=1", "/?size=6&seed=1&difficulty=impossible", "/?x=1"])(
    "shows the form at %s and leaves the address alone",
    async (link) => {
      const engine = engineWithSeeds();
      const generate = vi.spyOn(engine, "generate");
      const { added } = visit(link, engine);
      await form();
      expect(generate).not.toHaveBeenCalled();
      expect(address()).toBe(link);
      expect(added()).toBe(0);
    },
  );

  it("shows the nearest puzzle for a link that the engine cannot serve, and corrects the address", async () => {
    const engine = engineWithSeeds();
    const generate = vi.spyOn(engine, "generate");
    const { added } = visit("/?size=12&seed=5", engine);
    // The largest board of the fixtures has ten rows.
    await board(10);
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith({
      rules: { hands: 2 },
      size: 10,
      seed: "5",
      style: "mixed",
    });
    expect(screen.queryByRole("alert")).toBeNull();
    expect(address()).toBe("/?size=10&style=mixed&seed=5");
    expect(added()).toBe(0);
  });

  it("drops a difficulty that the size of a link does not reach", async () => {
    const { added } = visit("/?size=4&difficulty=master&seed=5");
    await board(4);
    expect(address()).toBe("/?size=4&style=mixed&seed=5");
    expect(added()).toBe(0);
  });

  it("shows the game that the engine has in place of the three-hand game of a link", async () => {
    const engine = engineWithSeeds();
    const generate = vi.spyOn(engine, "generate");
    const { added } = visit("/?hands=3&size=6&seed=5", engine);
    await board(6);
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith({
      rules: { hands: 2 },
      size: 6,
      seed: "5",
      style: "mixed",
    });
    expect(address()).toBe("/?size=6&style=mixed&seed=5");
    expect(added()).toBe(0);
  });

  it("keeps the corrected address apart from the entries before and after it", async () => {
    const { user, added } = visit("/?size=12&seed=5", engineWithSeeds("3"));
    await board(10);
    await user.click(button("New puzzle"));
    await form();
    expect(address()).toBe("/");
    await user.click(button("Generate"));
    await board(10);
    expect(address()).toBe("/?size=10&style=mixed&seed=3");
    expect(added()).toBe(2);

    await travel("back");
    await form();
    await travel("back");
    await board(10);
    // The way back leads to the corrected address, which asks for what is offered.
    expect(address()).toBe("/?size=10&style=mixed&seed=5");
  });
});

describe("an engine that does not start", () => {
  /** An engine that fails until it is started anew, as the engine behind a worker does. */
  function stubborn() {
    const served = engineWithSeeds();
    let working = false;
    const refuse = () => Promise.reject(new Error("the module could not be loaded"));
    const engine = {
      ...served,
      info: () => (working ? served.info() : refuse()),
      generate: (...args: Parameters<Engine["generate"]>) =>
        working ? served.generate(...args) : refuse(),
      restart: vi.fn(() => {
        working = true;
      }),
    };
    return engine;
  }

  it("is started anew when the visitor tries again", async () => {
    const engine = stubborn();
    const { user } = visit("/", engine);
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The puzzle generator could not be started.",
    );
    expect(screen.getByRole("heading", { level: 1, name: "guchopa" })).toBeInTheDocument();
    expect(engine.restart).not.toHaveBeenCalled();

    await user.click(button("Try again"));
    await form();
    expect(engine.restart).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows the puzzle of the link once it has started", async () => {
    const engine = stubborn();
    const { user, added } = visit("/?size=4&seed=9", engine);
    await screen.findByRole("alert");
    expect(address()).toBe("/?size=4&seed=9");

    await user.click(button("Try again"));
    await board(4);
    expect(address()).toBe("/?size=4&seed=9");
    expect(added()).toBe(0);
  });

  it("is asked again as it is when it cannot be started anew", async () => {
    const engine = engineWithSeeds();
    const info = vi.spyOn(engine, "info").mockRejectedValueOnce(new Error("not yet"));
    const { user } = visit("/", engine);
    await user.click(await screen.findByRole("button", { name: "Try again" }));
    await form();
    expect(info).toHaveBeenCalledTimes(2);
  });
});

describe("the address", () => {
  it("carries the request of a generated puzzle with the seed that was drawn", async () => {
    const { user, added } = visit("/", engineWithSeeds("41"));
    await form();
    await user.click(screen.getByRole("radio", { name: "Medium" }));
    await user.click(button("Generate"));
    await board(6);
    expect(address()).toBe("/?size=6&difficulty=medium&style=mixed&seed=41");
    expect(added()).toBe(1);
  });

  it("returns to the bare path for a new puzzle", async () => {
    const { user, added } = visit("/?size=4&seed=9");
    await board(4);
    await user.click(button("New puzzle"));
    await form();
    expect(address()).toBe("/");
    expect(added()).toBe(1);
  });

  it("keeps the path that the app is served under", async () => {
    const { user } = visit("/guchopa/", engineWithSeeds("2"));
    await form();
    await user.click(button("Generate"));
    await board(6);
    expect(address()).toBe("/guchopa/?size=6&style=mixed&seed=2");
    await user.click(button("New puzzle"));
    expect(address()).toBe("/guchopa/");
  });
});

describe("going back and forward", () => {
  it("returns to the form, to the puzzles and to the form again", async () => {
    const { user, engine } = visit("/", engineWithSeeds("0", "1"));
    const generate = vi.spyOn(engine, "generate");
    await form();
    await user.click(button("Generate"));
    await board(6);
    expect(givens()).toBe(count(fixtures.easy6.puzzle.givens));
    await user.click(button("New puzzle"));
    await user.click(screen.getByRole("radio", { name: /^4\s×\s4$/ }));
    await user.click(button("Generate"));
    await board(4);
    expect(address()).toBe("/?size=4&style=mixed&seed=1");
    expect(generate).toHaveBeenCalledTimes(2);

    await travel("back");
    await form();
    expect(address()).toBe("/");
    expect(screen.queryByRole("grid")).toBeNull();

    await travel("back");
    await board(6);
    expect(address()).toBe("/?size=6&style=mixed&seed=0");
    expect(givens()).toBe(count(fixtures.easy6.puzzle.givens));
    expect(generate).toHaveBeenCalledTimes(3);
    expect(generate).toHaveBeenLastCalledWith({
      rules: { hands: 2 },
      size: 6,
      seed: "0",
      style: "mixed",
    });

    await travel("back");
    await form();
    expect(address()).toBe("/");

    await travel("forward");
    await board(6);
    await travel("forward");
    await form();
    await travel("forward");
    await board(4);
    expect(address()).toBe("/?size=4&style=mixed&seed=1");
  });

  it("adds no entries of its own while it follows the history", async () => {
    const { user, added } = visit("/", engineWithSeeds("0"));
    await form();
    await user.click(button("Generate"));
    await board(6);
    expect(added()).toBe(1);
    await travel("back");
    await form();
    await travel("forward");
    await board(6);
    // Had the app pushed an entry for the puzzle it was sent to, there would be no way back.
    expect(added()).toBe(1);
    await travel("back");
    await form();
    expect(address()).toBe("/");
  });

  it("leaves the game alone when the address still asks for the same puzzle", async () => {
    const { user } = visit("/?size=6&seed=0");
    await board(6);
    await user.click(screen.getByRole("gridcell", { name: /^Row 1, column 3, empty/ }));
    act(() => {
      window.dispatchEvent(new PopStateEvent("popstate"));
    });
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.getByRole("gridcell", { name: /^Row 1, column 3, rock/ })).toBeInTheDocument();
  });

  it("drops a puzzle that arrives after the visitor has moved on", async () => {
    let deliver: (result: GenerateResult) => void = () => undefined;
    const served = engineWithSeeds("7");
    const engine: Engine = {
      ...served,
      generate: () =>
        new Promise((resolve) => {
          deliver = resolve;
        }),
    };
    const { user, added } = visit("/", engine);
    await form();
    await user.click(button("Generate"));
    expect(button("Generating…")).toBeInTheDocument();

    // The visitor follows a link to another address of the app and comes back.
    act(() => {
      window.history.pushState(null, "", "/?size=4&seed=1");
      window.dispatchEvent(new PopStateEvent("popstate"));
    });
    expect(await screen.findByRole("status")).toHaveTextContent("Preparing the puzzle…");
    await travel("back");
    await form();

    const late = await served.generate({ rules: { hands: 2 }, size: 4, seed: "1" });
    act(() => {
      deliver(late);
    });
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByRole("grid")).toBeNull();
    expect(address()).toBe("/");
    expect(added()).toBe(1);
  });
});
