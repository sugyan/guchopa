import type { MouseEvent, PointerEvent, SyntheticEvent } from "react";

/**
 * How far a finger may travel between touching down and lifting for the
 * gesture to still count as a tap, in CSS pixels. Farther than that, the
 * player was scrolling or changed their mind.
 */
const TAP_SLOP = 10;

/**
 * How long after a tap the clicks that browsers synthesise for it are
 * ignored, in milliseconds.
 */
const CLICK_SUPPRESSION_MS = 500;

interface Touch {
  element: Element;
  x: number;
  y: number;
}

// Both live at module scope: a touch can end after the component rendered
// again, and the synthesised click may be delivered to another element.
const touches = new Map<number, Touch>();
let suppressClicksUntil = 0;

/** The event handlers that `tapHandlers` produces. Spread them onto an element. */
export interface TapHandlers {
  onPointerDown: (event: PointerEvent) => void;
  onPointerUp: (event: PointerEvent) => void;
  onPointerCancel: (event: PointerEvent) => void;
  onClick: (event: MouseEvent) => void;
}

/**
 * Makes taps reliable on touch screens: every tap counts exactly once, also
 * when taps follow each other quickly.
 *
 * Touch and pen input is handled from the pointer events themselves. A tap is
 * a pointer that goes down on an element and up again close by without the
 * browser cancelling it, so starting to scroll on the board changes nothing.
 * This path does not depend on `click`, which some mobile browsers drop or
 * deliver to the previously tapped element when taps come in quick
 * succession. The click that follows a handled tap is ignored.
 *
 * A mouse keeps the usual behaviour: it acts on `click`, as do keyboards and
 * assistive technology that activate an element.
 *
 * `find` returns the element a pointer event belongs to, or `null` when the
 * event did not hit anything that can be tapped; `onTap` receives that
 * element.
 */
export function tapHandlers(
  find: (event: SyntheticEvent) => Element | null,
  onTap: (element: Element) => void,
): TapHandlers {
  return {
    onPointerDown(event) {
      if (event.pointerType === "mouse" || event.button !== 0) return;
      const element = find(event);
      if (element !== null) {
        touches.set(event.pointerId, { element, x: event.clientX, y: event.clientY });
      }
    },
    onPointerUp(event) {
      const touch = touches.get(event.pointerId);
      if (touch === undefined) return;
      touches.delete(event.pointerId);
      if (Math.hypot(event.clientX - touch.x, event.clientY - touch.y) > TAP_SLOP) return;
      suppressClicksUntil = performance.now() + CLICK_SUPPRESSION_MS;
      onTap(touch.element);
    },
    onPointerCancel(event) {
      touches.delete(event.pointerId);
    },
    onClick(event) {
      if (performance.now() < suppressClicksUntil) return;
      const element = find(event);
      if (element !== null) onTap(element);
    },
  };
}
