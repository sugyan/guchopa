import {
  useImperativeHandle,
  useLayoutEffect,
  useMemo,
  useRef,
  type FocusEvent,
  type Ref,
} from "react";
import type { Action, Cell, Edge, Hand, Line, Puzzle } from "../engine/types.js";
import {
  defaultMessages,
  type CellDescription,
  type Messages,
  type SignRelation,
} from "../messages.js";
import { allEdges, cellKey, edgeKey, handAt, lineCells, type Grid } from "../state/geometry.js";
import { allHands, handsOf, maskOf } from "../state/notes.js";
import { signAt, type ViolationMarks } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { CellView, cellOfElement, elementOfCell, type CellHighlight } from "./CellView.js";
import { classNames, customProperties, Root, type Theme } from "./root.js";
import { markedColumns, showCells, showColumns } from "./sideways.js";
import { SignView } from "./SignView.js";
import { tapHandlers } from "./tap.js";

/** The hands that a cell is said to be able to take, drawn small in the cell. */
export interface CellCandidates {
  cell: Cell;
  /** The hands that are still possible. */
  hands: readonly Hand[];
  /** Hands to draw crossed out: the cell cannot take them. */
  struck?: readonly Hand[] | undefined;
}

/**
 * What a board emphasises on top of the game itself, for example to
 * illustrate a hint. Everything is optional.
 */
export interface BoardHighlight {
  /**
   * Rows and columns to tint. Their empty cells carry their number along the
   * line in a corner, except where two of the lines cross.
   */
  lines?: readonly Line[] | undefined;
  /** Cells to emphasise, such as the cells a deduction starts from. */
  cells?: readonly Cell[] | undefined;
  /** Signs to emphasise. An edge without a sign shows nothing. */
  edges?: readonly Edge[] | undefined;
  /**
   * Sets of cells to show as belonging together, such as the cells of which
   * a deduction says that one of them holds a hand. Each set gets one
   * outline, around the smallest rectangle of cells that holds it, so two
   * sets that lie side by side can be told apart. A set without a cell
   * shows nothing.
   */
  groups?: readonly (readonly Cell[])[] | undefined;
  /** Cells to mark as the ones that are about to change. */
  targets?: readonly Cell[] | undefined;
  /**
   * What a step would do, as a preview in cells that are empty. A placement
   * draws its hand small, in place of the note of the cell. An elimination
   * draws its hand crossed out in the note; a cell without a note shows all
   * hands for it, since the two others are what the elimination leaves.
   */
  ghosts?: readonly Action[] | undefined;
  /**
   * Hands to draw in empty cells for as long as the highlight lasts, whatever
   * note the cell has. They take the place of a ghost hand as well; the
   * elimination of a ghost still crosses its hand out.
   */
  candidates?: readonly CellCandidates[] | undefined;
  /**
   * The cell whose hand is only assumed, as in a what-if. It wears a mark of
   * its own, which tells it from the cells that the assumption leads to.
   */
  assumed?: Cell | undefined;
}

/** What a host can ask of a rendered board. */
export interface BoardHandle {
  /**
   * Moves the keyboard focus to a cell. The browser scrolls to a cell that is
   * out of view unless the options say `preventScroll`.
   */
  focusCell(cell: Cell, options?: FocusOptions): void;
}

/** The properties of `Board`. */
export interface BoardProps {
  puzzle: Puzzle;
  /** The hands on the board, givens included. Defaults to the givens of the puzzle. */
  cells?: Grid | undefined;
  /**
   * The hands that every empty cell is seen to be able to take, as bit masks
   * in the shape of the board: bit `h` stands for hand `h`. `shownNotes` gives
   * them for a game. They are drawn small, each hand in a place of its own,
   * and named in the label of the cell. Default: no cell shows any.
   */
  notes?: readonly (readonly number[])[] | undefined;
  /** The cell that shows the selection ring and is the tab stop of the grid. */
  selected?: Cell | null | undefined;
  /**
   * The entries to mark as wrong. Where the board is wider than its frame and
   * scrolls in it, a new list on the same `cells` scrolls it to them, as after
   * a check, so keep it stable. A list that comes with new `cells`, as after
   * an edit, does not.
   */
  flagged?: readonly Cell[] | undefined;
  /** The cells and signs to mark as breaking a rule; see `violationMarks`. */
  marks?: ViolationMarks | undefined;
  /**
   * What to emphasise. Where the board is wider than its frame and scrolls in
   * it, a new object scrolls it to what is marked, so keep it stable.
   */
  highlight?: BoardHighlight | undefined;
  /** Shows the board in its completed state. */
  solved?: boolean | undefined;
  /**
   * Whether the hands hop, one after the other, when the board becomes
   * solved. Default: `true`.
   */
  celebrate?: boolean | undefined;
  /**
   * `false` makes the board a picture, for example to illustrate a rule: it
   * takes no focus and no input, and assistive technology sees one image
   * that is named by `label`. Default: `true`.
   */
  interactive?: boolean | undefined;
  /** The accessible name of the board. Default: `messages.boardLabel`. */
  label?: string | undefined;
  symbols?: SymbolSet | undefined;
  messages?: Messages | undefined;
  /** Used when the board is not rendered inside another component of the player. */
  theme?: Theme | undefined;
  className?: string | undefined;
  /** The `id` of an element that describes the grid, such as keyboard instructions. */
  describedBy?: string | undefined;
  /** A cell was tapped, clicked or activated by assistive technology. */
  onCellTap?: ((cell: Cell) => void) | undefined;
  /** The keyboard focus moved to a cell. */
  onCellFocus?: ((cell: Cell) => void) | undefined;
  ref?: Ref<BoardHandle> | undefined;
}

function relation(sign: NonNullable<ReturnType<typeof signAt>>, isFirst: boolean) {
  if (sign === "same" || sign === "differ") return sign;
  return (sign === "first-wins") === isFirst ? "wins" : "loses";
}

/** The signs around a cell, from its own point of view: left, right, above, below. */
function signsOf(puzzle: Puzzle, { row, col }: Cell): SignRelation[] {
  const around: [SignRelation["neighbour"], Edge, boolean][] = [
    ["left", { row, col: col - 1, dir: "right" }, false],
    ["right", { row, col, dir: "right" }, true],
    ["above", { row: row - 1, col, dir: "down" }, false],
    ["below", { row, col, dir: "down" }, true],
  ];
  return around.flatMap(([neighbour, edge, isFirst]) => {
    const sign = signAt(puzzle, edge);
    return sign === null ? [] : [{ relation: relation(sign, isFirst), neighbour }];
  });
}

/** The mask that holds some hands. */
function masksOf(hands: readonly Hand[]): number {
  return hands.reduce<number>((mask, hand) => mask | maskOf(hand), 0);
}

function keysOf(cells: readonly Cell[] | undefined): ReadonlySet<string> {
  return new Set(cells?.map(cellKey));
}

/** The rectangle of cells around a group: its first row and column and its size in cells. */
interface GroupOutline {
  key: string;
  row: number;
  col: number;
  rows: number;
  cols: number;
}

/**
 * The smallest rectangle of cells that holds each group. A group without a
 * cell has none, and groups with the same rectangle share one.
 */
function outlinesOf(groups: readonly (readonly Cell[])[] | undefined): GroupOutline[] {
  const outlines = new Map<string, GroupOutline>();
  for (const cells of groups ?? []) {
    if (cells.length === 0) continue;
    const row = Math.min(...cells.map((cell) => cell.row));
    const col = Math.min(...cells.map((cell) => cell.col));
    const rows = Math.max(...cells.map((cell) => cell.row)) - row + 1;
    const cols = Math.max(...cells.map((cell) => cell.col)) - col + 1;
    const key = `${row} ${col} ${rows} ${cols}`;
    outlines.set(key, { key, row, col, rows, cols });
  }
  return [...outlines.values()];
}

/**
 * The board of a puzzle: an accessible grid of cells with the signs drawn on
 * the borders between them. The board only displays what it is given and
 * reports taps and focus; `Player` adds the game around it. With
 * `interactive={false}` it is a picture of a board and reports nothing.
 *
 * The cells grow with the width the board is given, up to
 * `--guchopa-cell-max`. Where not even cells of `--guchopa-cell-min` fit, the
 * board scrolls sideways in its frame.
 */
export function Board({
  puzzle,
  cells = puzzle.givens,
  notes,
  selected = null,
  flagged,
  marks,
  highlight,
  solved = false,
  celebrate = true,
  interactive = true,
  label,
  symbols = handSymbols,
  messages = defaultMessages,
  theme,
  className,
  describedBy,
  onCellTap,
  onCellFocus,
  ref,
}: BoardProps) {
  const { size } = puzzle;
  const frame = useRef<HTMLDivElement>(null);
  const grid = useRef<HTMLDivElement>(null);

  useImperativeHandle(
    ref,
    () => ({
      focusCell(cell, options) {
        if (grid.current !== null) elementOfCell(grid.current, cell)?.focus(options);
      },
    }),
    [],
  );

  // Before anything is drawn, so that a hint shows its cells at once.
  useLayoutEffect(() => {
    if (highlight === undefined || frame.current === null) return;
    showColumns(frame.current, markedColumns(highlight));
  }, [highlight]);

  // A check flags entries of a board that stays as it is, and they can be out
  // of sight. An edit takes flags away, and then nothing moves under the
  // finger of the person.
  const seen = useRef<Grid>(null);
  useLayoutEffect(() => {
    const edited = seen.current !== null && seen.current !== cells;
    seen.current = cells;
    if (edited || flagged === undefined || frame.current === null) return;
    showCells(frame.current, flagged);
  }, [cells, flagged]);

  const signs = useMemo(
    () =>
      allEdges(size).flatMap((edge) => {
        const sign = signAt(puzzle, edge);
        return sign === null ? [] : [{ edge, sign, key: edgeKey(edge) }];
      }),
    [puzzle, size],
  );
  const signsByCell = useMemo(
    () =>
      Array.from({ length: size }, (_, row) =>
        Array.from({ length: size }, (_, col) => signsOf(puzzle, { row, col })),
      ),
    [puzzle, size],
  );

  const flaggedCells = keysOf(flagged);
  const conflictCells = keysOf(marks?.cells);
  const brokenEdges = new Set(marks?.edges.map(edgeKey));
  const lineCellKeys = keysOf(highlight?.lines?.flatMap((line) => lineCells(line, size)));
  // The empty cells of a marked line carry their number along it, which is
  // how a hint names them. A hand leaves no room for a number on a large board.
  const ordinals = new Map<string, number | null>();
  for (const line of highlight?.lines ?? []) {
    lineCells(line, size).forEach((cell, position) => {
      const key = cellKey(cell);
      // Where two marked lines cross, a number would count along one of them only.
      const counted = handAt(cells, cell) === null && !ordinals.has(key);
      ordinals.set(key, counted ? position + 1 : null);
    });
  }
  const emphasised = keysOf(highlight?.cells);
  const targets = keysOf(highlight?.targets);
  const highlightedEdges = new Set(highlight?.edges?.map(edgeKey));
  const outlines = outlinesOf(highlight?.groups);
  const ghosts = new Map<string, Hand>();
  /** The hands to cross out in every cell, as masks. */
  const struck = new Map<string, number>();
  const strike = (cell: Cell, mask: number) => {
    struck.set(cellKey(cell), (struck.get(cellKey(cell)) ?? 0) | mask);
  };
  for (const { kind, cell, hand } of highlight?.ghosts ?? []) {
    if (kind === "place") ghosts.set(cellKey(cell), hand);
    else strike(cell, maskOf(hand));
  }
  const candidates = new Map<string, number>();
  for (const { cell, hands, struck: out = [] } of highlight?.candidates ?? []) {
    candidates.set(cellKey(cell), masksOf(hands));
    strike(cell, masksOf(out));
  }
  const assumedKey = highlight?.assumed && cellKey(highlight.assumed);

  /** What an empty cell with the given note draws small: the hands, those crossed out, and a ghost. */
  const contentOf = (key: string, note: number) => {
    const out = struck.get(key) ?? 0;
    const shown = candidates.get(key);
    if (shown !== undefined) return { note: shown, struck: out, ghost: null };
    // An elimination in a cell without a note leaves the other hands as its note.
    const own = note === 0 && out !== 0 ? allHands(puzzle.rules) : note;
    return { note: own, struck: out, ghost: ghosts.get(key) ?? null };
  };

  const highlightOf = (key: string): CellHighlight | null => {
    if (targets.has(key)) return "target";
    if (emphasised.has(key)) return "cell";
    return lineCellKeys.has(key) ? "line" : null;
  };

  const taps = tapHandlers(
    (event) => (event.target as Element).closest(".guchopa-cell"),
    (element) => {
      const cell = cellOfElement(element);
      if (cell !== null) onCellTap?.(cell);
    },
  );
  const handleFocus = (event: FocusEvent) => {
    const cell = cellOfElement(event.target);
    if (cell !== null) onCellFocus?.(cell);
  };

  const tabStop = selected ?? { row: 0, col: 0 };
  const indices = Array.from({ length: size }, (_, index) => index);
  const name = label ?? messages.boardLabel(size);

  return (
    <Root ref={frame} theme={theme} className={classNames("guchopa-board-frame", className)}>
      <div
        className="guchopa-board"
        // A picture is one image; a board that is played is a grid of cells.
        role={interactive ? undefined : "img"}
        aria-label={interactive ? undefined : name}
        aria-describedby={interactive ? undefined : describedBy}
        data-solved={solved || undefined}
        data-celebrating={(solved && celebrate) || undefined}
        data-static={!interactive || undefined}
        style={customProperties({ "--guchopa-n": size })}
      >
        <div
          ref={grid}
          className="guchopa-grid"
          role={interactive ? "grid" : undefined}
          aria-label={interactive ? name : undefined}
          aria-describedby={interactive ? describedBy : undefined}
          aria-hidden={!interactive || undefined}
          onFocus={interactive ? handleFocus : undefined}
          {...(interactive ? taps : {})}
        >
          {indices.map((row) => (
            <div key={row} className="guchopa-row" role={interactive ? "row" : undefined}>
              {indices.map((col) => {
                const cell = { row, col };
                const key = cellKey(cell);
                const hand = handAt(cells, cell);
                const note = hand === null ? (notes?.[row]?.[col] ?? 0) : 0;
                const content = contentOf(key, note);
                const given = handAt(puzzle.givens, cell) !== null;
                const description: CellDescription = {
                  row,
                  col,
                  hand: hand === null ? null : symbols.hands[hand].label,
                  candidates: handsOf(note).map((item) => symbols.hands[item].label),
                  given,
                  flagged: flaggedCells.has(key),
                  conflict: conflictCells.has(key),
                  signs: signsByCell[row]?.[col] ?? [],
                };
                return (
                  <CellView
                    key={col}
                    row={row}
                    col={col}
                    hand={hand}
                    ghost={content.ghost}
                    note={content.note}
                    struck={content.struck}
                    given={given}
                    selected={selected?.row === row && selected.col === col}
                    tabbable={tabStop.row === row && tabStop.col === col}
                    flagged={description.flagged}
                    conflict={description.conflict}
                    highlight={highlightOf(key)}
                    assumed={key === assumedKey}
                    ordinal={ordinals.get(key) ?? null}
                    label={messages.cellLabel(description)}
                    inert={!interactive}
                    symbols={symbols}
                  />
                );
              })}
            </div>
          ))}
        </div>
        {outlines.length > 0 && (
          // Under the signs, so that a sign on the border of a group stays whole.
          <div className="guchopa-groups" aria-hidden="true">
            {outlines.map(({ key, row, col, rows, cols }) => (
              <span
                key={key}
                className="guchopa-group"
                style={customProperties({
                  "--guchopa-x": col,
                  "--guchopa-y": row,
                  "--guchopa-w": cols,
                  "--guchopa-h": rows,
                })}
              />
            ))}
          </div>
        )}
        <div className="guchopa-signs" aria-hidden="true">
          {signs.map(({ edge, sign, key }) => (
            <SignView
              key={key}
              row={edge.row}
              col={edge.col}
              dir={edge.dir}
              sign={sign}
              broken={brokenEdges.has(key)}
              highlighted={highlightedEdges.has(key)}
            />
          ))}
        </div>
      </div>
    </Root>
  );
}
