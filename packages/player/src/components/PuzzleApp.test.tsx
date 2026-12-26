import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { StrictMode, useState } from "react";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import { createEngineError } from "../engine/errors.js";
import type {
  Engine,
  EngineErrorCode,
  EngineInfo,
  GameInfo,
  GenerateRequest,
  GenerateResult,
} from "../engine/types.js";
import { defaultMessages } from "../messages.js";
import { letterSymbols } from "../symbols/letters.js";
import { createFixtureEngine } from "../testing/fixture-engine.js";
import { fixtures } from "../testing/fixtures.js";
import { PuzzleApp, type PuzzleAppProps } from "./PuzzleApp.js";

type Generated = NonNullable<PuzzleAppProps["onGenerated"]>;

/** The fixture engine with seeds that are handed out in order, and with other parts replaced. */
function engineWith(overrides: Partial<Engine> = {}, ...seeds: string[]): Engine {
  const upcoming = [...seeds];
  return { ...createFixtureEngine({ randomSeed: () => upcoming.shift() ?? "0" }), ...overrides };
}

/**
 * An engine that claims to offer the given games. It serves the fixture of
 * the wanted game and size, whatever style and difficulty are asked for.
 */
function offering(...games: GameInfo[]): Engine {
  // Among the 6x6 fixtures, an even seed selects the easy one.
  const engine = createFixtureEngine({ randomSeed: () => "0" });
  return {
    ...engine,
    info: async (): Promise<EngineInfo> => ({ ...(await engine.info()), games }),
    generate: async ({ rules, size, seed, style }) => ({
      ...(await engine.generate({ rules, size, seed })),
      style: style ?? "mixed",
    }),
  };
}

const rich: GameInfo = {
  rules: { hands: 2 },
  sizes: [
    { size: 4, styles: [{ style: "mixed", difficulties: ["easy"] }] },
    {
      size: 6,
      styles: [
        { style: "mixed", difficulties: ["easy", "medium", "hard"] },
        { style: "sign-heavy", difficulties: ["easy", "medium"] },
        { style: "classic", difficulties: ["medium", "hard", "expert"] },
      ],
    },
  ],
};

const threeHands: GameInfo = {
  rules: { hands: 3 },
  sizes: [{ size: 9, styles: [{ style: "classic", difficulties: ["master"] }] }],
};

/** A promise that the test settles by hand. */
function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}

function result(request: GenerateRequest, fixture = fixtures.easy6): GenerateResult {
  return {
    puzzle: fixture.puzzle,
    solution: fixture.solution,
    difficulty: fixture.difficulty ?? "easy",
    seed: request.seed,
    style: request.style ?? "mixed",
    stats: { givens: 0, signs: 0, attempts: 1 },
    generatorVersion: 0,
  };
}

function setup(props: Partial<PuzzleAppProps> = {}, strict = false) {
  const user = userEvent.setup();
  const handlers = { onGenerated: vi.fn<Generated>(), onCleared: vi.fn<() => void>() };
  const app = <PuzzleApp engine={engineWith()} {...handlers} {...props} />;
  const view = render(strict ? <StrictMode>{app}</StrictMode> : app);
  return { user, ...handlers, ...view };
}

function form(): Promise<HTMLElement> {
  return screen.findByRole("form", { name: "New puzzle" });
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

function radio(name: string | RegExp): HTMLInputElement {
  return screen.getByRole("radio", { name });
}

function size(cells: number): HTMLInputElement {
  return radio(new RegExp(`^${cells}\\s×\\s${cells}$`));
}

/** The labels of the radio buttons of one choice, in order. */
function choices(legend: string): string[] {
  const group = screen.getByRole("group", { name: legend });
  return within(group)
    .getAllByRole("radio")
    .map((input) => {
      // The name of the option, also where a picture is drawn in its place.
      const option = input.closest("label");
      const name = option?.querySelector(".guchopa-visually-hidden") ?? option;
      return name?.textContent.replaceAll(" ", " ") ?? "";
    });
}

function seedField(): HTMLInputElement {
  return screen.getByRole("textbox", { name: "Seed" });
}

/** Solves the 4x4 fixture by clicks alone; `beforeEntry` runs before every cell that it fills. */
async function solveEasy4(user: UserEvent, beforeEntry: () => void = () => undefined) {
  const { puzzle, solution } = fixtures.easy4;
  for (const [row, hands] of solution.entries()) {
    for (const [col, hand] of hands.entries()) {
      if (puzzle.givens[row]?.[col] !== null) continue;
      beforeEntry();
      const name = new RegExp(`^Row ${row + 1}, column ${col + 1},`);
      const cell = screen.getByRole("gridcell", { name });
      // The first click puts rock into the cell and the second one paper.
      for (let clicks = 0; clicks <= hand; clicks++) await user.click(cell);
    }
  }
}

describe("the form", () => {
  it("is built from what the engine offers", async () => {
    setup();
    expect(screen.getByRole("status")).toHaveTextContent("Loading…");
    await form();
    expect(screen.queryByText("Loading…")).toBeNull();
    // The form has a place for announcements, which is empty.
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
    expect(choices("Size")).toEqual(["4 × 4", "6 × 6", "8 × 8", "10 × 10"]);
    expect(choices("Clues")).toEqual(["Mixed"]);
    expect(choices("Difficulty")).toEqual(["Any", "Easy", "Medium", "Expert", "Master"]);
    expect(size(6)).toBeChecked();
    expect(radio("Mixed")).toBeChecked();
    // The easiest puzzles are the first ones; any difficulty is a choice of its own.
    expect(radio("Easy")).toBeChecked();
    expect(seedField()).toHaveValue("");
    expect(seedField()).toHaveAccessibleDescription(
      "Optional. The same seed and settings always give the same puzzle.",
    );
    expect(screen.queryByRole("grid")).toBeNull();
  });

  it("moves the chips of the sizes together only where there are many", async () => {
    const dense = () =>
      ["Size", "Clues", "Difficulty"].filter((name) =>
        screen.getByRole("group", { name }).hasAttribute("data-dense"),
      );
    const sized = (...sizes: number[]): GameInfo => ({
      rules: { hands: 2 },
      sizes: sizes.map((size) => ({ size, styles: [{ style: "mixed", difficulties: ["easy"] }] })),
    });
    const few = setup({ engine: offering(sized(4, 6, 8)) });
    await form();
    expect(dense()).toEqual([]);
    few.unmount();

    setup({ engine: offering(sized(4, 6, 8, 10, 12)) });
    await form();
    expect(dense()).toEqual(["Size"]);
    // They look closer together, and are named as before.
    expect(choices("Size")).toEqual(["4 × 4", "6 × 6", "8 × 8", "10 × 10", "12 × 12"]);
  });

  it("asks the engine once what it offers", async () => {
    const engine = engineWith();
    const info = vi.spyOn(engine, "info");
    setup({ engine }, true);
    await form();
    expect(info).toHaveBeenCalledTimes(1);
  });

  it("offers the choice between games only when there is more than one", async () => {
    const one = setup({ engine: offering(rich) });
    await form();
    expect(screen.queryByRole("group", { name: "Game" })).toBeNull();
    one.unmount();

    const { user } = setup({ engine: offering(rich, threeHands) });
    await form();
    expect(choices("Game")).toEqual(["Rock and paper", "Rock, paper and scissors"]);
    expect(radio("Rock and paper")).toBeChecked();

    await user.click(radio("Rock, paper and scissors"));
    expect(choices("Size")).toEqual(["9 × 9"]);
    expect(choices("Clues")).toEqual(["Hands only"]);
    expect(choices("Difficulty")).toEqual(["Any", "Master"]);
  });

  it("shows the hands of a game in place of its name, which assistive technology still reads", async () => {
    setup({ engine: offering(rich, threeHands), symbols: letterSymbols });
    await form();
    const chips = within(screen.getByRole("group", { name: "Game" }))
      .getAllByRole("radio")
      .map((input) => input.closest("label"));
    expect(chips.map((chip) => chip?.title)).toEqual([
      "Rock and paper",
      "Rock, paper and scissors",
    ]);
    const pictures = chips.map((chip) => chip?.querySelector(".guchopa-chip-hands"));
    expect(pictures.map((picture) => picture?.textContent)).toEqual(["RP", "RPS"]);
    for (const picture of pictures) expect(picture).toHaveAttribute("aria-hidden", "true");
    // The other choices are read as they are written.
    expect(size(6).closest("label")).not.toHaveAttribute("title");
  });

  it("settles on what the other game offers, there and back", async () => {
    const generate = vi.fn<Engine["generate"]>(() => new Promise(() => undefined));
    const { user } = setup({ engine: engineWith({ generate }) });
    await form();
    const [two, three] = ["Rock and paper", "Rock, paper and scissors"];
    const all = () => ["Size", "Clues", "Difficulty"].map(choices);
    const offeredWithTwo = all();
    await user.click(size(8));
    await user.click(radio("Any"));
    await user.click(radio(three));
    // Nine is nearer to eight than six is, and any difficulty is a wish of its own.
    expect(size(9)).toBeChecked();
    expect(radio("Any")).toBeChecked();
    expect(choices("Size")).toEqual(["6 × 6", "9 × 9"]);
    await user.click(size(6));
    await user.click(radio("Expert"));

    await user.click(radio(two));
    expect(size(6)).toBeChecked();
    expect(radio("Expert")).toBeChecked();
    expect(all()).toEqual(offeredWithTwo);
    await user.click(button("Generate"));
    expect(generate).toHaveBeenCalledWith(
      expect.objectContaining({ rules: { hands: 2 }, size: 6, difficulty: "expert" }),
    );
  });

  it("offers the styles of the size and the difficulties of the size and style", async () => {
    const { user } = setup({ engine: offering(rich) });
    await form();
    expect(choices("Clues")).toEqual(["Mixed", "Mostly signs", "Hands only"]);
    expect(choices("Difficulty")).toEqual(["Any", "Easy", "Medium", "Hard"]);

    await user.click(radio("Hands only"));
    expect(choices("Difficulty")).toEqual(["Any", "Medium", "Hard", "Expert"]);

    await user.click(size(4));
    expect(choices("Clues")).toEqual(["Mixed"]);
    expect(choices("Difficulty")).toEqual(["Any", "Easy"]);
  });

  it("keeps the chosen difficulty while it is still offered", async () => {
    const { user } = setup({ engine: offering(rich) });
    await form();
    await user.click(radio("Medium"));
    await user.click(radio("Mostly signs"));
    expect(radio("Medium")).toBeChecked();
    await user.click(radio("Hands only"));
    expect(radio("Medium")).toBeChecked();

    // The smallest board has no medium puzzles: the choice falls back for good.
    await user.click(size(4));
    expect(radio("Easy")).toBeChecked();
    await user.click(size(6));
    expect(radio("Easy")).toBeChecked();
    expect(radio("Mixed")).toBeChecked();

    // Down to the hardest puzzles below the chosen ones, and up where none are easier.
    await user.click(radio("Hard"));
    await user.click(radio("Mostly signs"));
    expect(radio("Medium")).toBeChecked();
    await user.click(radio("Easy"));
    await user.click(radio("Hands only"));
    expect(radio("Medium")).toBeChecked();
  });

  it("keeps the choice of any difficulty, which every size and style has", async () => {
    const engine = offering(rich);
    const generate = vi.spyOn(engine, "generate");
    const { user } = setup({ engine });
    await form();
    await user.click(radio("Any"));
    await user.click(radio("Hands only"));
    expect(radio("Any")).toBeChecked();
    await user.click(size(4));
    expect(radio("Any")).toBeChecked();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(generate.mock.calls[0]?.[0]).not.toHaveProperty("difficulty");
    await user.click(button("New puzzle"));
    expect(radio("Any")).toBeChecked();
  });

  it("says so when the engine offers nothing", async () => {
    setup({ engine: offering() });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The puzzle generator offers no puzzles.",
    );
    expect(screen.queryByRole("form")).toBeNull();
  });

  it("offers to ask again when the engine does not say what it offers", async () => {
    const engine = engineWith();
    vi.spyOn(engine, "info").mockRejectedValueOnce(new Error("no worker"));
    const { user } = setup({ engine });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The puzzle generator could not be started.",
    );
    expect(screen.queryByRole("form")).toBeNull();

    await user.click(button("Try again"));
    await form();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("tells the host before it asks again, so that the host can start the engine anew", async () => {
    let started = false;
    const served = engineWith();
    const engine = engineWith({
      info: () => (started ? served.info() : Promise.reject(new Error("no worker"))),
    });
    const info = vi.spyOn(engine, "info");
    const onRetry = vi.fn(() => {
      // The app has asked once and has not asked again yet.
      expect(info).toHaveBeenCalledTimes(1);
      started = true;
    });
    const { user } = setup({ engine, onRetry });
    await screen.findByRole("alert");
    expect(onRetry).not.toHaveBeenCalled();

    await user.click(button("Try again"));
    await form();
    expect(onRetry).toHaveBeenCalledTimes(1);
    expect(info).toHaveBeenCalledTimes(2);
  });

  it("survives an engine that throws instead of rejecting", async () => {
    const engine = engineWith({
      info: () => {
        throw new Error("broken");
      },
    });
    setup({ engine });
    expect(await screen.findByRole("alert")).toHaveTextContent("could not be started");
  });

  it("takes the focus when another try starts, and keeps it for the form", async () => {
    const offer = deferred<EngineInfo>();
    const served = engineWith();
    const engine = engineWith();
    vi.spyOn(engine, "info")
      .mockRejectedValueOnce(new Error("no worker"))
      .mockReturnValueOnce(offer.promise);
    const { user, container } = setup({ engine });
    await screen.findByRole("alert");
    button("Try again").focus();
    await user.keyboard("{Enter}");
    // The button is gone; the focus is on the app and not lost to the page.
    expect(screen.queryByRole("button", { name: "Try again" })).toBeNull();
    expect(container.firstElementChild).toHaveFocus();

    offer.resolve(await served.info());
    await form();
    expect(container.firstElementChild).toHaveFocus();
    // The next Tab leads into the form.
    await user.tab();
    expect(button("How to play")).toHaveFocus();
  });

  it("opens the rules of the chosen game", async () => {
    const { user } = setup();
    await form();
    await user.click(button("How to play"));
    const dialog = screen.getByRole<HTMLDialogElement>("dialog", { name: "How to play" });
    expect(dialog.open).toBe(true);
    expect(dialog).toHaveTextContent("Hint explains the next step");
    await user.click(within(dialog).getByRole("button", { name: "Got it" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("form")).toBeInTheDocument();
  });

  it("opens the rules of the three-hand game where that is chosen", async () => {
    const { user } = setup({ engine: offering(rich, threeHands) });
    await form();
    await user.click(radio("Rock, paper and scissors"));
    await user.click(button("How to play"));
    expect(screen.getByRole("dialog")).toHaveTextContent(
      "Fill every cell with rock, paper or scissors.",
    );
  });
});

describe("the seed", () => {
  it("is drawn by the engine when the field is empty", async () => {
    const engine = engineWith({}, "41", "42");
    const generate = vi.spyOn(engine, "generate");
    const { user } = setup({ engine });
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith({
      rules: { hands: 2 },
      size: 6,
      seed: "41",
      difficulty: "easy",
      style: "mixed",
    });
  });

  it("is taken from the field without spaces and leading zeros", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const { user } = setup({ engine });
    await form();
    await user.type(seedField(), " 007 ");
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(generate.mock.calls[0]?.[0].seed).toBe("7");
  });

  it("is refused when it is not a number that the engine takes", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const { user } = setup({ engine });
    await form();

    for (const text of ["12x", "-1", "1.5", "18446744073709551616"]) {
      await user.clear(seedField());
      await user.type(seedField(), text);
      expect(seedField()).not.toHaveAttribute("aria-invalid");
      await user.click(button("Generate"));
      expect(seedField()).toHaveAttribute("aria-invalid", "true");
      expect(seedField()).toHaveAccessibleDescription(
        "A seed is a whole number from 0 to 18446744073709551615.",
      );
      expect(seedField()).toHaveFocus();
    }
    expect(generate).not.toHaveBeenCalled();
    expect(screen.queryByRole("grid")).toBeNull();

    // The largest seed is fine.
    await user.clear(seedField());
    expect(seedField()).not.toHaveAttribute("aria-invalid");
    await user.type(seedField(), "18446744073709551615");
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(generate.mock.calls[0]?.[0].seed).toBe("18446744073709551615");
  });

  it("is refused aloud when Enter is pressed in the field", async () => {
    const { user } = setup();
    await form();
    expect(seedField()).toHaveAccessibleDescription(
      "Optional. The same seed and settings always give the same puzzle.",
    );
    expect(screen.queryByRole("alert")).toBeNull();

    // The focus does not move, so only an alert makes a screen reader speak.
    await user.type(seedField(), "x{Enter}");
    expect(seedField()).toHaveFocus();
    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("A seed is a whole number from 0 to 18446744073709551615.");
    expect(seedField().getAttribute("aria-describedby")).toBe(alert.id);

    await user.type(seedField(), "{Backspace}");
    expect(screen.queryByRole("alert")).toBeNull();
    expect(seedField()).toHaveAccessibleDescription(
      "Optional. The same seed and settings always give the same puzzle.",
    );
  });

  it("sends the form with Enter", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const { user } = setup({ engine });
    await form();
    await user.type(seedField(), "5{Enter}");
    await screen.findByRole("grid");
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate.mock.calls[0]?.[0].seed).toBe("5");
  });
});

describe("generating", () => {
  it("asks for the chosen settings and shows the puzzle in the player", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const { user, onGenerated, onCleared } = setup({ engine });
    await form();
    await user.click(radio("Medium"));
    await user.type(seedField(), "3");
    await user.click(button("Generate"));

    await screen.findByRole("grid", { name: "Puzzle board, 6 by 6 cells" });
    const request = {
      rules: { hands: 2 },
      size: 6,
      seed: "3",
      difficulty: "medium",
      style: "mixed",
    };
    expect(generate).toHaveBeenCalledWith(request);
    expect(screen.queryByRole("form")).toBeNull();
    expect(screen.getByText("Difficulty: Medium")).toBeInTheDocument();
    expect(screen.getAllByRole("gridcell", { name: /, given/ })).toHaveLength(
      fixtures.medium6.puzzle.givens.flat().filter((hand) => hand !== null).length,
    );

    expect(onGenerated).toHaveBeenCalledTimes(1);
    const [reported, generated] = onGenerated.mock.calls[0] ?? [];
    expect(reported).toEqual(request);
    expect(generated?.puzzle).toEqual(fixtures.medium6.puzzle);
    expect(generated?.seed).toBe("3");
    expect(onCleared).not.toHaveBeenCalled();
  });

  it("tells under the player which puzzle this is", async () => {
    const { user } = setup({ engine: engineWith({}, "123456789") });
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    const summary = screen.getByRole("list", { name: "This puzzle" });
    expect(
      within(summary)
        .getAllByRole("listitem")
        .map((item) => item.textContent),
    ).toEqual(["6 × 6", "Mixed", "Easy", "Seed 123456789"]);
  });

  it("puts the seed where the text of the host has it, to be selected as a whole", async () => {
    const seedIn = async (summarySeed: (seed: string) => string) => {
      const messages = {
        ...defaultMessages,
        app: { ...defaultMessages.app, summarySeed, summarySeparator: "/" },
      };
      const initialRequest: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "12" };
      const { unmount } = setup({ initialRequest, messages });
      await screen.findByRole("grid");
      const items = screen.getByRole("list", { name: "This puzzle" }).querySelectorAll("li");
      const between = Array.from(items, (item) => item.getAttribute("data-separator"));
      expect(between).toEqual([null, "/", "/", "/"]);
      const last = items[items.length - 1];
      const seen = [last?.textContent, last?.querySelector(".guchopa-app-seed")?.textContent];
      unmount();
      return seen;
    };
    expect(await seedIn((seed) => `Seed ${seed}`)).toEqual(["Seed 12", "12"]);
    expect(await seedIn((seed) => `seed:${seed}`)).toEqual(["seed:12", "12"]);
    expect(await seedIn((seed) => `${seed}, the seed`)).toEqual(["12, the seed", "12"]);
    // A text that has the seed in another form is shown as it is.
    expect(await seedIn(() => "one and two")).toEqual(["one and two", undefined]);
  });

  it("names the three-hand game under the player and to assistive technology", async () => {
    const { container, user } = setup({ engine: engineWith({}, "7") });
    await form();
    await user.click(radio("Rock, paper and scissors"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    const items = within(screen.getByRole("list", { name: "This puzzle" })).getAllByRole(
      "listitem",
    );
    expect(items.map((item) => item.textContent.replaceAll(" ", " "))).toEqual([
      "Three hands",
      "6 × 6",
      "Mixed",
      "Easy",
      "Seed 7",
    ]);
    expect(container.firstElementChild).toHaveAccessibleName(
      "Puzzle: Three hands, 6 × 6, Mixed, Easy, seed 7",
    );
  });

  it("names the difficulty that was asked for, next to the one the puzzle has", async () => {
    const engine = offering(rich);
    const { user } = setup({ engine });
    await form();
    await user.click(radio("Hard"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    // This engine serves an easy puzzle whatever is asked.
    expect(screen.getByText("Difficulty: Easy")).toBeInTheDocument();
    expect(screen.getByRole("list", { name: "This puzzle" })).toHaveTextContent("Hard");
  });

  it("shows a rating that cannot be asked for, and asks for no difficulty the next time either", async () => {
    // The list of a size and style holds what can be asked for. A puzzle that
    // is made without a difficulty has whatever rating came up.
    const engine = offering(rich);
    const { user, onGenerated, container } = setup({
      engine: {
        ...engine,
        generate: async (request) => ({
          ...(await engine.generate(request)),
          difficulty: "master",
        }),
      },
    });
    await form();
    await user.click(size(4));
    expect(choices("Difficulty")).toEqual(["Any", "Easy"]);
    await user.click(radio("Any"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");

    // The badge has the rating; the settings and the request have none.
    expect(screen.getByText("Difficulty: Master")).toBeInTheDocument();
    expect(
      within(screen.getByRole("list", { name: "This puzzle" }))
        .getAllByRole("listitem")
        .map((item) => item.textContent),
    ).toEqual(["4\u00a0×\u00a04", "Mixed", "Any difficulty", "Seed 0"]);
    expect(container.firstElementChild).toHaveAccessibleName(
      "Puzzle: 4\u00a0×\u00a04, Mixed, Any difficulty, seed 0",
    );
    expect(onGenerated).toHaveBeenCalledWith(
      { rules: { hands: 2 }, size: 4, seed: "0", style: "mixed" },
      expect.objectContaining({ difficulty: "master" }),
    );

    // The form is as it was: the rating has not become a choice or the chosen one.
    await user.click(button("New puzzle"));
    expect(choices("Difficulty")).toEqual(["Any", "Easy"]);
    expect(radio("Any")).toBeChecked();
  });

  it("keeps its button busy and offers to cancel while the engine works", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    const { user } = setup({ engine });
    await form();
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    await user.click(button("Generate"));

    const busy = button("Generating…");
    expect(busy).toHaveAttribute("aria-busy", "true");
    expect(busy).toHaveAttribute("aria-disabled", "true");
    expect(button("Cancel")).toBeInTheDocument();

    pending.resolve(result({ rules: { hands: 2 }, size: 6, seed: "0" }));
    await screen.findByRole("grid");
  });

  it("keeps the form usable while the engine works", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    const { user } = setup({ engine });
    await form();
    await user.type(seedField(), "5{Enter}");
    expect(button("Generating…")).toBeInTheDocument();

    for (const legend of ["Size", "Clues", "Difficulty"]) {
      expect(screen.getByRole("group", { name: legend })).toBeEnabled();
    }
    // The seed field keeps the focus that Enter left in it, and can be edited.
    expect(seedField()).not.toHaveAttribute("readonly");
    expect(seedField()).toHaveFocus();
    expect(seedField()).toHaveValue("5");

    // The request goes on as long as the form still asks for its puzzle.
    pending.resolve(result({ rules: { hands: 2 }, size: 6, seed: "5" }));
    await screen.findByRole("grid");
  });

  it.each([
    ["a setting", (user: ReturnType<typeof userEvent.setup>) => user.click(size(10))],
    ["the seed", (user: ReturnType<typeof userEvent.setup>) => user.type(seedField(), "1")],
  ])("withdraws the request when %s changes while the engine works", async (_, change) => {
    const answers = [deferred<GenerateResult>(), deferred<GenerateResult>()];
    const requests: GenerateRequest[] = [];
    const engine = engineWith({
      generate: (request) => {
        requests.push(request);
        return (answers[requests.length - 1] ?? deferred<GenerateResult>()).promise;
      },
    });
    const { user, onGenerated, onCleared } = setup({ engine });
    await form();
    await user.type(seedField(), "5{Enter}");
    expect(button("Generating…")).toBeInTheDocument();

    await change(user);
    expect(button("Generate")).not.toHaveAttribute("aria-busy");
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    expect(onCleared).not.toHaveBeenCalled();

    // The answer to the withdrawn request arrives and is dropped.
    answers[0]?.resolve(result({ rules: { hands: 2 }, size: 6, seed: "5" }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByRole("grid")).toBeNull();
    expect(onGenerated).not.toHaveBeenCalled();

    // The form as it is now is sent with the next press.
    await user.click(button("Generate"));
    expect(requests).toHaveLength(2);
    const [, second] = requests;
    if (second === undefined) throw new Error("the second request is missing");
    answers[1]?.resolve(result(second, second.size === 10 ? fixtures.easy10 : fixtures.easy6));
    await screen.findByRole("grid");
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(onGenerated.mock.calls[0]?.[0]).toBe(second);
    expect([second.size, second.seed]).toEqual(second.size === 10 ? [10, "5"] : [6, "51"]);
  });

  it("reports to the host as it is when the engine answers", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    const seen: number[] = [];
    function Host() {
      const [count, setCount] = useState(0);
      return (
        <>
          <button
            type="button"
            onClick={() => {
              setCount(count + 1);
            }}
          >
            Count
          </button>
          <PuzzleApp engine={engine} onGenerated={() => seen.push(count)} />
        </>
      );
    }
    const user = userEvent.setup();
    render(<Host />);
    await form();
    await user.click(button("Generate"));
    // The host renders twice while the engine works; each time its callback is a new one.
    await user.click(button("Count"));
    await user.click(button("Count"));
    pending.resolve(result({ rules: { hands: 2 }, size: 6, seed: "0" }));
    await screen.findByRole("grid");
    expect(seen).toEqual([2]);
  });

  it("asks once however often the busy button is pressed", async () => {
    const pending = deferred<GenerateResult>();
    const generate = vi.fn(() => pending.promise);
    const { user } = setup({ engine: engineWith({ generate }) });
    await form();
    await user.click(button("Generate"));
    await user.click(button("Generating…"));
    await user.type(seedField(), "{Enter}");
    expect(generate).toHaveBeenCalledTimes(1);
  });

  it("gives the player the engine for its hints", async () => {
    const { user } = setup();
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    await user.click(button("Hint"));
    const panel = await screen.findByRole("region", { name: "Hint" });
    expect(panel).toHaveTextContent("Pair");
  });

  it("tells the host when the puzzle is solved, and leaves the celebration to it if asked to", async () => {
    const onSolved = vi.fn<NonNullable<PuzzleAppProps["onSolved"]>>();
    const { user, container } = setup({ onSolved, celebrate: false });
    await form();
    await user.click(size(4));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    await solveEasy4(user, () => {
      expect(onSolved).not.toHaveBeenCalled();
    });
    expect(onSolved.mock.calls).toEqual([[{ assists: { checks: 0, hints: 0 } }]]);
    const board = container.querySelector(".guchopa-board");
    expect(board).toHaveAttribute("data-solved");
    expect(board).not.toHaveAttribute("data-celebrating");
  });

  it("leaves the end of a game to the host, and its own way to the next puzzle stays", async () => {
    const { user, container, onCleared } = setup({ completionBanner: "none" });
    await form();
    await user.click(size(4));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    await solveEasy4(user);
    expect(container.querySelector(".guchopa-board")).toHaveAttribute("data-solved");
    expect(container.querySelector(".guchopa-banner")).toBeNull();
    expect(screen.queryByText("Solved!")).toBeNull();
    // The only button for a new puzzle is the one above the board.
    const offer = button("New puzzle");
    expect(offer.closest(".guchopa-header")).not.toBeNull();
    expect(onCleared).not.toHaveBeenCalled();
    await user.click(offer);
    await form();
    expect(onCleared).toHaveBeenCalledTimes(1);
  });

  it.each([
    { name: "left out", props: {}, scrolled: ["guchopa-outcome"] },
    { name: "show", props: { completionBanner: "show" }, scrolled: [] },
  ] as const)("shows the banner and scrolls to it as the player does: $name", async (ending) => {
    const { user, container } = setup(ending.props);
    await form();
    await user.click(size(4));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    onTestFinished(() => {
      scroll.mockRestore();
    });
    await solveEasy4(user);
    expect(container.querySelectorAll(".guchopa-banner")).toHaveLength(1);
    expect(scroll.mock.instances.map((element) => (element as Element).className)).toEqual(
      ending.scrolled,
    );
  });

  it("moves the focus to the app when the form gives way to the player", async () => {
    const { user, container } = setup();
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(container.firstElementChild).toHaveFocus();
  });

  it("is named after the puzzle on show, so that the move of the focus announces it", async () => {
    const { user, container } = setup({ engine: engineWith({}, "42") });
    await form();
    expect(container.firstElementChild).toBe(screen.getByRole("group", { name: "Puzzles" }));
    await user.click(radio("Medium"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(container.firstElementChild).toHaveAccessibleName(
      "Puzzle: 6\u00a0×\u00a06, Mixed, Medium, seed 42",
    );
    expect(container.firstElementChild).toHaveFocus();

    await user.click(button("New puzzle"));
    await form();
    expect(container.firstElementChild).toHaveAccessibleName("Puzzles");
  });

  it("names a puzzle of any difficulty as such", async () => {
    const { container } = setup({
      initialRequest: { rules: { hands: 2 }, size: 6, seed: "7" },
    });
    await screen.findByRole("grid");
    expect(container.firstElementChild).toHaveAccessibleName(
      "Puzzle: 6\u00a0×\u00a06, Mixed, Any difficulty, seed 7",
    );
  });

  it("announces that it is generating once that has taken a moment", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    const { user } = setup({ engine });
    const status = within(await form()).getByRole("status");
    await user.click(button("Generate"));
    // A puzzle that comes at once is announced by itself.
    expect(status).toBeEmptyDOMElement();
    await waitFor(() => {
      expect(status).toHaveTextContent("Generating…");
    });

    await user.click(button("Cancel"));
    expect(status).toBeEmptyDOMElement();
  });

  it("gives the focus to the Generate button when the request is cancelled", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    const { user } = setup({ engine });
    await form();
    await user.click(button("Generate"));
    button("Cancel").focus();
    await user.keyboard("{Enter}");
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    expect(button("Generate")).toHaveFocus();
  });
});

describe("a new puzzle", () => {
  it("returns to the form with the last settings", async () => {
    const { user, onCleared, container } = setup();
    await form();
    await user.click(size(4));
    await user.click(radio("Easy"));
    await user.type(seedField(), "9");
    await user.click(button("Generate"));
    await screen.findByRole("grid", { name: "Puzzle board, 4 by 4 cells" });
    expect(onCleared).not.toHaveBeenCalled();

    await user.click(button("New puzzle"));
    expect(screen.queryByRole("grid")).toBeNull();
    expect(screen.getByRole("form")).toBeInTheDocument();
    expect(onCleared).toHaveBeenCalledTimes(1);
    expect(size(4)).toBeChecked();
    expect(radio("Easy")).toBeChecked();
    expect(container.firstElementChild).toHaveFocus();
  });

  it("returns to an empty seed field, so that the next puzzle is another one", async () => {
    const engine = engineWith({}, "77");
    const generate = vi.spyOn(engine, "generate");
    const { user } = setup({ engine });
    await form();
    await user.type(seedField(), "9");
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    // The seed stays on show under the board.
    expect(screen.getByRole("list", { name: "This puzzle" })).toHaveTextContent("Seed 9");

    await user.click(button("New puzzle"));
    expect(seedField()).toHaveValue("");
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(generate.mock.calls.map(([request]) => request.seed)).toEqual(["9", "77"]);
  });

  it("keeps the seed of a request that failed", async () => {
    const engine = engineWith({
      generate: () => Promise.reject(createEngineError("target-not-reached", "no luck")),
    });
    const { user } = setup({ engine });
    await form();
    await user.type(seedField(), "9");
    await user.click(button("Generate"));
    await screen.findByRole("alert");
    expect(seedField()).toHaveValue("9");
  });

  it("starts a fresh game, also for the puzzle that was just played", async () => {
    const { user } = setup();
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    await user.click(screen.getByRole("gridcell", { name: /^Row 1, column 3, empty/ }));
    expect(screen.getByRole("gridcell", { name: /^Row 1, column 3, rock/ })).toBeInTheDocument();

    await user.click(button("New puzzle"));
    // The game has an entry, so the player asks first.
    await user.click(
      within(screen.getByRole("dialog", { name: "Leave this puzzle?" })).getByRole("button", {
        name: "New puzzle",
      }),
    );
    await user.click(button("Generate"));
    expect(
      await screen.findByRole("gridcell", { name: /^Row 1, column 3, empty/ }),
    ).toBeInTheDocument();
  });
});

describe("a request that fails", () => {
  async function failWith(code: EngineErrorCode | null, seed = "") {
    const engine = engineWith({}, "77");
    const generate = vi
      .spyOn(engine, "generate")
      .mockRejectedValueOnce(
        code === null ? new Error("something else") : createEngineError(code, "the engine says no"),
      );
    const view = setup({ engine });
    await form();
    await view.user.click(radio("Medium"));
    if (seed !== "") await view.user.type(seedField(), seed);
    await view.user.click(button("Generate"));
    const alert = await screen.findByRole("alert");
    return { ...view, generate, alert };
  }

  it("says that no puzzle of the difficulty came up, with advice for a random seed", async () => {
    const { alert, onGenerated } = await failWith("target-not-reached");
    expect(alert).toHaveTextContent(
      "No medium puzzle came up for this seed. " +
        "Generate again for another seed, or choose another difficulty.",
    );
    expect(screen.getByRole("form")).toBeInTheDocument();
    expect(screen.queryByRole("grid")).toBeNull();
    expect(button("Generate")).not.toHaveAttribute("aria-busy");
    expect(onGenerated).not.toHaveBeenCalled();
  });

  it("gives other advice for a seed that was typed", async () => {
    const { alert } = await failWith("target-not-reached", "5");
    expect(alert).toHaveTextContent(
      "No medium puzzle came up for seed 5. Try another seed or another difficulty.",
    );
    expect(seedField()).toHaveValue("5");
  });

  it("puts the failure in the place of the help text of the seed, above the button", async () => {
    const help = "Optional. The same seed and settings always give the same puzzle.";
    const { alert, user } = await failWith("target-not-reached", "5");
    expect(screen.queryByText(help)).toBeNull();
    expect(seedField().getAttribute("aria-describedby")).toBe(alert.id);
    // The seed is a seed: the field is not marked as wrong.
    expect(seedField()).not.toHaveAttribute("aria-invalid");
    expect(
      alert.compareDocumentPosition(button("Generate")) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);

    await user.type(seedField(), "1");
    expect(seedField()).toHaveAccessibleDescription(help);
  });

  it.each([
    ["unsupported", "The generator does not offer puzzles with these settings."],
    ["invalid-request", "The generator did not accept these settings."],
    ["internal", "The puzzle could not be generated. Try again."],
    ["not-unique", "The puzzle could not be generated. Try again."],
    [null, "The puzzle could not be generated. Try again."],
  ] as const)("explains the error %s", async (code, text) => {
    const { alert } = await failWith(code);
    expect(alert).toHaveTextContent(text);
    expect(screen.getByRole("form")).toBeInTheDocument();
  });

  it("forgets the failure when the settings change or the next request works", async () => {
    const first = await failWith("unsupported");
    await first.user.click(radio("Easy"));
    expect(screen.queryByRole("alert")).toBeNull();
    first.unmount();

    const second = await failWith("unsupported");
    await second.user.type(seedField(), "1");
    expect(screen.queryByRole("alert")).toBeNull();
    second.unmount();

    const third = await failWith("internal");
    await third.user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(screen.queryByRole("alert")).toBeNull();
    expect(third.generate).toHaveBeenCalledTimes(2);
    expect(third.onGenerated).toHaveBeenCalledTimes(1);
  });

  it("survives an engine that throws instead of rejecting", async () => {
    const engine = engineWith({
      generate: () => {
        throw createEngineError("unsupported", "thrown");
      },
    });
    const { user } = setup({ engine });
    await form();
    await user.click(button("Generate"));
    expect(await screen.findByRole("alert")).toHaveTextContent("does not offer puzzles");
  });
});

describe("automatic candidates", () => {
  const candidates = () => screen.getByRole("switch", { name: "Auto candidates" });

  it("are as they were left when the next puzzle comes", async () => {
    const { user } = setup();
    await form();
    await user.click(radio("Rock, paper and scissors"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(candidates()).toHaveAttribute("aria-checked", "false");
    await user.click(candidates());

    await user.click(button("New puzzle"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(candidates()).toHaveAttribute("aria-checked", "true");

    // A puzzle of the other game in between changes nothing about that.
    await user.click(button("New puzzle"));
    await user.click(radio("Rock and paper"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(screen.queryByRole("switch")).toBeNull();
    await user.click(button("New puzzle"));
    await user.click(radio("Rock, paper and scissors"));
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(candidates()).toHaveAttribute("aria-checked", "true");
  });
});

describe("an initial request", () => {
  const initialRequest: GenerateRequest = {
    rules: { hands: 2 },
    size: 6,
    seed: "1",
    difficulty: "medium",
  };

  it("is generated at once, without the form", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const { onGenerated } = setup({ engine, initialRequest });
    expect(screen.getByRole("status")).toHaveTextContent("Preparing the puzzle…");
    expect(screen.queryByRole("form")).toBeNull();

    await screen.findByRole("grid");
    expect(screen.queryByRole("form")).toBeNull();
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith(initialRequest);
    expect(screen.getByText("Difficulty: Medium")).toBeInTheDocument();
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(onGenerated.mock.calls[0]?.[0]).toBe(initialRequest);
  });

  it("is generated exactly once in strict mode", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const info = vi.spyOn(engine, "info");
    const { onGenerated } = setup({ engine, initialRequest }, true);
    await screen.findByRole("grid");
    // Let anything that is still on its way arrive.
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(generate).toHaveBeenCalledTimes(1);
    expect(info).toHaveBeenCalledTimes(1);
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(screen.getAllByRole("grid")).toHaveLength(1);
  });

  it("does not take the focus when its puzzle appears", async () => {
    const { container } = setup({ initialRequest });
    await screen.findByRole("grid");
    expect(container.firstElementChild).not.toHaveFocus();
  });

  it("is not generated again when the property changes later", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const { rerender } = setup({ engine, initialRequest });
    await screen.findByRole("grid");
    rerender(<PuzzleApp engine={engine} initialRequest={{ ...initialRequest, seed: "2" }} />);
    rerender(<PuzzleApp engine={engine} initialRequest={null} />);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(generate).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("grid")).toBeInTheDocument();
  });

  it("leaves its settings in the form, and the seed field empty", async () => {
    const { user } = setup({ initialRequest: { ...initialRequest, size: 4, difficulty: "easy" } });
    await screen.findByRole("grid", { name: "Puzzle board, 4 by 4 cells" });
    await user.click(button("New puzzle"));
    expect(size(4)).toBeChecked();
    expect(radio("Easy")).toBeChecked();
    expect(seedField()).toHaveValue("");
  });

  it("waits for the engine to say what it offers", async () => {
    const offer = deferred<EngineInfo>();
    const served = engineWith();
    const engine = engineWith({ info: () => offer.promise });
    const generate = vi.spyOn(engine, "generate");
    setup({ engine, initialRequest });
    expect(screen.getByRole("status")).toHaveTextContent("Preparing the puzzle…");
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(generate).not.toHaveBeenCalled();

    offer.resolve(await served.info());
    await screen.findByRole("grid");
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith(initialRequest);
  });

  it("gives way to the nearest request that the engine offers, with its seed", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    // The fixtures have no hard puzzle of this size.
    const { user, onGenerated, onCleared } = setup({
      engine,
      initialRequest: { rules: { hands: 2 }, size: 4, seed: "8", difficulty: "hard" },
    });
    await screen.findByRole("grid", { name: "Puzzle board, 4 by 4 cells" });
    const nearest = {
      rules: { hands: 2 },
      size: 4,
      seed: "8",
      difficulty: "easy",
      style: "mixed",
    };
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith(nearest);
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(onGenerated.mock.calls[0]?.[0]).toEqual(nearest);
    expect(onCleared).not.toHaveBeenCalled();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(within(screen.getByRole("list", { name: "This puzzle" })).getByText("8")).toBeVisible();

    // The form shows what was generated, not what was asked for.
    await user.click(button("New puzzle"));
    expect(size(4)).toBeChecked();
    expect(radio("Easy")).toBeChecked();
  });

  it("asks for no difficulty where it names none, and neither does the form after it", async () => {
    const engine = engineWith();
    const generate = vi.spyOn(engine, "generate");
    const unnamed: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "1" };
    const { user, onGenerated } = setup({ engine, initialRequest: unnamed });
    await screen.findByRole("grid");
    // A link that was made without a difficulty leads to the puzzle that it always led to.
    expect(generate).toHaveBeenCalledWith(unnamed);
    expect(onGenerated.mock.calls[0]?.[0]).toBe(unnamed);
    expect(screen.getByText("Difficulty: Medium")).toBeInTheDocument();
    await user.click(button("New puzzle"));
    expect(radio("Any")).toBeChecked();
  });

  it("gives way to another size and another game where its own are not offered", async () => {
    const engine = offering(rich);
    const generate = vi.spyOn(engine, "generate");
    const { onGenerated } = setup({
      engine,
      initialRequest: { rules: { hands: 3 }, size: 9, seed: "3", style: "classic" },
    });
    await screen.findByRole("grid", { name: "Puzzle board, 6 by 6 cells" });
    const nearest = { rules: { hands: 2 }, size: 6, seed: "3", style: "classic" };
    expect(generate).toHaveBeenCalledWith(nearest);
    expect(onGenerated.mock.calls[0]?.[0]).toEqual(nearest);
  });

  it("is not generated by an engine that offers nothing", async () => {
    const engine = offering();
    const generate = vi.spyOn(engine, "generate");
    const { onGenerated } = setup({ engine, initialRequest });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The puzzle generator offers no puzzles.",
    );
    expect(generate).not.toHaveBeenCalled();
    expect(onGenerated).not.toHaveBeenCalled();
  });

  it("offers to cancel only after a moment", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    setup({ engine, initialRequest });
    expect(screen.getByRole("status")).toHaveTextContent("Preparing the puzzle…");
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    expect(await screen.findByRole("button", { name: "Cancel" })).toBeInTheDocument();
  });

  it.each(["a double click", "Enter pressed twice"])(
    "is not cancelled by %s on the button that tries again",
    async (how) => {
      const pending = deferred<GenerateResult>();
      const engine = engineWith({ generate: () => pending.promise });
      vi.spyOn(engine, "info").mockRejectedValueOnce(new Error("no worker"));
      const { user, container, onGenerated, onCleared } = setup({ engine, initialRequest });
      await screen.findByRole("alert");
      const retry = button("Try again");
      if (how === "a double click") {
        await user.dblClick(retry);
      } else {
        retry.focus();
        await user.keyboard("{Enter}{Enter}");
      }
      // The button did not turn into the one that cancels: it is gone, and the next one is not there yet.
      expect(retry).not.toBeInTheDocument();
      expect(screen.queryByRole("button")).toBeNull();
      expect(container.firstElementChild).toHaveFocus();
      expect(screen.getByRole("status")).toHaveTextContent("Preparing the puzzle…");

      pending.resolve(result(initialRequest));
      await screen.findByRole("grid");
      expect(onGenerated).toHaveBeenCalledTimes(1);
      expect(onCleared).not.toHaveBeenCalled();
    },
  );

  it("offers to cancel a new try after a moment as well", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    vi.spyOn(engine, "info").mockRejectedValueOnce(new Error("no worker"));
    const { user, onCleared } = setup({ engine, initialRequest });
    await screen.findByRole("alert");
    // The request has waited for longer than a moment by now; the new try has not.
    await new Promise((resolve) => setTimeout(resolve, 600));
    await user.click(button("Try again"));
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    await user.click(await screen.findByRole("button", { name: "Cancel" }));
    await form();
    expect(onCleared).toHaveBeenCalledTimes(1);
  });

  it("is generated after all when the engine starts at the second try", async () => {
    const engine = engineWith();
    vi.spyOn(engine, "info").mockRejectedValueOnce(new Error("no worker"));
    const generate = vi.spyOn(engine, "generate");
    const { user, onGenerated, onCleared } = setup({ engine, initialRequest });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The puzzle generator could not be started.",
    );
    expect(screen.queryByRole("status")).toBeNull();
    expect(generate).not.toHaveBeenCalled();

    await user.click(button("Try again"));
    await screen.findByRole("grid");
    expect(screen.queryByRole("form")).toBeNull();
    expect(generate).toHaveBeenCalledTimes(1);
    expect(generate).toHaveBeenCalledWith(initialRequest);
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(onCleared).not.toHaveBeenCalled();
  });

  it("shows the form with the reason when it fails", async () => {
    const engine = engineWith();
    vi.spyOn(engine, "generate").mockRejectedValueOnce(
      createEngineError("unsupported", "the engine says no"),
    );
    const { onGenerated, onCleared } = setup({ engine, initialRequest });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The generator does not offer puzzles with these settings.",
    );
    await form();
    expect(size(6)).toBeChecked();
    expect(radio("Medium")).toBeChecked();
    expect(onGenerated).not.toHaveBeenCalled();
    expect(onCleared).not.toHaveBeenCalled();
  });

  it("names its seed when no puzzle of the difficulty came up", async () => {
    const engine = engineWith();
    vi.spyOn(engine, "generate").mockRejectedValueOnce(
      createEngineError("target-not-reached", "the budget is used up"),
    );
    setup({ engine, initialRequest });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "No medium puzzle came up for seed 1. Try another seed or another difficulty.",
    );
  });

  it("can be cancelled before the engine has said what it offers", async () => {
    const offer = deferred<EngineInfo>();
    const served = engineWith();
    const engine = engineWith({ info: () => offer.promise });
    const generate = vi.spyOn(engine, "generate");
    const { user, container, onCleared } = setup({ engine, initialRequest });
    await user.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(onCleared).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("status")).toHaveTextContent("Loading…");
    // The button is gone; the focus is on the app.
    expect(container.firstElementChild).toHaveFocus();

    offer.resolve(await served.info());
    await form();
    expect(radio("Medium")).toBeChecked();
    expect(generate).not.toHaveBeenCalled();
  });

  it("can be cancelled, which leads to the form", async () => {
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    const { user, onGenerated, onCleared } = setup({ engine, initialRequest });
    await user.click(await screen.findByRole("button", { name: "Cancel" }));
    await form();
    expect(onCleared).toHaveBeenCalledTimes(1);
    expect(radio("Medium")).toBeChecked();

    // The answer of the engine arrives after all and is dropped.
    pending.resolve(result(initialRequest));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByRole("grid")).toBeNull();
    expect(onGenerated).not.toHaveBeenCalled();
  });
});

describe("an engine that takes long to say what it offers", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  /** Lets the time pass and what waits for it happen. */
  async function wait(ms: number): Promise<void> {
    await act(async () => {
      await vi.advanceTimersByTimeAsync(ms);
    });
  }

  /** An engine that answers the first two questions when the test says so; then the clock is the test's. */
  async function slowEngine() {
    const first = deferred<EngineInfo>();
    const second = deferred<EngineInfo>();
    const offered = await engineWith().info();
    const engine = engineWith();
    const info = vi
      .spyOn(engine, "info")
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    vi.useFakeTimers();
    return { engine, info, first, second, offered };
  }

  it("is given another try when the person asks for it", async () => {
    const { engine, info, first, second, offered } = await slowEngine();
    const onRetry = vi.fn();
    const { container } = setup({ engine, onRetry });
    await wait(5900);
    expect(screen.getByRole("status")).toHaveTextContent(/^Loading…$/);
    expect(screen.queryByRole("button")).toBeNull();

    await wait(200);
    expect(screen.getByRole("status")).toHaveTextContent(
      "Loading…This is taking longer than usual.",
    );
    fireEvent.click(button("Try again"));
    expect(onRetry).toHaveBeenCalledTimes(1);
    expect(info).toHaveBeenCalledTimes(2);
    expect(container.firstElementChild).toHaveFocus();
    // The new try starts with its own patience.
    expect(screen.getByRole("status")).toHaveTextContent(/^Loading…$/);
    expect(screen.queryByRole("button")).toBeNull();

    // What the first question brings in the end is dropped, a failure as well as an answer.
    first.reject(new Error("the engine was started anew"));
    await wait(10);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.getByRole("status")).toHaveTextContent(/^Loading…$/);

    second.resolve(offered);
    await wait(10);
    expect(screen.getByRole("form", { name: "New puzzle" })).toBeInTheDocument();
  });

  it("is given another try for the puzzle that the app starts with", async () => {
    const { engine, info, first, second, offered } = await slowEngine();
    const generate = vi.spyOn(engine, "generate");
    const initialRequest: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "1" };
    const { onGenerated, onCleared } = setup({ engine, initialRequest });
    await wait(6100);
    expect(screen.getByRole("status")).toHaveTextContent(
      "Preparing the puzzle…This is taking longer than usual.",
    );
    expect(screen.getAllByRole("button").map((item) => item.textContent)).toEqual([
      "Try again",
      "Cancel",
    ]);

    fireEvent.click(button("Try again"));
    expect(info).toHaveBeenCalledTimes(2);
    expect(screen.queryByRole("button")).toBeNull();
    // A late answer to the first question does not start the puzzle a second time.
    first.resolve(offered);
    await wait(10);
    expect(generate).not.toHaveBeenCalled();

    second.resolve(offered);
    await wait(10);
    expect(screen.getByRole("grid")).toBeInTheDocument();
    expect(generate).toHaveBeenCalledTimes(1);
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(onCleared).not.toHaveBeenCalled();
  });

  it("is not offered another try while a puzzle is generated", async () => {
    vi.useFakeTimers();
    const pending = deferred<GenerateResult>();
    const engine = engineWith({ generate: () => pending.promise });
    setup({ engine, initialRequest: { rules: { hands: 2 }, size: 6, seed: "1" } });
    await wait(7000);
    expect(screen.getByRole("status")).toHaveTextContent(/^Preparing the puzzle…$/);
    expect(screen.getAllByRole("button").map((item) => item.textContent)).toEqual(["Cancel"]);
  });
});

describe("requests that are no longer wanted", () => {
  it("drops the answer to a cancelled request and shows the next one", async () => {
    const answers = [deferred<GenerateResult>(), deferred<GenerateResult>()];
    const requests: GenerateRequest[] = [];
    const engine = engineWith(
      {
        generate: (request) => {
          requests.push(request);
          return (answers[requests.length - 1] ?? deferred<GenerateResult>()).promise;
        },
      },
      "10",
      "20",
    );
    const { user, onGenerated, onCleared } = setup({ engine });
    await form();
    await user.click(button("Generate"));
    await user.click(button("Cancel"));
    expect(button("Generate")).not.toHaveAttribute("aria-busy");
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    // Nothing was on show, so nothing was cleared.
    expect(onCleared).not.toHaveBeenCalled();

    await user.click(size(4));
    await user.click(button("Generate"));
    expect(requests.map((request) => [request.size, request.seed])).toEqual([
      [6, "10"],
      [4, "20"],
    ]);

    // The first answer comes late: nobody waits for it.
    answers[0]?.resolve(result(requests[0] ?? { rules: { hands: 2 }, size: 6, seed: "10" }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByRole("grid")).toBeNull();
    expect(onGenerated).not.toHaveBeenCalled();
    expect(button("Generating…")).toHaveAttribute("aria-busy", "true");

    answers[1]?.resolve(
      result(requests[1] ?? { rules: { hands: 2 }, size: 4, seed: "20" }, fixtures.easy4),
    );
    await screen.findByRole("grid", { name: "Puzzle board, 4 by 4 cells" });
    expect(onGenerated).toHaveBeenCalledTimes(1);
    expect(onGenerated.mock.calls[0]?.[0].seed).toBe("20");
  });

  it("drops a late failure of a cancelled request as well", async () => {
    const pending = deferred<GenerateResult>();
    const { user } = setup({ engine: engineWith({ generate: () => pending.promise }) });
    await form();
    await user.click(button("Generate"));
    await user.click(button("Cancel"));
    pending.reject(createEngineError("internal", "too late"));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("reports nothing once the app is gone", async () => {
    const pending = deferred<GenerateResult>();
    const request: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "1" };
    const { onGenerated, unmount } = setup({
      engine: engineWith({ generate: () => pending.promise }),
      initialRequest: request,
    });
    await waitFor(() => {
      expect(screen.getByRole("status")).toBeInTheDocument();
    });
    unmount();
    pending.resolve(result(request));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(onGenerated).not.toHaveBeenCalled();
  });
});

describe("presentation", () => {
  it("is the themed root and passes on class and theme", async () => {
    const { container } = setup({ className: "mine", theme: "dark", initialRequest: null });
    await form();
    const root = container.firstElementChild;
    expect(root).toHaveClass("guchopa-player", "guchopa-app", "mine");
    expect(root).toHaveAttribute("data-theme", "dark");
    expect(container.querySelectorAll(".guchopa-player")).toHaveLength(1);
  });

  it("keeps the player in its own root", async () => {
    const { user, container } = setup();
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(container.querySelectorAll(".guchopa-player")).toHaveLength(1);
    expect(container.querySelector(".guchopa-app > .guchopa-game")).not.toBeNull();
  });

  it("uses the symbols and the messages it is given", async () => {
    const messages = {
      ...defaultMessages,
      app: { ...defaultMessages.app, formTitle: "Neues Rätsel", generate: "Erzeugen" },
    };
    const { user } = setup({
      engine: offering(rich, threeHands),
      symbols: letterSymbols,
      messages,
    });
    await screen.findByRole("form", { name: "Neues Rätsel" });
    const [rock, paper] = letterSymbols.hands;
    expect(choices("Game")[0]?.toLowerCase()).toBe(
      `${rock.label} and ${paper.label}`.toLowerCase(),
    );
    await user.click(button("Erzeugen"));
    await screen.findByRole("grid");
    expect(
      screen.getAllByRole("gridcell", { name: new RegExp(`, ${rock.label}, given`) }).length,
    ).toBeGreaterThan(0);
  });

  it("puts the hint panel where it is told to", async () => {
    const { user, container } = setup({ hintPlacement: "beside" });
    await form();
    await user.click(button("Generate"));
    await screen.findByRole("grid");
    expect(container.querySelector(".guchopa-stage")).toHaveAttribute("data-hint", "beside");
  });
});
