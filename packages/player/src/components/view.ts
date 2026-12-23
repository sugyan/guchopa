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
  /** The height that the window shows of it, without what the host says is covered. */
  free: number;
}

/** A `scroll-padding` in pixels. It can be a share of the scroller, or `auto`. */
function pixels(padding: string, shown: number): number {
  const value = Number.parseFloat(padding);
  if (Number.isNaN(value)) return 0;
  return padding.endsWith("%") ? (shown * value) / 100 : value;
}

/** The view of a scroller. Its `scroll-padding` is that of the element `styled`. */
function viewIn(scroller: Element, shown: number, styled = scroller): View {
  const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(styled);
  const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
  return { scroller, shown, free: Math.min(shown, window.innerHeight) - covered };
}

/**
 * The view that an element is in: that of the nearest box around it which
 * has more content than it shows, or else that of the window. A box that
 * could scroll but grows with its content is none of them. To learn what is
 * going to scroll once the content has grown, make it grow first.
 */
export function viewOf(element: Element): View {
  const { documentElement: page, body } = document;
  for (let box = element.parentElement; box !== null && box !== page; box = box.parentElement) {
    // The window takes the overflow of the body, unless the page has one of its own.
    if (box === body && getComputedStyle(page).overflow === "visible") break;
    const { overflowY } = getComputedStyle(box);
    const scrolls = overflowY === "auto" || overflowY === "scroll";
    if (scrolls && box.scrollHeight > box.clientHeight) return viewIn(box, box.clientHeight);
  }
  // A page without a doctype scrolls as its body, and has its `scroll-padding` all the same.
  return viewIn(document.scrollingElement ?? page, window.innerHeight, page);
}
