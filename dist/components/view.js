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
/** A `scroll-padding` in pixels. It can be a share of what scrolls, or `auto`. */
function pixels(padding, shown) {
	const value = Number.parseFloat(padding);
	if (Number.isNaN(value)) return 0;
	return padding.endsWith("%") ? shown * value / 100 : value;
}
/** The view of what shows so many pixels of its content, with the `scroll-padding` of an element. */
function viewIn(shown, styled) {
	const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(styled);
	const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
	const height = Math.min(shown, window.innerHeight);
	return {
		height,
		free: covered < height / 2 ? height - covered : height
	};
}
/** What an element lies in on the page. In a shadow tree that can be an element outside of it. */
function parentOf(element) {
	const root = element.getRootNode();
	const host = root instanceof ShadowRoot ? root.host : null;
	return element.assignedSlot ?? element.parentElement ?? host;
}
/** The boxes around an element whose overflow is their own, from the inside to the outside. */
function boxesAround(element) {
	const { documentElement: page, body } = document;
	const boxes = [];
	for (let box = parentOf(element); box !== null && box !== page; box = parentOf(box)) {
		if (box === body && getComputedStyle(page).overflow === "visible") break;
		boxes.push(box);
	}
	return boxes;
}
/** Whether a box can be scrolled by hand, up or down. One that has grown with its content cannot. */
function scrolls(box) {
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
function isFixed(box) {
	if (getComputedStyle(box).position !== "fixed") return false;
	const { offsetParent } = box;
	return offsetParent === null || offsetParent === document.body;
}
/**
* The view that an element is in: that of the nearest box around it that
* scrolls, or else that of the window. To learn what is going to scroll once
* the content has grown, make it grow first.
*/
function viewOf(element) {
	for (const box of boxesAround(element)) {
		if (scrolls(box)) return viewIn(box.clientHeight, box);
		if (isFixed(box)) break;
	}
	return viewIn(window.innerHeight, document.documentElement);
}
/**
* Whether the lower end of an element could be scrolled to if the element
* were so many pixels high. It could on every page that scrolls, however long
* that page is for other reasons, but not in a box that has a fixed place or
* cuts off what is too much.
*/
function inReach(element, height) {
	const lowest = element.getBoundingClientRect().top + height;
	for (const box of boxesAround(element)) {
		if (scrolls(box)) return true;
		if (isFixed(box)) return false;
		const { overflowY } = getComputedStyle(box);
		if (overflowY === "clip" && lowest > box.getBoundingClientRect().bottom) return false;
		if (overflowY === "hidden" && height > box.clientHeight) return false;
	}
	return true;
}
/**
* Remembers where the page around an element is scrolled to. That is a matter
* of the nearest box that is scrolled at all, which can be one that only
* `show` scrolls, or else of the window.
*/
function placeOf(element) {
	const box = boxesAround(element).find(({ scrollTop }) => scrollTop !== 0);
	const scroller = box ?? document.scrollingElement;
	const shown = box?.clientHeight ?? window.innerHeight;
	const scrolled = () => scroller?.scrollTop ?? window.scrollY;
	/** How far down the content the page can be scrolled. */
	const end = () => (scroller ?? document.documentElement).scrollHeight - shown;
	const top = scrolled();
	const [fromEnd, away] = top < 0 ? [true, 1] : [false, 0];
	const place = fromEnd ? end() + top : top;
	const beyond = () => place + away - end();
	const goBack = () => {
		const goal = fromEnd ? place - end() : place;
		(scroller ?? window).scrollTo({
			top: goal,
			behavior: "instant"
		});
		return fromEnd ? beyond() : place - scrolled();
	};
	return {
		beyond,
		goBack
	};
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
* end of it wherever room would change nothing. Then comes a guess, since a
* content that is lower than what shows it does not tell how much lower it
* is, and the guess is put right a few times at most. When the place is still
* out of reach, no room is left.
*/
function showWithRoom(element, room, leave) {
	show(element);
	const first = placeOf(element);
	leave(room);
	first.goBack();
	show(element);
	const place = placeOf(element);
	let left = Math.max(0, Math.ceil(room + place.beyond()));
	/** Tries so much room: how much more it takes or, below zero, how much of it is not needed. */
	const missing = (tried) => {
		leave(tried);
		const short = place.goBack();
		return short >= 1 ? Math.ceil(short) : Math.min(0, Math.ceil(place.beyond()));
	};
	if (missing(0) <= 0) return;
	let more = missing(left);
	for (let tries = 0; tries < 3 && more !== 0; tries += 1) {
		left += more;
		more = missing(left);
	}
	if (more > 0) missing(0);
}
export { focusInView, inReach, show, showWithRoom, viewOf };
