import type { Difficulty, Hand, Puzzle, Step, Style } from "../engine/types.js";
/** A canned puzzle with its unique solution. */
export interface Fixture {
    /** A short name for test titles and demo menus. */
    name: string;
    puzzle: Puzzle;
    solution: Hand[][];
    /**
     * The difficulty the puzzle is presented with, which is its rating, as
     * `guchopa rate` of the command-line tool prints it. With two hands, `easy`
     * means that the four easy techniques (pair, sandwich, sign, full quota)
     * solve the puzzle, which the tests of this module verify. The ratings
     * above that need the engine: the tests of the web app hold them to the
     * module. A three-hand puzzle has the rating of its `steps`. `generate` of
     * the fixture engine never serves a fixture without a difficulty.
     */
    difficulty?: Difficulty;
    /** The style that the puzzle is served as. Omitted = "mixed". */
    style?: Style;
    /**
     * The hints of a game that is played by its hints alone, from the givens to
     * the solution. Every three-hand fixture has them. For the two-hand game
     * there are sample steps instead.
     */
    steps?: readonly Step[];
}
/** The canned puzzles by name. Every one of them has exactly one solution. */
export declare const fixtures: {
    threeMixedEasy6: Fixture;
    threeMixedMedium6: Fixture;
    threeHands6: Fixture;
    threeMixedExpert6: Fixture;
    threeSignsEasy6: Fixture;
    threeSignsMedium6: Fixture;
    threeSignsHard6: Fixture;
    threeSignsExpert6: Fixture;
    threeClassicEasy6: Fixture;
    threeMixedEasy9: Fixture;
    threeMixedMedium9: Fixture;
    threeMixedHard9: Fixture;
    threeMixedExpert9: Fixture;
    threeSignsEasy9: Fixture;
    threeSignsMedium9: Fixture;
    threeSignsHard9: Fixture;
    threeSignsExpert9: Fixture;
    threeClassicEasy9: Fixture;
    threeClassicHard9: Fixture;
    threeClassicExpert9: Fixture;
    easy4: Fixture;
    easy6: Fixture;
    medium6: Fixture;
    master6: Fixture;
    lastPair6: Fixture;
    easy8: Fixture;
    groupCount8: Fixture;
    easy10: Fixture;
};
/** The canned puzzles as a list: those of each game together, the smallest board first. */
export declare const allFixtures: readonly Fixture[];
