// src/testing/marked.ts
var OPENING = "⟦⟪";
var CLOSING = "⟧⟫";
function markedValue(value) {
	if (typeof value === "function") {
		const tell = value;
		return (...parts) => markedValue(tell(...parts));
	}
	if (Array.isArray(value)) return value.map(markedValue);
	if (typeof value === "object" && value !== null) return Object.fromEntries(Object.entries(value).map(([key, text]) => [key, markedValue(text)]));
	return typeof value === "string" ? `⟦${value}⟧` : value;
}
/**
* The same messages with every text between two marks, `⟦Undo⟧`, also those
* that a member returns when it is called. It goes through the set by itself
* and knows no member by its name.
*/
function markedMessages(messages) {
	return markedValue(messages);
}
/** The same drawings, with the name of every hand between two marks of its own, `⟪rock⟫`. */
function markedSymbols({ hands: [rock, paper, scissors] }) {
	return { hands: [
		{
			...rock,
			label: `⟪${rock.label}⟫`
		},
		{
			...paper,
			label: `⟪${paper.label}⟫`
		},
		{
			...scissors,
			label: `⟪${scissors.label}⟫`
		}
	] };
}
/**
* The attributes whose value is read or drawn as a text. The style sheet
* draws the last one between two items.
*/
var TEXT_ATTRIBUTES = [
	"alt",
	"aria-braillelabel",
	"aria-brailleroledescription",
	"aria-description",
	"aria-label",
	"aria-placeholder",
	"aria-roledescription",
	"aria-valuetext",
	"label",
	"placeholder",
	"title",
	"data-separator"
];
/** The elements whose content nobody reads. */
var SILENT = /* @__PURE__ */ new Set([
	"NOSCRIPT",
	"SCRIPT",
	"STYLE",
	"TEMPLATE"
]);
/** An element as the way to it names it, by its classes where it has some. */
function nameOf(element) {
	const classes = [...element.classList].map((name) => `.${name}`).join("");
	return `${element.localName}${classes}`;
}
/** The part of a text that is outside of all marks, and how many are open after it. */
function outside(text, open) {
	let rest = "";
	let depth = open;
	for (const character of text) if (OPENING.includes(character)) depth += 1;
	else if (CLOSING.includes(character)) depth -= 1;
	else if (depth <= 0) rest += character;
	return {
		rest,
		open: depth
	};
}
/**
* Whether what is outside of the marks may be there: nothing at all, white
* space, or a number that has its element or its attribute for itself. Next
* to a marked text even a space is one that the code has put there, between
* two texts that a language might want to join in another way.
*/
function isFree(rest, joined) {
	return rest === "" || !joined && /^[\d\s]*$/.test(rest);
}
/** Every text in an element, the element itself included: of the page and of its attributes. */
function textsIn(container) {
	const found = [];
	const visit = (element, above, before) => {
		if (SILENT.has(element.nodeName.toUpperCase())) return;
		const place = above === "" ? nameOf(element) : `${above} > ${nameOf(element)}`;
		for (const name of TEXT_ATTRIBUTES) {
			const text = element.getAttribute(name);
			if (text === null) continue;
			const { rest, open } = outside(text, 0);
			found.push({
				text,
				place: `${place} [${name}]`,
				rest,
				cutOff: open !== 0
			});
		}
		let open = before;
		let rest = "";
		let own = "";
		for (const node of element.childNodes) if (node.nodeType === Node.ELEMENT_NODE) visit(node, place, open);
		else if (node.nodeType === Node.TEXT_NODE) {
			const text = node.nodeValue ?? "";
			const next = outside(text, open);
			own += text;
			rest += next.rest;
			open = next.open;
		}
		found.push({
			text: own,
			place,
			rest,
			cutOff: open !== before
		});
	};
	visit(container, "", 0);
	return found;
}
/**
* Everything in an element, the element itself included, that a person sees or
* hears and that does not stand between the marks of `markedMessages` and
* `markedSymbols`: in the texts of the page, also those that are there for
* assistive technology alone, and in the attributes that are read aloud or
* drawn. Numbers and white space need no marks where they stand alone. A
* text may go on in the elements inside of it, as one does whose number is an
* element of its own.
*
* Render a component with the two marked sets, bring it into the state in
* question, and an empty list says that a host can replace every word of it.
* With `{ ...markedMessages(defaultMessages), ...own }` it is the other way
* round: what stands between marks is what the set `own` leaves in English.
*/
function unmarkedTexts(container) {
	return textsIn(container).filter(({ text, rest, cutOff }) => cutOff || !isFree(rest, rest !== text)).map(({ text, place }) => ({
		text,
		place
	}));
}
export { markedMessages, markedSymbols, unmarkedTexts };
