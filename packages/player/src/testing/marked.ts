/*
 * Tells on the page which texts come from a host. A set of messages whose
 * every text stands between two marks, and a set of symbols whose names do,
 * leave no mark on anything else: what a component writes by itself, and what
 * it puts together from several texts.
 */
import type { Messages } from "../messages.js";
import type { SymbolSet } from "../symbols/types.js";

const OPENING = "⟦⟪";
const CLOSING = "⟧⟫";

function markedValue(value: unknown): unknown {
  if (typeof value === "function") {
    const tell = value as (...parts: unknown[]) => unknown;
    return (...parts: unknown[]) => markedValue(tell(...parts));
  }
  if (Array.isArray(value)) return value.map(markedValue);
  if (typeof value === "object" && value !== null) {
    return Object.fromEntries(Object.entries(value).map(([key, text]) => [key, markedValue(text)]));
  }
  return typeof value === "string" ? `⟦${value}⟧` : value;
}

/**
 * The same messages with every text between two marks, `⟦Undo⟧`, also those
 * that a member returns when it is called. It goes through the set by itself
 * and knows no member by its name.
 */
export function markedMessages(messages: Messages): Messages {
  return markedValue(messages) as Messages;
}

/** The same drawings, with the name of every hand between two marks of its own, `⟪rock⟫`. */
export function markedSymbols({ hands: [rock, paper, scissors] }: SymbolSet): SymbolSet {
  return {
    hands: [
      { ...rock, label: `⟪${rock.label}⟫` },
      { ...paper, label: `⟪${paper.label}⟫` },
      { ...scissors, label: `⟪${scissors.label}⟫` },
    ],
  };
}

/**
 * Whether a text stands between two marks as a whole: one text of a marked
 * set, and not two of them side by side or one with something beside it.
 */
export function isMarked(text: string): boolean {
  const characters = [...text];
  let depth = 0;
  for (const [at, character] of characters.entries()) {
    if (OPENING.includes(character)) depth += 1;
    else if (CLOSING.includes(character)) depth -= 1;
    // Such a text is not outside of its marks before it ends.
    if (depth <= 0 && at < characters.length - 1) return false;
  }
  return depth === 0 && CLOSING.includes(characters.at(-1) ?? " ");
}

/** Something that a person sees or hears although no marked text says it. */
export interface UnmarkedText {
  /** The whole text that it is a part of. */
  text: string;
  /** Where that stands: the elements from the outside to the inside, and the attribute if it is one. */
  place: string;
}

/**
 * The attributes whose value is read or drawn as a text. The style sheet
 * draws the last one between two items.
 */
const TEXT_ATTRIBUTES = [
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
  "data-separator",
];

/** The elements whose content nobody reads. */
const SILENT = new Set(["NOSCRIPT", "SCRIPT", "STYLE", "TEMPLATE"]);

/** An element as the way to it names it, by its classes where it has some. */
function nameOf(element: Element): string {
  const classes = [...element.classList].map((name) => `.${name}`).join("");
  return `${element.localName}${classes}`;
}

/** The part of a text that is outside of all marks, and how many are open after it. */
function outside(text: string, open: number): { rest: string; open: number } {
  let rest = "";
  let depth = open;
  for (const character of text) {
    if (OPENING.includes(character)) depth += 1;
    else if (CLOSING.includes(character)) depth -= 1;
    else if (depth <= 0) rest += character;
  }
  return { rest, open: depth };
}

/**
 * Whether what is outside of the marks may be there: nothing at all, white
 * space, or a number that has its element or its attribute for itself. Next
 * to a marked text even a space is one that the code has put there, between
 * two texts that a language might want to join in another way.
 */
function isFree(rest: string, joined: boolean): boolean {
  return rest === "" || (!joined && /^[\d\s]*$/.test(rest));
}

/** A text that a person sees or hears, with what of it stands outside of all marks. */
interface ReadText extends UnmarkedText {
  rest: string;
  /** A mark that begins in it ends elsewhere, or the other way round. */
  cutOff: boolean;
}

/** Every text in an element, the element itself included: of the page and of its attributes. */
function textsIn(container: Element): ReadText[] {
  const found: ReadText[] = [];

  const visit = (element: Element, above: string, before: number) => {
    if (SILENT.has(element.nodeName.toUpperCase())) return;
    const place = above === "" ? nameOf(element) : `${above} > ${nameOf(element)}`;
    for (const name of TEXT_ATTRIBUTES) {
      const text = element.getAttribute(name);
      if (text === null) continue;
      const { rest, open } = outside(text, 0);
      found.push({ text, place: `${place} [${name}]`, rest, cutOff: open !== 0 });
    }

    let open = before;
    let rest = "";
    let own = "";
    for (const node of element.childNodes) {
      if (node.nodeType === Node.ELEMENT_NODE) {
        visit(node as Element, place, open);
      } else if (node.nodeType === Node.TEXT_NODE) {
        const text = node.nodeValue ?? "";
        const next = outside(text, open);
        own += text;
        rest += next.rest;
        open = next.open;
      }
    }
    found.push({ text: own, place, rest, cutOff: open !== before });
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
export function unmarkedTexts(container: Element): UnmarkedText[] {
  return textsIn(container)
    .filter(({ text, rest, cutOff }) => cutOff || !isFree(rest, rest !== text))
    .map(({ text, place }) => ({ text, place }));
}

/**
 * Every text in an element that has the name of a hand of `symbols` outside of
 * the marks of `markedSymbols`, in capitals or not. Such a text can stand
 * between the marks of `markedMessages` as a whole: a message tells the name
 * that it is given, and that can come from another set than the one of the host.
 */
export function unmarkedNames(container: Element, { hands }: SymbolSet): UnmarkedText[] {
  const names = hands.map(({ label }) => label.toLowerCase());
  return textsIn(container)
    .filter(({ text }) => {
      const rest = text.replaceAll(/⟪[^⟫]*⟫/g, "⟪⟫").toLowerCase();
      return names.some((name) => rest.includes(name));
    })
    .map(({ text, place }) => ({ text, place }));
}
