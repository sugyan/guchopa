import type { BoardHighlight } from "../components/Board.js";
import type {
  Action,
  Blocked,
  Cell,
  Contradiction,
  Edge,
  Hand,
  Line,
  Puzzle,
  Reason,
  Rules,
  Step,
  Technique,
  ThreeHandReason,
  TwoHandTechnique,
} from "../engine/types.js";
import { deductionsOf } from "../engine/deductions.js";
import type { CellPair, HandCount, HintFlaw, HintPlacement, Messages } from "../messages.js";
import { cellKey, edgeEnds, edgeKey, handAt, lineCells, type Grid } from "../state/geometry.js";
import { quota, violationMarks, type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";

/**
 * What a frame is for. Every hint starts with a `nudge`. A simple step then
 * has one `explanation`, or several where its argument has stages, as that
 * of a `last-pair` and of a `group-count` has; a what-if goes on with its
 * `assumption`, an `implication` for every deduction of its chain, the
 * `contradiction` and the `conclusion`.
 * `stuck` is the single frame of a board without a hint.
 */
export type HintFrameKind =
  "nudge" | "explanation" | "assumption" | "implication" | "contradiction" | "conclusion" | "stuck";

/** One way to fill a line, for a frame that lists them. */
export interface HintCompletion {
  /** The hands of the line, from the left or from the top. */
  hands: Hand[];
  /** The accessible name of the row of hands. */
  label: string;
}

/** A piece of the text of a frame, in reading order. */
export type HintPiece =
  /** A paragraph. */
  | { kind: "text"; text: string }
  /** What the frame arrives at; shown with emphasis. */
  | { kind: "conclusion"; text: string }
  /** Short items that belong together, such as the cells that are ruled out. */
  | { kind: "list"; items: string[] }
  /**
   * Every way to fill a line, as rows of hands. `placed` are the positions
   * that the board fills already and `agreeing` the empty positions that
   * hold the same hand in every row.
   */
  | { kind: "completions"; rows: HintCompletion[]; placed: number[]; agreeing: number[] };

/** One stage of a hint: what the panel says and what the board shows with it. */
export interface HintFrame {
  kind: HintFrameKind;
  /** The caption of the frame. */
  title: string;
  pieces: HintPiece[];
  highlight: BoardHighlight;
  /**
   * Cells and signs to show as breaking a rule: the contradiction of a
   * what-if, or what a filling breaks that a frame tries out.
   */
  marks?: ViolationMarks;
}

/** What `hintFrames` needs besides the step. */
export interface HintContext {
  puzzle: Puzzle;
  /** The board the hint was computed on. */
  cells: Grid;
  /** Names the hands. */
  symbols: SymbolSet;
  messages: Messages;
}

type ReasonOf<Kind extends Reason["kind"]> = Extract<Reason, { kind: Kind }>;

/** One frame of the explanation of a simple step, without what all of them share. */
interface Stage {
  pieces: HintPiece[];
  highlight: Omit<BoardHighlight, "lines">;
  marks?: ViolationMarks;
}

/**
 * A reason of a what-if chain or of a simple step of the two-hand game: every
 * kind of that game but the what-if itself.
 */
type SimpleReason = Exclude<Reason, { kind: "what-if" } | ThreeHandReason>;

function unsupported(what: string): never {
  throw new Error(`guchopa: hints do not cover ${what}`);
}

/** The reason as one that has frames, which those of the three-hand game do not have. */
function covered(reason: Exclude<Reason, { kind: "what-if" }>): SimpleReason {
  switch (reason.kind) {
    case "last-hand":
    case "last-place":
    case "line-count":
    case "hand-fit":
    case "line-fit":
      return unsupported(`the reason ${reason.kind}`);
    default:
      return reason;
  }
}

function other(hand: Hand): Hand {
  return hand === 0 ? 1 : 0;
}

function lineOfEdge(edge: Edge): Line {
  return edge.dir === "right" ? { row: edge.row } : { col: edge.col };
}

function pairOf(edge: Edge): CellPair {
  return edgeEnds(edge);
}

/** The position of a cell in its line. */
function positionIn(line: Line, cell: Cell): number {
  return "row" in line ? cell.col : cell.row;
}

/** Where the first of some cells of a line lies in it. */
function startIn(line: Line, cells: readonly Cell[]): number {
  return Math.min(...cells.map((cell) => positionIn(line, cell)));
}

/**
 * Cells or edges of a line in the order of the line. An engine gives them
 * in this order already; the texts name cells from the left or from the
 * top and do not rely on it.
 */
function inOrder<T extends Cell>(line: Line, items: readonly T[]): T[] {
  return [...items].sort((a, b) => positionIn(line, a) - positionIn(line, b));
}

/** A list without the entries that repeat an earlier one. */
function distinct<T>(items: readonly T[], key: (item: T) => string): T[] {
  const seen = new Set<string>();
  return items.filter((item) => {
    const known = seen.has(key(item));
    seen.add(key(item));
    return !known;
  });
}

/**
 * A highlight in which no list names a cell, a sign, a line, a group or a
 * hand in a cell twice: two witnesses of a reason can share a sign, and
 * each of them brings it along.
 */
function withoutRepeats(highlight: BoardHighlight): BoardHighlight {
  const { lines, cells, edges, groups, targets, ghosts, ...rest } = highlight;
  return {
    ...(lines ? { lines: distinct(lines, (line) => JSON.stringify(line)) } : {}),
    ...(cells ? { cells: distinct(cells, cellKey) } : {}),
    ...(edges ? { edges: distinct(edges, edgeKey) } : {}),
    ...(groups ? { groups: distinct(groups, (group) => group.map(cellKey).join(" ")) } : {}),
    ...(targets ? { targets: distinct(targets, cellKey) } : {}),
    ...(ghosts ? { ghosts: distinct(ghosts, (ghost) => JSON.stringify(ghost)) } : {}),
    ...rest,
  };
}

/**
 * The groups of a `group-count` by their kind, each as its two or three
 * empty cells in the order of the line, and the groups of a kind in that
 * order as well.
 */
function groupsOf(
  reason: ReasonOf<"group-count">,
): Record<"pairs" | "capped" | "triples", Cell[][]> {
  const { line } = reason;
  const sorted = (groups: readonly (readonly Cell[])[]) =>
    groups.map((cells) => inOrder(line, cells)).sort((a, b) => startIn(line, a) - startIn(line, b));
  return {
    pairs: sorted(reason.pairs.map(edgeEnds)),
    capped: sorted(reason.capped.map(({ cells }) => cells)),
    triples: sorted(reason.triples),
  };
}

/** All groups of a `group-count`, whatever their kind, in the order of the line. */
function allGroups(reason: ReasonOf<"group-count">): Cell[][] {
  const { pairs, capped, triples } = groupsOf(reason);
  return [...pairs, ...capped, ...triples].sort(
    (a, b) => startIn(reason.line, a) - startIn(reason.line, b),
  );
}

/** The four cells of a block, in line order: an empty = pair with the cell on either side of it. */
function blockOf({ row, col, dir }: Edge): Cell[] {
  return [-1, 0, 1, 2].map((step) =>
    dir === "right" ? { row, col: col + step } : { row: row + step, col },
  );
}

/** What a frame marks of groups of cells: the outline of each, its cells and those that count besides. */
function withGroups(
  line: Line,
  counted: readonly Cell[],
  groups: readonly (readonly Cell[])[],
): Pick<BoardHighlight, "cells" | "groups"> {
  const sorted = [...groups].sort((a, b) => startIn(line, a) - startIn(line, b));
  return { cells: [...counted, ...sorted.flat()], groups: sorted.map((cells) => [...cells]) };
}

/** The line a reason is about. A sign lies in the row or column of its edge. */
function lineOf(reason: SimpleReason): Line {
  return reason.kind === "sign" ? lineOfEdge(reason.edge) : reason.line;
}

/**
 * The blocked cells of a `last-one` that the frame of `actions` lists with
 * what stops the hand there. A step that places the hand itself rests on
 * every blocked cell, and so does a line in which the hand fits nowhere;
 * a step that only fills blocked cells rests on those cells alone.
 */
function shownBlocked(reason: ReasonOf<"last-one">, actions: readonly Action[]): Blocked[] {
  const targets = new Set(actions.map((action) => cellKey(action.cell)));
  const all = reason.free.length === 0 || reason.free.some((cell) => targets.has(cellKey(cell)));
  return [...reason.blocked]
    .sort((a, b) => positionIn(reason.line, a.cell) - positionIn(reason.line, b.cell))
    .filter(({ cell }) => all || targets.has(cellKey(cell)));
}

/**
 * The placement in an = pair that follows from a reason but is not among
 * `actions`, which fill the other cell of the pair. The argument is about
 * both cells, while a move of a what-if fills only those that its chain
 * needs. `null` where both are filled and for a reason that is not about an
 * empty = pair.
 */
function leftOut(reason: SimpleReason, actions: readonly Action[]): Action | null {
  switch (reason.kind) {
    case "equal-pair-capped":
    case "equal-pair-quota":
    case "last-pair": {
      const filled = new Set(actions.map((action) => cellKey(action.cell)));
      const cell = edgeEnds(reason.edge).find((end) => !filled.has(cellKey(end)));
      return cell === undefined ? null : { kind: "place", cell, hand: other(reason.hand) };
    }
    default:
      return null;
  }
}

/**
 * What the explanation of a reason speaks of, for the step that fills the
 * cells of `actions`: the filled cells, the signs and the groups of empty
 * cells. An = pair of which the step fills only one cell is such a group,
 * so that the other cell is seen to belong to the argument.
 */
function premise(
  reason: SimpleReason,
  actions: readonly Action[],
): Pick<BoardHighlight, "cells" | "edges" | "groups"> {
  const named = namedBy(reason, actions);
  if (leftOut(reason, actions) === null || !("edge" in reason)) return named;
  return { ...named, groups: [[...edgeEnds(reason.edge)]] };
}

/** The part of `premise` that the fields of a reason name. */
function namedBy(
  reason: SimpleReason,
  actions: readonly Action[],
): Pick<BoardHighlight, "cells" | "edges" | "groups"> {
  switch (reason.kind) {
    case "pair":
    case "sandwich":
    case "quota-full":
      return { cells: reason.cells };
    case "sign":
      return { cells: [reason.from], edges: [reason.edge] };
    case "equal-pair-capped":
      return { cells: [reason.cap], edges: [reason.edge] };
    case "equal-pair-quota":
      return { cells: reason.cells, edges: [reason.edge] };
    // The cells that hold the hand, and every pair or block with its sign.
    case "cross-pair-count":
      return {
        ...withGroups(reason.line, reason.cells, reason.pairs.map(edgeEnds)),
        edges: reason.pairs,
      };
    case "balanced-block":
      return {
        ...withGroups(reason.line, reason.cells, [
          ...reason.blocks.map(blockOf),
          ...reason.pairs.map(edgeEnds),
        ]),
        edges: [...reason.blocks, ...reason.pairs],
      };
    case "last-one":
      return {
        cells: reason.cells,
        edges: shownBlocked(reason, actions).flatMap(({ witness }) =>
          witness.kind === "sign" ? [witness.edge] : [],
        ),
      };
    // The cells that hold the hand, the = pair and what the tried filling breaks.
    case "last-pair": {
      const { witness } = reason;
      return {
        cells: distinct(
          [...reason.cells, ...(witness.kind === "triple" ? witness.cells : [])],
          cellKey,
        ),
        edges: distinct([reason.edge, ...(witness.kind === "sign" ? [witness.edge] : [])], edgeKey),
      };
    }
    // The cells that hold the hand, and every group with its sign or its cap.
    case "group-count": {
      const groups = allGroups(reason);
      return {
        cells: distinct(
          [...reason.cells, ...groups.flat(), ...reason.capped.map(({ cap }) => cap)],
          cellKey,
        ),
        edges: distinct(reason.pairs, edgeKey),
        groups,
      };
    }
    // What limits the completions depends on the board: see `openSigns`.
    case "line-enumeration":
      return {};
  }
}

/**
 * Whether a reason reads wrongly on a board that holds `action` in its
 * line although the reason was found without it. That is so when the hand
 * lies in a cell that the reason calls empty, or when it is one more of the
 * hand that the reason counts. A reason about filled cells and the cells
 * that it fills itself reads the same with any other hand in the line, and
 * so does a `last-pair` with the other hand in a cell outside its pair:
 * its trial puts that hand there as well.
 */
function disturbs(reason: SimpleReason, action: Action): boolean {
  const key = cellKey(action.cell);
  const onEdge = (edge: Edge) => edgeEnds(edge).some((cell) => cellKey(cell) === key);
  switch (reason.kind) {
    case "pair":
    case "sandwich":
    case "sign":
      return false;
    case "quota-full":
      return action.hand === reason.hand;
    case "equal-pair-capped":
      return onEdge(reason.edge);
    case "equal-pair-quota":
    case "last-pair":
      return action.hand === reason.hand || onEdge(reason.edge);
    case "cross-pair-count":
      return action.hand === reason.hand || reason.pairs.some(onEdge);
    // These speak about every empty cell of the line.
    case "last-one":
    case "group-count":
    case "balanced-block":
    case "line-enumeration":
      return true;
  }
}

/** A copy of a board with the hands of some placements on it. */
function withHands(board: Grid, actions: readonly Action[]): (Hand | null)[][] {
  const copy = board.map((row) => [...row]);
  for (const { cell, hand } of actions) {
    const row = copy[cell.row];
    if (row !== undefined && cell.col in row) row[cell.col] = hand;
  }
  return copy;
}

/** The builders of the frames of one hint. */
function frameBuilders({ puzzle, cells: boardCells, symbols, messages }: HintContext) {
  const { hints } = messages;

  function name(hand: Hand): string {
    return symbols.hands[hand].label;
  }

  /** What the messages call a technique, and what they say about it. */
  function described(technique: Technique): { name: string; description: string } {
    return technique in hints.technique
      ? hints.technique[technique as TwoHandTechnique]
      : unsupported(`the technique ${technique}`);
  }

  /** The sign on an edge, which a two-hand hint can only meet as `same` or `differ`. */
  function signOn(edge: Edge): "same" | "differ" {
    const signs = edge.dir === "right" ? puzzle.signs.right : puzzle.signs.down;
    const sign = signs[edge.row]?.[edge.col];
    return sign === "same" || sign === "differ" ? sign : unsupported("an edge without = or x");
  }

  /** The signs of a line that still say something about an empty cell of `board`, in line order. */
  function openSigns(line: Line, board: Grid): Edge[] {
    const dir = "row" in line ? "right" : "down";
    const signs = puzzle.signs[dir];
    return lineCells(line, puzzle.size)
      .map((cell): Edge => ({ ...cell, dir }))
      .filter(
        (edge) =>
          signs[edge.row]?.[edge.col] != null &&
          edgeEnds(edge).some((cell) => handAt(board, cell) === null),
      );
  }

  function handCount(line: Line, hand: Hand, count: number): HandCount {
    return {
      line,
      hand: name(hand),
      count,
      quota: quota(puzzle.rules, puzzle.size),
    };
  }

  /**
   * The placements among the actions, grouped by hand. The cells of a group
   * and the groups themselves come in the order of the line.
   */
  function placements(line: Line, actions: readonly Action[]): HintPlacement[] {
    const groups = new Map<Hand, Cell[]>();
    for (const action of actions) {
      if (action.kind !== "place") unsupported("eliminations");
      groups.set(action.hand, [...(groups.get(action.hand) ?? []), action.cell]);
    }
    const first = ({ cells }: HintPlacement) =>
      Math.min(...cells.map((cell) => positionIn(line, cell)));
    return [...groups]
      .map(([hand, cells]) => ({ hand: name(hand), cells: inOrder(line, cells) }))
      .sort((a, b) => first(a) - first(b));
  }

  /** What the completion that a `last-pair` tries out breaks, for the text and for the board. */
  function flawOf({ line, witness }: ReasonOf<"last-pair">): {
    flaw: HintFlaw;
    marks: ViolationMarks;
  } {
    if (witness.kind === "triple") {
      const cells = inOrder(line, witness.cells);
      return {
        flaw: { kind: "triple", cells, hand: name(witness.hand) },
        marks: { cells, edges: [] },
      };
    }
    const pair = pairOf(witness.edge);
    return {
      flaw: { kind: "sign", sign: signOn(witness.edge), pair },
      marks: { cells: [...pair], edges: [witness.edge] },
    };
  }

  /**
   * The filling that a `last-pair` tries out on `board`: the hand in both
   * cells of its = pair and the other hand in every other empty cell of the
   * line. `rest` counts those other cells.
   */
  function trialOf(reason: ReasonOf<"last-pair">, board: Grid): { fill: Action[]; rest: number } {
    const pair = new Set(edgeEnds(reason.edge).map(cellKey));
    const fill = lineCells(reason.line, puzzle.size)
      .filter((cell) => handAt(board, cell) === null)
      .map((cell): Action => ({
        kind: "place",
        cell,
        hand: pair.has(cellKey(cell)) ? reason.hand : other(reason.hand),
      }));
    return { fill, rest: fill.filter(({ cell }) => !pair.has(cellKey(cell))).length };
  }

  /** The three sentences of a `last-pair` on `board`: what the line needs, the trial and what it leaves. */
  function lastPairTexts(reason: ReasonOf<"last-pair">, board: Grid) {
    const { line } = reason;
    const hand = name(reason.hand);
    const pair = pairOf(reason.edge);
    return {
      need: hints.lastPair({ ...handCount(line, reason.hand, reason.cells.length), pair }),
      trial: hints.lastPairTrial({
        line,
        hand,
        other: name(other(reason.hand)),
        rest: trialOf(reason, board).rest,
        flaw: flawOf(reason).flaw,
      }),
      refuted: hints.lastPairRefuted({ line, pair, hand }),
    };
  }

  /**
   * The sentences of a `group-count`: one for every kind of group that the
   * line has, the x pairs first, then the pairs next to a cell with the
   * other hand, then the triples; and the count.
   */
  function groupCountTexts(reason: ReasonOf<"group-count">) {
    const { line } = reason;
    const parts = { line, hand: name(reason.hand), other: name(other(reason.hand)) };
    const capped = reason.capped
      .map(({ cells, cap }) => {
        const [first, second] = inOrder(line, cells);
        if (first === undefined || second === undefined) return unsupported("a pair of one cell");
        return { cells: [first, second] as const, cap };
      })
      .sort((a, b) => startIn(line, a.cells) - startIn(line, b.cells));
    const { triples } = groupsOf(reason);
    return {
      pairs:
        reason.pairs.length > 0
          ? hints.crossPairs({ ...parts, pairs: inOrder(line, reason.pairs).map(pairOf) })
          : null,
      capped: capped.length > 0 ? hints.cappedPairs({ ...parts, pairs: capped }) : null,
      triples: triples.length > 0 ? hints.emptyTriples({ ...parts, triples }) : null,
      count: hints.groupCount({
        ...handCount(line, reason.hand, reason.cells.length),
        groups: allGroups(reason),
      }),
    };
  }

  /**
   * The text of a reason, as far as it explains the given actions. `board`
   * is the board that the reason is read on.
   */
  function explain(reason: SimpleReason, actions: readonly Action[], board: Grid): HintPiece[] {
    const line = lineOf(reason);
    const conclusion: HintPiece = {
      kind: "conclusion",
      text: hints.conclusion({ line, placements: placements(line, actions) }),
    };
    const text = (...texts: string[]): HintPiece[] => [
      ...texts.map((item): HintPiece => ({ kind: "text", text: item })),
      conclusion,
    ];

    switch (reason.kind) {
      case "pair": {
        const [first, second] = inOrder(line, reason.cells);
        if (first === undefined || second === undefined) return unsupported("a pair of one cell");
        return text(hints.pair({ line, cells: [first, second], hand: name(reason.hand) }));
      }
      case "sandwich": {
        // The cell between the two, whichever of them comes first.
        const [first, second] = reason.cells;
        const middle = { row: (first.row + second.row) / 2, col: (first.col + second.col) / 2 };
        return text(hints.sandwich({ line, middle, hand: name(reason.hand) }));
      }
      case "sign":
        if (reason.sign !== "same" && reason.sign !== "differ") unsupported("win signs");
        return text(
          hints.sign({
            line,
            sign: reason.sign,
            cells: pairOf(reason.edge),
            from: reason.from,
            hand: name(reason.hand),
          }),
        );
      case "quota-full":
        return text(hints.quotaFull(handCount(line, reason.hand, reason.cells.length)));
      case "equal-pair-capped":
        return text(
          hints.equalPairCapped({
            line,
            pair: pairOf(reason.edge),
            cap: reason.cap,
            hand: name(reason.hand),
          }),
        );
      case "equal-pair-quota":
        return text(
          hints.equalPairQuota({
            ...handCount(line, reason.hand, reason.cells.length),
            pair: pairOf(reason.edge),
          }),
        );
      case "cross-pair-count":
        return text(
          hints.crossPairs({
            line,
            pairs: inOrder(line, reason.pairs).map(pairOf),
            hand: name(reason.hand),
          }),
          hints.usedUp(handCount(line, reason.hand, reason.cells.length)),
        );
      case "balanced-block": {
        const hand = name(reason.hand);
        const blocks = inOrder(line, reason.blocks).map(blockOf);
        return text(
          hints.blocks({ line, blocks, hand }),
          ...(reason.pairs.length > 0
            ? [hints.crossPairs({ line, pairs: inOrder(line, reason.pairs).map(pairOf), hand })]
            : []),
          hints.usedUp(handCount(line, reason.hand, reason.cells.length)),
        );
      }
      case "last-one":
        return explainLastOne(reason, actions, conclusion);
      // In one frame, a move of a what-if: the trial is told and not shown.
      case "last-pair": {
        const { need, trial } = lastPairTexts(reason, board);
        return text(need, trial);
      }
      case "group-count": {
        const { pairs, capped, triples, count } = groupCountTexts(reason);
        return text(
          ...[pairs, capped, triples].flatMap((item) => (item === null ? [] : [item])),
          count,
        );
      }
      case "line-enumeration": {
        const targets = new Set(actions.map((action) => cellKey(action.cell)));
        const at = lineCells(line, puzzle.size);
        const positions = (wanted: (cell: Cell) => boolean) =>
          at.flatMap((cell, position) => (wanted(cell) ? [position] : []));
        const needs = ([0, 1] as const)
          .map((hand) => ({
            hand: name(hand),
            count:
              quota(puzzle.rules, puzzle.size) -
              at.filter((cell) => handAt(board, cell) === hand).length,
          }))
          .filter(({ count }) => count > 0);
        const signs = openSigns(line, board).map((edge) => ({
          sign: signOn(edge),
          pair: pairOf(edge),
        }));
        return [
          {
            kind: "text",
            text: hints.lineEnumeration({
              line,
              total: reason.total,
              needs,
              signs,
              agreeing: targets.size,
            }),
          },
          {
            kind: "completions",
            rows: [...reason.completions]
              .sort((a, b) => a.join("").localeCompare(b.join("")))
              .map((hands) => ({
                hands,
                label: hints.completion(hands.map((hand) => name(hand))),
              })),
            placed: positions((cell) => handAt(board, cell) !== null),
            agreeing: positions((cell) => targets.has(cellKey(cell))),
          },
          conclusion,
        ];
      }
    }
  }

  /**
   * The last missing hand of a line: every blocked cell with what would
   * break there. Actions that only fill blocked cells need only the
   * witnesses of those cells; placing the hand itself needs all of them.
   *
   * Inside a what-if the hand can be blocked in every empty cell. Each
   * blocked cell still takes the other hand for its own witness alone, so
   * the conclusion stands; but a reader who looks for the cell that is left
   * for the hand finds none, and the text says that the line is beyond
   * help instead of leaving that open. That is a claim about every empty
   * cell of the line, so the frame then lists all of them with what stops
   * the hand there, as it does when the hand is placed.
   */
  function explainLastOne(
    reason: ReasonOf<"last-one">,
    actions: readonly Action[],
    conclusion: HintPiece,
  ): HintPiece[] {
    const { line } = reason;
    const beyondHelp = reason.free.length === 0;
    const items = shownBlocked(reason, actions).map(({ cell, witness }) =>
      witness.kind === "triple"
        ? hints.blockedByTriple({
            line,
            cell,
            cells: inOrder(line, witness.cells),
            triple: name(witness.hand),
          })
        : hints.blockedBySign({
            line,
            cell,
            sign: signOn(witness.edge),
            pair: pairOf(witness.edge),
          }),
    );
    const intro = hints.lastOne({
      line,
      hand: name(reason.hand),
      other: name(other(reason.hand)),
    });
    const pieces: HintPiece[] = [
      { kind: "text", text: intro },
      { kind: "list", items },
      conclusion,
    ];
    if (beyondHelp) {
      pieces.push({
        kind: "text",
        text: hints.lastOneNowhere({ line, hand: name(reason.hand) }),
      });
    }
    return pieces;
  }

  /**
   * The stages of a `last-pair` as a step of its own: what the line needs
   * and its = pair; the trial, with the tried filling on the board and what
   * it breaks marked; and what is left for the pair.
   */
  function lastPairStages(step: Step, reason: ReasonOf<"last-pair">): Stage[] {
    const { line, edge } = reason;
    const { need, trial, refuted } = lastPairTexts(reason, boardCells);
    const pair = [...pairOf(edge)];
    const conclusion: HintPiece = {
      kind: "conclusion",
      text: hints.conclusion({ line, placements: placements(line, step.actions) }),
    };
    return [
      {
        pieces: [{ kind: "text", text: need }],
        highlight: { cells: reason.cells, edges: [edge], targets: pair },
      },
      {
        pieces: [{ kind: "text", text: trial }],
        highlight: {
          cells: reason.cells,
          edges: [edge],
          targets: pair,
          ghosts: trialOf(reason, boardCells).fill,
        },
        marks: flawOf(reason).marks,
      },
      {
        pieces: [{ kind: "text", text: refuted }, conclusion],
        highlight: {
          edges: [edge],
          targets: step.actions.map((action) => action.cell),
          ghosts: step.actions,
        },
      },
    ];
  }

  /**
   * The stages of a `group-count`: every kind of group that the line has
   * on its own, with its cells and what makes them a group marked, and then
   * the count with all of them and the cells that hold the hand. Every
   * group is listed as a group of the highlight in all of these stages, so
   * that the board outlines it: two groups without a sign between them can
   * lie side by side.
   */
  function groupCountStages(step: Step, reason: ReasonOf<"group-count">): Stage[] {
    const { line } = reason;
    const { pairs, capped, triples, count } = groupCountTexts(reason);
    const groups = groupsOf(reason);
    // Every pair with the filled cell next to it; two pairs can share that cell.
    const withCaps = [...reason.capped]
      .sort((a, b) => startIn(line, a.cells) - startIn(line, b.cells))
      .flatMap(({ cells, cap }) => [...inOrder(line, cells), cap]);
    const shown: [string | null, Pick<BoardHighlight, "cells" | "edges" | "groups">][] = [
      [pairs, { cells: groups.pairs.flat(), edges: reason.pairs, groups: groups.pairs }],
      [capped, { cells: withCaps, groups: groups.capped }],
      [triples, { cells: groups.triples.flat(), groups: groups.triples }],
    ];
    const kinds = shown.flatMap(([text, highlight]): Stage[] =>
      text === null ? [] : [{ pieces: [{ kind: "text", text }], highlight }],
    );
    return [
      ...kinds,
      {
        pieces: [
          { kind: "text", text: count },
          {
            kind: "conclusion",
            text: hints.conclusion({ line, placements: placements(line, step.actions) }),
          },
        ],
        highlight: {
          cells: [
            ...reason.cells,
            ...groups.pairs.flat(),
            ...groups.capped.flat(),
            ...groups.triples.flat(),
          ],
          ...(reason.pairs.length > 0 ? { edges: reason.pairs } : {}),
          groups: allGroups(reason),
          targets: step.actions.map((action) => action.cell),
          ghosts: step.actions,
        },
      },
    ];
  }

  /**
   * The nudge and the explanation of a step that is not a what-if. A
   * `last-pair` and a `group-count` are explained in stages, each a frame
   * of its own; every other reason has one frame.
   */
  function simple(step: Step, reason: SimpleReason): HintFrame[] {
    const technique = described(step.technique);
    const line = lineOf(reason);
    const stages: Stage[] =
      reason.kind === "last-pair"
        ? lastPairStages(step, reason)
        : reason.kind === "group-count"
          ? groupCountStages(step, reason)
          : [
              {
                pieces: explain(reason, step.actions, boardCells),
                highlight: {
                  ...premise(reason, step.actions),
                  ...(reason.kind === "line-enumeration"
                    ? { edges: openSigns(line, boardCells) }
                    : {}),
                  targets: step.actions.map((action) => action.cell),
                  ghosts: step.actions,
                },
              },
            ];
    return [
      {
        kind: "nudge",
        title: technique.name,
        pieces: [
          { kind: "text", text: technique.description },
          { kind: "text", text: hints.lookAtLine(line) },
        ],
        highlight: { lines: [line] },
      },
      ...stages.map(({ pieces, highlight, marks }): HintFrame => ({
        kind: "explanation",
        title: technique.name,
        pieces,
        highlight: { lines: [line], ...highlight },
        ...(marks ? { marks } : {}),
      })),
    ];
  }

  /** What breaks at the end of a what-if chain, and the cells and signs that show it. */
  function describeContradiction(
    contradiction: Contradiction,
    chain: readonly Action[],
    board: Grid,
  ): { text: string; marks: ViolationMarks; lines?: Line[] } {
    if (contradiction.kind === "conflict") {
      const { cell } = contradiction;
      const [first, second] = chain
        .filter((action) => cellKey(action.cell) === cellKey(cell))
        .map((action) => name(action.hand));
      if (first === undefined || second === undefined) {
        return unsupported("a conflict without two implications");
      }
      return {
        text: hints.conflict({ cell, hands: [first, second] }),
        marks: { cells: [cell], edges: [] },
      };
    }
    if (contradiction.kind !== "rule") {
      return unsupported(`the contradiction ${contradiction.kind}`);
    }
    const { violation } = contradiction;
    const marks = violationMarks([violation], board);
    switch (violation.kind) {
      case "triple":
        return {
          text: hints.brokenTriple({
            line: violation.line,
            cells: marks.cells,
            hand: name(violation.hand),
          }),
          marks,
        };
      case "quota":
        return {
          text: hints.brokenQuota(handCount(violation.line, violation.hand, violation.count)),
          marks,
          lines: [violation.line],
        };
      case "sign":
        return {
          text: hints.brokenSign({
            line: lineOfEdge(violation.edge),
            sign: signOn(violation.edge),
            pair: pairOf(violation.edge),
          }),
          marks,
        };
    }
  }

  /** The frames of a what-if: the assumption, its chain, the contradiction and the conclusion. */
  function whatIf(step: Step, reason: ReasonOf<"what-if">): HintFrame[] {
    const technique = described(step.technique);
    const { cell, assumed, chain } = reason;
    const assumption: Action = { kind: "place", cell, hand: assumed };
    const frames: HintFrame[] = [
      {
        kind: "nudge",
        title: technique.name,
        pieces: [
          { kind: "text", text: technique.description },
          { kind: "text", text: hints.lookAtCell(cell) },
        ],
        highlight: { cells: [cell], assumed: cell },
      },
      {
        kind: "assumption",
        title: hints.assumptionTitle,
        pieces: [{ kind: "text", text: hints.assume({ cell, hand: name(assumed) }) }],
        highlight: { targets: [cell], ghosts: [assumption], assumed: cell },
      },
    ];

    // A deduction, one reason that forces several cells in one round, is
    // explained once, for all of them.
    const moves = deductionsOf(chain).map((implications) => {
      const [{ round, reason: why }] = implications;
      if (why.kind === "what-if") unsupported("a what-if inside a what-if");
      return { round, reason: covered(why), actions: implications.map(({ action }) => action) };
    });

    /** The cells that the chain fills. */
    const chained = new Set(chain.map(({ action }) => cellKey(action.cell)));

    // The moves of one round all start from the board at the end of the
    // round before, and the reason of a move is true of that board: a cell
    // that it calls empty may be filled by an earlier move of its round. A
    // reason speaks about one line, so the frame of a move leaves out the
    // hands that its own round has put into that line so far, as far as
    // the reason would read wrongly with them, and says so. They are back
    // with the next frame that they do not disturb. A cell that the move
    // fills itself after an earlier move of its round, which is a conflict
    // in the making, shows the hand of this move, and the frame says that
    // the cell is empty on the board that the move follows from.
    const ghosts: Action[] = [assumption];
    /** The hands of the round that is being told, each with the number of its move. */
    let found: { action: Action; move: number }[] = [];
    /** The board that the moves of the round follow from: the assumption and the rounds before. */
    let before = withHands(boardCells, ghosts);
    moves.forEach(({ round, reason: why, actions }, index) => {
      if (moves[index - 1]?.round !== round) {
        found = [];
        before = withHands(boardCells, ghosts);
      }
      const line = lineOf(why);
      const cellsOfLine = new Set(lineCells(line, puzzle.size).map(cellKey));
      const own = new Set(actions.map((action) => cellKey(action.cell)));
      // Cells of the line that the round has filled so far, and the number
      // of moves that did so: one move can fill several of them.
      const filledBefore = (wanted: (action: Action) => boolean) => {
        const fills = found.filter(
          ({ action }) => cellsOfLine.has(cellKey(action.cell)) && wanted(action),
        );
        const cells = new Map(fills.map(({ action }) => [cellKey(action.cell), action.cell]));
        return {
          keys: new Set(cells.keys()),
          cells: inOrder(line, [...cells.values()]),
          steps: new Set(fills.map(({ move }) => move)).size,
        };
      };
      const refilled = filledBefore((action) => own.has(cellKey(action.cell)));
      const hidden = filledBefore(
        (action) => !own.has(cellKey(action.cell)) && disturbs(why, action),
      );
      const leadIns: string[] = [
        ...(hidden.steps > 0
          ? [hints.sameBoard({ line, cells: hidden.cells, steps: hidden.steps })]
          : []),
        ...(refilled.steps > 0
          ? [hints.sameCell({ line, cells: refilled.cells, steps: refilled.steps })]
          : []),
      ];
      // The board that the frame shows, without the cells that it fills.
      const left = (cell: Cell) => !hidden.keys.has(cellKey(cell)) && !own.has(cellKey(cell));
      const shown = withHands(
        before,
        found.flatMap(({ action }) => (left(action.cell) ? [action] : [])),
      );
      // The other cell of an = pair stays empty on the board, unless a
      // move of the chain fills it, so the frame says what becomes of it.
      const rest = leftOut(why, actions);
      const remarks: HintPiece[] =
        rest === null || chained.has(cellKey(rest.cell))
          ? []
          : [
              {
                kind: "text",
                text: hints.pairRest({ line, cell: rest.cell, hand: name(rest.hand) }),
              },
            ];
      frames.push({
        kind: "implication",
        title: hints.implicationTitle(index + 1, moves.length),
        pieces: [
          ...leadIns.map((text): HintPiece => ({ kind: "text", text })),
          ...explain(why, actions, shown),
          ...remarks,
        ],
        highlight: {
          lines: [line],
          ...premise(why, actions),
          targets: actions.map((action) => action.cell),
          ghosts: [
            ...ghosts.filter(
              ({ cell: at }) => !hidden.keys.has(cellKey(at)) && !refilled.keys.has(cellKey(at)),
            ),
            ...actions,
          ],
          assumed: cell,
        },
      });
      ghosts.push(...actions);
      found.push(...actions.map((action) => ({ action, move: index })));
    });

    // The board at the end of the chain. A cell with two demands stays empty.
    const conflict = reason.contradiction.kind === "conflict" ? reason.contradiction.cell : null;
    const settled = ghosts.filter(
      (ghost) => conflict === null || cellKey(ghost.cell) !== cellKey(conflict),
    );
    const board = withHands(boardCells, settled);
    const broken = describeContradiction(
      reason.contradiction,
      chain.map((implication) => implication.action),
      board,
    );
    frames.push({
      kind: "contradiction",
      title: hints.contradictionTitle,
      pieces: [{ kind: "text", text: broken.text }],
      highlight: {
        ...(broken.lines ? { lines: broken.lines } : {}),
        ghosts: settled,
        assumed: cell,
      },
      marks: broken.marks,
    });

    frames.push({
      kind: "conclusion",
      title: hints.conclusionTitle,
      pieces: [
        {
          kind: "conclusion",
          text: hints.refuted({
            cell,
            assumed: name(assumed),
            hand: name(other(assumed)),
          }),
        },
      ],
      highlight: { targets: [cell], ghosts: step.actions, assumed: cell },
    });
    return frames;
  }
  return { simple, whatIf };
}

/** Whether `hintFrames` can explain the steps of a game. So far it covers the two-hand game. */
export function hasHints(rules: Rules): boolean {
  return rules.hands === 2;
}

/**
 * Turns a hint step into the frames that the hint panel walks through, so
 * that the answer is disclosed in stages:
 *
 * - every hint starts with a nudge, the name of the technique and where to
 *   look, without the answer;
 * - a simple step then has one explanation: the reason, with the premise
 *   highlighted and the placements shown as ghost hands. A
 *   `line-enumeration` names and marks the signs that limit the completions
 *   it lists;
 * - a `last-pair` is explained in three frames: what the line needs and
 *   its = pair; the trial, which shows the hand in both cells of the pair
 *   and the other hand in every other empty cell of the line as ghost
 *   hands, and marks what that breaks; and the conclusion;
 * - a `group-count` has a frame for every kind of group that its line has,
 *   which marks the cells of those groups and the sign or the filled cell
 *   that makes them one, and then a frame with the count and the
 *   conclusion, which marks all groups and the cells that hold the hand.
 *   The highlight of each of these frames lists its groups, so that the
 *   board outlines every one of them: two groups without a sign can lie
 *   side by side, and the marks of their cells are the same. The pairs of a
 *   `cross-pair-count` and the blocks of a `balanced-block` are groups of
 *   the highlight as well;
 * - a what-if shows its assumption, the forced moves in the order of the
 *   chain, the contradiction and the conclusion. Moves of one round that
 *   have the same reason share a frame. The ghost hands accumulate along
 *   the chain, with one exception: the moves of a round all follow from
 *   the board before that round, so the frame of a move leaves out a hand
 *   that an earlier move of its round put where its reason sees an empty
 *   cell or counts the hands, and says so. What a frame says about its
 *   line is then true of the board that is shown with it. Where a move
 *   fills a cell that an earlier move of its round has filled, the frame
 *   shows the hand of this move and says that the cell is empty on the
 *   board that the move follows from; the contradiction comes next. The
 *   assumed cell wears a mark of its own in every one of these frames, so
 *   that a reader of a long chain does not lose track of what was assumed.
 *   A `last-pair` in a chain is told in one frame, which names what its
 *   trial breaks and marks those cells or that sign.
 *   Where a chain needs only one cell of an = pair, the frame marks the pair
 *   as a group, because its argument is about both cells, and says that the
 *   other cell takes the same hand, unless a move of the chain fills it.
 *   A move that follows from the last missing hand of a line is told with
 *   what stops that hand in the cells that the move fills; when the hand
 *   fits no cell at all, the frame shows that for every empty cell of the
 *   line and says that the line cannot be completed.
 *
 * The texts name cells in the order of their line, whatever the order of
 * the lists in the step.
 *
 * The last frame is the one to offer the step for applying. The function is
 * pure.
 *
 * Hints exist for the two-hand game only: a puzzle with three hands, an
 * elimination or a win sign makes the function throw. `hasHints` tells
 * beforehand whether a game is covered.
 */
export function hintFrames(step: Step, context: HintContext): HintFrame[] {
  if (!hasHints(context.puzzle.rules)) unsupported("the three-hand game");
  const { simple, whatIf } = frameBuilders(context);
  const { reason } = step;
  const frames = reason.kind === "what-if" ? whatIf(step, reason) : simple(step, covered(reason));
  return frames.map((frame) => ({ ...frame, highlight: withoutRepeats(frame.highlight) }));
}

/**
 * The single frame for a board on which no technique finds a step: it
 * offers to reveal `target`, the cell that `revealTarget` chooses.
 */
export function stuckFrame(target: Cell, messages: Messages): HintFrame {
  return {
    kind: "stuck",
    title: messages.hints.stuckTitle,
    pieces: [{ kind: "text", text: messages.hints.stuck }],
    highlight: { targets: [target] },
  };
}
