/*
 * How the player scrolls the page of its host.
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
