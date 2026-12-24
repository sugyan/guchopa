import type { Hand, Puzzle } from "../engine/types.js";
/**
 * Reads a grid of hands written as rows of `R`, `P`, `S` and `.` (an empty
 * cell). Rows are separated by line breaks or `/`; spaces are ignored.
 *
 * ```ts
 * parseGrid("RRPP / PRPR / RPRP / PPRR");
 * ```
 */
export declare function parseGrid(text: string): (Hand | null)[][];
/**
 * Reads a full grid of hands, as `parseGrid` does, and rejects empty cells.
 */
export declare function parseSolution(text: string): Hand[][];
/**
 * Reads a puzzle in the text format of the project. Signs between the cells
 * of a row are written between them, signs between two rows on a line of
 * their own, below the upper cell:
 *
 * ```text
 * hands=3
 * +-------------+
 * | . . .=. . . |      = same hand        x different hands
 * |     ^       |      > left beats right < right beats left
 * | . . . . . . |      v upper beats lower ^ lower beats upper
 * ...
 * +-------------+
 * ```
 *
 * The `hands=` line is optional and defaults to two hands. Blank lines
 * around the puzzle and a common indentation are ignored.
 */
export declare function parsePuzzle(text: string): Puzzle;
