/*
 * What the frames of both games are made of: the shape of a frame, and the
 * helpers that build one.
 */
import type { BoardHighlight } from "../components/Board.js";
import type { Action, Cell, Edge, Hand, Line, Puzzle, Reason, Technique } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { cellKey, edgeKey, type Grid } from "../state/geometry.js";
import type { ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";

/**
 * What a frame is for. Every hint starts with a `nudge`. A simple step then
 * has one `explanation`, or several where its argument has stages, as that
 * of a `last-pair` and of a `group-count` has; a what-if goes on with its
 * `assumption`, an `implication` for every deduction of its chain, the
 * `contradiction` and the `conclusion`. In the three-hand game nearly every
 * argument has stages, also that of a deduction and of a contradiction.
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

/** One way to place the missing hands of a line, for a frame that lists them. */
export interface HintFit {
  /** What the line then holds; `null` for a cell that the way leaves open. */
  hands: (Hand | null)[];
  /** The accessible name of the row. */
  label: string;
}

/** One of the ways to fill a group of empty cells that signs join. */
export interface HintUnitWay {
  /** The hands of the cells, in the order of the line. */
  hands: Hand[];
  /** How many of them are the hand that the frame counts. */
  count: number;
  /** Whether the way is still possible, was out before, or is ruled out by this step. */
  status: "possible" | "out" | "refuted";
  /** The accessible name of the way. */
  label: string;
}

/** A group of empty cells with the ways to fill it. */
export interface HintUnit {
  name: string;
  ways: HintUnitWay[];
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
  | { kind: "completions"; rows: HintCompletion[]; placed: number[]; agreeing: number[] }
  /** Every way to place one hand in a line. `placed` are the positions that the board fills already. */
  | { kind: "fits"; rows: HintFit[]; placed: number[] }
  /** The groups of a line with their ways, and in each the number of cells that hold `hand`. */
  | { kind: "units"; hand: Hand; units: HintUnit[] };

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

export type ReasonOf<Kind extends Reason["kind"]> = Extract<Reason, { kind: Kind }>;

/** One frame of the explanation of a simple step, without what all of them share. */
export interface Stage {
  pieces: HintPiece[];
  highlight: Omit<BoardHighlight, "lines">;
  marks?: ViolationMarks;
}

export function unsupported(what: string): never {
  throw new Error(`guchopa: hints do not cover ${what}`);
}

/** What the messages call a technique, and what they say about it. */
export function described(
  technique: Technique,
  { hints }: Messages,
): { name: string; description: string } {
  return Object.hasOwn(hints.technique, technique)
    ? hints.technique[technique]
    : unsupported(`the technique ${technique}`);
}

export function lineOfEdge(edge: Edge): Line {
  return edge.dir === "right" ? { row: edge.row } : { col: edge.col };
}

/** Whether a cell belongs to a line. */
export function liesIn(line: Line, cell: Cell): boolean {
  return "row" in line ? line.row === cell.row : line.col === cell.col;
}

/** The position of a cell in its line. */
export function positionIn(line: Line, cell: Cell): number {
  return "row" in line ? cell.col : cell.row;
}

/**
 * Cells or edges of a line in the order of the line. An engine gives them
 * in this order already; the texts name cells from the left or from the
 * top and do not rely on it.
 */
export function inOrder<T extends Cell>(line: Line, items: readonly T[]): T[] {
  return [...items].sort((a, b) => positionIn(line, a) - positionIn(line, b));
}

/** A list without the entries that repeat an earlier one. */
export function distinct<T>(items: readonly T[], key: (item: T) => string): T[] {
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
export function withoutRepeats(highlight: BoardHighlight): BoardHighlight {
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

/** A copy of a board with the hands of some placements on it. */
export function withHands(board: Grid, actions: readonly Action[]): (Hand | null)[][] {
  const copy = board.map((row) => [...row]);
  for (const { cell, hand } of actions) {
    const row = copy[cell.row];
    if (row !== undefined && cell.col in row) row[cell.col] = hand;
  }
  return copy;
}
