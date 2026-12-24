// src/components/view.ts
/**
* Scrolls as little as it takes to show an element. It is done at once, also
* on a page that asks for smooth scrolling: what is measured or scrolled to
* next has to find the page where it will stay.
*/
function show(element) {
	element?.scrollIntoView({
		block: "nearest",
		inline: "nearest",
		behavior: "instant"
	});
}
/** Moves the keyboard focus to an element and shows it as `show` does. */
function focusInView(element) {
	element?.focus({ preventScroll: true });
	show(element);
}
/** A `scroll-padding` in pixels. It can be a share of the scroller, or `auto`. */
function pixels(padding, shown) {
	const value = Number.parseFloat(padding);
	if (Number.isNaN(value)) return 0;
	return padding.endsWith("%") ? shown * value / 100 : value;
}
function viewIn(scroller, shown) {
	const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(scroller);
	const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
	return {
		scroller,
		shown,
		free: Math.min(shown, window.innerHeight) - covered
	};
}
/**
* The view that an element is in: that of the nearest box around it which
* has more content than it shows, or else that of the window. A box that
* could scroll but grows with its content is none of them. To learn what is
* going to scroll once the content has grown, make it grow first.
*/
function viewOf(element) {
	const { documentElement: page, body } = document;
	for (let box = element.parentElement; box !== null && box !== page; box = box.parentElement) {
		if (box === body && getComputedStyle(page).overflow === "visible") break;
		const { overflowY } = getComputedStyle(box);
		if ((overflowY === "auto" || overflowY === "scroll") && box.scrollHeight > box.clientHeight) return viewIn(box, box.clientHeight);
	}
	return viewIn(page, window.innerHeight);
}
export { focusInView, show, viewOf };
