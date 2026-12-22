/*
 * The orders that the engine contract fixes inside a hint step, as a check
 * of a step that the engine gave. The player reads the lists of a step in
 * any order, so nothing else would notice an engine that leaves the order
 * of the contract:
 *
 * - the cells of a reason and its blocked cells ascend along their line,
 *   and so do its edges by their first end and its capped pairs and
 *   triples by their first cell;
 * - the actions of a step about one line ascend along the line, and a
 *   what-if has one action;
 * - the completions of a line come in the order of their hands, rock first;
 * - a chain is sorted by round, and inside a round by technique in the
 *   order of the ladder and then by line, the rows before the columns; the
 *   moves of one instance of a technique ascend along its line.
 *
 * Between two instances of one technique in one line the contract goes on
 * to the order in which the solver finds them; that part is left to the
 * tests of the Rust side.
 *
 * The check covers the two-hand game, the only one that the engine gives
 * hints for; it refuses a reason of the three-hand game.
 */
import type {
  Action,
  Cell,
  Edge,
  Line,
  Reason,
  Step,
  Technique,
  ThreeHandReason,
} from "guchopa-player";
import { isDeepStrictEqual } from "node:util";

/** A reason about a single line of the two-hand game. */
type LineReason = Exclude<Reason, { kind: "what-if" } | ThreeHandReason>;

/** The reason as one about a single line of the two-hand game; throws for one of the three-hand game. */
function ofTwoHands(reason: Exclude<Reason, { kind: "what-if" }>): LineReason {
  switch (reason.kind) {
    case "last-hand":
    case "last-place":
    case "line-count":
    case "hand-fit":
    case "line-fit":
      throw new Error(`the order of a ${reason.kind} is not checked`);
    default:
      return reason;
  }
}

/** The position of a cell in a line. */
function positionIn(line: Line, cell: Cell): number {
  return "row" in line ? cell.col : cell.row;
}

/** The line that a reason of a single line is about; a sign lies in the line of its edge. */
function lineOf(reason: LineReason): Line {
  if (reason.kind !== "sign") return reason.line;
  return reason.edge.dir === "right" ? { row: reason.edge.row } : { col: reason.edge.col };
}

/** The place of a line among all lines: the rows from the top, then the columns from the left. */
function lineRank(line: Line, size: number): number {
  return "row" in line ? line.row : size + line.col;
}

function ascending(numbers: readonly number[]): boolean {
  return numbers.every((number, index) => index === 0 || (numbers[index - 1] ?? number) < number);
}

/** Whether a list of hands comes before another one, rock before paper. */
function before(first: readonly number[], second: readonly number[]): boolean {
  for (const [index, hand] of first.entries()) {
    const other = second[index] ?? -1;
    if (hand !== other) return hand < other;
  }
  return false;
}

/** What is out of order in the lists of a reason of a single line. */
function reasonFlaws(reason: LineReason): string[] {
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
      if (
        !reason.completions.every(
          (hands, index) => index === 0 || before(reason.completions[index - 1] ?? [], hands),
        )
      ) {
        flaws.push("the completions are not in the order of their hands");
      }
      break;
  }
  return flaws;
}

function actionsAscend(line: Line, actions: readonly Action[]): boolean {
  return ascending(actions.map((action) => positionIn(line, action.cell)));
}

/**
 * Everything in a step that is not in the order of the engine contract;
 * nothing for a step that keeps it. `ladder` is the list of techniques of
 * the engine, cheapest first, and `size` the side of the board.
 */
export function orderFlaws(step: Step, ladder: readonly Technique[], size: number): string[] {
  if (step.reason.kind !== "what-if") {
    const reason = ofTwoHands(step.reason);
    const flaws = reasonFlaws(reason);
    if (!actionsAscend(lineOf(reason), step.actions)) {
      flaws.push(`the actions of a ${reason.kind} do not ascend along the line`);
    }
    return flaws;
  }

  const flaws: string[] = [];
  if (step.actions.length !== 1) flaws.push("a what-if does not have one action");
  /** The implication before the current one, with its round, its technique and its line. */
  let last: { rank: [number, number, number]; reason?: Reason; action?: Action } = {
    rank: [0, 0, 0],
  };
  for (const { round, action, reason } of step.reason.chain) {
    if (reason.kind === "what-if") {
      flaws.push("a chain holds a what-if");
      continue;
    }
    const why = ofTwoHands(reason);
    flaws.push(...reasonFlaws(why));
    // Inside a chain the kind of a reason is the name of its technique.
    const line = lineOf(why);
    const rank: [number, number, number] = [round, ladder.indexOf(why.kind), lineRank(line, size)];
    if (rank[1] === -1) flaws.push(`the ladder has no technique ${why.kind}`);
    const moved = rank.findIndex((part, index) => part !== last.rank[index]);
    // Two moves with one reason are the moves of one instance of a technique.
    const together = moved === -1 && isDeepStrictEqual(why, last.reason);
    if (
      (moved !== -1 && (rank[moved] ?? 0) < (last.rank[moved] ?? 0)) ||
      (together && last.action !== undefined && !actionsAscend(line, [last.action, action]))
    ) {
      flaws.push(
        `round ${round} of the chain is not in the order of the solver at its ${why.kind}`,
      );
    }
    last = { rank, reason: why, action };
  }
  return flaws;
}
