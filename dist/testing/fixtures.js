import { parsePuzzle, parseSolution } from "./text.js";
/** The canned puzzles by name. Every one of them has exactly one solution. */
var fixtures = {
	easy4: {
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
		solution: parseSolution("RRPP / PRPR / RPRP / PPRR")
	},
	easy6: {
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
		solution: parseSolution("RRPRPP / PRRPRP / RPRPPR / RPPRPR / PRPRRP / PPRPRR")
	},
	medium6: {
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
		solution: parseSolution("PRRPRP / RPPRPR / RPRPRP / PRPRPR / PPRRPR / RRPPRP")
	},
	master6: {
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
		solution: parseSolution("PRRPRP / PPRRPR / RPPRPR / RRPPRP / PPRPRR / RRPRPP")
	},
	lastPair6: {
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
		solution: parseSolution("RRPPRP / RPPRPR / PRRPRP / RRPPRP / PPRRPR / PPRRPR")
	},
	easy8: {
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
		solution: parseSolution("PPRRPRRP / PPRPRPRR / RRPPRPPR / RRPRPRPP / PPRPRPRR / RRPRPPRP / PRRPRRPP / RPPRPRPR")
	},
	groupCount8: {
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
		solution: parseSolution("PRPRRPRP / PPRPRRPR / RRPRPRPP / RPRPRPRP / PRPRPRPR / PPRRPPRR / RRPPRPRP / RPRPPRPR")
	},
	easy10: {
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
  `)
	},
	threeHands6: {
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
		solution: parseSolution("RPSSRP / PSRPSR / PPSSRR / SRRPPS / SRPRPS / RSPRSP")
	}
};
/** The canned puzzles as a list, smallest board first. */
var allFixtures = Object.values(fixtures);
export { allFixtures, fixtures };
