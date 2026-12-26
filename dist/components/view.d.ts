/**
 * Scrolls as little as it takes to show an element. It is done at once, also
 * on a page that asks for smooth scrolling: what is measured or scrolled to
 * next has to find the page where it will stay.
 */
export declare function show(element: Element | null): void;
/** Moves the keyboard focus to an element and shows it as `show` does. */
export declare function focusInView(element: HTMLElement | null): void;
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
/** Whether an element lies in another one on the page, or is that one. */
export declare function liesIn(element: Element, other: Element): boolean;
/**
 * The view that an element is in: that of the nearest box around it that
 * scrolls, or else that of the window. To learn what is going to scroll once
 * the content has grown, make it grow first.
 */
export declare function viewOf(element: Element): View;
/**
 * Whether the lower end of an element could be scrolled to if the element
 * were so many pixels high. It could on every page that scrolls, however long
 * that page is for other reasons, but not in a box that has a fixed place or
 * cuts off what is too much.
 */
export declare function inReach(element: Element, height: number): boolean;
/**
 * How many pixels of the window a pixel of the layout takes in an element. A
 * host can draw the player larger or smaller than it is laid out, as with a
 * scale in the `transform` of a dialog.
 */
export declare function scaleOf(element: HTMLElement): number;
/**
 * Does something that makes the page around an element longer for a moment.
 * A list that starts at its end can lose its place by that and is scrolled
 * back. Everything else is left to the browser: it holds the place of a page
 * that starts at its top, and it also remembers where that was before the
 * window got too high for it, but only until a script scrolls the page.
 */
export declare function keepPlace(element: Element, change: () => void): void;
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
export declare function showWithRoom(element: Element, room: number, leave: (room: number) => void): void;
