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
}

/** A `scroll-padding` in pixels. It can be a share of what scrolls, or `auto`. */
function pixels(padding: string, shown: number): number {
  const value = Number.parseFloat(padding);
  if (Number.isNaN(value)) return 0;
  return padding.endsWith("%") ? (shown * value) / 100 : value;
}

/** The view of what shows so many pixels of its content, with the `scroll-padding` of an element. */
function viewIn(shown: number, styled: Element): View {
  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(styled);
  const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
  const height = Math.min(shown, window.innerHeight);
  // Half of the view and more is no bar, but where the page wants to have what it jumps to.
  const free = covered < height / 2 ? height - covered : height;
  return { height, free };
}

/** What an element lies in on the page. In a shadow tree that can be an element outside of it. */
function parentOf(element: Element): Element | null {
  const root = element.getRootNode();
  const host = root instanceof ShadowRoot ? root.host : null;
  return element.assignedSlot ?? element.parentElement ?? host;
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
    if (scrolls(box)) return viewIn(box.clientHeight, box);
    if (isFixed(box)) break;
  }
  // The window has the `scroll-padding` of the root element, also where the body stands for the page.
  return viewIn(window.innerHeight, document.documentElement);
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
 * Keeps the page around an element where it is scrolled to, with as little
 * room under the content as that takes. So much room is there now, and
 * `leave` gets all that is to be there, in pixels.
 *
 * Only the page itself can say how little that is. What scrolls need not get
 * longer by the room, as when the player stands in a dialog with a fixed
 * place over the page, or not by all of it, as on a page that is zoomed. So
 * the page has to come to its place without any room first, which is the end
 * of it wherever room would change nothing. Then comes a guess, since a
 * content that is lower than what shows it does not tell how much lower it
 * is, and the guess is put right a few times at most. When the place is still
 * out of reach, no room is left.
 */
export function keepPlace(element: Element, room: number, leave: (room: number) => void) {
  // The nearest box that is scrolled at all is what the end of the content could push back. That
  // can be one which only `show` scrolls. A page without a doctype scrolls as its body, and where
  // that body has an overflow of its own as well, no element stands for the window.
  const box = boxesAround(element).find(({ scrollTop }) => scrollTop !== 0);
  const scroller = box ?? document.scrollingElement;
  const shown = box?.clientHeight ?? window.innerHeight;
  const scrolled = () => scroller?.scrollTop ?? window.scrollY;
  /** How far down the content the page can be scrolled. */
  const end = () => (scroller ?? document.documentElement).scrollHeight - shown;

  // A list that starts at its end (`column-reverse`) counts from there, below zero. The browser
  // holds its place while the content grows, but not at the very end.
  const top = scrolled();
  const fromEnd = top < 0;
  const place = fromEnd ? end() + top : top;
  let left = Math.max(0, Math.ceil(room + place - end()));

  /** Tries so much room: how much more it takes or, below zero, how much of it is not needed. */
  const missing = (tried: number): number => {
    leave(tried);
    const beyond = place - end();
    (scroller ?? window).scrollTo({ top: fromEnd ? beyond : place, behavior: "instant" });
    const short = fromEnd ? beyond + 1 : place - scrolled();
    // The place may be off by the part of a pixel that a page does not scroll by.
    if (short >= 1) return Math.ceil(short);
    return Math.min(0, Math.ceil(fromEnd ? short : beyond));
  };
  if (missing(0) <= 0) return;
  let more = missing(left);
  for (let tries = 0; tries < 3 && more !== 0; tries += 1) {
    left += more;
    more = missing(left);
  }
  if (more > 0) missing(0);
}
