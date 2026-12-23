import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState, type Ref } from "react";
import type { Hand } from "../engine/types.js";
import type { HintFrame, HintPiece } from "../hint/frame.js";
import { defaultMessages, type Messages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { Button } from "./Button.js";
import { classNames, customProperties, Root, type Theme } from "./root.js";

/** What a host can ask of a rendered hint panel. */
export interface HintPanelHandle {
  /** Moves the keyboard focus to the button that leads on: Next, or Apply on the last frame. */
  focus(): void;
  /** Whether the keyboard focus is inside the panel. */
  hasFocus(): boolean;
}

/** The properties of `HintPanel`. */
export interface HintPanelProps {
  /**
   * The frames of the open hint, as `hintFrames` returns them. With `null`
   * or without frames the panel is closed: it takes no room and keeps only
   * its live region, so that the first frame of the next hint is announced.
   * Keep the list stable while the hint is open: another list is another
   * hint, for which the panel starts with a height of its own.
   */
  frames: readonly HintFrame[] | null;
  /** The frame to show, counted from zero. */
  index: number;
  /** Back or Next was pressed. */
  onIndexChange: (index: number) => void;
  /** The button of the last frame was pressed. */
  onApply: () => void;
  onClose: () => void;
  /** The label of the button of the last frame. Default: `messages.hints.apply`. */
  applyLabel?: string | undefined;
  symbols?: SymbolSet | undefined;
  messages?: Messages | undefined;
  /** Used when the panel is not rendered inside another component of the player. */
  theme?: Theme | undefined;
  className?: string | undefined;
  ref?: Ref<HintPanelHandle> | undefined;
}

/**
 * A side of an element in pixels, as it is laid out, whatever a transition
 * draws meanwhile. `NaN` where nothing is laid out, as in a test.
 */
function laidOut(element: Element, side: "width" | "height"): number {
  return Number.parseFloat(getComputedStyle(element)[side]);
}

/** Lets the style sheet hold the panel to the height that it has now, as the least one. */
function keepHeight(panel: HTMLElement) {
  const height = laidOut(panel, "height");
  if (height > 0) panel.style.setProperty("--guchopa-hint-kept", `${height}px`);
}

function forgetHeight(panel: HTMLElement) {
  panel.style.removeProperty("--guchopa-hint-kept");
}

/** One hand in a list of the panel, or the place of a cell that holds none. */
function Slot({
  hand,
  symbols,
  placed = false,
  agreeing = false,
}: {
  hand: Hand | null;
  symbols: SymbolSet;
  placed?: boolean;
  agreeing?: boolean;
}) {
  return (
    <span
      className="guchopa-hint-slot"
      data-placed={placed || undefined}
      data-agreeing={agreeing || undefined}
    >
      {hand !== null && (
        <span className="guchopa-hand" data-hand={hand}>
          {symbols.hands[hand].render()}
        </span>
      )}
    </span>
  );
}

/** Ways to fill a line, one row of hands for each. */
function Rows({
  rows,
  symbols,
  isPlaced,
  isAgreeing = () => false,
}: {
  rows: readonly { hands: readonly (Hand | null)[]; label: string }[];
  symbols: SymbolSet;
  isPlaced: (position: number) => boolean;
  isAgreeing?: (position: number) => boolean;
}) {
  const size = Math.max(0, ...rows.map((row) => row.hands.length));
  return (
    <div className="guchopa-hint-completions" style={customProperties({ "--guchopa-n": size })}>
      {rows.map((row, index) => (
        <div key={index} className="guchopa-hint-completion" role="img" aria-label={row.label}>
          {row.hands.map((hand, position) => (
            <Slot
              key={position}
              hand={hand}
              symbols={symbols}
              placed={isPlaced(position)}
              agreeing={isAgreeing(position)}
            />
          ))}
        </div>
      ))}
    </div>
  );
}

function Piece({ piece, symbols }: { piece: HintPiece; symbols: SymbolSet }) {
  switch (piece.kind) {
    case "text":
      return <p className="guchopa-hint-paragraph">{piece.text}</p>;
    case "conclusion":
      return <p className="guchopa-hint-conclusion">{piece.text}</p>;
    case "list":
      return (
        <ul className="guchopa-hint-list">
          {piece.items.map((item, index) => (
            <li key={index}>{item}</li>
          ))}
        </ul>
      );
    case "completions":
      return (
        <Rows
          rows={piece.rows}
          symbols={symbols}
          isPlaced={(position) => piece.placed.includes(position)}
          isAgreeing={(position) => piece.agreeing.includes(position)}
        />
      );
    case "fits":
      return (
        <Rows
          rows={piece.rows}
          symbols={symbols}
          isPlaced={(position) => piece.placed.includes(position)}
        />
      );
    case "units":
      return (
        <div className="guchopa-hint-units">
          {piece.units.map((unit, index) => (
            <div key={index} className="guchopa-hint-unit" role="group" aria-label={unit.name}>
              <span className="guchopa-hint-unit-name" aria-hidden="true">
                {unit.name}
              </span>
              {unit.ways.map((way, at) => (
                <div
                  key={at}
                  className="guchopa-hint-way"
                  role="img"
                  aria-label={way.label}
                  data-status={way.status}
                >
                  {way.hands.map((hand, position) => (
                    <Slot
                      key={position}
                      hand={hand}
                      symbols={symbols}
                      // The number counts these, and the other hands step back.
                      placed={hand !== piece.hand}
                    />
                  ))}
                  <span className="guchopa-hint-count">{way.count}</span>
                </div>
              ))}
            </div>
          ))}
        </div>
      );
  }
}

/**
 * Shows a hint one frame at a time, with buttons to step back and forth, to
 * apply the hint from its last frame and to close it. The panel is part of
 * the page, not a dialog: it belongs under the board or beside it, so the
 * board stays usable while the hint is read. When a frame does not fit into
 * the window, the page scrolls just far enough to show the panel. When the
 * panel is given less height than a frame needs, the text of the frame
 * scrolls inside it and the buttons stay in view.
 *
 * The buttons lie under the text, and texts differ in length. So that the
 * buttons do not wander while a hint is read, the panel never gets shorter as
 * long as the hint is open: it keeps the largest height that one of its
 * frames has had so far.
 *
 * Assistive technology hears every frame, because the text sits in a live
 * region that exists before the first frame arrives. Render the panel for
 * as long as hints can be asked for, and pass `frames` while one is open.
 */
export function HintPanel({
  frames,
  index,
  onIndexChange,
  onApply,
  onClose,
  applyLabel,
  symbols = handSymbols,
  messages = defaultMessages,
  theme,
  className,
  ref,
}: HintPanelProps) {
  const { hints } = messages;
  const root = useRef<HTMLDivElement>(null);
  const text = useRef<HTMLDivElement>(null);
  const leading = useRef<HTMLButtonElement>(null);
  /** The width of the panel when it last kept its height: at another one the lines break anew. */
  const keptAt = useRef<number>(NaN);
  const [scrolls, setScrolls] = useState(false);

  useImperativeHandle(
    ref,
    () => ({
      focus() {
        leading.current?.focus();
      },
      hasFocus() {
        return root.current?.contains(document.activeElement) ?? false;
      },
    }),
    [],
  );

  const total = frames?.length ?? 0;
  const position = Math.min(Math.max(index, 0), total - 1);
  const frame = frames?.[position];
  const last = position === total - 1;

  // A frame can be longer than the one before it. The page scrolls as little
  // as it takes to keep the whole panel, with its buttons, in view.
  const open = frame !== undefined;

  // The height that the frames of a hint have needed goes with the hint.
  useLayoutEffect(() => {
    const panel = root.current;
    if (panel === null || !open) return;
    return () => {
      forgetHeight(panel);
    };
  }, [open, frames]);

  // The panel keeps the height that it has with this frame, which is never
  // less than the one that it kept before. A text that scrolls starts at its
  // top, and the keyboard can reach it.
  useLayoutEffect(() => {
    const panel = root.current;
    const region = text.current;
    if (panel === null || region === null || !open) return;
    region.scrollTop = 0;
    const keep = () => {
      keepHeight(panel);
      keptAt.current = laidOut(panel, "width");
    };
    const measure = () => {
      setScrolls(region.scrollHeight > region.clientHeight + 1);
    };
    keep();
    measure();
    if (typeof ResizeObserver === "undefined") return;
    // The room of the text changes with the window and with the host. Another
    // width, as after a turn of the phone, gives every frame another height,
    // so the panel starts over from the frame on show; in the next frame of
    // the page, because an observer must not resize what it observes.
    let turn = 0;
    const observer = new ResizeObserver(() => {
      measure();
      if (Object.is(laidOut(panel, "width"), keptAt.current)) return;
      cancelAnimationFrame(turn);
      turn = requestAnimationFrame(() => {
        forgetHeight(panel);
        keep();
      });
    });
    observer.observe(region);
    return () => {
      cancelAnimationFrame(turn);
      observer.disconnect();
    };
  }, [open, frames, position]);

  useEffect(() => {
    if (open) root.current?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [open, position]);

  return (
    <Root
      ref={root}
      theme={theme}
      className={classNames("guchopa-hint", className)}
      role={frame === undefined ? undefined : "region"}
      aria-label={frame === undefined ? undefined : hints.panel}
      data-open={frame !== undefined || undefined}
    >
      <div
        ref={text}
        className="guchopa-hint-text"
        aria-live="polite"
        aria-atomic="true"
        tabIndex={open && scrolls ? 0 : undefined}
        data-scrolls={(open && scrolls) || undefined}
      >
        {frame !== undefined && (
          <div key={position} className="guchopa-hint-frame" data-kind={frame.kind}>
            <p className="guchopa-hint-head">
              <span className="guchopa-hint-title">{frame.title}</span>
              {total > 1 && (
                <span className="guchopa-hint-progress">{hints.progress(position + 1, total)}</span>
              )}
            </p>
            {frame.pieces.map((piece, at) => (
              <Piece key={at} piece={piece} symbols={symbols} />
            ))}
          </div>
        )}
      </div>
      {frame !== undefined && (
        <div className="guchopa-hint-actions">
          {total > 1 && (
            <Button
              disabled={position === 0}
              onPress={() => {
                onIndexChange(position - 1);
              }}
            >
              {hints.back}
            </Button>
          )}
          <Button
            ref={leading}
            variant="primary"
            onPress={() => {
              if (last) onApply();
              else onIndexChange(position + 1);
            }}
          >
            {last ? (applyLabel ?? hints.apply) : hints.next}
          </Button>
          <span className="guchopa-hint-spacer" />
          <Button variant="quiet" onPress={onClose}>
            {hints.close}
          </Button>
        </div>
      )}
    </Root>
  );
}
