/*
 * The orders that the engine contract fixes inside a hint step, as a check
 * of a step that the engine gave. The player reads the lists of a step in
 * any order, so nothing else would notice an engine that leaves the order
 * of the contract. In both games
 *
 * - the lists of cells of a reason ascend along their line;
 * - the actions of a step about one line ascend along the line, and a
 *   what-if has one action;
 * - the completions of a line come in the order of their hands, rock first;
 * - a chain is sorted by round, and inside a round by technique in the
 *   order of the ladder; the moves of one deduction stand together and ascend
 *   along its line.
 *
 * In the two-hand game the blocked cells ascend as well, and so do edges by
 * their first end and capped pairs and triples by their first cell. Inside a
 * round, the deductions of one technique come by line, the rows before the
 * columns. Between two of them in one line the contract goes on to the order
 * in which the solver finds them; that part is left to the tests of the Rust
 * side.
 *
 * In the three-hand game
 *
 * - the hands that a cell cannot hold come rock first, those of a line by cell
 *   and then by hand, and those that keep one hand out of a line by cell;
 * - the units of a line ascend, and the state with the number of a hand has
 *   that hand in the first cell of its unit;
 * - the ways to place a hand come in the order of their positions;
 * - the actions of a line fit go by cell and then by hand;
 * - inside a round, a `sign` comes by line and by its place there, a
 *   `last-hand` by cell in row-major order and a `last-place` by line and then
 *   by hand. A deduction that looks through a sign belongs to the technique
 *   that is `linked-`.
 *
 * What a certificate says is left to `verifyStep` of the player.
 */
import type {
  Action,
  Cell,
  Edge,
  Excluded,
  Exclusion,
  Line,
  Puzzle,
  Reason,
  Step,
  Technique,
  ThreeHandReason,
  Unit,
} from "guchopa-player";
import { isDeepStrictEqual } from "node:util";

/** A reason that is no what-if. */
type SimpleReason = Exclude<Reason, { kind: "what-if" }>;

/** A reason about a single line of the two-hand game. The kind `sign` belongs to both games. */
type LineReason = Exclude<SimpleReason, ThreeHandReason>;

/** The position of a cell in a line. */
function positionIn(line: Line, cell: Cell): number {
  return "row" in line ? cell.col : cell.row;
}

/** The line of an edge: the one that holds both of its ends. */
function lineOfEdge(edge: Edge): Line {
  return edge.dir === "right" ? { row: edge.row } : { col: edge.col };
}

/** The line that a reason is about; a sign lies in the line of its edge. */
function lineOf(reason: Exclude<SimpleReason, { kind: "last-hand" }>): Line {
  return reason.kind === "sign" ? lineOfEdge(reason.edge) : reason.line;
}

/** The place of a line among all lines: the rows from the top, then the columns from the left. */
function lineRank(line: Line, size: number): number {
  return "row" in line ? line.row : size + line.col;
}

/** Whether a list of numbers comes before another one, as words do in a dictionary. */
function before(first: readonly number[], second: readonly number[]): boolean {
  for (const [index, number] of first.entries()) {
    const other = second[index] ?? -1;
    if (number !== other) return number < other;
  }
  return false;
}

/** Whether every list of numbers comes before the next one. */
function inOrder(lists: readonly (readonly number[])[]): boolean {
  return lists.every((list, index) => index === 0 || before(lists[index - 1] ?? [], list));
}

function ascending(numbers: readonly number[]): boolean {
  return inOrder(numbers.map((number) => [number]));
}

/** What is out of order in the lists of a reason of the two-hand game. */
function twoHandFlaws(reason: LineReason): string[] {
  const line = lineOf(reason);
  const flaws: string[] = [];
  const cells = (name: string, list: readonly Cell[]) => {
    if (!ascending(list.map((cell) => positionIn(line, cell)))) {
      flaws.push(`the ${name} of a ${reason.kind} do not ascend along the line`);
    }
  };
  const edges = (name: string, list: readonly Edge[]) => {
    cells(name, list);
  };
  switch (reason.kind) {
    case "pair":
    case "sandwich":
    case "quota-full":
    case "equal-pair-quota":
      cells("cells", reason.cells);
      break;
    case "sign":
    case "equal-pair-capped":
      break;
    case "cross-pair-count":
      edges("pairs", reason.pairs);
      cells("cells", reason.cells);
      break;
    case "last-one":
      cells("cells", reason.cells);
      cells("free cells", reason.free);
      cells(
        "blocked cells",
        reason.blocked.map(({ cell }) => cell),
      );
      for (const { witness } of reason.blocked) {
        if (witness.kind === "triple") cells("cells of a witness", witness.cells);
      }
      break;
    case "last-pair":
      cells("cells", reason.cells);
      if (reason.witness.kind === "triple") cells("cells of a witness", reason.witness.cells);
      break;
    case "group-count":
      cells("cells", reason.cells);
      edges("pairs", reason.pairs);
      cells(
        "capped pairs",
        reason.capped.map((pair) => pair.cells[0]),
      );
      for (const pair of reason.capped) cells("cells of a capped pair", pair.cells);
      cells(
        "triples",
        reason.triples.map((triple) => triple[0]),
      );
      for (const triple of reason.triples) cells("cells of a triple", triple);
      break;
    case "balanced-block":
      edges("blocks", reason.blocks);
      edges("pairs", reason.pairs);
      cells("cells", reason.cells);
      break;
    case "line-enumeration":
      if (!inOrder(reason.completions)) {
        flaws.push("the completions are not in the order of their hands");
      }
      break;
  }
  return flaws;
}

/** What is out of order in the lists of an exclusion and of the one that it rests on. */
function exclusionFlaws(why: Exclusion): string[] {
  const cells = (line: Line, list: readonly Cell[]) =>
    ascending(list.map((cell) => positionIn(line, cell)))
      ? []
      : [`the cells of a ${why.kind} do not ascend along the line`];
  switch (why.kind) {
    case "noted":
    case "differ":
    case "pair-capped":
      return [];
    case "quota":
    case "pair-quota":
      return cells(why.line, why.cells);
    case "triple":
      // The two cells share a row or a column.
      return cells(
        why.cells[0].row === why.cells[1].row
          ? { row: why.cells[0].row }
          : { col: why.cells[0].col },
        why.cells,
      );
    case "linked":
      return exclusionFlaws(why.why);
  }
}

/** What is out of order in a list of the hands that one cell cannot hold: rock, paper, scissors. */
function handFlaws(what: string, excluded: readonly Excluded[]): string[] {
  return [
    ...(ascending(excluded.map(({ hand }) => hand))
      ? []
      : [`the hands of a ${what} are not in their order`]),
    ...excluded.flatMap(({ why }) => exclusionFlaws(why)),
  ];
}

/** What is out of order in a list of cells of a line that cannot hold one hand. */
function blockedFlaws(what: string, line: Line, blocked: readonly Excluded[]): string[] {
  return [
    ...(ascending(blocked.map(({ cell }) => positionIn(line, cell)))
      ? []
      : [`the blocked cells of a ${what} do not ascend along the line`]),
    ...blocked.flatMap(({ why }) => exclusionFlaws(why)),
  ];
}

/** What is out of order in the units of a line. */
function unitFlaws(what: string, line: Line, units: readonly Unit[]): string[] {
  const flaws: string[] = [];
  if (!ascending(units.flatMap(({ cells }) => cells.map((cell) => positionIn(line, cell))))) {
    flaws.push(`the units of a ${what} do not ascend along the line`);
  }
  for (const { states } of units) {
    if (!states.every(({ hands }, index) => hands[0] === index)) {
      flaws.push(`the states of a unit of a ${what} are not in the order of their hands`);
    }
    for (const state of states) {
      if (state.status === "dead") flaws.push(...exclusionFlaws(state.dead.why));
    }
  }
  return flaws;
}

/** What is out of order in the lists of a reason of the three-hand game. */
function threeHandFlaws(reason: ThreeHandReason): string[] {
  const { kind } = reason;
  if (kind === "last-hand") return handFlaws(kind, reason.excluded);
  const { line } = reason;
  const along = (cells: readonly Cell[]) => cells.map((cell) => positionIn(line, cell));
  const flaws: string[] = [];
  if (kind !== "line-fit" && !ascending(along(reason.cells))) {
    flaws.push(`the cells of a ${kind} do not ascend along the line`);
  }
  switch (kind) {
    case "last-place":
      flaws.push(...blockedFlaws(kind, line, reason.blocked));
      break;
    case "line-count":
      flaws.push(...unitFlaws(kind, line, reason.units));
      break;
    case "hand-fit":
      flaws.push(...unitFlaws(kind, line, reason.units));
      if (!reason.fits.every((fit) => ascending(along(fit))) || !inOrder(reason.fits.map(along))) {
        flaws.push("the fits are not in the order of their positions");
      }
      break;
    case "line-fit":
      if (!inOrder(reason.completions)) {
        flaws.push("the completions are not in the order of their hands");
      }
      if (!inOrder(reason.excluded.map(({ cell, hand }) => [positionIn(line, cell), hand]))) {
        flaws.push("the excluded hands of a line-fit do not go by cell and by hand");
      }
      flaws.push(...reason.excluded.flatMap(({ why }) => exclusionFlaws(why)));
      break;
  }
  return flaws;
}

/** Whether a reason is one that only the three-hand game has. */
function isOfThreeHands(reason: SimpleReason): reason is ThreeHandReason {
  switch (reason.kind) {
    case "last-hand":
    case "last-place":
    case "line-count":
    case "hand-fit":
    case "line-fit":
      return true;
    default:
      return false;
  }
}

/** What is out of order in the lists of a reason that is no what-if. */
function reasonFlaws(reason: SimpleReason): string[] {
  return isOfThreeHands(reason) ? threeHandFlaws(reason) : twoHandFlaws(reason);
}

/**
 * Whether the actions of a reason come in their order. A `last-hand` has one,
 * a `line-fit` can take several hands out of one cell, and every other reason
 * says one thing of each of its cells.
 */
function actionsInOrder(reason: SimpleReason, actions: readonly Action[]): boolean {
  if (reason.kind === "last-hand") return actions.length === 1;
  const line = lineOf(reason);
  return inOrder(
    actions.map(({ cell, hand }) =>
      reason.kind === "line-fit" ? [positionIn(line, cell), hand] : [positionIn(line, cell)],
    ),
  );
}

/** Whether an exclusion looks through a sign. */
function looksThroughASign({ why }: Excluded): boolean {
  return ["pair-quota", "pair-capped", "linked"].includes(why.kind);
}

/**
 * The technique of a deduction inside a chain. It has the name of its reason,
 * except in the three-hand game where one of its exclusions looks through a
 * sign: further than one sign none of a chain does.
 */
function techniqueOf(reason: SimpleReason): Technique {
  switch (reason.kind) {
    case "last-hand":
      return reason.excluded.some(looksThroughASign) ? "linked-last-hand" : "last-hand";
    case "last-place":
      return reason.blocked.some(looksThroughASign) ? "linked-last-place" : "last-place";
    default:
      return reason.kind;
  }
}

/**
 * The place of a deduction among those of its technique in a round, as far as
 * the contract tells it by itself.
 */
function placeOf(reason: SimpleReason, size: number, hands: 2 | 3): number[] {
  if (reason.kind === "last-hand") return [reason.cell.row * size + reason.cell.col];
  const line = lineRank(lineOf(reason), size);
  if (hands === 2) return [line];
  switch (reason.kind) {
    case "sign":
      return [line, positionIn(lineOf(reason), reason.edge)];
    case "last-place":
      return [line, reason.hand];
    default:
      return [line];
  }
}

/** What is out of order in how a what-if ends. */
function contradictionFlaws({ contradiction }: Extract<Reason, { kind: "what-if" }>): string[] {
  switch (contradiction.kind) {
    case "conflict":
    case "rule":
      return [];
    case "no-hand":
      return handFlaws(contradiction.kind, contradiction.excluded);
    case "no-place": {
      const { kind, line, cells, blocked } = contradiction;
      return [
        ...(ascending(cells.map((cell) => positionIn(line, cell)))
          ? []
          : [`the cells of a ${kind} do not ascend along the line`]),
        ...blockedFlaws(kind, line, blocked),
      ];
    }
  }
}

/**
 * Everything in a step that is not in the order of the engine contract;
 * nothing for a step that keeps it. `puzzle` tells the game and the size of
 * the board, and `ladder` is the list of the techniques of the game, cheapest
 * first.
 */
export function orderFlaws(
  step: Step,
  { rules: { hands }, size }: Pick<Puzzle, "rules" | "size">,
  ladder: readonly Technique[],
): string[] {
  const { reason } = step;
  if (reason.kind !== "what-if") {
    const flaws = reasonFlaws(reason);
    if (!actionsInOrder(reason, step.actions)) {
      flaws.push(`the actions of a ${reason.kind} are not in the order of its cells`);
    }
    return flaws;
  }

  const flaws = contradictionFlaws(reason);
  if (step.actions.length !== 1) flaws.push("a what-if does not have one action");
  /** The deduction before the current move, with its rank and the moves that it has given so far. */
  let last: { rank: number[]; reason?: SimpleReason; actions: Action[] } = {
    rank: [],
    actions: [],
  };
  for (const { round, action, reason: why } of reason.chain) {
    if (why.kind === "what-if") {
      flaws.push("a chain holds a what-if");
      continue;
    }
    flaws.push(...reasonFlaws(why));
    const technique = techniqueOf(why);
    const rung = ladder.indexOf(technique);
    if (rung === -1) flaws.push(`the ladder has no technique ${technique}`);
    const rank = [round, rung, ...placeOf(why, size, hands)];
    // Moves with one reason are the moves of one deduction. With two hands,
    // two deductions can have the same place as far as this check knows it.
    const same = isDeepStrictEqual(rank, last.rank);
    const together = same && isDeepStrictEqual(why, last.reason);
    const actions = together ? [...last.actions, action] : [action];
    const keeps = together
      ? actionsInOrder(why, actions)
      : before(last.rank, rank) || last.reason === undefined || (same && hands === 2);
    if (!keeps) {
      flaws.push(
        `round ${round} of the chain is not in the order of the solver at its ${technique}`,
      );
    }
    last = { rank, reason: why, actions };
  }
  return flaws;
}
