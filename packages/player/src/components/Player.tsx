import { useEffect, useId, useMemo, useReducer, useRef, useState, type KeyboardEvent } from "react";
import type { Cell, Difficulty, Hand, Puzzle } from "../engine/types.js";
import { defaultMessages, type Messages } from "../messages.js";
import { cellKey } from "../state/geometry.js";
import { createGame, gameReducer, hasEntries } from "../state/reducer.js";
import { handsInPlay, violationMarks, violations } from "../state/rules.js";
import type { Assists, GameAction, GameState } from "../state/types.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { Board, type BoardHandle } from "./Board.js";
import { Button } from "./Button.js";
import { cellOfElement } from "./CellView.js";
import { CompletionBanner } from "./CompletionBanner.js";
import { ConfirmDialog } from "./ConfirmDialog.js";
import { Controls } from "./Controls.js";
import { keyCommand } from "./keyboard.js";
import { classNames, Root, type Theme } from "./root.js";

/**
 * When the board shows rule violations: `live` marks them while the player
 * fills the board, `check` only on the entries that a check has flagged.
 */
export type RuleFeedback = "live" | "check";

/** What `onSolved` reports. */
export interface SolveResult {
  /** How much help the player used. */
  assists: Assists;
}

/** The properties of `Player`. */
export interface PlayerProps {
  /**
   * The puzzle to play. A new `puzzle` or `solution` object starts a new
   * game, so keep both stable while a game is in progress.
   */
  puzzle: Puzzle;
  /** The unique solution of the puzzle, as the engine returns it. */
  solution: Hand[][];
  /** Shown as a badge above the board. */
  difficulty?: Difficulty | undefined;
  /** Adds a "New puzzle" button above the board and to the completion banner. */
  onNewPuzzle?: (() => void) | undefined;
  /** Called once each time the board becomes solved. */
  onSolved?: ((result: SolveResult) => void) | undefined;
  /** How the hands are drawn and named. Default: `handSymbols`. */
  symbols?: SymbolSet | undefined;
  /** The strings of the user interface. Default: `defaultMessages`. */
  messages?: Messages | undefined;
  /** Default: `live`. */
  ruleFeedback?: RuleFeedback | undefined;
  /** Default: `auto`. */
  theme?: Theme | undefined;
  /** An additional class for the outer element of the player. */
  className?: string | undefined;
}

interface CheckResult {
  /** Distinguishes two checks with the same result, so both are announced. */
  id: number;
  mistakes: number;
}

function start({ puzzle, solution }: Pick<PlayerProps, "puzzle" | "solution">): GameState {
  return createGame(puzzle, solution);
}

/**
 * A playable puzzle: the board with pointer and keyboard input, undo and
 * redo, reset, a check against the solution and a banner on completion.
 *
 * A tap or click on a cell selects it and advances it to its next hand:
 * empty, rock, paper (scissors with three hands) and empty again.
 *
 * The keyboard works while the focus is anywhere inside the player, so
 * several players can share a page: the arrow keys move the selection; `1`
 * or `R` places rock, `2` or `P` paper and, with three hands, `3` or `S`
 * scissors; `0`, Backspace and Delete empty the cell; Space and Enter cycle
 * it; Ctrl+Z or Cmd+Z undoes and, with Shift or as Ctrl+Y, redoes; Escape
 * removes the selection.
 *
 * Throws while rendering when the puzzle and the solution do not belong
 * together, as `createGame` does.
 */
export function Player(props: PlayerProps) {
  const [loaded, setLoaded] = useState({
    puzzle: props.puzzle,
    solution: props.solution,
    game: 0,
  });
  let current = loaded;
  if (loaded.puzzle !== props.puzzle || loaded.solution !== props.solution) {
    current = { puzzle: props.puzzle, solution: props.solution, game: loaded.game + 1 };
    setLoaded(current);
  }
  return <Game key={current.game} {...props} />;
}

function Game({
  puzzle,
  solution,
  difficulty,
  onNewPuzzle,
  onSolved,
  symbols = handSymbols,
  messages = defaultMessages,
  ruleFeedback = "live",
  theme,
  className,
}: PlayerProps) {
  const [state, dispatch] = useReducer(gameReducer, { puzzle, solution }, start);
  const [checked, setChecked] = useState<CheckResult | null>(null);
  const [resetting, setResetting] = useState(false);
  const board = useRef<BoardHandle>(null);
  const helpId = useId();
  const solved = state.status === "solved";

  const solvedHandler = useRef(onSolved);
  useEffect(() => {
    solvedHandler.current = onSolved;
  });
  const reported = useRef(solved);
  useEffect(() => {
    if (solved && !reported.current) solvedHandler.current?.({ assists: state.assists });
    reported.current = solved;
  }, [solved, state.assists]);

  const marks = useMemo(() => {
    const found = violations(state.puzzle, state.cells);
    if (ruleFeedback === "live") return violationMarks(found, state.cells);
    const flagged = new Set(state.flagged.map(cellKey));
    const explained = found.filter((violation) =>
      violationMarks([violation], state.cells).cells.some((cell) => flagged.has(cellKey(cell))),
    );
    return violationMarks(explained, state.cells);
  }, [state.puzzle, state.cells, state.flagged, ruleFeedback]);

  /**
   * Sends actions to the game and returns the state they lead to from the
   * state of this render.
   */
  const run = (...actions: GameAction[]): GameState => {
    let next = state;
    for (const action of actions) {
      next = gameReducer(next, action);
      dispatch(action);
    }
    // The result of a check describes the board it was made on.
    if (next.cells !== state.cells) setChecked(null);
    return next;
  };

  const handleKeyDown = (event: KeyboardEvent) => {
    if (event.defaultPrevented || event.nativeEvent.isComposing) return;
    const target = event.target as Element;
    if (target.closest("dialog, input, select, textarea, [contenteditable]") !== null) return;
    const command = keyCommand(event, state.puzzle.rules, performance.now());
    if (command === null) return;
    // Space and Enter belong to a focused button.
    const activates = event.key === " " || event.key === "Enter";
    if (activates && target.closest("button, a[href], summary") !== null) return;
    // Without a selection, Escape is left to whatever contains the player.
    if (event.key === "Escape" && state.selected === null) return;
    event.preventDefault();

    // A cell can have the focus without being selected, after Escape.
    const focused = cellOfElement(target);
    const next =
      command.onBoard && state.selected === null && focused !== null
        ? run({ type: "select", cell: focused }, command.action)
        : run(command.action);
    if (command.onBoard && next.selected !== null) board.current?.focusCell(next.selected);
  };

  const handleTap = (cell: Cell) => {
    run({ type: "cycle", cell, at: performance.now() });
  };

  const handleCheck = () => {
    const next = run({ type: "check" });
    setChecked({ id: (checked?.id ?? 0) + 1, mistakes: next.flagged.length });
  };

  const hands = handsInPlay(state.puzzle.rules).map((hand) => symbols.hands[hand].label);

  return (
    <Root theme={theme} className={classNames("guchopa-game", className)} onKeyDown={handleKeyDown}>
      {(difficulty !== undefined || onNewPuzzle !== undefined) && (
        <div className="guchopa-header">
          {difficulty === undefined ? (
            <span />
          ) : (
            <span className="guchopa-badge" data-difficulty={difficulty}>
              <span aria-hidden="true">{messages.difficulty[difficulty]}</span>
              <span className="guchopa-visually-hidden">
                {messages.difficultyLabel(messages.difficulty[difficulty])}
              </span>
            </span>
          )}
          {onNewPuzzle !== undefined && (
            <Button variant="quiet" onPress={onNewPuzzle}>
              {messages.newPuzzle}
            </Button>
          )}
        </div>
      )}
      <Board
        ref={board}
        puzzle={state.puzzle}
        cells={state.cells}
        selected={state.selected}
        flagged={state.flagged}
        marks={marks}
        solved={solved}
        symbols={symbols}
        messages={messages}
        describedBy={helpId}
        onCellTap={handleTap}
        onCellFocus={(cell) => {
          run({ type: "select", cell });
        }}
      />
      <p id={helpId} className="guchopa-visually-hidden">
        {messages.keyboardHelp(hands)}
      </p>
      {solved && (
        <CompletionBanner messages={messages} assists={state.assists} onNewPuzzle={onNewPuzzle} />
      )}
      <Controls
        messages={messages}
        canUndo={state.past.length > 0}
        canRedo={state.future.length > 0}
        canReset={state.past.length > 0 || state.future.length > 0 || hasEntries(state)}
        canCheck={!solved}
        onUndo={() => {
          run({ type: "undo" });
        }}
        onRedo={() => {
          run({ type: "redo" });
        }}
        onReset={() => {
          setResetting(true);
        }}
        onCheck={handleCheck}
      />
      <p className="guchopa-status" role="status">
        {solved ? (
          <span className="guchopa-visually-hidden">{messages.solvedAnnouncement}</span>
        ) : (
          checked !== null && <span key={checked.id}>{messages.checkResult(checked.mistakes)}</span>
        )}
      </p>
      {resetting && (
        <ConfirmDialog
          title={messages.resetTitle}
          message={messages.resetMessage}
          confirmLabel={messages.resetConfirm}
          cancelLabel={messages.cancel}
          destructive
          onConfirm={() => {
            setResetting(false);
            run({ type: "reset" });
          }}
          onCancel={() => {
            setResetting(false);
          }}
        />
      )}
    </Root>
  );
}
