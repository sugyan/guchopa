/**
 * Scrolls as little as it takes to show an element. It is done at once, also
 * on a page that asks for smooth scrolling: what is measured or scrolled to
 * next has to find the page where it will stay.
 */
export declare function show(element: Element | null): void;
/** Moves the keyboard focus to an element and shows it as `show` does. */
export declare function focusInView(element: HTMLElement | null): void;
/** What is in view of the page around an element. */
export interface View {
    /** What scrolls: a box of the host, or the element that stands for the page. */
    scroller: Element;
    /** How much of its content the scroller shows at once, in pixels. */
    shown: number;
    /** The height that the window shows of it, without what the host says is covered. */
    free: number;
}
/**
 * The view that an element is in: that of the nearest box around it which
 * has more content than it shows, or else that of the window. A box that
 * could scroll but grows with its content is none of them. To learn what is
 * going to scroll once the content has grown, make it grow first.
 */
export declare function viewOf(element: Element): View;
