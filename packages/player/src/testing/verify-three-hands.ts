import type {
  Action,
  Board,
  Cell,
  Edge,
  Excluded,
  Hand,
  Implication,
  Line,
  Puzzle,
  Reason,
  Step,
  ThreeHandTechnique,
  Unit,
  UnitState,
} from "../engine/types.js";
import { sameValue } from "../engine/equal.js";
import { cellKey, edgeEnds, handAt, lineCells, sameCell, type Grid } from "../state/geometry.js";
import { quota, signAllows, signAt, violations } from "../state/rules.js";

/** The techniques that a step of the three-hand game can name. */
type Ladder = ThreeHandTechnique | "sign" | "what-if-short" | "what-if-long";

/**
 * What every technique has to show: the kind of its reason and, for those
 * that share a kind, how far the farthest of its exclusions reaches.
 */
const TECHNIQUES: Record<Ladder, { kind: Reason["kind"]; reach?: (reach: number) => boolean }> = {
  sign: { kind: "sign" },
  "last-hand": { kind: "last-hand", reach: (reach) => reach === 0 },
  "last-place": { kind: "last-place", reach: (reach) => reach === 0 },
  "linked-last-hand": { kind: "last-hand", reach: (reach) => reach === 1 },
  "linked-last-place": { kind: "last-place", reach: (reach) => reach === 1 },
  "chained-last-hand": { kind: "last-hand", reach: (reach) => reach >= 2 },
  "chained-last-place": { kind: "last-place", reach: (reach) => reach >= 2 },
  "line-count": { kind: "line-count" },
  "hand-fit": { kind: "hand-fit" },
  "line-fit": { kind: "line-fit" },
  "what-if-short": { kind: "what-if" },
  "what-if-long": { kind: "what-if" },
};

const HANDS: readonly Hand[] = [0, 1, 2];

/** The most fits of a `hand-fit` and the most completions of a `line-fit`. */
const MAX_WAYS = 3;

/** The longest chain of a `what-if-short`. */
const SHORT_CHAIN = 4;

/** How far an exclusion may reach inside a what-if. */
const CHAIN_REACH = 1;

function demand(condition: boolean, message: string): asserts condition {
  if (!condition) throw new Error(`hint step: ${message}`);
}

/** The hand that the other end of a sign takes when one end holds `hand`, or `null` when it is open. */
function forced(puzzle: Puzzle, edge: Edge, from: Cell, hand: Hand): Hand | null {
  const sign = signAt(puzzle, edge);
  const isFirst = sameCell(edgeEnds(edge)[0], from);
  switch (sign) {
    case null:
    case "differ":
      return null;
    case "same":
      return hand;
    // The hand that loses to a hand is the one before it, and the one that beats it comes after it.
    case "first-wins":
    case "second-wins":
      return (((sign === "first-wins") === isFirst ? hand + 2 : hand + 1) % 3) as Hand;
  }
}

function lineOfEdge(edge: Edge): Line {
  return edge.dir === "right" ? { row: edge.row } : { col: edge.col };
}

/**
 * Every way to take one item from each list, in the order of the lists. A
 * beginning that `keeps` refuses is not followed.
 */
function ways<T>(
  lists: readonly (readonly T[])[],
  keeps: (beginning: readonly T[]) => boolean = () => true,
): T[][] {
  return lists.reduce<T[][]>(
    (rows, items) => rows.flatMap((row) => items.map((item) => [...row, item])).filter(keeps),
    [[]],
  );
}

/**
 * A board of the three-hand game as somebody reads it who has the hands and
 * the notes in front of him.
 */
function reading(puzzle: Puzzle, grid: Grid, notes: Board["notes"]) {
  const each = quota(puzzle.rules, puzzle.size);

  /** The hand in a cell of the board. */
  function heldIn(cell: Cell): Hand | null {
    const { row, col } = cell;
    const { size } = puzzle;
    demand(row >= 0 && row < size && col >= 0 && col < size, `${cellKey(cell)} is off the board`);
    return handAt(grid, cell);
  }

  function cellsOf(line: Line): Cell[] {
    const index = "row" in line ? line.row : line.col;
    demand(Number.isInteger(index) && index >= 0 && index < puzzle.size, "a line is off the board");
    return lineCells(line, puzzle.size);
  }

  function inLine(line: Line, cell: Cell): boolean {
    return cellsOf(line).some((item) => sameCell(item, cell));
  }

  /** The other end of an edge that touches a cell. */
  function across(edge: Edge, cell: Cell): Cell {
    const ends = edgeEnds(edge);
    const other = ends.find((end) => !sameCell(end, cell));
    demand(
      other !== undefined && ends.some((end) => sameCell(end, cell)),
      "an edge does not touch its cell",
    );
    heldIn(other);
    return other;
  }

  /** Checks that `cells` are the cells of a line that hold a hand, in the order of the line. */
  function holders(line: Line, hand: Hand, cells: readonly Cell[]): number {
    demand(
      sameValue(
        cells,
        cellsOf(line).filter((cell) => heldIn(cell) === hand),
      ),
      "the counted cells are not the cells that hold the hand",
    );
    return cells.length;
  }

  function emptyCells(line: Line): Cell[] {
    return cellsOf(line).filter((cell) => heldIn(cell) === null);
  }

  /** Checks the certificate of one excluded hand and measures how far it reaches. */
  function reachOf({ cell, hand, why }: Excluded): number {
    demand(heldIn(cell) === null, "a hand is excluded in a filled cell");
    demand(HANDS.includes(hand), "an excluded hand is not in play");
    switch (why.kind) {
      case "noted": {
        const note = notes?.[cell.row]?.[cell.col] ?? [];
        demand(note.length > 0 && !note.includes(hand), "the note does not rule the hand out");
        return 0;
      }
      case "quota":
        demand(inLine(why.line, cell), "a full line does not hold the cell");
        demand(holders(why.line, hand, why.cells) >= each, "a line has room left");
        return 0;
      case "triple": {
        // The type says two, but a step can come from an engine as plain data.
        const placed: readonly Cell[] = why.cells;
        demand(placed.length === 2, "a triple does not name two cells");
        const three = [cell, ...placed];
        demand(
          why.cells.every((item) => heldIn(item) === hand),
          "the two cells of a triple do not hold the hand",
        );
        const line = [{ row: cell.row }, { col: cell.col }].find((item) =>
          why.cells.every((other) => inLine(item, other)),
        );
        demand(line !== undefined, "the cells of a triple are not in one line");
        const positions = cellsOf(line).flatMap((item, position) =>
          three.some((other) => sameCell(other, item)) ? [position] : [],
        );
        const [start = 0] = positions;
        demand(sameValue(positions, [start, start + 1, start + 2]), "a triple is not in a row");
        demand(
          why.cells[0].row + why.cells[0].col < why.cells[1].row + why.cells[1].col,
          "the cells of a triple are not in order",
        );
        return 0;
      }
      case "differ":
        demand(signAt(puzzle, why.edge) === "differ", "an edge does not carry an x");
        demand(heldIn(across(why.edge, cell)) === hand, "the neighbour holds another hand");
        return 0;
      case "pair-quota":
      case "pair-capped": {
        const { edge } = why;
        demand(signAt(puzzle, edge) === "same", "an edge does not carry an =");
        demand(heldIn(across(edge, cell)) === null, "the pair is not empty");
        const line = lineOfEdge(edge);
        if (why.kind === "pair-quota") {
          demand(sameValue(why.line, line), "a pair does not lie in its line");
          demand(
            holders(line, hand, why.cells) === each - 1,
            "the line of a pair does not have room for exactly one more",
          );
          return 1;
        }
        const cells = cellsOf(line);
        const slot = cells.findIndex((item) => sameCell(item, edge));
        const beside = [cells[slot - 1], cells[slot + 2]];
        demand(
          beside.some((item) => item !== undefined && sameCell(item, why.cap)),
          "a cap is not next to its pair",
        );
        demand(heldIn(why.cap) === hand, "a cap does not hold the hand");
        return 1;
      }
      case "linked": {
        const via = across(why.edge, cell);
        demand(sameValue(via, why.via), "a link does not lead to the stated cell");
        const next = forced(puzzle, why.edge, cell, hand);
        demand(next !== null, "an edge is no link");
        demand(next === why.hand, "a link does not force the stated hand");
        return 1 + reachOf({ cell: via, hand: next, why: why.why });
      }
    }
  }

  /**
   * Checks the units of a line and returns the hands of every state that is
   * not dead, unit by unit.
   */
  function liveStates(line: Line, hand: Hand, units: readonly Unit[]): UnitState[][] {
    const runs: Cell[][] = [];
    const cells = cellsOf(line);
    cells.forEach((cell, position) => {
      if (heldIn(cell) !== null) return;
      const before = cells[position - 1];
      const run = runs.at(-1);
      const joined =
        before !== undefined &&
        heldIn(before) === null &&
        forced(puzzle, edgeFrom(before, line), before, 0) !== null;
      if (joined && run !== undefined) run.push(cell);
      else runs.push([cell]);
    });
    demand(
      sameValue(
        units.map((unit) => unit.cells),
        runs,
      ),
      "the units are not the runs of the line",
    );
    return units.map(({ cells: run, states }) => {
      demand(states.length === HANDS.length, "a unit does not have three states");
      states.forEach((state, first) => {
        const hands: Hand[] = [];
        run.forEach((_, index) => {
          const before = run[index - 1];
          const last = hands.at(-1);
          const next =
            before === undefined || last === undefined
              ? (first as Hand)
              : forced(puzzle, edgeFrom(before, line), before, last);
          demand(next !== null, "a unit is not tied together");
          hands.push(next);
        });
        demand(sameValue(state.hands, hands), "a state does not follow the signs of its unit");
        demand(
          state.count === hands.filter((item) => item === hand).length,
          "a state is not counted right",
        );
        if (state.status !== "dead") return;
        const { dead } = state;
        const at = run.findIndex((cell) => sameCell(cell, dead.cell));
        demand(
          at !== -1 && hands[at] === dead.hand,
          "a dead state does not hold the excluded hand",
        );
        reachOf(dead);
      });
      const live = states.filter(({ status }) => status !== "dead");
      demand(live.length > 0, "a unit has no state left");
      return live;
    });
  }

  /** The edge from a cell to the next one of a line. */
  function edgeFrom(cell: Cell, line: Line): Edge {
    return { ...cell, dir: "row" in line ? "right" : "down" };
  }

  /** What follows for the cells of the units when some of their states are refuted. */
  function unitActions(units: readonly Unit[]): Action[] {
    return units.flatMap(({ cells, states }) => {
      const refuted = states.filter(({ status }) => status === "refuted");
      const [rest, second] = states.filter(({ status }) => status === "kept");
      const [out] = refuted;
      if (out === undefined) return [];
      demand(rest !== undefined, "a unit loses every state");
      const [kind, from] =
        second === undefined ? (["place", rest] as const) : (["eliminate", out] as const);
      demand(kind === "place" || refuted.length === 1, "a unit has too many states");
      return cells.map((cell, index): Action => ({ kind, cell, hand: from.hands[index] ?? 0 }));
    });
  }

  /** What follows from a reason that is no what-if, and how far its exclusions reach. */
  function simple(reason: Reason): { actions: Action[]; reach: number } {
    switch (reason.kind) {
      case "sign": {
        const { edge, sign, from, hand } = reason;
        demand(signAt(puzzle, edge) === sign, "the edge does not carry the stated sign");
        const cell = across(edge, from);
        demand(heldIn(from) === hand, "the placed end does not hold the hand");
        demand(heldIn(cell) === null, "the other end of the sign is not empty");
        const next = forced(puzzle, edge, from, hand);
        demand(next !== null, "the sign does not fix a hand");
        return { actions: [{ kind: "place", cell, hand: next }], reach: 0 };
      }
      case "last-hand": {
        const { cell, hand, excluded } = reason;
        demand(HANDS.includes(hand), "the hand is not in play");
        demand(
          sameValue(
            excluded.map((item) => [item.cell, item.hand]),
            HANDS.filter((item) => item !== hand).map((item) => [cell, item]),
          ),
          "the two other hands are not excluded",
        );
        const reach = Math.max(...excluded.map((item) => reachOf(item)));
        return { actions: [{ kind: "place", cell, hand }], reach };
      }
      case "last-place": {
        const { line, hand, cells, blocked } = reason;
        const need = each - holders(line, hand, cells);
        demand(need > 0, "the line needs no more of the hand");
        const free = freeCells(line, hand, blocked);
        demand(free.length === need, "the free cells are not as many as the line needs");
        return {
          actions: free.map((cell) => ({ kind: "place", cell, hand })),
          reach: Math.max(0, ...blocked.map((item) => reachOf(item))),
        };
      }
      case "line-count":
      case "hand-fit": {
        const { line, hand, need, cells, units } = reason;
        demand(need === each - holders(line, hand, cells), "the need is not right");
        demand(need > 0, "the line needs no more of the hand");
        const live = liveStates(line, hand, units);
        const refuted =
          reason.kind === "line-count"
            ? uncounted(need, live)
            : unfitting(reason, need, units, live);
        demand(
          live.flat().every((state) => (state.status === "refuted") === refuted.has(state)),
          "the refuted states are not those that the count rules out",
        );
        return { actions: unitActions(units), reach: 0 };
      }
      case "line-fit":
        return { actions: lineFit(reason), reach: 0 };
      default:
        throw new Error(`hint step: a ${reason.kind} is no simple reason of the three-hand game`);
    }
  }

  /** The empty cells of a line that are not among its blocked ones, which have to be in order. */
  function freeCells(line: Line, hand: Hand, blocked: readonly Excluded[]): Cell[] {
    const empty = emptyCells(line);
    const listed = new Set(blocked.map(({ cell }) => cellKey(cell)));
    demand(
      blocked.every((item) => item.hand === hand) &&
        sameValue(
          blocked.map(({ cell }) => cell),
          empty.filter((cell) => listed.has(cellKey(cell))),
        ),
      "the blocked cells are not empty cells of the line in order",
    );
    return empty.filter((cell) => !listed.has(cellKey(cell)));
  }

  /** The states whose count does not go with what the other units bring. */
  function uncounted(need: number, live: readonly UnitState[][]): Set<UnitState> {
    const least = live.map((states) => Math.min(...states.map(({ count }) => count)));
    const most = live.map((states) => Math.max(...states.map(({ count }) => count)));
    const others = (counts: readonly number[], unit: number) =>
      counts.reduce((sum, count, index) => (index === unit ? sum : sum + count), 0);
    return new Set(
      live.flatMap((states, unit) =>
        states.filter(
          ({ count }) => count + others(least, unit) > need || count + others(most, unit) < need,
        ),
      ),
    );
  }

  /** The states that go with none of the fits, after the fits have been found anew. */
  function unfitting(
    { line, hand, fits }: Extract<Reason, { kind: "hand-fit" }>,
    need: number,
    units: readonly Unit[],
    live: readonly UnitState[][],
  ): Set<UnitState> {
    const cells = cellsOf(line);
    const position = (cell: Cell) => cells.findIndex((item) => sameCell(item, cell));
    /** The positions of the hand in a unit under one of its states. */
    const pattern = (unit: number, { hands }: UnitState) =>
      (units[unit]?.cells ?? []).filter((_, index) => hands[index] === hand).map(position);
    const found = new Map<string, number[]>();
    for (const states of ways(live)) {
      const fit = states.flatMap((state, unit) => pattern(unit, state)).sort((a, b) => a - b);
      const holds = cells.map((cell, at) => heldIn(cell) === hand || fit.includes(at));
      const three = holds.some((held, at) => held && holds[at + 1] === true && holds[at + 2]);
      if (fit.length === need && !three) found.set(fit.join(), fit);
    }
    const all = [...found.values()].sort((a, b) => {
      const at = a.findIndex((item, index) => item !== b[index]);
      return (a[at] ?? 0) - (b[at] ?? 0);
    });
    demand(all.length >= 1 && all.length <= MAX_WAYS, "the hand does not fit in one to three ways");
    demand(
      sameValue(
        fits.map((fit) => fit.map(position)),
        all,
      ),
      "the fits are not all fits",
    );
    return new Set(
      live.flatMap((states, unit) => {
        const inside = new Set((units[unit]?.cells ?? []).map(position));
        const parts = new Set(all.map((fit) => fit.filter((at) => inside.has(at)).join()));
        return states.filter((state) => !parts.has(pattern(unit, state).join()));
      }),
    );
  }

  function lineFit({
    line,
    total,
    completions,
    excluded,
  }: Extract<Reason, { kind: "line-fit" }>): Action[] {
    const cells = cellsOf(line);
    const out = new Set(excluded.map(({ cell, hand }) => `${cellKey(cell)} ${hand}`));
    demand(
      sameValue(
        excluded.map(({ cell, hand }) => [cell, hand]),
        emptyCells(line).flatMap((cell) =>
          HANDS.filter((hand) => out.has(`${cellKey(cell)} ${hand}`)).map((hand) => [cell, hand]),
        ),
      ),
      "the excluded hands are not in the order of the line",
    );
    excluded.forEach((item) => reachOf(item));
    const choices = cells.map((cell) => {
      const placed = heldIn(cell);
      return placed === null
        ? HANDS.filter((hand) => !out.has(`${cellKey(cell)} ${hand}`))
        : [placed];
    });
    const signs = cells.slice(0, -1).map((cell) => signAt(puzzle, edgeFrom(cell, line)));
    // A full line in which no hand is there too often holds each as often as it has to.
    const all = ways(choices, (hands) => {
      const at = hands.length - 1;
      const [hand, before] = [hands[at], hands[at - 1]];
      const sign = signs[at - 1];
      return (
        hands.filter((item) => item === hand).length <= each &&
        (hand !== before || hand !== hands[at - 2]) &&
        (sign == null ||
          hand === undefined ||
          before === undefined ||
          signAllows(sign, before, hand, puzzle.rules))
      );
    });
    demand(all.length >= 1 && all.length <= MAX_WAYS, "the line has not one to three completions");
    demand(total === all.length, "the total is not the number of completions");
    demand(sameValue(completions, all), "the completions are not all");
    return emptyCells(line).flatMap((cell): Action[] => {
      const position = cells.findIndex((item) => sameCell(item, cell));
      const given = new Set(all.map((hands) => hands[position]));
      const [hand] = given;
      if (given.size === 1 && hand !== undefined) return [{ kind: "place", cell, hand }];
      return (choices[position] ?? [])
        .filter((item) => !given.has(item))
        .map((item) => ({ kind: "eliminate", cell, hand: item }));
    });
  }

  /** Checks one move of a chain on the board that it starts from. */
  function implied({ round, action, reason }: Implication): void {
    demand(action.kind === "place", "an implication does not place a hand");
    demand(
      ["sign", "last-hand", "last-place"].includes(reason.kind),
      `a what-if chain uses a ${reason.kind}`,
    );
    const { actions, reach } = simple(reason);
    demand(reach <= CHAIN_REACH, "a what-if chain looks through more than one sign");
    demand(
      actions.some((item) => sameValue(item, action)),
      `the ${reason.kind} of round ${round} does not give its action`,
    );
  }

  function whatIf(step: Step, reason: Extract<Reason, { kind: "what-if" }>): Action[] {
    const { cell, assumed, chain, contradiction } = reason;
    demand(heldIn(cell) === null, "the assumed cell is not empty");
    demand(HANDS.includes(assumed), "the assumed hand is not in play");
    const state = grid.map((row) => [...row]);
    const put = (at: Cell, hand: Hand) => {
      const row = state[at.row];
      if (row !== undefined) row[at.col] = hand;
    };
    put(cell, assumed);
    demand(
      chain.every(({ round }, at) => {
        const before = chain[at - 1]?.round ?? 0;
        return round === before + 1 || (round === before && round > 0);
      }),
      "the rounds of the chain do not follow each other",
    );

    let conflicts = new Set<string>();
    /** The deductions of the chain: in every round the implications that have one reason. */
    let deductions = 0;
    for (let round = 1; round <= (chain.at(-1)?.round ?? 0); round++) {
      demand(conflicts.size === 0, "the chain goes on after a conflict");
      const before = reading(
        puzzle,
        state.map((row) => [...row]),
        notes,
      );
      const hands = new Map<string, Action[]>();
      const reasons: Reason[] = [];
      for (const implication of chain.filter((item) => item.round === round)) {
        const { action, reason: why } = implication;
        before.implied(implication);
        if (!sameValue(reasons.at(-1), why)) {
          demand(
            !reasons.some((item) => sameValue(item, why)),
            "the implications of one deduction do not follow each other",
          );
          reasons.push(why);
        }
        const known = hands.get(cellKey(action.cell)) ?? [];
        demand(!known.some((item) => sameValue(item, action)), "an implication is listed twice");
        hands.set(cellKey(action.cell), [...known, action]);
      }
      deductions += reasons.length;
      conflicts = new Set([...hands].filter(([, { length }]) => length > 1).map(([key]) => key));
      for (const [action, clash] of hands.values()) {
        if (action !== undefined && clash === undefined) put(action.cell, action.hand);
      }
    }

    const end = reading(puzzle, state, notes);
    demand(
      conflicts.size === 0 ||
        (conflicts.size === 1 &&
          contradiction.kind === "conflict" &&
          conflicts.has(cellKey(contradiction.cell))),
      "a cell takes two hands and the contradiction does not name it",
    );
    switch (contradiction.kind) {
      case "conflict":
        demand(conflicts.size === 1, "there is no conflict on the cell");
        break;
      case "rule":
        demand(
          violations(puzzle, state).some((item) => sameValue(item, contradiction.violation)),
          "the chain does not break the stated rule",
        );
        break;
      case "no-hand": {
        const { cell: at, excluded } = contradiction;
        demand(
          sameValue(
            excluded.map((item) => [item.cell, item.hand]),
            HANDS.map((hand) => [at, hand]),
          ),
          "not every hand of the cell is excluded",
        );
        demand(
          excluded.every((item) => end.reachOf(item) <= CHAIN_REACH),
          "the contradiction looks through more than one sign",
        );
        break;
      }
      case "no-place": {
        const { line, hand, cells, blocked } = contradiction;
        const held = end.holders(line, hand, cells);
        demand(held < each, "the line needs no more of the hand");
        demand(
          blocked.every((item) => end.reachOf(item) <= CHAIN_REACH),
          "the contradiction looks through more than one sign",
        );
        demand(
          held + end.freeCells(line, hand, blocked).length < each,
          "the line has enough places for the hand",
        );
        break;
      }
    }
    // To see that nothing is left for a cell or a hand counts like a deduction.
    const worked = contradiction.kind === "no-hand" || contradiction.kind === "no-place" ? 1 : 0;
    demand(
      deductions + worked <= SHORT_CHAIN === (step.technique === "what-if-short"),
      "the technique does not go with the length of the chain",
    );
    return [{ kind: "eliminate", cell, hand: assumed }];
  }

  /** Checks a whole step. */
  function check(step: Step): void {
    const { technique, reason, actions } = step;
    demand(Object.hasOwn(TECHNIQUES, technique), `${technique} is not of the three-hand game`);
    const { kind, reach } = TECHNIQUES[technique as Ladder];
    demand(kind === reason.kind, `the technique ${technique} does not give a ${reason.kind}`);
    let expected: Action[];
    if (reason.kind === "what-if") {
      expected = whatIf(step, reason);
    } else {
      const found = simple(reason);
      expected = found.actions;
      demand(
        reach === undefined || reach(found.reach),
        `the exclusions of a ${technique} do not reach as far as it says`,
      );
    }
    demand(expected.length > 0, "nothing follows from the reason");
    demand(
      sameValue(actions, expected),
      `the actions are not what follows: expected ${JSON.stringify(expected)}`,
    );
  }

  return { check, holders, freeCells, implied, reachOf };
}

/** Checks a step of the three-hand game; see `verifyStep`. */
export function verifyThreeHandStep(
  puzzle: Puzzle,
  cells: Grid,
  notes: Board["notes"],
  step: Step,
): void {
  reading(puzzle, cells, notes).check(step);
}

/** Checks one move of a chain of the three-hand game; see `verifyImplication`. */
export function verifyThreeHandImplication(
  puzzle: Puzzle,
  cells: Grid,
  notes: Board["notes"],
  implication: Implication,
): void {
  reading(puzzle, cells, notes).implied(implication);
}
