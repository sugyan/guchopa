/*
 * Holds the player to the words of its host: with `messages` and `symbols` of
 * its own, nothing on the page is a word of the package. Every text of the
 * default messages gets marks here, by one function that knows none of them
 * by its name, and the player and the app are brought into the states in
 * which they show or say something. The tests see what they render and no
 * more: a notice that both games share is looked at in one of them, and the
 * app is not looked at in every view around a puzzle. What has no mark then
 * was written into a component, or was put together there from several
 * texts. The names of the hands get marks of their own: a name without them,
 * also one inside a text of the host, was taken from the symbols of the
 * package. What the messages are told is looked at as well, because the page
 * does not show who has put a list or a sentence together: every string has
 * to be a text between the marks of the host, digits, or one of the codes
 * that the types of the messages have. A text that a component has changed
 * between its marks, such as a name put into capitals, is not noticed.
 *
 * A text that is new in `Messages` is marked without a change to this file,
 * but the last test asks for a state in which a component uses it, and for one
 * in which a message is told a code that is new in the types.
 */
import { act, fireEvent, render } from "@testing-library/react";
import type { ReactElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi, type RunnerTask } from "vitest";
import { PuzzleApp, type PuzzleAppProps } from "./components/PuzzleApp.js";
import { Player, type PlayerProps } from "./components/Player.js";
import { createEngineError } from "./engine/errors.js";
import type {
  Difficulty,
  Engine,
  EngineErrorCode,
  EngineInfo,
  GenerateRequest,
  Hand,
  Hint,
  Reason,
  Step,
  Style,
} from "./engine/types.js";
import {
  defaultMessages,
  type HintBar,
  type HintExclusion,
  type HintFlaw,
  type HintLink,
  type HintSign,
  type Messages,
  type SignRelation,
  type ThreeHandHintMessages,
} from "./messages.js";
import { cellKey } from "./state/geometry.js";
import type { EntryRefusal } from "./state/reducer.js";
import { handSymbols } from "./symbols/hands.js";
import type { SymbolSet } from "./symbols/types.js";
import { createFixtureEngine } from "./testing/fixture-engine.js";
import { fixtures, type Fixture } from "./testing/fixtures.js";
import {
  isMarked,
  markedMessages,
  markedSymbols,
  unmarkedNames,
  unmarkedTexts,
} from "./testing/marked.js";
import { sampleSteps, samplePuzzle, type SampleStep } from "./testing/steps.js";
import { threeHandSampleSteps } from "./testing/three-hand-samples.js";

/** The members of the messages that a component has read so far, such as `hints.technique.pair.name`. */
const read = new Set<string>();

/** A string that a member of the messages was told. */
interface Told {
  member: string;
  /** Where it stands in what the member was called with: `0.out.1`. */
  part: string;
  text: string;
}

/** What the messages have been told since the test last looked. */
let told: Told[] = [];

/** Finds the strings in what a member is told, also in the objects and the lists in it. */
function toldIn(member: string, value: unknown, part = ""): Told[] {
  if (typeof value === "string") return [{ member, part, text: value }];
  if (typeof value !== "object" || value === null) return [];
  return Object.entries(value).flatMap(([key, inner]: [string, unknown]) =>
    toldIn(member, inner, part === "" ? key : `${part}.${key}`),
  );
}

/** The same texts; it writes down which of them are read, and what they are told. */
function watched<Texts extends object>(texts: Texts, path = ""): Texts {
  return new Proxy(texts, {
    get(target, key) {
      const value: unknown = Reflect.get(target, key);
      const name = `${path}${String(key)}`;
      if (typeof value === "object" && value !== null) return watched(value, `${name}.`);
      read.add(name);
      if (typeof value !== "function") return value;
      const tell = value as (...parts: unknown[]) => unknown;
      return (...parts: unknown[]) => {
        told.push(...toldIn(name, parts));
        return tell(...parts);
      };
    },
  });
}

/** The sides on which a cell has a neighbour. */
const SIDES = { left: true, right: true, above: true, below: true } satisfies Record<
  SignRelation["neighbour"],
  true
>;

/**
 * The codes that a message can be told, by the name of the field that holds
 * them: a message has words of its own for each. The types of the messages
 * say which there are. Most of these offer no values, so the codes are written
 * down here, and the compiler asks for every one.
 */
const CODES: Record<string, Record<string, unknown>> = {
  /** What stops a hand, what a tried filling breaks, and what a frame is about. */
  kind: {
    noted: true,
    quota: true,
    triple: true,
    differ: true,
    "pair-quota": true,
    "pair-capped": true,
    sign: true,
    cell: true,
    place: true,
    both: true,
  } satisfies Record<(HintBar | HintFlaw | HintExclusion["about"])["kind"], true>,
  /** How a cell relates to its neighbour in the label of a cell and in a hint. */
  relation: {
    same: true,
    differ: true,
    wins: true,
    loses: true,
    beats: true,
  } satisfies Record<(SignRelation | HintLink)["relation"], true>,
  /** The same sides: the neighbour in the label of a cell, and the one in a hint. */
  neighbour: SIDES,
  side: SIDES,
  /** The signs of the two-hand game that a hint names, two of `Sign` in the engine contract. */
  sign: { same: true, differ: true } satisfies Record<HintSign["sign"], true>,
  /** What has become of a way to fill a group. */
  status: { possible: true, out: true, refuted: true } satisfies Record<
    Parameters<ThreeHandHintMessages["way"]>[0]["status"],
    true
  >,
  /** Why a hand cannot be entered: `EntryRefusal` of the state of the game. */
  reason: {
    solved: true,
    "nothing-selected": true,
    given: true,
    filled: true,
    "nothing-to-erase": true,
    "ruled-out": true,
    "last-candidate": true,
  } satisfies Record<EntryRefusal, true>,
  /** The styles of the engine contract, which the messages have names for. */
  style: defaultMessages.app.styleName,
};

/** The name of the field that holds a string. The items of a list belong to the field of the list. */
function fieldOf({ part }: Told): string {
  return part.split(".").findLast((key) => !/^\d+$/.test(key)) ?? "";
}

/** Whether a message may be told this string: a text between marks of the host, a seed, a code. */
function mayBeTold(item: Told): boolean {
  const { text } = item;
  return isMarked(text) || /^\d+$/.test(text) || Object.hasOwn(CODES[fieldOf(item)] ?? {}, text);
}

/** What the messages have been told so far, each string after the name of its field: `side left`. */
const everTold = new Set<string>();

/** The names of all members, as `watched` writes them down. */
function membersOf(texts: object, path = ""): string[] {
  return Object.entries(texts).flatMap(([key, value]: [string, unknown]) =>
    typeof value === "object" && value !== null
      ? membersOf(value, `${path}${key}.`)
      : [`${path}${key}`],
  );
}

interface Words {
  messages?: Messages;
  symbols?: SymbolSet;
}

const marked: Words = {
  messages: watched(markedMessages(defaultMessages)),
  symbols: markedSymbols(handSymbols),
};

/**
 * Renders a component in the default words. `look` then changes the words of
 * its host: every text on the page has to follow, and once the host changes
 * them back, the page has to be what it was.
 */
function mount(component: (words: Words) => ReactElement) {
  const view = render(component({}));
  const look = (state: string) => {
    const before = document.body.innerHTML;
    expect(before, `${state}: the default words`).not.toMatch(/[⟦⟧⟪⟫]/);
    told = [];
    view.rerender(component(marked));
    expect(document.body.innerHTML, `${state}: the page`).toMatch(/⟦/);
    expect(unmarkedTexts(document.body), state).toEqual([]);
    expect(unmarkedNames(document.body, handSymbols), `${state}: names of hands`).toEqual([]);
    expect(
      told.filter((item) => !mayBeTold(item)),
      `${state}: told to a message`,
    ).toEqual([]);
    for (const item of told) everTold.add(`${fieldOf(item)} ${item.text}`);
    view.rerender(component({}));
    expect(document.body.innerHTML, `${state}: back in the default words`).toBe(before);
  };
  return { look, unmount: view.unmount };
}

function mountPlayer(fixture: Pick<Fixture, "puzzle" | "solution">, props?: Partial<PlayerProps>) {
  return mount((words) => (
    <Player puzzle={fixture.puzzle} solution={fixture.solution} {...props} {...words} />
  ));
}

function find(selector: string): HTMLElement {
  const element = document.querySelector<HTMLElement>(selector);
  if (element === null) throw new Error(`nothing on the page is ${selector}`);
  return element;
}

/** Everything that has a name on it to press, in the default words. */
function buttons(name: string): HTMLElement[] {
  return [...document.querySelectorAll<HTMLElement>("button")].filter(
    (button) => (button.getAttribute("aria-label") ?? button.textContent) === name,
  );
}

function press(name: string) {
  const [button] = buttons(name);
  if (button === undefined) throw new Error(`no button has the name ${name}`);
  fireEvent.click(button);
}

/** Selects a cell without a change to what it holds. */
function select(row: number, col: number) {
  act(() => {
    find(`.guchopa-game .guchopa-cell[data-row="${row}"][data-col="${col}"]`).focus();
  });
}

function type(key: string) {
  fireEvent.keyDown(document.activeElement ?? document.body, { key });
}

/** Lets the time pass that an answer takes or that a wait has to last. */
async function wait(milliseconds: number) {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(milliseconds);
  });
}

/** The empty cells of a puzzle with the hands that belong into them. */
function openCells({ puzzle, solution }: Fixture): { row: number; col: number; hand: Hand }[] {
  return solution.flatMap((hands, row) =>
    hands.flatMap((hand, col) => (puzzle.givens[row]?.[col] === null ? [{ row, col, hand }] : [])),
  );
}

/** The puzzle with every hand of its solution given but one, and that one. */
function lastCell(fixture: Fixture) {
  const [last] = openCells(fixture);
  if (last === undefined) throw new Error(`${fixture.name} has no empty cell`);
  const givens = fixture.solution.map((hands, row) =>
    hands.map((hand, col) => (row === last.row && col === last.col ? null : hand)),
  );
  return { ...last, fixture: { ...fixture, puzzle: { ...fixture.puzzle, givens } } };
}

/** An engine with one answer to every request for a hint. */
function answering(answer: () => Hint | Promise<Hint>): PlayerProps["engine"] {
  return { hint: () => Promise.resolve().then(answer) };
}

const { easy4, easy6, easy10, threeHands6, threeClassicEasy6 } = fixtures;

const GAMES = [
  ["two hands", easy6],
  ["three hands", threeHands6],
] as const;

const DIFFICULTIES = Object.keys(defaultMessages.difficulty) as Difficulty[];

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

/** The tests of a suite and of the suites in it. */
function testsIn(task: RunnerTask): RunnerTask[] {
  return task.type === "suite" ? task.tasks.flatMap(testsIn) : [task];
}

describe("the player says nothing but the words of its host", () => {
  it.each(DIFFICULTIES)("above a board with the difficulty %s", (difficulty) => {
    const { look } = mountPlayer(easy4, { difficulty, onNewPuzzle: vi.fn() });
    look("the start");
  });

  /** Both games, with the rules marked while the board is filled and only by a check. */
  const feedbacks = GAMES.flatMap(([name, fixture]) =>
    (["live", "check"] as const).map((ruleFeedback) => ({ name, fixture, ruleFeedback })),
  );

  it.each(feedbacks)(
    "on a board with $name that is filled wrongly, $ruleFeedback",
    ({ fixture, ruleFeedback }) => {
      const { look } = mountPlayer(fixture, { ruleFeedback });
      look("nothing entered");
      // The same hand in every cell breaks every rule sooner or later, and the signs with it.
      for (const { row, col } of openCells(fixture)) {
        select(row, col);
        type("1");
      }
      look("every rule broken");
      press("Check");
      look("every rule broken, after a check");
    },
  );

  it.each(GAMES)("with an entry to undo and to redo, with %s", (_, fixture) => {
    const { look } = mountPlayer(fixture);
    const [cell] = openCells(fixture);
    if (cell === undefined) throw new Error("the board is full");
    select(cell.row, cell.col);
    type("1");
    look("something to undo");
    press("Undo");
    look("something to redo");
    press("Redo");
    look("nothing to redo any more");
  });

  it("on a board that is wider than others", () => {
    const { look } = mountPlayer(easy10);
    look("10x10");
  });

  it.each(feedbacks)("after a check, with $name, $ruleFeedback", ({ fixture, ruleFeedback }) => {
    const { look } = mountPlayer(fixture, { ruleFeedback });
    press("Check");
    look("no mistakes");
    for (const [index, { row, col, hand }] of openCells(fixture).slice(0, 2).entries()) {
      select(row, col);
      type(hand === 0 ? "2" : "1");
      press("Check");
      look(`${index + 1} wrong`);
    }
  });

  it.each(GAMES)("in the two questions, with %s", (_, fixture) => {
    const { look } = mountPlayer(fixture, { onNewPuzzle: vi.fn() });
    const ask = (state: string) => {
      press("Reset");
      expect(document.querySelector("dialog")).not.toBeNull();
      look(`reset, ${state}`);
      press("Cancel");
      press("New puzzle");
      expect(document.querySelector("dialog")).not.toBeNull();
      look(`leave, ${state}`);
      press("Cancel");
    };
    const [cell] = openCells(fixture);
    if (cell === undefined) throw new Error("the board is full");
    select(cell.row, cell.col);
    type("1");
    ask("with an entry");
    if (fixture.puzzle.rules.hands === 2) return;
    select(cell.row, cell.col);
    for (const key of ["0", "n", "1"]) type(key);
    ask("with a note");
  });

  it.each(
    GAMES.flatMap(([name, fixture]) =>
      (["none", "check", "hint"] as const).flatMap((assist) =>
        (["live", "check"] as const).map((ruleFeedback) => ({
          name,
          fixture,
          assist,
          ruleFeedback,
        })),
      ),
    ),
  )("in the rules of $name with $assist and $ruleFeedback", ({ fixture, ...props }) => {
    const { look } = mountPlayer(fixture, { engine: createFixtureEngine(), ...props });
    press("How to play");
    expect(document.querySelector("dialog")).not.toBeNull();
    look("the rules");
  });

  it.each(
    GAMES.flatMap(([name, fixture]) =>
      (["scroll", "show", "none"] as const).flatMap((completionBanner) =>
        (["none", "hint"] as const).map((assist) => ({ name, fixture, completionBanner, assist })),
      ),
    ),
  )(
    "on a solved board with $name, the banner $completionBanner and the help $assist",
    async ({ fixture, completionBanner, assist }) => {
      const { row, col, hand, fixture: nearly } = lastCell(fixture);
      const { look } = mountPlayer(nearly, {
        completionBanner,
        assist,
        engine: answering(() => ({ kind: "stuck" })),
        ...(assist === "none" ? {} : { onNewPuzzle: vi.fn() }),
      });
      select(row, col);
      type(`${hand + 1}`);
      look("without help");
      if (assist === "none") return;
      // More and more help: a check, a cell that was revealed, and a second check.
      press("Undo");
      press("Check");
      type(`${hand + 1}`);
      look("one check");
      press("Undo");
      press("Hint");
      await wait(0);
      press("Reveal the cell");
      look("one check and one hint");
      press("Undo");
      press("Check");
      type(`${hand + 1}`);
      look("two checks and one hint");
    },
  );
});

describe("the palette says nothing but the words of its host", () => {
  const [empty] = openCells(threeClassicEasy6);
  const given = threeClassicEasy6.puzzle.givens.flatMap((hands, row) =>
    hands.flatMap((hand, col) => (hand === null ? [] : [{ row, col }])),
  )[0];
  if (empty === undefined || given === undefined) throw new Error("the board is full or empty");

  /** The way to each refusal, and the button that is refused then. */
  const refusals: Record<EntryRefusal, { prepare: () => void; name: RegExp }> = {
    solved: { prepare: () => undefined, name: /^Rock$/ },
    "nothing-selected": { prepare: () => undefined, name: /^Rock$/ },
    given: {
      prepare: () => {
        select(given.row, given.col);
      },
      name: /^Rock$/,
    },
    filled: {
      prepare: () => {
        select(empty.row, empty.col);
        type("1");
        type("n");
      },
      name: /^Note rock$/,
    },
    "nothing-to-erase": {
      prepare: () => {
        select(empty.row, empty.col);
      },
      name: /^Erase$/,
    },
    "ruled-out": {
      prepare: () => {
        press("Auto candidates");
        press("Notes");
        ruleOut();
      },
      name: /^Note /,
    },
    "last-candidate": {
      prepare: () => {
        press("Auto candidates");
        press("Notes");
        select(empty.row, empty.col);
        for (const key of ["1", "2", "3"]) type(key);
      },
      name: /^Note /,
    },
  };

  /** Selects an empty cell that cannot take every hand by what is filled in. */
  function ruleOut() {
    for (const { row, col } of openCells(threeClassicEasy6)) {
      select(row, col);
      const [button] = refused(/^Note /);
      if (button?.textContent.includes("rule out") === true) return;
    }
    throw new Error("no cell rules a hand out");
  }

  /** The buttons with such a name that are switched off. */
  function refused(name: RegExp): HTMLElement[] {
    return [...document.querySelectorAll<HTMLElement>(".guchopa-palette button")].filter(
      (button) =>
        name.test(button.getAttribute("aria-label") ?? "") &&
        button.getAttribute("aria-disabled") === "true",
    );
  }

  it.each(Object.entries(refusals))("when a hand is refused: %s", (reason, { prepare, name }) => {
    const { row, col, hand, fixture: nearly } = lastCell(threeClassicEasy6);
    const { look } = mountPlayer(reason === "solved" ? nearly : threeClassicEasy6);
    if (reason === "solved") {
      select(row, col);
      type(`${hand + 1}`);
    }
    prepare();
    look("what the buttons say");
    const [button] = refused(name);
    if (button === undefined) throw new Error("no button is refused");
    const why = button.querySelector("[hidden]")?.textContent;
    expect(why).toMatch(/\.$/);
    fireEvent.click(button);
    // A solved board says that it is solved, and nothing else.
    if (reason !== "solved") expect(find(".guchopa-status").textContent).toBe(why);
    look("what the line under the controls says");
  });

  it("with the notes and the automatic candidates", () => {
    const { look } = mountPlayer(threeClassicEasy6);
    select(empty.row, empty.col);
    type("n");
    look("notes on, by the key");
    type("1");
    look("a note of one hand");
    type("2");
    look("a note of two hands");
    type("n");
    look("notes off, by the key");
    press("Auto candidates");
    look("automatic candidates");
    press("Notes");
    look("both");
  });
});

describe("a hint says nothing but the words of its host", () => {
  const samples: [string, SampleStep][] = Object.entries({
    ...sampleSteps,
    ...threeHandSampleSteps,
  });

  /** The board of a sample, with an engine that answers with a step of its own or with another one. */
  async function openHint(sample: SampleStep, step = sample.step, props?: Partial<PlayerProps>) {
    const { look } = mountPlayer(
      { puzzle: samplePuzzle(sample), solution: sample.fixture.solution },
      { engine: answering(() => ({ kind: "step", step })), ...props },
    );
    press("Hint");
    await wait(0);
    return { look, isOpen: document.querySelector(".guchopa-hint[data-open]") !== null };
  }

  /** Opens the hint of a sample, goes through its frames and applies it. */
  async function walkThrough(sample: SampleStep, step?: Step, props?: Partial<PlayerProps>) {
    const { look, isOpen } = await openHint(sample, step, props);
    expect(isOpen).toBe(true);
    look("frame 1");
    for (let frame = 2; buttons("Next").length > 0; frame += 1) {
      press("Next");
      look(`frame ${frame}`);
    }
    press("Apply");
    look("applied");
  }

  it.each(samples)("in every frame of %s", async (_, sample) => {
    await walkThrough(sample);
  });

  it.each([
    ["two hands", sampleSteps.whatIfTriple],
    ["three hands", threeHandSampleSteps.threeLineFit],
  ])("beside the board, with %s", async (_, sample) => {
    await walkThrough(sample, sample.step, { hintPlacement: "beside" });
    expect(document.querySelector(".guchopa-stage[data-hint=beside]")).not.toBeNull();
  });

  /** A what-if whose chain is the one deduction of a sample. Nothing else about it proves a thing. */
  function insideWhatIf({ cells, step: { actions, reason } }: SampleStep): Step {
    const filled = new Set(actions.map(({ cell }) => cellKey(cell)));
    const cell = cells
      .flatMap((hands, row) => hands.map((hand, col) => ({ hand, row, col })))
      .find((open) => open.hand === null && !filled.has(cellKey(open)));
    if (cell === undefined) throw new Error("the step fills the board");
    const { row, col } = cell;
    return {
      technique: "what-if-short",
      actions: [{ kind: "place", cell: { row, col }, hand: 0 }],
      reason: {
        kind: "what-if",
        cell: { row, col },
        assumed: 1,
        chain: actions.map((action) => ({ round: 1, action, reason })),
        contradiction: {
          kind: "rule",
          violation: { kind: "quota", line: { row }, hand: 1, count: cells.length },
        },
      },
    };
  }

  // The chain of an engine has none of these, so no sample has one either, but the frames tell
  // what they are given.
  const unchained: Reason["kind"][] = ["group-count", "balanced-block", "line-enumeration"];

  it.each(
    Object.entries(sampleSteps).filter(([, { step }]) => unchained.includes(step.reason.kind)),
  )("in the frame of %s inside a what-if", async (_, sample) => {
    await walkThrough(sample, insideWhatIf(sample));
  });

  it.each([
    ["two hands", sampleSteps.pair],
    ["three hands", threeHandSampleSteps.threeLastHand],
  ])("when it cannot be explained, with %s", async (_, sample) => {
    // The reason of an engine that knows more than this player.
    const reason = { kind: "unheard-of" } as unknown as Reason;
    const { look, isOpen } = await openHint(sample, { ...sample.step, reason });
    expect(isOpen).toBe(false);
    expect(find(".guchopa-status").textContent).toBe(defaultMessages.hints.unsupported);
    look("no hint");
  });

  it("in a frame that tells what an exclusion rules out on its way", async () => {
    // No sample has one hand that is out for a reason of its own and is passed by another one.
    const sample = threeHandSampleSteps.threeLineFit;
    const { reason } = sample.step;
    if (reason.kind !== "line-fit") throw new Error(`the sample has a ${reason.kind}`);
    const why = { kind: "noted" } as const;
    const [first, second] = [
      { row: 0, col: 4 },
      { row: 1, col: 4 },
    ];
    const edge = { ...first, dir: "down" } as const;
    const excluded: typeof reason.excluded = [
      { cell: first, hand: 1, why: { kind: "linked", edge, via: second, hand: 1, why } },
      { cell: second, hand: 1, why },
    ];
    await walkThrough(sample, { ...sample.step, reason: { ...reason, excluded } });
  });

  it("in the frame of a line whose empty cells all take the hand", async () => {
    // Every line of the samples has a cell that cannot.
    const { row, col, hand, fixture } = lastCell(threeHands6);
    const { givens } = fixture.puzzle;
    const cells = (givens[row] ?? []).flatMap((given, at) =>
      given === hand ? [{ row, col: at }] : [],
    );
    const step: Step = {
      technique: "last-place",
      actions: [{ kind: "place", cell: { row, col }, hand }],
      reason: { kind: "last-place", line: { row }, hand, cells, blocked: [] },
    };
    await walkThrough({ name: "one cell left", fixture, cells: givens, step });
  });

  it("where a what-if with three hands breaks a sign that is none for a win", async () => {
    // That of the samples does. Nothing else of the step belongs to the other sign.
    const sample = threeHandSampleSteps.threeWhatIfSign;
    const { reason } = sample.step;
    if (reason.kind !== "what-if") throw new Error(`the sample has a ${reason.kind}`);
    const { right } = sample.fixture.puzzle.signs;
    const [edge] = right.flatMap((signs, row) =>
      signs.flatMap((sign, col) => (sign === "same" ? [{ row, col, dir: "right" as const }] : [])),
    );
    if (edge === undefined) throw new Error("the puzzle has no = sign in a row");
    const contradiction = { kind: "rule", violation: { kind: "sign", edge } } as const;
    await walkThrough(sample, { ...sample.step, reason: { ...reason, contradiction } });
  });

  it("while the engine works on it, and when it finds none", async () => {
    let answer: (hint: Hint) => void = () => undefined;
    const engine = answering(
      () =>
        new Promise((resolve) => {
          answer = resolve;
        }),
    );
    const { look } = mountPlayer(easy6, { engine });
    press("Hint");
    look("asked");
    await wait(1000);
    look("still searching");
    answer({ kind: "stuck" });
    await wait(0);
    look("a cell to reveal");
    press("Reveal the cell");
    look("revealed");
  });

  it("in place of a hint while entries are wrong", async () => {
    const { look } = mountPlayer(easy6, {
      engine: answering(() => ({ kind: "mistakes", cells: [] })),
    });
    // The engine is wrong about a board without entries.
    press("Hint");
    await wait(0);
    look("no mistake after all");
    for (const [index, { row, col, hand }] of openCells(easy6).slice(0, 2).entries()) {
      select(row, col);
      type(hand === 0 ? "2" : "1");
      press("Hint");
      await wait(0);
      look(`${index + 1} wrong`);
    }
  });

  it.each(["unsupported", "internal"] as const)("when the engine fails: %s", async (code) => {
    const engine = answering(() => {
      throw createEngineError(code, "a message for developers");
    });
    const { look } = mountPlayer(easy6, { engine });
    press("Hint");
    await wait(0);
    expect(find(".guchopa-status").textContent).not.toBe("");
    look(code);
  });
});

describe("the app says nothing but the words of its host", () => {
  const STYLES = Object.keys(defaultMessages.app.styleName) as Style[];

  /** Everything that a form can offer: both games with every style and every difficulty. */
  const everything: EngineInfo = {
    engineVersion: "0.0.0",
    generatorVersion: 0,
    techniques: [],
    games: ([2, 3] as const).map((hands) => ({
      rules: { hands },
      sizes: [6, 9].map((size) => ({
        size,
        styles: STYLES.map((style) => ({ style, difficulties: DIFFICULTIES })),
      })),
    })),
  };

  const never = () => new Promise<never>(() => undefined);

  function engineWith(parts: Partial<Engine>): Engine {
    return {
      info: () => Promise.resolve(everything),
      generate: ({ rules, seed, style = "mixed" }) => {
        const { puzzle, solution } = rules.hands === 3 ? threeHands6 : easy6;
        return Promise.resolve({
          puzzle,
          solution,
          difficulty: "easy",
          seed,
          style,
          stats: { givens: 0, signs: 0, attempts: 1 },
          generatorVersion: 0,
        });
      },
      hint: never,
      randomSeed: () => "7",
      ...parts,
    };
  }

  function mountApp(parts: Partial<Engine>, props?: Partial<PuzzleAppProps>) {
    const engine = engineWith(parts);
    return mount((words) => <PuzzleApp engine={engine} {...props} {...words} />);
  }

  /** Chooses an option by its label in the default words. */
  function choose(name: string) {
    const label = [...document.querySelectorAll("label")].find(
      ({ textContent }) => textContent.replaceAll("\u00a0", " ") === name,
    );
    const input = label?.querySelector("input");
    if (input == null) throw new Error(`nothing to choose has the name ${name}`);
    fireEvent.click(input);
  }

  function enterSeed(value: string) {
    fireEvent.change(find(".guchopa-input"), { target: { value } });
  }

  const request: GenerateRequest = { rules: { hands: 2 }, size: 6, style: "mixed", seed: "5" };

  it("while it waits for the engine, and when that fails", async () => {
    let attempts = 0;
    const { look } = mountApp({
      info: () => {
        attempts += 1;
        return attempts < 3 ? never() : Promise.reject(new Error("a message for developers"));
      },
    });
    look("loading");
    await wait(6000);
    look("loading for long");
    press("Try again");
    look("loading once more");
    await wait(6000);
    press("Try again");
    await wait(0);
    look("failed");
  });

  it("while it waits for the first puzzle", async () => {
    const { look } = mountApp({ info: never }, { initialRequest: request });
    look("preparing");
    await wait(600);
    look("preparing for a moment");
    await wait(6000);
    look("preparing for long");
  });

  it("when the engine offers nothing", async () => {
    const { look } = mountApp({ info: () => Promise.resolve({ ...everything, games: [] }) });
    await wait(0);
    look("nothing offered");
  });

  it("in its form", async () => {
    const { look } = mountApp({ generate: never });
    await wait(0);
    look("the form");
    press("How to play");
    look("the rules of the first game");
    press("Got it");
    choose("Rock, paper and scissors");
    choose("9 × 9");
    look("the form of the other game");
    press("How to play");
    look("the rules of the other game");
    press("Got it");
    enterSeed("five");
    press("Generate");
    look("no seed");
    enterSeed("5");
    press("Generate");
    look("generating");
    await wait(600);
    look("generating for a moment");
    press("Cancel");
    look("cancelled");
  });

  /** Every way in which the engine can fail to generate a puzzle. */
  const codes = Object.keys({
    "invalid-request": true,
    unsupported: true,
    "target-not-reached": true,
    "no-solution": true,
    "not-unique": true,
    internal: true,
  } satisfies Record<EngineErrorCode, true>) as EngineErrorCode[];

  it.each(codes)("when no puzzle comes of a request: %s", async (code) => {
    const { look } = mountApp({
      generate: () => Promise.reject(createEngineError(code, "a message for developers")),
    });
    await wait(0);
    for (const difficulty of ["Any", ...Object.values(defaultMessages.difficulty)]) {
      choose(difficulty);
      for (const seed of ["", "5"]) {
        enterSeed(seed);
        press("Generate");
        await wait(0);
        expect(find("[role=alert]").textContent).not.toBe("");
        look(`${difficulty}, seed: ${seed}`);
      }
    }
  });

  it.each(
    ([2, 3] as const).flatMap((hands) => STYLES.map((style) => [`${hands} hands`, style, hands])),
  )("around a puzzle with %s in the style %s", async (_, style, hands) => {
    for (const difficulty of [undefined, ...DIFFICULTIES]) {
      const { look, unmount } = mountApp(
        {},
        {
          initialRequest: {
            ...request,
            rules: { hands: hands as 2 | 3 },
            style: style as Style,
            ...(difficulty === undefined ? {} : { difficulty }),
          },
        },
      );
      await wait(0);
      expect(document.querySelector(".guchopa-app-summary")).not.toBeNull();
      look(`difficulty: ${difficulty ?? "any"}`);
      unmount();
    }
  });
});

describe("the messages", () => {
  it("have no text and are told no code that these tests have left out", ({ task, skip }) => {
    const others = task.file.tasks.flatMap(testsIn).filter((test) => test !== task);
    skip(
      others.some(({ result }) => result?.state !== "pass"),
      "not every other test of this file has passed",
    );
    expect(membersOf(defaultMessages).filter((name) => !read.has(name))).toEqual([]);
    const codes = Object.entries(CODES).flatMap(([field, all]) =>
      Object.keys(all).map((code) => `${field} ${code}`),
    );
    expect(codes.filter((code) => !everTold.has(code))).toEqual([]);
  });
});
