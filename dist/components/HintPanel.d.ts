import { type Ref } from "react";
import type { HintFrame } from "../hint/frames.js";
import { type Messages } from "../messages.js";
import type { SymbolSet } from "../symbols/types.js";
import { type Theme } from "./root.js";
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
 * Shows a hint one frame at a time, with buttons to step back and forth, to
 * apply the hint from its last frame and to close it. The panel is part of
 * the page, not a dialog: it belongs under the board or beside it, so the
 * board stays usable while the hint is read. When a frame does not fit into
 * the window, the page scrolls just far enough to show the panel. When the
 * panel is given less height than a frame needs, the text of the frame
 * scrolls inside it and the buttons stay in view.
 *
 * Assistive technology hears every frame, because the text sits in a live
 * region that exists before the first frame arrives. Render the panel for
 * as long as hints can be asked for, and pass `frames` while one is open.
 */
export declare function HintPanel({ frames, index, onIndexChange, onApply, onClose, applyLabel, symbols, messages, theme, className, ref, }: HintPanelProps): import("react").JSX.Element;
