/*
 * How the player scrolls the page of its host, and what of that page is in
 * view: a host may scroll the window, or put the player into a box that
 * scrolls by itself, such as the part of an app under a bar of its own.
 */

/**
 * Scrolls as little as it takes to show an element. It is done at once, also
 * on a page that asks for smooth scrolling: what is measured or scrolled to
 * next has to find the page where it will stay.
 */
export function show(element: Element | null) {
  element?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "instant" });
}

/** Moves the keyboard focus to an element and shows it as `show` does. */
export function focusInView(element: HTMLElement | null) {
  element?.focus({ preventScroll: true });
  show(element);
}

/** What is in view of the page around an element. */
export interface View {
  /** What scrolls: a box of the host, or the element that stands for the page. */
  scroller: Element;
  /** How much of its content the scroller shows at once, in pixels. */
  shown: number;
  /** The height that the window shows of it. */
  height: number;
  /** That height without what the host says is covered. */
  free: number;
  /** Whether the element has a fixed place in the window, which nothing scrolls. */
  fixed: boolean;
}

/** A `scroll-padding` in pixels. It can be a share of the scroller, or `auto`. */
function pixels(padding: string, shown: number): number {
  const value = Number.parseFloat(padding);
  if (Number.isNaN(value)) return 0;
  return padding.endsWith("%") ? (shown * value) / 100 : value;
}

/** The view of a scroller. Its `scroll-padding` is that of the element `styled`. */
function viewIn(scroller: Element, shown: number, styled = scroller, fixed = false): View {
  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(styled);
  const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
  const height = Math.min(shown, window.innerHeight);
  // Half of the view and more is no bar, but where the page wants to have what it jumps to.
  const free = covered < height / 2 ? height - covered : height;
  return { scroller, shown, height, free, fixed };
}

/**
 * The view that an element is in: that of the nearest box around it which
 * has more content than it shows, or else that of the window. A box that
 * could scroll but grows with its content is none of them. To learn what is
 * going to scroll once the content has grown, make it grow first.
 */
export function viewOf(element: Element): View {
  const { documentElement: page, body } = document;
  let fixed = false;
  for (let box = element.parentElement; box !== null && box !== page; box = box.parentElement) {
    // The window takes the overflow of the body, unless the page has one of its own.
    if (box === body && getComputedStyle(page).overflow === "visible") break;
    const { overflowY, position } = getComputedStyle(box);
    const scrolls = overflowY === "auto" || overflowY === "scroll";
    if (scrolls && box.scrollHeight > box.clientHeight) return viewIn(box, box.clientHeight);
    // No box around this one moves it either.
    fixed = position === "fixed";
    if (fixed) break;
  }
  // A page without a doctype scrolls as its body, and has its `scroll-padding` all the same.
  return viewIn(document.scrollingElement ?? page, window.innerHeight, page, fixed);
}

/**
 * Scrolls a view to a place that its content may end too early for. Where it
 * does, room is left under the content: `leave` gets all of it in pixels.
 *
 * Only the page itself can say how much room that takes. What scrolls need
 * not get longer by the room, as when the player stands in a dialog with a
 * fixed place over the page, or not by all of it, as on a page that is
 * zoomed. So the place is tried without any room first, which is the end of
 * it wherever room would change nothing. Then comes a guess, since a content
 * that is lower than its scroller does not tell how much lower it is, and
 * the guess is put right twice at most. When the place is still out of
 * reach, no room is left.
 */
export function reach(
  { scroller, shown }: View,
  place: number,
  guess: number,
  leave: (room: number) => void,
) {
  /** Tries so much room: how much more it takes or, below zero, how much of it is not needed. */
  const missing = (room: number): number => {
    leave(room);
    scroller.scrollTo({ top: place, behavior: "instant" });
    const short = place - scroller.scrollTop;
    // The place may be off by the part of a pixel that a page does not scroll by.
    if (short >= 1) return Math.ceil(short);
    return Math.min(0, Math.ceil(place + shown - scroller.scrollHeight));
  };
  if (missing(0) <= 0) return;
  let room = Math.max(0, guess);
  let more = missing(room);
  for (let tries = 0; tries < 2 && more !== 0; tries += 1) {
    room += more;
    more = missing(room);
  }
  if (more > 0) missing(0);
}
