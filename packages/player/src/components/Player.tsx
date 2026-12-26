import {
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
  type KeyboardEvent,
} from "react";
import { engineErrorCode } from "../engine/errors.js";
import { sameValue } from "../engine/equal.js";
import type {
  Action,
  Cell,
  Difficulty,
  Engine,
  Hand,
  Hint,
  Puzzle,
  Step,
} from "../engine/types.js";
import type { HintFrame } from "../hint/frame.js";
import { hintFrames, stuckFrame } from "../hint/frames.js";
import { defaultMessages, type Messages } from "../messages.js";
import { cellKey, handAt, type Grid } from "../state/geometry.js";
import { shownNotes } from "../state/notes.js";
import {
  createGame,
  entryRefusal,
  findMistakes,
  gameReducer,
  hasEntries,
  hasNotes,
  revealTarget,
  sameBoard,
  toBoard,
  type EntryRefusal,
} from "../state/reducer.js";
import { handsInPlay, violationMarks, violations } from "../state/rules.js";
import type { Assists, GameAction, GameState } from "../state/types.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { Board, type BoardHandle } from "./Board.js";
import { Button } from "./Button.js";
import { cellOfElement, elementOfCell } from "./CellView.js";
import { CompletionBanner } from "./CompletionBanner.js";
import { ConfirmDialog } from "./ConfirmDialog.js";
import { Controls } from "./Controls.js";
import { HintPanel, type HintPanelHandle } from "./HintPanel.js";
import { callHost } from "./host.js";
import { HowToPlay } from "./HowToPlay.js";
import { keyCommand } from "./keyboard.js";
import { Palette } from "./Palette.js";
import { classNames, Root, type Theme } from "./root.js";
import { showAtHeight } from "./sideways.js";
import {
  focusInView,
  inReach,
  keepPlace,
  scaleOf,
  show,
  showWithRoom,
  viewOf,
  type View,
} from "./view.js";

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
  /**
   * Where hints come from. With an engine the player has a Hint button; the
   * engine has to know the puzzle it is asked about.
   */
  engine?: Pick<Engine, "hint"> | undefined;
  /**
   * How much of the help that uses the solution the player offers: `hint`
   * (default) has the Check button and, with an engine, the Hint button,
   * `check` has the Check button only, and `none` has neither. There are no
   * hints without checks, because a hint on a board with wrong entries is a
   * check. The notes and the automatic candidates of the three-hand game do
   * not use the solution and are there in every case.
   *
   * It may change during a game. Hints that are taken away leave nothing
   * behind: an open one closes, and one that the engine still works on is
   * given up.
   */
  assist?: "none" | "check" | "hint" | undefined;
  /**
   * Where the hint panel goes. `below` (default): under the board. `beside`:
   * next to the board where the viewport is at least 80rem wide, and under
   * it otherwise. Beside the board the panel lies outside the column of the
   * player, on the side where a line of text ends, so a host that asks for
   * it has to keep 21rem free there.
   */
  hintPlacement?: "below" | "beside" | undefined;
  /**
   * Whether the player has a button above the board that opens the rules of
   * the game. Default: `true`.
   */
  howToPlay?: boolean | undefined;
  /**
   * Adds a "New puzzle" button above the board and to the completion banner.
   * While the board holds entries and is not solved, the button above the
   * board asks before it calls this.
   */
  onNewPuzzle?: (() => void) | undefined;
  /**
   * Three-hand game only: whether empty cells show automatic candidates, the
   * hands that the filled cells leave to them, when a game starts. The player
   * has a switch to change that. Read when a game starts; later changes wait
   * for the next puzzle. Default: `false`.
   */
  autoCandidates?: boolean | undefined;
  /** The switch of the automatic candidates was used, for a host that keeps the choice. */
  onAutoCandidatesChange?: ((on: boolean) => void) | undefined;
  /** Called once each time the board becomes solved. */
  onSolved?: ((result: SolveResult) => void) | undefined;
  /**
   * Whether the hands of a solved board hop, one after the other. With
   * `false` the board keeps still, for a host that has a celebration of its
   * own, which it can start from `onSolved`. Default: `true`.
   */
  celebrate?: boolean | undefined;
  /**
   * How much the player does under the controls to say that the board is
   * solved: with `scroll` (default) the completion banner appears there, and
   * the page scrolls just far enough to show it, `show` has the banner
   * without the scroll, and `none` has neither. This is for a host that shows
   * the result of a game itself, from `onSolved`. The board is marked as
   * solved, assistive technology hears of it and `onSolved` is called in
   * every case, and `celebrate` is a choice of its own.
   *
   * It may change at any time. On a solved board the banner comes and goes
   * with it, but the page does not scroll: it does so only when the board
   * becomes solved.
   */
  completionBanner?: "scroll" | "show" | "none" | undefined;
  /**
   * Called with every action that is sent to the game, in their order: the
   * input of the person, and what the player sends on its own, which is the
   * check in place of a hint when entries are wrong and the count of a hint
   * that was shown. Actions that change nothing are among them.
   *
   * A host can record a game and replay it: from `createGame` with the same
   * puzzle, the same solution and, as its option, the value that
   * `autoCandidates` had when the game started, `gameReducer` comes through
   * the same actions to the same states.
   *
   * Nothing is reported once the player is unmounted or hidden by an
   * `<Activity>`: a hint that the engine still works on is given up. An error
   * that the function throws is reported like an uncaught one, and the game
   * goes on.
   */
  onAction?: ((action: GameAction) => void) | undefined;
  /**
   * Called each time the person asks for a hint, before the engine answers
   * and whether or not a hint comes of it. An error that it throws is
   * treated like one of `onAction`.
   */
  onHintRequest?: (() => void) | undefined;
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

/**
 * Tells something in the words of the host. What is on show is kept like this
 * and not as a text, so that it follows when the host changes its words.
 */
type Telling<Told> = (messages: Messages, symbols: SymbolSet) => Told;

/** A line under the buttons that tells what just happened. */
interface Notice {
  /** Tells every notice of a game from the others, also two with the same text. */
  id: number;
  tell: Telling<string>;
  /** It says why a hand cannot be entered, which is true of the selected cell alone. */
  refusal: boolean;
}

/** The hint in the panel. */
interface OpenHint {
  tell: Telling<HintFrame[]>;
  /** The frame on show. */
  index: number;
  /** What the button of the last frame does: it applies a step or reveals a cell. */
  ending: { kind: "apply"; actions: Action[] } | { kind: "reveal"; cell: Cell };
}

/** A hint request that takes longer than this says that it is still running. */
const SEARCH_NOTICE_MS = 600;

const tellSearching: Telling<string> = ({ hints }) => hints.searching;

/**
 * What was told at an earlier render, for as long as what is told now says the
 * same. A host may write its messages or its symbols in place, anew at each of
 * its renders; what goes by the object, as the panel and the board go by the
 * frames of a hint, would take every one of them for a new hint.
 */
function useSame<Told>(told: Told): Told {
  const [kept, setKept] = useState(told);
  if (kept === told || sameValue(kept, told)) return kept;
  setKept(told);
  return told;
}

/** The room that stays free above the board and under an open hint, in CSS pixels. */
const STAGE_MARGIN = 8;

/** The least height that an open hint is held to, in CSS pixels: a few lines above the buttons. */
const HINT_MIN_ROOM = 160;

/**
 * How much of a button the panel of a hint gives way for where the window cuts
 * off the rest, in CSS pixels.
 */
const BUTTON_STRIP = 12;

/**
 * How little of a button is still worth a lower panel, in CSS pixels: a finger
 * reaches a strip of that height.
 */
const BUTTON_LEAST = 4;

function start({
  puzzle,
  solution,
  autoCandidates,
}: Pick<PlayerProps, "puzzle" | "solution" | "autoCandidates">): GameState {
  return createGame(puzzle, solution, { autoCandidates });
}

/**
 * A playable puzzle: the board with pointer and keyboard input, undo and
 * redo, reset, a check against the solution, hints from an engine and a
 * banner on completion.
 *
 * With two hands, a tap or click on a cell selects it and advances it to its
 * next hand: empty, rock, paper and empty again. With three hands it only
 * selects the cell. A palette under the board then has a button for every
 * hand and one to erase, and two switches: one makes the buttons write the
 * note of an empty cell, the other one shows automatic candidates.
 *
 * The keyboard works while the focus is anywhere inside the player, so
 * several players can share a page: the arrow keys move the selection; `1`
 * or `R` places rock, `2` or `P` paper and, with three hands, `3` or `S`
 * scissors; `0`, Backspace and Delete empty the cell; Space and Enter cycle
 * it; Ctrl+Z or Cmd+Z undoes and, with Shift or as Ctrl+Y, redoes; `H` asks
 * for a hint; Escape closes an open hint and otherwise removes the selection.
 * With three hands, `N` turns the notes on and off, and the keys of the hands
 * and of erasing do what the buttons of the palette do.
 *
 * The button with the question mark opens the rules of the game.
 *
 * A hint opens in a panel under the board and explains the next step in
 * stages: first where to look, then why, and at the end it offers to apply
 * the step. Every hint that is shown counts in the `assists`, once per board.
 * When entries are wrong, the player marks them instead, as a check does;
 * when the engine finds no step, the player offers to reveal one cell. Any
 * change of the board closes the hint.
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
  engine: hintEngine,
  assist = "hint",
  hintPlacement = "below",
  howToPlay = true,
  onNewPuzzle,
  autoCandidates,
  onAutoCandidatesChange,
  onSolved,
  celebrate,
  completionBanner = "scroll",
  onAction,
  onHintRequest,
  symbols = handSymbols,
  messages = defaultMessages,
  ruleFeedback = "live",
  theme,
  className,
}: PlayerProps) {
  const [state, dispatch] = useReducer(gameReducer, { puzzle, solution, autoCandidates }, start);
  /** Whether the palette and the keys of the hands write notes; always `false` with two hands. */
  const [noting, setNoting] = useState(false);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [hint, setHint] = useState<OpenHint | null>(null);
  const [searching, setSearching] = useState(false);
  const [resetting, setResetting] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const [helping, setHelping] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  const board = useRef<BoardHandle>(null);
  const panel = useRef<HintPanelHandle>(null);
  const outcome = useRef<HTMLDivElement>(null);
  const helpId = useId();
  const solved = state.status === "solved";
  /** The board is solved, and its host wants the page to stay where it is. */
  const keepsPlace = solved && completionBanner !== "scroll";
  const showsBanner = solved && completionBanner !== "none";

  const offersCheck = assist !== "none";
  // A player that offers no hints is the same as one without an engine.
  const engine = assist === "hint" ? hintEngine : undefined;
  const offersHint = engine !== undefined;
  // The host may take the hints away while one is open.
  if (!offersHint && hint !== null) setHint(null);

  /** Numbers the notices. A new one never has the number of one that is gone. */
  const lastNotice = useRef(0);
  /** Numbers the hint requests; an answer counts only while its number is the latest. */
  const request = useRef(0);
  /** The hint that is already counted in the assists: its step, and the hands of its board. */
  const hinted = useRef<{ cells: Grid; step: Step } | null>(null);
  /** What had the focus before the hint took it, and whether to give it back. */
  const focusBeforeHint = useRef<HTMLElement | null>(null);
  const returnFocus = useRef(false);

  const solvedHandler = useRef(onSolved);
  const actionHandler = useRef(onAction);
  useEffect(() => {
    solvedHandler.current = onSolved;
    actionHandler.current = onAction;
  });

  const marks = useMemo(() => {
    const found = violations(state.puzzle, state.cells);
    if (ruleFeedback === "live") return violationMarks(found, state.cells);
    const flagged = new Set(state.flagged.map(cellKey));
    const explained = found.filter((violation) =>
      violationMarks([violation], state.cells).cells.some((cell) => flagged.has(cellKey(cell))),
    );
    return violationMarks(explained, state.cells);
  }, [state.puzzle, state.cells, state.flagged, ruleFeedback]);

  const notes = useMemo(
    () =>
      shownNotes({
        puzzle: state.puzzle,
        cells: state.cells,
        notes: state.notes,
        autoCandidates: state.autoCandidates,
      }),
    [state.puzzle, state.cells, state.notes, state.autoCandidates],
  );

  const selected = useRef(state.selected);
  useEffect(() => {
    selected.current = state.selected;
  });
  const hintOpen = hint !== null;
  const tellHint = hint?.tell;
  /** The open hint in the words of the host: the same list for as long as it says the same. */
  const frames = useSame(
    useMemo(() => tellHint?.(messages, symbols) ?? null, [tellHint, messages, symbols]),
  );
  useEffect(() => {
    if (hintOpen) {
      // The hint takes the focus when the player has it or nothing else does.
      const active = document.activeElement;
      const inPlayer = root.current?.contains(active) ?? false;
      if (inPlayer || active === null || active === document.body) {
        focusBeforeHint.current = inPlayer && active instanceof HTMLElement ? active : null;
        panel.current?.focus();
      }
    } else if (returnFocus.current) {
      returnFocus.current = false;
      const before = focusBeforeHint.current;
      focusBeforeHint.current = null;
      const place =
        before?.isConnected === true
          ? before
          : stage.current && elementOfCell(stage.current, selected.current ?? { row: 0, col: 0 });
      // A hint that closes on a solved board has just solved it. Where the page
      // is to stay where it is, it does not follow the focus either.
      if (keepsPlace) place?.focus({ preventScroll: true });
      else focusInView(place);
    }
  }, [hintOpen, keepsPlace]);

  // An open hint may be as high as the view leaves beside what lies above it,
  // so that the board it talks about stays in view with it.
  const viewHeight = useRef(NaN);
  /** Makes room for the open hint once more, when its words are others; `null` while none is open. */
  const makeRoomAnew = useRef<(() => void) | null>(null);
  /** How high the open panel was before the words of the host changed. */
  const panelHeight = useRef(0);
  useLayoutEffect(() => {
    const element = stage.current;
    const end = outcome.current;
    const below = element?.querySelector<HTMLElement>(":scope > .guchopa-hint");
    if (!hintOpen || element == null || below == null || end === null) return;
    /** Leaves so many pixels free under the controls. */
    const leave = (room: number) => {
      end.style.setProperty("margin-block-end", room > 0 ? `${room}px` : "");
    };
    // The place of the panel in the stage, wherever a transition draws it meanwhile.
    const placeInStage = () => (below.offsetParent === element ? below.offsetTop : 0);
    /**
     * Gives the panel its room in the view of the long page, and returns how
     * far down the stage it can reach.
     */
    const measure = (view: View): number => {
      const above = placeInStage();
      const least = above + HINT_MIN_ROOM;
      // The panel has to fit into what the host leaves free of the view. A
      // `scroll-padding` that takes the least of a hint away is no bar over
      // the page, so the whole view counts then; and where a box is too low
      // for that, the window does, but the panel gets no higher than the box
      // unless that is lower than the least of a hint itself.
      const height = [view.free, view.height, window.innerHeight].find((all) => all >= least);
      viewHeight.current = Math.min(height ?? view.free, view.height);
      const most = viewHeight.current - 2 * STAGE_MARGIN;
      element.style.setProperty("--guchopa-hint-view", `${most}px`);
      const longest = panel.current?.fullHeight() ?? NaN;
      // A window that cannot show the least of a hint under the board holds
      // the panel to nothing: the page scrolls instead. A box that has a fixed
      // place or cuts off what is too much would keep the reader from the
      // buttons of the longest text, so the panel keeps to the least there.
      if (height === undefined && inReach(below, longest)) {
        element.style.removeProperty("--guchopa-hint-room");
        return 0;
      }
      const under = Math.floor((height ?? least) - above - 2 * STAGE_MARGIN);
      const room = Math.max(Math.min(under, most), HINT_MIN_ROOM);
      element.style.setProperty("--guchopa-hint-room", `${room}px`);
      return above + Math.min(room, longest);
    };
    /**
     * Measures on the page with much more room under the controls than a hint
     * can take, two heights of the window. What scrolls then is what will
     * scroll when the panel has grown. In some hosts the room changes nothing
     * about what scrolls, or moves the player instead, so nothing may be
     * concluded from where the page lies meanwhile. Nothing of this is drawn.
     */
    const measureLong = (): number => {
      const before = end.style.getPropertyValue("margin-block-end");
      leave(2 * window.innerHeight);
      const reached = measure(viewOf(element));
      end.style.setProperty("margin-block-end", before);
      return reached;
    };
    /**
     * Nobody scrolls a box with a fixed place that does not scroll by itself,
     * such as a dialog that hangs from the top. Where the longest frame, which
     * reaches so far down the stage, would push the buttons out of the window
     * there, the panel gets lower, but not lower than the least of a hint.
     * Where even that leaves the buttons out, the panel stays as it was: the
     * reader would lose a part of the text and gain nothing. All of this is
     * measured in the pixels of the layout.
     */
    const keepInWindow = (reached: number) => {
      // Where room was left, the player itself has scrolled the box.
      if (inReach(below, 0) || end.style.marginBlockEnd !== "") return;
      // So it does where a box hides what is too much: only what is out after that is out of reach.
      show(element);
      const scale = scaleOf(element);
      const above = placeInStage();
      const heightNow = () => element.getBoundingClientRect().height / scale;
      /** How far down the stage would end below the window if it were so high. */
      const outWith = (height: number): number => {
        // Room under the controls moves the box as the panel does: one in the middle of the window
        // goes up by half of it.
        leave(height - heightNow());
        const { top } = element.getBoundingClientRect();
        leave(0);
        return height - (window.innerHeight - top) / scale;
      };
      const longest = Math.max(heightNow(), reached);
      let out = outWith(longest);
      // The edge of the panel under the buttons may be out: the text keeps its room for that.
      const edge = Number.parseFloat(getComputedStyle(below).paddingBottom) || 0;
      if (!(out > edge)) return;
      // So far may the panel end below the window with a strip of its last button in there.
      const button = below.querySelector(".guchopa-hint-actions > :last-child") ?? below;
      const rise =
        (below.getBoundingClientRect().bottom - button.getBoundingClientRect().top) / scale;
      const most = rise - BUTTON_STRIP;
      const before = element.style.getPropertyValue("--guchopa-hint-room");
      let room = longest - above;
      // A box in the middle of the window comes down by half of what the panel gives up, so once may
      // not be enough.
      do {
        room = Math.max(Math.floor(room - out - STAGE_MARGIN), HINT_MIN_ROOM);
        element.style.setProperty("--guchopa-hint-room", `${room}px`);
        out = outWith(above + room);
      } while (out > most && room > HINT_MIN_ROOM);
      // The least of a hint may leave less of the button than that. What a finger still reaches is
      // worth the text that the panel gave up for it.
      if (!(out > rise - BUTTON_LEAST)) return;
      element.style.setProperty("--guchopa-hint-room", before);
      // A box that hides what is too much has gone back with the lower panel.
      show(element);
    };
    /** Makes room for the longest frame, and shows a part of the stage together with it. */
    const makeRoom = (shown: HTMLElement) => {
      // A host can have a transition on every property, even with `!important`.
      // What is set here would then not be there yet when it is looked at, and
      // the panel would get lower for a moment, in which the page falls back.
      const parts = [element, below, end];
      for (const { style } of parts) {
        style.setProperty("transition-property", "opacity, transform", "important");
      }
      // The panel grows with the longer frames of the hint. The page goes to
      // where the longest one is in view now, so that the board does not move
      // while the hint is read. Where the page ends too early for that before
      // the panel has grown, it gets what it lacks under the controls.
      const reached = measureLong();
      const growth = reached - element.getBoundingClientRect().height;
      if (growth > 0) {
        shown.style.setProperty("scroll-margin-block-end", `${growth + STAGE_MARGIN}px`);
        showWithRoom(shown, growth, leave);
        shown.style.removeProperty("scroll-margin-block-end");
      }
      keepInWindow(reached);
      // The browser has laid out all of this by now, so nothing is left that a
      // transition could start with.
      for (const { style } of parts) style.removeProperty("transition-property");
    };
    makeRoom(element);
    // The page is where the reader has scrolled it by now. A list that starts at its end moves
    // when it gets longer, and does not come back when that is taken away again.
    const measureAgain = () => {
      keepPlace(element, () => {
        keepInWindow(measureLong());
      });
    };
    window.addEventListener("resize", measureAgain);
    makeRoomAnew.current = () => {
      // What the reader has scrolled to is what is in view in the box that scrolls, if there is one.
      const view = viewOf(element);
      const { top, bottom } = below.getBoundingClientRect();
      // Whoever has scrolled away from the hint, perhaps to where the host
      // changes its words, stays there. A panel above the view reaches into it
      // now if it has grown, unless the browser has held the page in its place.
      if (Math.min(bottom, top + panelHeight.current) <= view.top || top >= view.bottom) {
        measureAgain();
        return;
      }
      // A reader who has scrolled the board out of view does not get it back.
      const whole = element.getBoundingClientRect().top >= view.top;
      makeRoom(whole ? element : below);
      show(below);
      if (whole && element.getBoundingClientRect().height <= viewHeight.current) show(element);
    };
    return () => {
      makeRoomAnew.current = null;
      window.removeEventListener("resize", measureAgain);
      element.style.removeProperty("--guchopa-hint-view");
      element.style.removeProperty("--guchopa-hint-room");
      end.style.removeProperty("margin-block-end");
    };
  }, [hintOpen]);

  // A host that changes its words tells an open hint anew, and in another
  // language it can be longer. The panel has measured its frames once more by
  // now. As long as the words say the same, nothing is measured or moved here.
  const roomIsFor = useRef(frames);
  useLayoutEffect(() => {
    const before = roomIsFor.current;
    roomIsFor.current = frames;
    if (before !== null && frames !== null && before !== frames) makeRoomAnew.current?.();
  }, [frames]);

  // This comes after the effect above, which asks for the height from before.
  const hintIndex = hint?.index;
  useLayoutEffect(() => {
    const open = stage.current?.querySelector(":scope > .guchopa-hint");
    if (frames !== null) panelHeight.current = open?.getBoundingClientRect().height ?? 0;
  }, [frames, hintIndex]);

  // The panel has scrolled itself into view. Where the board fits into the
  // view together with it, the page shows both.
  useEffect(() => {
    const element = stage.current;
    if (!hintOpen || element === null) return;
    if (element.getBoundingClientRect().height <= viewHeight.current) show(element);
  }, [hintOpen, hintIndex]);

  // What the player has to say stands under the controls, where a low window
  // may not reach. The page scrolls to the banner of a solved board, and to
  // the answer to a press of a button or a key, but there not so far that
  // what has the focus, such as the selected cell, goes out of view. This
  // comes after the effects above, which can give the focus back to a cell.
  // Where the host wants the page to keep its place, a solved board scrolls
  // to neither. A notice can come with the end of a game: the one about the
  // last cell, when that was revealed.
  const reported = useRef(solved);
  useEffect(() => {
    if (solved && !reported.current) {
      if (!keepsPlace) show(outcome.current);
      callHost(solvedHandler.current, { assists: state.assists });
    }
    reported.current = solved;
  }, [solved, keepsPlace, state.assists]);
  const noticeId = notice?.id;
  /** The notice that the page has scrolled to: one that is shown again does not scroll it again. */
  const answered = useRef(0);
  useEffect(() => {
    if (noticeId === undefined || noticeId === answered.current) return;
    answered.current = noticeId;
    if (keepsPlace) return;
    show(outcome.current);
    const active = document.activeElement;
    // The board can have scrolled sideways to a wrong entry, away from what has the focus.
    if (active !== null && root.current?.contains(active) === true) showAtHeight(active);
  }, [noticeId, keepsPlace]);

  useEffect(() => {
    if (!searching) return;
    const timer = setTimeout(() => {
      setNotice({ id: (lastNotice.current += 1), tell: tellSearching, refusal: false });
    }, SEARCH_NOTICE_MS);
    return () => {
      clearTimeout(timer);
      setNotice((shown) => (shown?.tell === tellSearching ? null : shown));
    };
  }, [searching]);

  // A request is given up when the player is unmounted, when an `<Activity>`
  // hides it and when it stops to offer hints: its answer would open and count
  // a hint that nobody sees or wants.
  useLayoutEffect(
    () => () => {
      request.current += 1;
      setSearching(false);
    },
    [offersHint],
  );

  const announce = (tell: Telling<string>, refusal = false) => {
    setNotice({ id: (lastNotice.current += 1), tell, refusal });
  };

  /** Says why `hand` was not entered, or for `null` why nothing was erased. */
  const refuse = (reason: EntryRefusal, hand: Hand | null) => {
    announce(
      ({ palette }, { hands }) =>
        palette.refused({ reason, hand: hand === null ? null : hands[hand].label }),
      true,
    );
  };

  /** Takes back why a hand was refused, once that may no longer be so. */
  const withdrawRefusal = () => {
    setNotice((shown) => (shown?.refusal === true ? null : shown));
  };

  const closeHint = () => {
    // The buttons of the panel disappear; the focus must not go with them.
    if (panel.current?.hasFocus() === true) returnFocus.current = true;
    setHint(null);
  };

  /**
   * Sends an action to the game and tells the host. Every action goes
   * through here: a host replays the game from what it was told.
   */
  const send = (action: GameAction) => {
    dispatch(action);
    callHost(actionHandler.current, action);
  };

  /**
   * Sends actions to the game and returns the state they lead to from the
   * state of this render.
   */
  const run = (...actions: GameAction[]): GameState => {
    let next = state;
    for (const action of actions) {
      next = gameReducer(next, action);
      send(action);
    }
    // A notice, a hint and a request for one all belong to the board they were
    // made on, and the notes are part of what the engine was asked about.
    if (!sameBoard(next, state)) {
      setNotice(null);
      if (hint !== null) closeHint();
      request.current += 1;
      setSearching(false);
    } else if (!sameValue(next.selected, state.selected)) {
      withdrawRefusal();
    }
    return next;
  };

  /** Acts on the answer of the engine for the board `asked`, which is still the current one. */
  const receive = (answer: Hint, asked: GameState) => {
    switch (answer.kind) {
      case "mistakes": {
        const mistakes = findMistakes(asked).length;
        if (mistakes === 0) {
          announce(({ hints }) => hints.failed);
          return;
        }
        send({ type: "check" });
        announce(({ hints }) => hints.mistakes(mistakes));
        return;
      }
      case "step": {
        const { step } = answer;
        const tell: OpenHint["tell"] = (words, drawings) =>
          hintFrames(step, {
            puzzle: asked.puzzle,
            cells: asked.cells,
            symbols: drawings,
            messages: words,
          });
        try {
          // A step that cannot be explained is not shown at all.
          tell(messages, symbols);
        } catch {
          announce(({ hints }) => hints.unsupported);
          return;
        }
        // The same step for the same hands is the same hint, opened once more.
        // Another step for them comes after an elimination, which changes notes only.
        const known = hinted.current;
        if (known?.cells !== asked.cells || !sameValue(known.step, step)) {
          hinted.current = { cells: asked.cells, step };
          send({ type: "countHint" });
        }
        setNotice(null);
        setHint({ tell, index: 0, ending: { kind: "apply", actions: step.actions } });
        return;
      }
      case "stuck": {
        // The board is the one that was asked about; the selection may have moved since.
        const cell = revealTarget({ cells: asked.cells, selected: selected.current });
        if (cell === null) return;
        setNotice(null);
        setHint({
          tell: (words) => [stuckFrame(cell, words)],
          index: 0,
          ending: { kind: "reveal", cell },
        });
        return;
      }
      case "solved":
        return;
    }
  };

  const canHint = offersHint && !solved && !searching && hint === null;

  const requestHint = () => {
    if (engine === undefined || !canHint) return;
    callHost(onHintRequest);
    const asked = state;
    const id = (request.current += 1);
    setSearching(true);
    setNotice(null);
    // An engine that throws instead of rejecting fails like any other.
    new Promise<Hint>((resolve) => {
      resolve(engine.hint(asked.puzzle, toBoard(asked)));
    }).then(
      (answer) => {
        // The board has changed since: the answer is about another one.
        if (request.current !== id) return;
        setSearching(false);
        receive(answer, asked);
      },
      (error: unknown) => {
        if (request.current !== id) return;
        setSearching(false);
        const unsupported = engineErrorCode(error) === "unsupported";
        announce(({ hints }) => (unsupported ? hints.unsupported : hints.failed));
      },
    );
  };

  const finishHint = () => {
    if (hint === null) return;
    if (hint.ending.kind === "apply") {
      const next = run({ type: "applyHint", actions: hint.ending.actions });
      // A step that changes nothing has nothing more to offer either.
      if (sameBoard(next, state)) closeHint();
      return;
    }
    const { cell } = hint.ending;
    const next = run({ type: "reveal", cell });
    if (sameBoard(next, state)) {
      closeHint();
      return;
    }
    const hand = handAt(next.cells, cell);
    if (hand !== null) {
      announce(({ hints }, { hands }) => hints.revealed({ cell, hand: hands[hand].label }));
    }
  };

  const handleKeyDown = (event: KeyboardEvent) => {
    if (event.defaultPrevented || event.nativeEvent.isComposing) return;
    const target = event.target as Element;
    if (target.closest("input, select, textarea, [contenteditable]") !== null) return;
    // The dialogs of the player have keys of their own. One of the host can hold the player.
    const dialog = target.closest("dialog");
    if (dialog !== null && root.current?.contains(dialog) === true) return;
    const { rules } = state.puzzle;
    const command = keyCommand(event, rules, performance.now(), noting);
    if (command === null) return;
    // The keys of the board scroll a long hint while its text has the focus.
    if (command.onBoard && target.closest(".guchopa-hint-text") !== null) return;
    // Space and Enter belong to a focused button.
    const activates = event.key === " " || event.key === "Enter";
    if (activates && target.closest("button, a[href], summary") !== null) return;
    if (command.action.type === "hint") {
      if (!offersHint) return;
      event.preventDefault();
      requestHint();
      return;
    }
    if (command.action.type === "notes") {
      event.preventDefault();
      if (event.repeat) return;
      setNoting(!noting);
      announce(({ palette }) => palette.notesSwitched(!noting));
      return;
    }
    if (event.key === "Escape" && hint !== null) {
      event.preventDefault();
      closeHint();
      return;
    }
    // Without a selection, Escape is left to whatever contains the player.
    if (event.key === "Escape" && state.selected === null) return;
    event.preventDefault();

    // A key that takes back what it did last must not do so while it is held down.
    const { action } = command;
    const toggles = action.type === "toggleHand" || action.type === "toggleNote";
    if (toggles && event.repeat) return;

    // A cell can have the focus without being selected, after Escape.
    const focused = cellOfElement(target);
    const selects = command.onBoard && state.selected === null && focused !== null;
    const next = selects ? run({ type: "select", cell: focused }, action) : run(action);
    if (command.onBoard && next.selected !== null) {
      // The key may have come from a button, with the selected cell out of
      // view, and the browser scrolls to a cell that gets the focus. Where the
      // page is to stay where it is, the entry that solves the board does not
      // move it either.
      const solves = next.status === "solved" && !solved;
      const preventScroll = solves && completionBanner !== "scroll";
      board.current?.focusCell(next.selected, { preventScroll });
    }
    // As with the buttons of the palette, a hand that cannot be entered is told why.
    if (toggles && sameBoard(next, state)) {
      const reason = entryRefusal(next, action.hand, noting);
      if (reason !== null) refuse(reason, action.hand);
    }
  };

  const threeHands = state.puzzle.rules.hands === 3;

  const handleTap = (cell: Cell) => {
    run(threeHands ? { type: "select", cell } : { type: "cycle", cell, at: performance.now() });
  };

  const handleCheck = () => {
    const mistakes = run({ type: "check" }).flagged.length;
    announce((words) => words.checkResult(mistakes));
  };

  const hands = handsInPlay(state.puzzle.rules).map((hand) => symbols.hands[hand].label);
  const frame = frames?.[hint?.index ?? 0];

  return (
    <Root
      ref={root}
      theme={theme}
      className={classNames("guchopa-game", className)}
      data-hands={state.puzzle.rules.hands}
      data-size={state.puzzle.size}
      onKeyDown={handleKeyDown}
    >
      {(difficulty !== undefined || onNewPuzzle !== undefined || howToPlay) && (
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
          <div className="guchopa-header-actions">
            {onNewPuzzle !== undefined && (
              <Button
                variant="quiet"
                onPress={() => {
                  // A game in progress is not thrown away without a question.
                  if ((hasEntries(state) || hasNotes(state)) && !solved) setLeaving(true);
                  else onNewPuzzle();
                }}
              >
                {messages.newPuzzle}
              </Button>
            )}
            {howToPlay && (
              <Button
                variant="quiet"
                label={messages.help.title}
                onPress={() => {
                  setHelping(true);
                }}
              >
                <span className="guchopa-help-mark" aria-hidden="true">
                  {messages.help.mark}
                </span>
              </Button>
            )}
          </div>
        </div>
      )}
      <div ref={stage} className="guchopa-stage" data-hint={hintPlacement}>
        <Board
          ref={board}
          puzzle={state.puzzle}
          cells={state.cells}
          notes={notes}
          selected={state.selected}
          flagged={state.flagged}
          marks={frame?.marks ?? marks}
          highlight={frame?.highlight}
          solved={solved}
          celebrate={celebrate}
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
          {threeHands && (
            <>
              {messages.sentenceGap}
              {messages.palette.keyboardHelp}
            </>
          )}
        </p>
        {offersHint && (
          <HintPanel
            ref={panel}
            frames={frames}
            index={hint?.index ?? 0}
            applyLabel={hint?.ending.kind === "reveal" ? messages.hints.reveal : undefined}
            symbols={symbols}
            messages={messages}
            onIndexChange={(index) => {
              setHint((open) => open && { ...open, index });
            }}
            onApply={finishHint}
            onClose={closeHint}
          />
        )}
      </div>
      {threeHands && (
        <Palette
          state={state}
          noting={noting}
          symbols={symbols}
          messages={messages}
          onHand={(hand) => {
            run({ type: noting ? "toggleNote" : "toggleHand", hand });
          }}
          onErase={() => {
            run({ type: "clear" });
          }}
          onRefused={refuse}
          onNotingChange={(on) => {
            setNoting(on);
            withdrawRefusal();
          }}
          onAutoCandidatesChange={(on) => {
            run({ type: "setAutoCandidates", on });
            onAutoCandidatesChange?.(on);
          }}
        />
      )}
      <Controls
        messages={messages}
        canUndo={state.past.length > 0}
        canRedo={state.future.length > 0}
        canReset={
          state.past.length > 0 || state.future.length > 0 || hasEntries(state) || hasNotes(state)
        }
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
        onCheck={offersCheck ? handleCheck : undefined}
        onHint={offersHint ? requestHint : undefined}
        canHint={canHint}
        hintBusy={searching}
      />
      {/*
        The banner has the place of the line that reports a check, under the
        controls: nothing above it moves when the board becomes solved. Without
        the banner the line keeps its height, with nothing in it to be seen: a
        player that got lower would move the page where that is scrolled to its
        end, and the board in a dialog in the middle of the window.
      */}
      <div ref={outcome} className="guchopa-outcome">
        {showsBanner && (
          <CompletionBanner
            messages={messages}
            assists={offersCheck ? state.assists : undefined}
            onNewPuzzle={onNewPuzzle}
          />
        )}
        <p
          className={classNames("guchopa-status", showsBanner && "guchopa-visually-hidden")}
          role="status"
        >
          {showsBanner && messages.solvedAnnouncement}
          {solved && !showsBanner && (
            <span className="guchopa-visually-hidden">{messages.solvedAnnouncement}</span>
          )}
          {!solved && notice !== null && (
            <span key={notice.id}>{notice.tell(messages, symbols)}</span>
          )}
        </p>
      </div>
      {resetting && (
        <ConfirmDialog
          title={messages.resetTitle}
          message={hasNotes(state) ? messages.resetMessageWithNotes : messages.resetMessage}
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
      {leaving && onNewPuzzle !== undefined && (
        <ConfirmDialog
          title={messages.leaveTitle}
          message={hasNotes(state) ? messages.leaveMessageWithNotes : messages.leaveMessage}
          confirmLabel={messages.leaveConfirm}
          cancelLabel={messages.cancel}
          destructive
          onConfirm={() => {
            setLeaving(false);
            onNewPuzzle();
          }}
          onCancel={() => {
            setLeaving(false);
          }}
        />
      )}
      {helping && (
        <HowToPlay
          rules={state.puzzle.rules}
          checks={offersCheck}
          hints={offersHint}
          liveFeedback={ruleFeedback === "live"}
          symbols={symbols}
          messages={messages}
          onClose={() => {
            setHelping(false);
          }}
        />
      )}
    </Root>
  );
}
