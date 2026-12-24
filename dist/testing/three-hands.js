import { parsePuzzle, parseSolution } from "./text.js";
import { threeHandSteps } from "./three-hand-steps.js";
// src/testing/three-hands.ts
/** Reads steps in the JSON of the engine contract, one on each line. */
function parseSteps(text) {
	return text.trim().split("\n").map((line) => JSON.parse(line));
}
/** The canned puzzles of the three-hand game by name, the smaller boards first. */
var threeHandFixtures = {
	threeMixedEasy6: {
		name: "6x6 three hands, easy",
		difficulty: "easy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | .<. .<.>P>. |
    |       v     |
    | . . P . . R |
    |             |
    | . S . . P . |
    |             |
    | R .<. . . . |
    |           ^ |
    | . . . . .=. |
    | =     =     |
    | P . S . S . |
    +-------------+
  `),
		solution: parseSolution("SRPSPR / SSPPRR / RSRPPS / RPSSRP / PPRRSS / PRSRSP"),
		steps: parseSteps(threeHandSteps.threeMixedEasy6)
	},
	threeMixedMedium6: {
		name: "6x6 three hands, medium",
		difficulty: "medium",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | R R . . . . |
    |             |
    | . . . . . . |
    |           ^ |
    | S . . . .>. |
    |   v         |
    | R .=. . R P |
    |             |
    | . P R . .>R |
    |             |
    | . . . P . . |
    +-------------+
  `),
		solution: parseSolution("RRPSPS / PPSRSR / SRPRSP / RSSPRP / SPRSPR / PSRPRS"),
		steps: parseSteps(threeHandSteps.threeMixedMedium6)
	},
	threeHands6: {
		name: "6x6 three hands, hard",
		difficulty: "hard",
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
		steps: parseSteps(threeHandSteps.threeHands6)
	},
	threeMixedExpert6: {
		name: "6x6 three hands, expert",
		difficulty: "expert",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | . R . . . R |
    | v         v |
    | P S . . . . |
    |       ^     |
    | . . . . R . |
    |   ^     ^   |
    | . . R>. . . |
    |             |
    | . . P . . . |
    |           ^ |
    | R . . .<.=. |
    +-------------+
  `),
		solution: parseSolution("SRPPSR / PSRPRS / PRSSRP / RPRSPS / SPPRSR / RSSRPP"),
		steps: parseSteps(threeHandSteps.threeMixedExpert6)
	},
	threeSignsEasy6: {
		name: "6x6 three hands, signs, easy",
		difficulty: "easy",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | . .>.>.>.>. |
    |           ^ |
    | .=. . . . . |
    |   =       ^ |
    | . . . . . . |
    | v   =   = = |
    | . . . .>S>. |
    |   v ^     ^ |
    | .>. . .<.>. |
    | v           |
    | . .<.=.>.>. |
    +-------------+
  `),
		solution: parseSolution("PRSPRS / SSPRPR / RSRPSP / SPRRSP / PRPSRS / RPSSPR"),
		steps: parseSteps(threeHandSteps.threeSignsEasy6)
	},
	threeSignsMedium6: {
		name: "6x6 three hands, signs, medium",
		difficulty: "medium",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | .<. . . . . |
    |       ^     |
    | .<. .>. .=. |
    |             |
    | . .<.<. . . |
    | v ^   = ^   |
    | . S>. . . . |
    |   = v     ^ |
    | . . . .<. . |
    |     ^ ^ ^ ^ |
    | . . .<. .>. |
    +-------------+
  `),
		solution: parseSolution("RPSPRS / SRRSPP / SPSRPR / PSPRSR / RSRPSP / PRPSRS"),
		steps: parseSteps(threeHandSteps.threeSignsMedium6)
	},
	threeSignsHard6: {
		name: "6x6 three hands, signs, hard",
		difficulty: "hard",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | . .>. . . . |
    |         =   |
    | . . .=. .>. |
    |             |
    | . . .>. . . |
    |         ^   |
    | . . . .>.=. |
    |       ^     |
    | .<. . .<. . |
    |     v       |
    | . . .=. P . |
    +-------------+
  `),
		solution: parseSolution("PRSSRP / RSPPRS / SSPRPR / PPRRSS / SRRPSP / RPSSPR"),
		steps: parseSteps(threeHandSteps.threeSignsHard6)
	},
	threeSignsExpert6: {
		name: "6x6 three hands, signs, expert",
		difficulty: "expert",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | . . . . .>. |
    |     ^       |
    | .>. . . . . |
    | v v ^     ^ |
    | . . .<R>. . |
    |             |
    | . . . . . . |
    |   ^     ^   |
    | . .<. . . . |
    | =       =   |
    | . . .<. .>. |
    +-------------+
  `),
		solution: parseSolution("SRRPSP / SPPSRR / PRSRSP / PPSRRS / RSRPPS / RSPSPR"),
		steps: parseSteps(threeHandSteps.threeSignsExpert6)
	},
	threeClassicEasy6: {
		name: "6x6 three hands, hands only, easy",
		difficulty: "easy",
		style: "classic",
		puzzle: parsePuzzle(`
    hands=3
    +-------------+
    | . S . R P . |
    |             |
    | . . P . . P |
    |             |
    | . R S . . . |
    |             |
    | S . . . P . |
    |             |
    | P . R . . S |
    |             |
    | . . R R . P |
    +-------------+
  `),
		solution: parseSolution("RSPRPS / RSPSRP / PRSPSR / SRSPPR / PPRSRS / SPRRSP"),
		steps: parseSteps(threeHandSteps.threeClassicEasy6)
	},
	threeMixedEasy9: {
		name: "9x9 three hands, easy",
		difficulty: "easy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . . .<S . .>.>. . |
    |       =       = v |
    | . . S . . . S . . |
    |     ^             |
    | P . . . . R . . . |
    |                 v |
    | . . . . . S . .>. |
    |                   |
    | S . . . . . . P . |
    |         v         |
    | . . . R . .<R . P |
    |   v         =   ^ |
    | P S . . . . .<. . |
    | ^     v           |
    | . . . R>. . . S . |
    |                   |
    | . R=. . . . .>P . |
    +-------------------+
  `),
		solution: parseSolution(`
    RPPSRSPRS / RPSSRPSRP / PSRPPRSSR / RPSPPSRRS / SSPRSRPPR /
    PRSRPSRSP / PSRPSRRPS / SRPRSPPSR / SRRSRPSPP
  `),
		steps: parseSteps(threeHandSteps.threeMixedEasy9)
	},
	threeMixedMedium9: {
		name: "9x9 three hands, medium",
		difficulty: "medium",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | .<P .<. . . . S . |
    |   ^ v       v v   |
    | . . . R . .=. . P |
    |                 v |
    | P .<. P . . . . . |
    |         v         |
    | . .=S .>. .>. P . |
    |   ^               |
    | . .=. . . .=. . S |
    |                   |
    | . . . . . P<. . S |
    |                   |
    | S . P<. P S . P . |
    |   v               |
    | . . . .=. . . .<. |
    |                   |
    | S R . . . . . . P |
    +-------------------+
  `),
		solution: parseSolution(`
    RPSRRPPSS / SSPRSRRPP / PPSPRRSSR / RSSRSPRPP / PRRPPSSRS /
    PPRSRPSRS / SRPSPSRPR / RSRPPSPSR / SRPSSRPRP
  `),
		steps: parseSteps(threeHandSteps.threeMixedMedium9)
	},
	threeMixedHard9: {
		name: "9x9 three hands, hard",
		difficulty: "hard",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . . . R>. . . R R |
    |   ^               |
    | .>. . . . . P . . |
    |                   |
    | . . P . . . . P>. |
    |                   |
    | . P . . . S . . . |
    | v   ^             |
    | . .<. P . . . .<. |
    |                   |
    | . . . . . . .>S . |
    |           v ^ v   |
    | . . P . . . . . . |
    |   v   v     ^     |
    | S . . . . . . . P |
    |     ^             |
    | R P . P<. .=. . S |
    +-------------------+
  `),
		solution: parseSolution(`
    PSSRSPPRR / PRRSRPPSS / SRPRPSSPR / PPSRPSRSR / RSRPSPSRP /
    SPRSPRRSP / RRPSRSPPS / SSPPRRSRP / RPSPSRRPS
  `),
		steps: parseSteps(threeHandSteps.threeMixedHard9)
	},
	threeMixedExpert9: {
		name: "9x9 three hands, expert",
		difficulty: "expert",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . .<R . . . .>. R |
    |     v =           |
    | . P . . S .>. . . |
    |                 v |
    | . . P R . .>. . . |
    |           ^   v   |
    | . . . P . .>. . . |
    |     v           ^ |
    | . . S . . . S . . |
    |                   |
    | P . . . P . . . . |
    | ^ =               |
    | . . . . . . R . . |
    |           v     ^ |
    | R . R . .>.=. . . |
    |             v     |
    | . . . .<. . P . . |
    +-------------------+
  `),
		solution: parseSolution(`
    PSRPSPRSR / RPSPSPRRS / SRPRRSPSP / SPRPSRSPR / PRSSRPSRP /
    PSSRPRPRS / SSPSPRRPR / RPRSRSSPP / RRPRPSPSS
  `),
		steps: parseSteps(threeHandSteps.threeMixedExpert9)
	},
	threeSignsEasy9: {
		name: "9x9 three hands, signs, easy",
		difficulty: "easy",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | .>. . . . .<.<. . |
    | v ^           =   |
    | . .>. .>. .<.<. . |
    | v   ^ ^ v   ^     |
    | . .>. . .<. . . . |
    | =     =     ^     |
    | . . . . . . . . . |
    | ^       v   =     |
    | . . . . . . .>. . |
    | v   v     v   ^   |
    | .<. . .=.<.>.>. . |
    |   v         ^   ^ |
    | . . . . .<. . .=. |
    |   =     v v =     |
    | . . .>. . .<. . . |
    |   ^ = = v         |
    | .>R>. .<. .<. . . |
    +-------------------+
  `),
		solution: parseSolution(`
    PRRSSRPSP / RPRSPRPSS / SSPRRPSPR / SPSRRPRPS / RPPSSRRSP /
    SRRPPSPRS / PSPRPSSRR / RSSPRPSPR / PRSPSSRRP
  `),
		steps: parseSteps(threeHandSteps.threeSignsEasy9)
	},
	threeSignsMedium9: {
		name: "9x9 three hands, signs, medium",
		difficulty: "medium",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . .=. . .<. .=. . |
    |     v     =     ^ |
    | .=. . .>. . .<.<. |
    |     ^     ^       |
    | . . . . . .>.<. . |
    |     v         ^ v |
    | .=.<.=. . . . .=. |
    | ^ v   v   v     v |
    | . . . P>. . . .<. |
    | ^ v   v           |
    | . .<. . . .>. .>. |
    |     v ^           |
    | . . .>. . . .<. . |
    |                   |
    | . . . . .<. .=. . |
    |   ^   ^           |
    | . .>. . . . .>. . |
    +-------------------+
  `),
		solution: parseSolution(`
    PRRSRPSSP / RRSSPPRPS / RPRRSSPSP / PPSSRPSRR / SRPPRRSPS /
    RSRRPSPSP / PSSPSRRPR / SPPRPSRRS / SSPPSRPRR
  `),
		steps: parseSteps(threeHandSteps.threeSignsMedium9)
	},
	threeSignsHard9: {
		name: "9x9 three hands, signs, hard",
		difficulty: "hard",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . . .>. . .<. . . |
    |         v       ^ |
    | .=. . . . P>.>.=. |
    |   = ^ =     ^ = ^ |
    | . .=. .<. . . . . |
    |                   |
    | . . . . .<. . . . |
    | v         v       |
    | .=. . . . .<.>. . |
    |     = v     v     |
    | . . . .<.<. .<. . |
    |               =   |
    | . . . . . . . . . |
    |     ^     v       |
    | . . . . . .=. . . |
    |   v               |
    | . . . . .=. . . . |
    +-------------------+
  `),
		solution: parseSolution(`
    RSSPPSRRP / PPRSRPRSS / SPPSRRPSR / SRPRSRPPS / PPRRSSRSP /
    PSRSRPSRP / SRPPSRPRS / RRSPPSSPR / RSSRPPSPR
  `),
		steps: parseSteps(threeHandSteps.threeSignsHard9)
	},
	threeSignsExpert9: {
		name: "9x9 three hands, signs, expert",
		difficulty: "expert",
		style: "sign-heavy",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . . . . . . .=. . |
    |   =   ^     =     |
    | . . .<. . . .<.<. |
    |     ^   ^   ^   v |
    | . . . .<. .>. .>. |
    |                   |
    | . . .>. . .<. . . |
    | ^     ^   ^   ^ ^ |
    | . . . . . . . . . |
    | ^         ^       |
    | . . . . .>. . . . |
    | ^   ^   ^     =   |
    | . . . .=. . . . . |
    |         =         |
    | .<.=. .<. .>.<. . |
    |   v       ^ v   v |
    | . .<. . . . . . R |
    +-------------------+
  `),
		solution: parseSolution(`
    SSPRPPRRS / PSRPSRRPS / RRPSRSPSP / SRPRSRPSP / RPRPSPSRS /
    PPSSRSRPR / SRRPPSSPR / PSSRPRSRP / RPSSRPPSR
  `),
		steps: parseSteps(threeHandSteps.threeSignsExpert9)
	},
	threeClassicEasy9: {
		name: "9x9 three hands, hands only, easy",
		difficulty: "easy",
		style: "classic",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | P . . . R P . R . |
    |                   |
    | . R R . . . S . S |
    |                   |
    | P . S . P . . P S |
    |                   |
    | . S P S . P . . . |
    |                   |
    | . . . . P . R . . |
    |                   |
    | . S S . R P P . . |
    |                   |
    | . P S . . . . S R |
    |                   |
    | R P P . S . . P . |
    |                   |
    | . . . . S S . . R |
    +-------------------+
  `),
		solution: parseSolution(`
    PSRSRPSRP / SRRPPRSPS / PRSRPSRPS / RSPSSPPRR / SPRSPSRRP /
    RSSRRPPSP / SPSPRRPSR / RPPRSRSPS / PRPPSSRSR
  `),
		steps: parseSteps(threeHandSteps.threeClassicEasy9)
	},
	threeClassicHard9: {
		name: "9x9 three hands, hands only, hard",
		difficulty: "hard",
		style: "classic",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . . R S . . . . . |
    |                   |
    | S . S S . . . P . |
    |                   |
    | . . P . P . . . P |
    |                   |
    | . S S R . . . S . |
    |                   |
    | P . . . . S . . . |
    |                   |
    | . P S . . . . R . |
    |                   |
    | . P . . P S . R . |
    |                   |
    | S S . P . P . . S |
    |                   |
    | R . . . . S R S S |
    +-------------------+
  `),
		solution: parseSolution(`
    PRRSSRPPS / SRSSRPRPP / SSPRPRSRP / PSSRRPPSR / PRRPSSPSR /
    RPSPSRSRP / RPPSPSSRR / SSRPRPRPS / RPPRPSRSS
  `),
		steps: parseSteps(threeHandSteps.threeClassicHard9)
	},
	threeClassicExpert9: {
		name: "9x9 three hands, hands only, expert",
		difficulty: "expert",
		style: "classic",
		puzzle: parsePuzzle(`
    hands=3
    +-------------------+
    | . . . . . S . . S |
    |                   |
    | S S . S R . . . . |
    |                   |
    | R . S . . P . R . |
    |                   |
    | R . . S R . . . R |
    |                   |
    | . . . . R S . . . |
    |                   |
    | S . . S P . . P . |
    |                   |
    | P P R . . R P . . |
    |                   |
    | P P . . . . . S . |
    |                   |
    | . . S . S R . . R |
    +-------------------+
  `),
		solution: parseSolution(`
    RRPRPSSPS / SSPSRRPRP / RSSPSPRRP / RPPSRPSSR / PSRPRSSRP /
    SRSSPPRPR / PPRRSRPSS / PPRRPSRSS / SRSPSRPPR
  `),
		steps: parseSteps(threeHandSteps.threeClassicExpert9)
	}
};
export { threeHandFixtures };
