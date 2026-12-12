import type { BoardHighlight } from "../components/Board.js";
import type {
  Action,
  Cell,
  Contradiction,
  Edge,
  Hand,
  Line,
  Puzzle,
  Reason,
  Rules,
  Step,
} from "../engine/types.js";
import { sameValue } from "../engine/equal.js";
import type { CellPair, HandCount, HintPlacement, Messages } from "../messages.js";
import { cellKey, edgeEnds, handAt, lineCells, type Grid } from "../state/geometry.js";
import { quota, violationMarks, type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";

/**
 * What a frame is for. Every hint starts with a `nudge`. A simple step then
 * has one `explanation`; a what-if goes on with its `assumption`, an
 * `implication` for every reason of its chain, the `contradiction` and the
 * `conclusion`.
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
  /** Cells and signs to show as breaking a rule: the contradiction of a what-if. */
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

/**
 * A reason of a what-if chain or of a simple step that the frames tell:
 * every kind but the what-if itself and the two that version 2 of the
 * ladder adds, which the frames do not cover yet.
 */
type SimpleReason = Exclude<Reason, { kind: "what-if" | "last-pair" | "group-count" }>;

function unsupported(what: string): never {
  throw new Error(`guchopa: hints do not cover ${what}`);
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

/**
 * Cells or edges of a line in the order of the line. An engine gives them
 * in this order already; the texts name cells from the left or from the
 * top and do not rely on it.
 */
function inOrder<T extends Cell>(line: Line, items: readonly T[]): T[] {
  return [...items].sort((a, b) => positionIn(line, a) - positionIn(line, b));
}

/** The line a reason is about. A sign lies in the row or column of its edge. */
function lineOf(reason: SimpleReason): Line {
  return reason.kind === "sign" ? lineOfEdge(reason.edge) : reason.line;
}

/** The filled cells and the signs a reason starts from. */
function premise(reason: SimpleReason): Pick<BoardHighlight, "cells" | "edges"> {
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
    case "cross-pair-count":
      return { cells: reason.cells, edges: reason.pairs };
    case "last-one":
      return {
        cells: reason.cells,
        edges: reason.blocked.flatMap(({ witness }) =>
          witness.kind === "sign" ? [witness.edge] : [],
        ),
      };
    case "balanced-block":
      return { cells: reason.cells, edges: [...reason.blocks, ...reason.pairs] };
    case "line-enumeration":
      return {};
  }
}

/**
 * Whether a reason reads wrongly on a board that holds `action` in its
 * line although the reason was found without it. That is so when the hand
 * lies in a cell that the reason calls empty, or when it is one more of the
 * hand that the reason counts. A reason about filled cells and the cells
 * that it fills itself reads the same with any other hand in the line.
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
      return action.hand === reason.hand || onEdge(reason.edge);
    case "cross-pair-count":
      return action.hand === reason.hand || reason.pairs.some(onEdge);
    // These speak about every empty cell of the line.
    case "last-one":
    case "balanced-block":
    case "line-enumeration":
      return true;
  }
}

/** The builders of the frames of one hint. */
function frameBuilders({ puzzle, cells: boardCells, symbols, messages }: HintContext) {
  const { hints } = messages;

  function name(hand: Hand): string {
    return symbols.hands[hand].label;
  }

  /** The sign on an edge, which a two-hand hint can only meet as `same` or `differ`. */
  function signOn(edge: Edge): "same" | "differ" {
    const signs = edge.dir === "right" ? puzzle.signs.right : puzzle.signs.down;
    const sign = signs[edge.row]?.[edge.col];
    return sign === "same" || sign === "differ" ? sign : unsupported("an edge without = or x");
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

  /** The text of a reason, as far as it explains the given actions. */
  function explain(reason: SimpleReason, actions: readonly Action[]): HintPiece[] {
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
        const blocks = inOrder(line, reason.blocks).map((edge) => {
          const start = positionIn(line, edge) - 1;
          return lineCells(line, puzzle.size).slice(start, start + 4);
        });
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
      case "line-enumeration": {
        const targets = new Set(actions.map((action) => cellKey(action.cell)));
        const at = lineCells(line, puzzle.size);
        const positions = (wanted: (cell: Cell) => boolean) =>
          at.flatMap((cell, position) => (wanted(cell) ? [position] : []));
        return [
          { kind: "text", text: hints.lineEnumeration({ line, total: reason.total }) },
          {
            kind: "completions",
            rows: [...reason.completions]
              .sort((a, b) => a.join("").localeCompare(b.join("")))
              .map((hands) => ({
                hands,
                label: hints.completion(hands.map((hand) => name(hand))),
              })),
            placed: positions((cell) => handAt(boardCells, cell) !== null),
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
    const targets = new Set(actions.map((action) => cellKey(action.cell)));
    const placesTheHand = reason.free.some((cell) => targets.has(cellKey(cell)));
    const beyondHelp = reason.free.length === 0;
    const items = [...reason.blocked]
      .sort((a, b) => positionIn(line, a.cell) - positionIn(line, b.cell))
      .filter(({ cell }) => placesTheHand || beyondHelp || targets.has(cellKey(cell)))
      .map(({ cell, witness }) =>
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

  /** The nudge and the explanation of a step that is not a what-if. */
  function simple(step: Step, reason: SimpleReason): HintFrame[] {
    const technique = hints.technique[step.technique];
    const line = lineOf(reason);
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
      {
        kind: "explanation",
        title: technique.name,
        pieces: explain(reason, step.actions),
        highlight: {
          lines: [line],
          ...premise(reason),
          targets: step.actions.map((action) => action.cell),
          ghosts: step.actions,
        },
      },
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
    const technique = hints.technique[step.technique];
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
        highlight: { cells: [cell] },
      },
      {
        kind: "assumption",
        title: hints.assumptionTitle,
        pieces: [{ kind: "text", text: hints.assume({ cell, hand: name(assumed) }) }],
        highlight: { targets: [cell], ghosts: [assumption] },
      },
    ];

    // A reason that forces several cells in one round is explained once, for all of them.
    const moves: { round: number; reason: SimpleReason; actions: Action[] }[] = [];
    for (const { round, action, reason: why } of chain) {
      if (why.kind === "what-if") unsupported("a what-if inside a what-if");
      if (why.kind === "last-pair" || why.kind === "group-count") unsupported(`a ${why.kind}`);
      const last = moves.at(-1);
      if (last?.round === round && sameValue(last.reason, why)) {
        last.actions.push(action);
      } else {
        moves.push({ round, reason: why, actions: [action] });
      }
    }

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
    moves.forEach(({ round, reason: why, actions }, index) => {
      if (moves[index - 1]?.round !== round) found = [];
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
      frames.push({
        kind: "implication",
        title: hints.implicationTitle(index + 1, moves.length),
        pieces: [
          ...leadIns.map((text): HintPiece => ({ kind: "text", text })),
          ...explain(why, actions),
        ],
        highlight: {
          lines: [line],
          ...premise(why),
          targets: actions.map((action) => action.cell),
          ghosts: [
            ...ghosts.filter(
              ({ cell: at }) => !hidden.keys.has(cellKey(at)) && !refilled.keys.has(cellKey(at)),
            ),
            ...actions,
          ],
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
    const board = boardCells.map((row) => [...row]);
    for (const { cell: at, hand } of settled) {
      const row = board[at.row];
      if (row !== undefined && at.col in row) row[at.col] = hand;
    }
    const broken = describeContradiction(
      reason.contradiction,
      chain.map((implication) => implication.action),
      board,
    );
    frames.push({
      kind: "contradiction",
      title: hints.contradictionTitle,
      pieces: [{ kind: "text", text: broken.text }],
      highlight: { ...(broken.lines ? { lines: broken.lines } : {}), ghosts: settled },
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
      highlight: { targets: [cell], ghosts: step.actions },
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
 *   highlighted and the placements shown as ghost hands;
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
 *   board that the move follows from; the contradiction comes next.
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
 * beforehand whether a game is covered. A `last-pair` and a `group-count`
 * make it throw as well.
 */
export function hintFrames(step: Step, context: HintContext): HintFrame[] {
  if (!hasHints(context.puzzle.rules)) unsupported("the three-hand game");
  const { simple, whatIf } = frameBuilders(context);
  const { reason } = step;
  if (reason.kind === "what-if") return whatIf(step, reason);
  if (reason.kind === "last-pair" || reason.kind === "group-count") {
    return unsupported(`a ${reason.kind}`);
  }
  return simple(step, reason);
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
