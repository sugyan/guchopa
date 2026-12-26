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
/**
* The view of what shows so many pixels of its content from `top` to `bottom`
* in the window, with the `scroll-padding` of an element.
*/
function viewIn(shown, styled, { top, bottom }) {
	const { scrollPaddingTop, scrollPaddingBottom } = getComputedStyle(styled);
	const covered = pixels(scrollPaddingTop, shown) + pixels(scrollPaddingBottom, shown);
	const height = Math.min(shown, window.innerHeight);
	return {
		height,
		free: covered < height / 2 ? height - covered : height,
		top: Math.max(0, top),
		bottom: Math.min(bottom, window.innerHeight)
	};
}
/** What an element lies in on the page. In a shadow tree that can be an element outside of it. */
function parentOf(element) {
	const root = element.getRootNode();
	const host = root instanceof ShadowRoot ? root.host : null;
	return element.assignedSlot ?? element.parentElement ?? host;
}
/** Whether an element lies in another one on the page, or is that one. */
function liesIn(element, other) {
	for (let around = element; around !== null; around = parentOf(around)) if (around === other) return true;
	return false;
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
		if (scrolls(box)) return viewIn(box.clientHeight, box, box.getBoundingClientRect());
		if (isFixed(box)) break;
	}
	const { innerHeight } = window;
	return viewIn(innerHeight, document.documentElement, {
		top: 0,
		bottom: innerHeight
	});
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
* How many pixels of the window a pixel of the layout takes in an element. A
* host can draw the player larger or smaller than it is laid out, as with a
* scale in the `transform` of a dialog.
*/
function scaleOf(element) {
	const drawn = element.getBoundingClientRect().height;
	const laidOut = element.offsetHeight;
	if (drawn === 0 || laidOut === 0 || Math.abs(drawn - laidOut) < 1) return 1;
	return drawn / laidOut;
}
/** Remembers where a box is scrolled to or, without a box, the window. */
function placeIn(box) {
	const scroller = box ?? document.scrollingElement;
	const shown = box?.clientHeight ?? window.innerHeight;
	const scrolled = () => scroller?.scrollTop ?? window.scrollY;
	/** How far down the content the page can be scrolled. */
	const end = () => (scroller ?? document.documentElement).scrollHeight - shown;
	const top = scrolled();
	const [fromEnd, away] = top < 0 ? [true, 1] : [false, 0];
	const place = fromEnd ? end() + top : top;
	const goal = () => fromEnd ? place - end() : place;
	const beyond = () => place + away - end();
	const lost = () => fromEnd && scrolled() !== goal();
	const goBack = () => {
		(scroller ?? window).scrollTo({
			top: goal(),
			behavior: "instant"
		});
		return fromEnd ? beyond() : place - scrolled();
	};
	return {
		beyond,
		lost,
		goBack
	};
}
/**
* Remembers where the page around an element is scrolled to: every box that
* is scrolled at all, from the inside to the outside, and the window. The
* nearest one alone would not do: a box that hides what sticks out of it often
* has a few pixels to scroll, which only `show` ever does, and it is the page
* around it that has to stay.
*/
function placesAround(element) {
	return [...boxesAround(element).filter(({ scrollTop }) => scrollTop !== 0).map((box) => placeIn(box)), placeIn()];
}
/**
* Does something that makes the page around an element longer for a moment.
* A list that starts at its end can lose its place by that and is scrolled
* back. Everything else is left to the browser: it holds the place of a page
* that starts at its top, and it also remembers where that was before the
* window got too high for it, but only until a script scrolls the page.
*/
function keepPlace(element, change) {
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
function showWithRoom(element, room, leave) {
	show(element);
	const first = placesAround(element);
	leave(room);
	for (const place of first) place.goBack();
	show(element);
	const places = placesAround(element);
	const guesses = places.map((place) => Math.max(0, Math.ceil(room + place.beyond())));
	/** Goes back with so much room, everywhere. Returns how much of the way is missing in each place. */
	const goBackWith = (tried) => {
		leave(tried);
		return places.map((place) => place.goBack());
	};
	const at = goBackWith(0).findIndex((short) => short >= 1);
	const place = places[at];
	if (place === void 0) return;
	let left = guesses[at] ?? 0;
	/** Tries so much room: how much more it takes or, below zero, how much of it is not needed. */
	const missing = (tried) => {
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
export { focusInView, inReach, keepPlace, liesIn, scaleOf, show, showWithRoom, viewOf };
