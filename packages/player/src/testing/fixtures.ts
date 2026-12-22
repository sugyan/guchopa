import type { Difficulty, Hand, Puzzle } from "../engine/types.js";
import { parsePuzzle, parseSolution } from "./text.js";

/** A canned puzzle with its unique solution. */
export interface Fixture {
  /** A short name for test titles and demo menus. */
  name: string;
  puzzle: Puzzle;
  solution: Hand[][];
  /**
   * The difficulty the puzzle is presented with, which is the rating of the
   * engine; `guchopa rate` of the command-line tool prints it. `easy` means
   * that the four easy techniques (pair, sandwich, sign, full quota) solve
   * the puzzle, which the tests of this module verify. The ratings above
   * that need the engine: the tests of the web app hold them to the module.
   * A fixture without a difficulty exists to exercise rendering, and
   * `generate` of the fixture engine never serves it.
   */
  difficulty?: Difficulty;
}

/** The smallest board: 4x4 with two givens and three signs. */
const easy4: Fixture = {
  name: "4x4 easy",
  difficulty: "easy",
  puzzle: parsePuzzle(`
    +---------+
    | .=. . . |
    |         |
    | .xR . . |
    |         |
    | . . . . |
    |       x |
    | P . . . |
    +---------+
  `),
  solution: parseSolution("RRPP / PRPR / RPRP / PPRR"),
};

/** A gentle 6x6 puzzle with signs of both kinds in both directions. */
const easy6: Fixture = {
  name: "6x6 easy",
  difficulty: "easy",
  puzzle: parsePuzzle(`
    +-------------+
    | .=. . . . . |
    |           = |
    | . R .x. . . |
    |       =   x |
    | . . . P P . |
    |             |
    | . .=. . . . |
    |             |
    | . R . . . P |
    |         =   |
    | P . . .x. . |
    +-------------+
  `),
  solution: parseSolution("RRPRPP / PRRPRP / RPRPPR / RPPRPR / PRPRRP / PPRPRR"),
};

/** A sparse 6x6 puzzle that needs more than the easy techniques. */
const medium6: Fixture = {
  name: "6x6 medium",
  difficulty: "medium",
  puzzle: parsePuzzle(`
    +-------------+
    | . . R . . . |
    |             |
    | . . . . . . |
    |   =     x   |
    | . . .x. . . |
    |         x x |
    | . .x. . . R |
    |   x         |
    | . P . . . . |
    |         x   |
    | R . . P . . |
    +-------------+
  `),
  solution: parseSolution("PRRPRP / RPPRPR / RPRPRP / PRPRPR / PPRRPR / RRPPRP"),
};

/**
 * A 6x6 puzzle with one given and five signs. It carries the sample steps
 * that are answers of the engine, and it is one itself: `generate` for mixed
 * clues, the difficulty `master` and the seed 3891 with version 3 of the
 * generator. The first hint of the engine is a what-if.
 */
const master6: Fixture = {
  name: "6x6 master",
  difficulty: "master",
  puzzle: parsePuzzle(`
    +-------------+
    | . . . . . . |
    | =           |
    | .=. . . .x. |
    |           = |
    | . . . . . . |
    |             |
    | . . . . . . |
    |             |
    | . P . . . . |
    |             |
    | . . . . .=. |
    +-------------+
  `),
  solution: parseSolution("PRRPRP / PPRRPR / RPPRPR / RRPPRP / PPRPRR / RRPRPP"),
};

/**
 * A 6x6 puzzle with three givens. It carries the sample steps of a
 * `last-pair`, which are written by hand: its rows and columns need two
 * more of a hand where they hold an empty = pair. The first hint of the
 * engine is a `last-pair` as well, the one in row 2 that the sample
 * `lastPairSign` has; a what-if later on makes the puzzle an expert one.
 */
const lastPair6: Fixture = {
  name: "6x6 last pair",
  difficulty: "expert",
  puzzle: parsePuzzle(`
    +-------------+
    | . . . P . . |
    |             |
    | . .=. .x. R |
    |             |
    | . . . . . . |
    |             |
    | . R . . . . |
    |             |
    | .=. . . . . |
    | =     =     |
    | .=. . . . . |
    +-------------+
  `),
  solution: parseSolution("RRPPRP / RPPRPR / PRRPRP / RRPPRP / PPRRPR / PPRRPR"),
};

/** An 8x8 puzzle. */
const easy8: Fixture = {
  name: "8x8 easy",
  difficulty: "easy",
  puzzle: parsePuzzle(`
    +-----------------+
    | . . . . . R R . |
    |             =   |
    | . . .x. . . . . |
    |                 |
    | . .x. . . . P . |
    |   =   x         |
    | . . P R . R P . |
    |       x x x     |
    | P=. . .x. . . . |
    |                 |
    | . . . . P=. . . |
    |                 |
    | . R=. . . . . . |
    |                 |
    | . .=P . P .x. . |
    +-----------------+
  `),
  solution: parseSolution(
    "PPRRPRRP / PPRPRPRR / RRPPRPPR / RRPRPRPP / PPRPRPRR / RRPRPPRP / PRRPRRPP / RPPRPRPR",
  ),
};

/**
 * An 8x8 puzzle that carries the sample steps of a `group-count`, which are
 * written by hand: three of its lines hold a pair of empty cells next to a
 * cell with the other hand, or three empty cells in a row. The first hint of
 * the engine is a `pair`; the `group-count` of the sample `groupCount`, on
 * which the rating rests, comes when the easier steps are used up.
 */
const groupCount8: Fixture = {
  name: "8x8 group count",
  difficulty: "hard",
  puzzle: parsePuzzle(`
    +-----------------+
    | . . . . . . R . |
    |       x =       |
    | P .x. . . . . . |
    |                 |
    | . . P . . . . P |
    |                 |
    | . . R P .x. . . |
    |                 |
    | P . . R . . P . |
    |                 |
    | P . R . . . R . |
    |               x |
    | . . . . R . R . |
    | =               |
    | . . . P . . . . |
    +-----------------+
  `),
  solution: parseSolution(
    "PRPRRPRP / PPRPRRPR / RRPRPRPP / RPRPRPRP / PRPRPRPR / PPRRPPRR / RRPPRPRP / RPRPPRPR",
  ),
};

/** The largest board the player is laid out for: 10x10. */
const easy10: Fixture = {
  name: "10x10 easy",
  difficulty: "easy",
  puzzle: parsePuzzle(`
    +---------------------+
    | . . . . . . . P P . |
    |           =         |
    | . .x. R=. . . . . P |
    | =                   |
    | . . R . . . . P R P |
    |                 x   |
    | . R . .x. .x. . .x. |
    | x       =           |
    | . . . R . . . R . . |
    |   x                 |
    | . R .x. . . R . .xP |
    |                     |
    | . . . R . .xP .=R . |
    |         x           |
    | . . P R . . . .x. . |
    |                     |
    | . .x. P P . . . . . |
    |             x x     |
    | . .=.xR . . . . . . |
    +---------------------+
  `),
  solution: parseSolution(`
    PRRPRPRPPR / RRPRRPPRPP / RPRPPRRPRP / PRRPRPRPPR / RPPRRPPRPR /
    PRRPPRRPRP / RPPRPRPRRP / PRPRRPPRPR / PPRPPRRPRR / RPPRPRPRRP
  `),
};

/** A three-hand puzzle with ties and win signs in both directions. */
const threeHands6: Fixture = {
  name: "6x6 three hands",
  puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | . . .=. . . |
    |     ^       |
    | . . . . . . |
    |       ^   = |
    | . . . S . . |
    |       v     |
    | . . . .=. S |
    | =           |
    | . R . . . . |
    |             |
    | R>. . . S . |
    +-------------+
  `),
  solution: parseSolution("RPSSRP / PSRPSR / PPSSRR / SRRPPS / SRPRPS / RSPRSP"),
};

/** The canned puzzles by name. Every one of them has exactly one solution. */
export const fixtures = {
  easy4,
  easy6,
  medium6,
  master6,
  lastPair6,
  easy8,
  groupCount8,
  easy10,
  threeHands6,
};

/** The canned puzzles as a list, smallest board first. */
export const allFixtures: readonly Fixture[] = Object.values(fixtures);
