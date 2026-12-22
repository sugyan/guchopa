import type { Edge, Sign } from "../engine/types.js";
/** The properties of `SignView`. */
export interface SignViewProps {
    /** The row of the first cell of the edge. */
    row: number;
    /** The column of the first cell of the edge. */
    col: number;
    dir: Edge["dir"];
    sign: Sign;
    /** Both ends are filled and break the sign. */
    broken: boolean;
    /** A hint points at the sign. */
    highlighted: boolean;
}
/**
 * A sign, drawn as a small badge that is centred on the border between the
 * two cells it joins. It is decoration for assistive technology: the labels
 * of the two cells describe it.
 */
export declare const SignView: import("react").MemoExoticComponent<({ row, col, dir, sign, broken, highlighted, }: SignViewProps) => import("react").JSX.Element>;
