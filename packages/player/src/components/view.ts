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

/** What is in view of the page around an element, in pixels. */
export interface View {
  /** The height that the window shows of what scrolls there. */
  height: number;
  /** That height without what the host says is covered. */
  free: number;
  /**
   * Where in the window that begins and ends, whatever of it is covered. What
   * scrolls there is seen between the two and nowhere else.
   */
  top: number;
  bottom: number;
}

type Edges = Pick<View, "top" | "bottom">;

/** A `scroll-padding` in pixels. It can be a share of what scrolls, or `auto`. */
function pixels(padding: string, shown: number): number {
  const value = Number.parseFloat(padding);
  if (Number.isNaN(value)) return 0;
  return padding.endsWith("%") ? (shown * value) / 100 : value;
}

/**
 * The view of what shows so many pixels of its content from `top` to `bottom`
 * in the window, with the `scroll-padding` of an element.
 */
function viewIn(shown: number, styled: Element, { top, bottom }: Edges): View {
  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(styled);
  const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
  const height = Math.min(shown, window.innerHeight);
  // Half of the view and more is no bar, but where the page wants to have what it jumps to.
  const free = covered < height / 2 ? height - covered : height;
  return { height, free, top: Math.max(0, top), bottom: Math.min(bottom, window.innerHeight) };
}

/** What an element lies in on the page. In a shadow tree that can be an element outside of it. */
function parentOf(element: Element): Element | null {
  const root = element.getRootNode();
  const host = root instanceof ShadowRoot ? root.host : null;
  return element.assignedSlot ?? element.parentElement ?? host;
}

/** Whether an element lies in another one on the page, or is that one. */
export function liesIn(element: Element, other: Element): boolean {
  for (let around: Element | null = element; around !== null; around = parentOf(around)) {
    if (around === other) return true;
  }
  return false;
}

/** The boxes around an element whose overflow is their own, from the inside to the outside. */
function boxesAround(element: Element): Element[] {
  const { documentElement: page, body } = document;
  const boxes: Element[] = [];
  for (let box = parentOf(element); box !== null && box !== page; box = parentOf(box)) {
    // The window takes the overflow of the body, unless the page has one of its own.
    if (box === body && getComputedStyle(page).overflow === "visible") break;
    boxes.push(box);
  }
  return boxes;
}

/** Whether a box can be scrolled by hand, up or down. One that has grown with its content cannot. */
function scrolls(box: Element): boolean {
  const { overflowY } = getComputedStyle(box);
  return (overflowY === "auto" || overflowY === "scroll") && box.scrollHeight > box.clientHeight;
}

/**
 * Whether a box has a fixed place in the window, so that nothing around it
 * scrolls it. In an element that has a `transform`, for example, the position
 * `fixed` means a place in that element, and the box scrolls with it. The
 * browser names that element as the parent for offsets; of a box with a place
 * in the window it names none, or the body.
 */
function isFixed(box: Element): boolean {
  if (getComputedStyle(box).position !== "fixed") return false;
  const { offsetParent } = box as HTMLElement;
  return offsetParent === null || offsetParent === document.body;
}

/**
 * The view that an element is in: that of the nearest box around it that
 * scrolls, or else that of the window. To learn what is going to scroll once
 * the content has grown, make it grow first.
 */
export function viewOf(element: Element): View {
  for (const box of boxesAround(element)) {
    if (scrolls(box)) return viewIn(box.clientHeight, box, box.getBoundingClientRect());
    if (isFixed(box)) break;
  }
  // The window has the `scroll-padding` of the root element, also where the body stands for the page.
  const { innerHeight } = window;
  return viewIn(innerHeight, document.documentElement, { top: 0, bottom: innerHeight });
}

/**
 * Whether the lower end of an element could be scrolled to if the element
 * were so many pixels high. It could on every page that scrolls, however long
 * that page is for other reasons, but not in a box that has a fixed place or
 * cuts off what is too much.
 */
export function inReach(element: Element, height: number): boolean {
  const lowest = element.getBoundingClientRect().top + height;
  for (const box of boxesAround(element)) {
    if (scrolls(box)) return true;
    if (isFixed(box)) return false;
    const { overflowY } = getComputedStyle(box);
    if (overflowY === "clip" && lowest > box.getBoundingClientRect().bottom) return false;
    // Nobody scrolls this one by hand, but `show` does.
    if (overflowY === "hidden" && height > box.clientHeight) return false;
  }
  return true;
}

/**
 * How many pixels of the window a pixel of the layout takes in an element. A
 * host can draw the player larger or smaller than it is laid out, as with a
 * scale in the `transform` of a dialog.
 */
export function scaleOf(element: HTMLElement): number {
  const drawn = element.getBoundingClientRect().height;
  const laidOut = element.offsetHeight;
  // The layout tells whole pixels only, so less than one between the two is no scale.
  if (drawn === 0 || laidOut === 0 || Math.abs(drawn - laidOut) < 1) return 1;
  return drawn / laidOut;
}

/** Where a box, or the window, is scrolled to. */
interface Place {
  /** How much content is missing under what is in view there; below zero, how much is left. */
  beyond: () => number;
  /** Whether this is a list that starts at its end and has been moved away from there. */
  lost: () => boolean;
  /** Scrolls there again. Returns how much of the way there is missing, in pixels. */
  goBack: () => number;
}

/** Remembers where a box is scrolled to or, without a box, the window. */
function placeIn(box?: Element): Place {
  // A page without a doctype scrolls as its body. Where that body has an overflow of its own as
  // well, no element stands for the window.
  const scroller = box ?? document.scrollingElement;
  const shown = box?.clientHeight ?? window.innerHeight;
  const scrolled = () => scroller?.scrollTop ?? window.scrollY;
  /** How far down the content the page can be scrolled. */
  const end = () => (scroller ?? document.documentElement).scrollHeight - shown;
  // A list that starts at its end (`column-reverse`) counts from there, below zero. The browser
  // holds its place while the content grows, but only if that is a pixel away from the very end.
  const top = scrolled();
  const [fromEnd, away] = top < 0 ? [true, 1] : [false, 0];
  const place = fromEnd ? end() + top : top;
  const goal = () => (fromEnd ? place - end() : place);
  const beyond = () => place + away - end();
  const lost = () => fromEnd && scrolled() !== goal();
  const goBack = () => {
    (scroller ?? window).scrollTo({ top: goal(), behavior: "instant" });
    return fromEnd ? beyond() : place - scrolled();
  };
  return { beyond, lost, goBack };
}

/**
 * Remembers where the page around an element is scrolled to: every box that
 * is scrolled at all, from the inside to the outside, and the window. The
 * nearest one alone would not do: a box that hides what sticks out of it often
 * has a few pixels to scroll, which only `show` ever does, and it is the page
 * around it that has to stay.
 */
function placesAround(element: Element): Place[] {
  const boxes = boxesAround(element).filter(({ scrollTop }) => scrollTop !== 0);
  return [...boxes.map((box) => placeIn(box)), placeIn()];
}

/**
 * Does something that makes the page around an element longer for a moment.
 * A list that starts at its end can lose its place by that and is scrolled
 * back. Everything else is left to the browser: it holds the place of a page
 * that starts at its top, and it also remembers where that was before the
 * window got too high for it, but only until a script scrolls the page.
 */
export function keepPlace(element: Element, change: () => void) {
  const places = placesAround(element);
  change();
  for (const place of places) if (place.lost()) place.goBack();
}

/**
 * Shows an element that the page may end too early for. Where it does, room
 * is left under the content, at most as much as is given and as little as it
 * takes: `leave` gets all that is to be there, in pixels.
 *
 * Only the page itself can say how little that is. What scrolls need not get
 * longer by the room, as when the player stands in a dialog with a fixed
 * place over the page, or not by all of it, as on a page that is zoomed. So
 * the page has to come back to its place without any room first, which is the
 * end of it wherever room would change nothing. Of the boxes that are scrolled
 * and the window, the room is for the first one that does not come back. Then
 * comes a guess, since a content that is lower than what shows it does not
 * tell how much lower it is, and the guess is put right a few times at most.
 * When the place is still out of reach, no room is left.
 */
export function showWithRoom(element: Element, room: number, leave: (room: number) => void) {
  // As far as the page goes by itself. A column with the position `sticky` goes along with the page
  // up to its own end, and each of the two steps brings it nearer to there.
  show(element);
  const first = placesAround(element);
  leave(room);
  // The browser keeps what is in view in its place, and that can be what the room pushes down.
  for (const place of first) place.goBack();
  show(element);
  const places = placesAround(element);
  const guesses = places.map((place) => Math.max(0, Math.ceil(room + place.beyond())));
  /** Goes back with so much room, everywhere. Returns how much of the way is missing in each place. */
  const goBackWith = (tried: number): number[] => {
    leave(tried);
    return places.map((place) => place.goBack());
  };
  // The place may be off by the part of a pixel that a page does not scroll by.
  const at = goBackWith(0).findIndex((short) => short >= 1);
  const place = places[at];
  if (place === undefined) return;
  let left = guesses[at] ?? 0;
  /** Tries so much room: how much more it takes or, below zero, how much of it is not needed. */
  const missing = (tried: number): number => {
    const short = goBackWith(tried)[at] ?? 0;
    return short >= 1 ? Math.ceil(short) : Math.min(0, Math.ceil(place.beyond()));
  };
  let more = missing(left);
  for (let tries = 0; tries < 3 && more !== 0; tries += 1) {
    left += more;
    more = missing(left);
  }
  if (more > 0) goBackWith(0);
}
