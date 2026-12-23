import type { Hand, Puzzle, Step } from "../engine/types.js";
import { type Fixture } from "./fixtures.js";
/**
 * A hint step on a state of a fixture puzzle, written by hand. The samples
 * cover every kind of reason the engine can give, so that hints can be
 * tested and looked at without a solver. A sample is a valid step for its
 * board; it is not always the step a solver would name first there. The
 * chain of a what-if sample ends in the one contradiction it names: the
 * assumption alone breaks no rule, and nothing else is broken at the end.
 *
 * Two samples are no work of a hand but answers of the engine on the board
 * of the sample, because no board that is made by hand shows the same:
 * `whatIfNoRoom` and `whatIfBeyond`. Each is the `step` of
 *
 *     hint({ puzzle: sample.fixture.puzzle, board: { cells: sample.cells } })
 *
 * of the WebAssembly module, which `guchopa hint puzzle.txt --board
 * board.txt --format json` of the command-line tool prints as well. The
 * tests of the web app make this call and compare. A change to the logic
 * solver that gives another step there asks for a new sample.
 *
 * The samples of a `last-pair` and of a `group-count` are written by hand
 * like the others, and three of them are the examples of the engine
 * contract, to the letter. `lastPair`, `lastPairColumn`, `lastPairSign` and
 * `groupCount` are also steps that the engine takes on their fixtures when
 * it comes to them. On the boards of the other group counts and of the
 * what-if with a `last-pair` as its first deduction it has an easier step.
 */
export interface SampleStep {
    /** A short name for test titles and demo menus. */
    name: string;
    fixture: Fixture;
    /** The board the step is stated on: the givens of the fixture and correct entries. */
    cells: (Hand | null)[][];
    /**
     * Three-hand game only: the notes that the engine was asked with, as
     * `Board.notes` has them. They hold what earlier hints struck out.
     */
    notes?: Hand[][][];
    step: Step;
}
/** The sample steps by name: at least one for every kind of reason, witness and contradiction. */
export declare const sampleSteps: {
    pair: SampleStep;
    sandwich: SampleStep;
    sign: SampleStep;
    signSame: SampleStep;
    quotaFull: SampleStep;
    equalPairCapped: SampleStep;
    equalPairQuota: SampleStep;
    crossPairCount: SampleStep;
    lastOne: SampleStep;
    lastOneOpen: SampleStep;
    lastPair: SampleStep;
    lastPairColumn: SampleStep;
    lastPairSign: SampleStep;
    groupCount: SampleStep;
    groupCountTriple: SampleStep;
    groupCountSharedCap: SampleStep;
    groupCountAdjacent: SampleStep;
    balancedBlock: SampleStep;
    lineEnumeration: SampleStep;
    whatIfConflict: SampleStep;
    whatIfTriple: SampleStep;
    whatIfQuota: SampleStep;
    whatIfSign: SampleStep;
    whatIfLastPair: SampleStep;
    whatIfLastOne: SampleStep;
    whatIfNoRoom: SampleStep;
    whatIfBeyond: SampleStep;
};
/** The sample steps as a list, cheapest technique first. */
export declare const allSampleSteps: readonly SampleStep[];
/**
 * The puzzle that starts on the board of a sample: the fixture with the
 * entries of the sample as further givens. It has the solution of the
 * fixture and no other, because it only adds clues.
 */
export declare function samplePuzzle(sample: SampleStep): Puzzle;
