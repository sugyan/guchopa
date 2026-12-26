import type { Messages } from "../messages.js";
import type { SymbolSet } from "../symbols/types.js";
/**
 * The same messages with every text between two marks, `⟦Undo⟧`, also those
 * that a member returns when it is called. It goes through the set by itself
 * and knows no member by its name.
 */
export declare function markedMessages(messages: Messages): Messages;
/** The same drawings, with the name of every hand between two marks of its own, `⟪rock⟫`. */
export declare function markedSymbols({ hands: [rock, paper, scissors] }: SymbolSet): SymbolSet;
/**
 * Whether a text stands between two marks as a whole: one text of a marked
 * set, and not two of them side by side or one with something beside it.
 */
export declare function isMarked(text: string): boolean;
/** Something that a person sees or hears although no marked text says it. */
export interface UnmarkedText {
    /** The whole text that it is a part of. */
    text: string;
    /** Where that stands: the elements from the outside to the inside, and the attribute if it is one. */
    place: string;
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
export declare function unmarkedTexts(container: Element): UnmarkedText[];
/**
 * Every text in an element that has the name of a hand of `symbols` outside of
 * the marks of `markedSymbols`, in capitals or not. Such a text can stand
 * between the marks of `markedMessages` as a whole: a message tells the name
 * that it is given, and that can come from another set than the one of the host.
 */
export declare function unmarkedNames(container: Element, { hands }: SymbolSet): UnmarkedText[];
