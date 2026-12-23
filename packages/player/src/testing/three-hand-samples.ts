import type { Hand, Step } from "../engine/types.js";
import { createGame, gameReducer, toBoard } from "../state/reducer.js";
import { fixtures, type Fixture } from "./fixtures.js";
import type { SampleStep } from "./steps.js";
import { parseGrid, parsePuzzle, parseSolution } from "./text.js";

/*
 * Hint steps of the three-hand game, each on the board and with the notes
 * that it was found on. They cover every technique, every kind of exclusion
 * and every way in which a what-if can end. All of them are answers of the
 * engine: most are steps of the games that the fixtures are played by, and
 * the others come from further puzzles, for what no fixture shows. Each is the
 * `step` of `engine.hint(fixture.puzzle, { cells, notes })`, which the tests of
 * the web app check. After a change to the solver, take such a step anew and
 * see whether it still shows what its sample is there for; a step of a fixture
 * can have moved to another place in its game.
 */

/** A step of the game that is played by the hints of a fixture alone, counted from zero. */
function inGame(name: string, fixture: Fixture, index: number): SampleStep {
  const { puzzle, solution, steps = [] } = fixture;
  const step = steps[index];
  if (step === undefined) throw new Error(`${fixture.name} has no step ${index}`);
  const game = steps
    .slice(0, index)
    .reduce(
      (state, { actions }) => gameReducer(state, { type: "applyHint", actions }),
      createGame(puzzle, solution),
    );
  const { cells, notes = [] } = toBoard(game);
  return { name, fixture, cells, notes, step };
}

/** Reads a step in the JSON of the engine contract. */
function parseStep(text: string): Step {
  return JSON.parse(text) as Step;
}

/** Notes in the shape of a board, from the hands of the cells that have one: `{ "0,3": "PS" }`. */
function written(size: number, notes: Record<string, string>): Hand[][][] {
  const letters = "RPS";
  return Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col) =>
      Array.from(notes[`${row},${col}`] ?? "", (letter) => letters.indexOf(letter) as Hand),
    ),
  );
}

/**
 * A cell next to a × sign. A generated puzzle of the three-hand game has none;
 * this one is made by hand.
 */
const threeLastHandDiffer: SampleStep = {
  name: "3 hands: last-hand, ×",
  fixture: {
    name: "3 hands: last-hand, ×",
    puzzle: parsePuzzle(`
      hands=3
      +-------------+
      | R . S . . . |
      |             |
      | R S P=P R S |
      |         ^   |
      | Px.xS . P . |
      |         ^   |
      | P . . . S<R |
      | ^           |
      | S . . .<. . |
      |   v         |
      | S . . R=R>S |
      +-------------+
    `),
    solution: parseSolution("RRSPSP / RSPPRS / PRSSPR / PPRSSR / SSRRPP / SPPRRS"),
  },
  cells: parseGrid("R.S... / RSPPRS / P.S.P. / P...SR / S..... / S..RRS"),
  step: parseStep(`
{"technique":"last-hand","actions":[{"kind":"place","cell":{"row":2,"col":1},"hand":0}],"reason":{"kind":"last-hand","cell":{"row":2,"col":1},"hand":0,"excluded":[{"cell":{"row":2,"col":1},"hand":1,"why":{"kind":"quota","line":{"row":2},"cells":[{"row":2,"col":0},{"row":2,"col":4}]}},{"cell":{"row":2,"col":1},"hand":2,"why":{"kind":"differ","edge":{"row":2,"col":1,"dir":"right"}}}]}}
`),
};

/**
 * An empty = pair next to a cell that would make three in a row with it, which
 * a board of 6x6 never shows: its lines hold a hand twice.
 */
const threeLinkedLastHandCapped: SampleStep = {
  name: "3 hands: linked-last-hand, capped pair",
  fixture: {
    name: "3 hands: linked-last-hand, capped pair",
    puzzle: parsePuzzle(`
      hands=3
      +-------------------+
      | . . . S . P . . . |
      |       =   v       |
      | . R . . .<. . . . |
      |                 = |
      | . R . . . . . . . |
      |                   |
      | . . . . . . . . . |
      |                   |
      | . . . S . . P .=. |
      |   v               |
      | . .=. . . .>.<. . |
      |                   |
      | R . .<. . . . S . |
      |         = v       |
      | . . P . . S P . . |
      |                   |
      | .=R . .>. .>. .=. |
      +-------------------+
    `),
    solution: parseSolution(
      "SPSSRPRPR / PRRSSRSPP / SRSRPPRSP / RSSPRPRPS / PSRSPSPRR / SPPRPRSRS / RPRPSRSSP / PSPRSSPRR / RRPPRSPSS",
    ),
  },
  cells: parseGrid(
    ".PSS.PR.. / PRRSSRSPP / .RS...R.P / ..S...R.. / .SRS..PRR / SPPRPRSRS / R.RP.RSSP / ..PR.SPRR / RRP..SPSS",
  ),
  notes: written(9, { "6,4": "PS" }),
  step: parseStep(`
{"technique":"linked-last-hand","actions":[{"kind":"place","cell":{"row":6,"col":4},"hand":2}],"reason":{"kind":"last-hand","cell":{"row":6,"col":4},"hand":2,"excluded":[{"cell":{"row":6,"col":4},"hand":0,"why":{"kind":"noted"}},{"cell":{"row":6,"col":4},"hand":1,"why":{"kind":"pair-capped","edge":{"row":6,"col":4,"dir":"down"},"cap":{"row":5,"col":4}}}]}}
`),
};

/** A line of which three = signs to other lines keep the hand out. */
const threeLinkedLastPlaceMany: SampleStep = {
  name: "3 hands: linked-last-place, three signs",
  fixture: {
    name: "3 hands: linked-last-place, three signs",
    puzzle: parsePuzzle(`
      hands=3
      +-------------+
      | P P . . . . |
      |             |
      | . . S .>. . |
      |       =     |
      | S . . . . . |
      |             |
      | . . . .<. R |
      |       =     |
      | . .>. . .<. |
      | ^           |
      | . . S . . . |
      +-------------+
    `),
    solution: parseSolution("PPRSSR / RPSPRS / SRRPSP / SSPRPR / RSPRPS / PRSSRP"),
  },
  cells: parseGrid("PPRS.. / ..S... / S..... / ..P..R / ...... / ..S..."),
  notes: written(6, {
    "1,0": "RP",
    "3,0": "RS",
    "3,1": "RS",
    "3,3": "RP",
    "3,4": "PS",
    "4,0": "RS",
    "4,4": "PS",
    "5,3": "RS",
    "5,4": "RP",
  }),
  step: parseStep(`
{"technique":"linked-last-place","actions":[{"kind":"place","cell":{"row":5,"col":3},"hand":2}],"reason":{"kind":"last-place","line":{"col":3},"hand":2,"cells":[{"row":0,"col":3}],"blocked":[{"cell":{"row":1,"col":3},"hand":2,"why":{"kind":"pair-quota","edge":{"row":1,"col":3,"dir":"down"},"line":{"col":3},"cells":[{"row":0,"col":3}]}},{"cell":{"row":2,"col":3},"hand":2,"why":{"kind":"pair-quota","edge":{"row":1,"col":3,"dir":"down"},"line":{"col":3},"cells":[{"row":0,"col":3}]}},{"cell":{"row":3,"col":3},"hand":2,"why":{"kind":"noted"}},{"cell":{"row":4,"col":3},"hand":2,"why":{"kind":"pair-quota","edge":{"row":3,"col":3,"dir":"down"},"line":{"col":3},"cells":[{"row":0,"col":3}]}}]}}
`),
};

/**
 * The shortest count: three cells that signs join hold rock once, whatever they
 * hold, and the column needs it once.
 */
const threeLineCountOne: SampleStep = {
  name: "3 hands: line-count",
  fixture: {
    name: "3 hands: line-count",
    puzzle: parsePuzzle(`
      hands=3
      +-------------+
      | . . . .=S . |
      |             |
      | . . P . . . |
      |             |
      | . . . . . . |
      |   v     ^   |
      | . . . . .<. |
      |     ^ ^ ^ v |
      | .=. . . . . |
      | v           |
      | . . . . R=. |
      +-------------+
    `),
    solution: parseSolution("RPRSSP / SRPRPS / RRPPSS / PSSRRP / SSRPPR / PPSSRR"),
  },
  cells: parseGrid("...SS. / ..P... / ...... / ...... / ...... / ....RR"),
  step: parseStep(`
{"technique":"line-count","actions":[{"kind":"eliminate","cell":{"row":1,"col":4},"hand":0}],"reason":{"kind":"line-count","line":{"col":4},"hand":0,"need":1,"cells":[{"row":5,"col":4}],"units":[{"cells":[{"row":1,"col":4}],"states":[{"hands":[0],"count":1,"status":"refuted"},{"hands":[1],"count":0,"status":"kept"},{"hands":[2],"count":0,"status":"kept"}]},{"cells":[{"row":2,"col":4},{"row":3,"col":4},{"row":4,"col":4}],"states":[{"hands":[0,1,2],"count":1,"status":"kept"},{"hands":[1,2,0],"count":1,"status":"kept"},{"hands":[2,0,1],"count":1,"status":"kept"}]}]}}
`),
};

/**
 * Two signs lead from the assumed cell to one that three = signs leave without
 * a hand.
 */
const threeWhatIfNoHand: SampleStep = {
  name: "3 hands: what-if, no hand left",
  fixture: {
    name: "3 hands: what-if, no hand left",
    puzzle: parsePuzzle(`
      hands=3
      +-------------+
      | . . . . . P |
      |             |
      | . R<. . . . |
      |             |
      | .=. . . .>. |
      |           = |
      | P .<. .=. . |
      |   v   v =   |
      | . . . . . . |
      |             |
      | R . . . . . |
      +-------------+
    `),
    solution: parseSolution("SPSRRP / PRPSRS / SSRPPR / PRPSSR / RSRPSP / RPSRPS"),
  },
  cells: parseGrid(".....P / .RP... / ...... / P..... / ...... / R....."),
  notes: written(6, {
    "0,1": "PS",
    "2,0": "PS",
    "2,1": "PS",
    "3,1": "RP",
    "3,2": "PS",
    "5,1": "PS",
  }),
  step: parseStep(`
{"technique":"what-if-short","actions":[{"kind":"eliminate","cell":{"row":2,"col":5},"hand":2}],"reason":{"kind":"what-if","cell":{"row":2,"col":5},"assumed":2,"chain":[{"round":1,"action":{"kind":"place","cell":{"row":2,"col":4},"hand":0},"reason":{"kind":"sign","edge":{"row":2,"col":4,"dir":"right"},"sign":"first-wins","from":{"row":2,"col":5},"hand":2}},{"round":1,"action":{"kind":"place","cell":{"row":3,"col":5},"hand":2},"reason":{"kind":"sign","edge":{"row":2,"col":5,"dir":"down"},"sign":"same","from":{"row":2,"col":5},"hand":2}}],"contradiction":{"kind":"no-hand","cell":{"row":3,"col":4},"excluded":[{"cell":{"row":3,"col":4},"hand":0,"why":{"kind":"pair-quota","edge":{"row":3,"col":4,"dir":"down"},"line":{"col":4},"cells":[{"row":2,"col":4}]}},{"cell":{"row":3,"col":4},"hand":1,"why":{"kind":"pair-quota","edge":{"row":3,"col":3,"dir":"right"},"line":{"row":3},"cells":[{"row":3,"col":0}]}},{"cell":{"row":3,"col":4},"hand":2,"why":{"kind":"pair-quota","edge":{"row":3,"col":3,"dir":"right"},"line":{"row":3},"cells":[{"row":3,"col":5}]}}]}}}
`),
};

/**
 * A chain with a deduction of every kind, which ends in three equal hands. One
 * of them rests on a hand that the notes rule out.
 */
const threeWhatIfTriple: SampleStep = {
  name: "3 hands: what-if, three in a row",
  fixture: {
    name: "3 hands: what-if, three in a row",
    puzzle: parsePuzzle(`
      hands=3
      +-------------+
      | .=. . . . . |
      |   ^         |
      | . . . . . . |
      |           ^ |
      | . . .>.>.>. |
      |           v |
      | . .<. P=. . |
      |         ^   |
      | . . . . .=. |
      |             |
      | .<.=. . . . |
      +-------------+
    `),
    solution: parseSolution("RRPSPS / PPSSRR / SRPRSP / SSRPPR / RPRPSS / PSSRRP"),
  },
  cells: parseGrid("...... / ..S..R / ..PRSP / SSRPPR / ....SS / ......"),
  notes: written(6, { "0,0": "RP", "0,2": "PS", "1,0": "RP", "1,3": "PS" }),
  step: parseStep(`
{"technique":"what-if-short","actions":[{"kind":"eliminate","cell":{"row":0,"col":3},"hand":0}],"reason":{"kind":"what-if","cell":{"row":0,"col":3},"assumed":0,"chain":[{"round":1,"action":{"kind":"place","cell":{"row":1,"col":3},"hand":2},"reason":{"kind":"last-place","line":{"col":3},"hand":2,"cells":[],"blocked":[{"cell":{"row":4,"col":3},"hand":2,"why":{"kind":"quota","line":{"row":4},"cells":[{"row":4,"col":4},{"row":4,"col":5}]}}]}},{"round":1,"action":{"kind":"place","cell":{"row":0,"col":1},"hand":1},"reason":{"kind":"last-hand","cell":{"row":0,"col":1},"hand":1,"excluded":[{"cell":{"row":0,"col":1},"hand":0,"why":{"kind":"pair-quota","edge":{"row":0,"col":0,"dir":"right"},"line":{"row":0},"cells":[{"row":0,"col":3}]}},{"cell":{"row":0,"col":1},"hand":2,"why":{"kind":"linked","edge":{"row":0,"col":0,"dir":"right"},"via":{"row":0,"col":0},"hand":2,"why":{"kind":"noted"}}}]}},{"round":2,"action":{"kind":"place","cell":{"row":1,"col":1},"hand":2},"reason":{"kind":"sign","edge":{"row":0,"col":1,"dir":"down"},"sign":"second-wins","from":{"row":0,"col":1},"hand":1}}],"contradiction":{"kind":"rule","violation":{"kind":"triple","line":{"row":1},"start":1,"hand":2}}}}
`),
};

/**
 * Twelve deductions, as many as a rating follows, with several in one round and
 * two hands for one cell at the end.
 */
const threeWhatIfLong: SampleStep = {
  name: "3 hands: what-if, long",
  fixture: {
    name: "3 hands: what-if, long",
    puzzle: parsePuzzle(`
      hands=3
      +-------------+
      | .>. . . . . |
      | v   v     v |
      | . . . .=. . |
      |   =         |
      | .<. . . . . |
      |         v   |
      | .<.>. . . R |
      |     v       |
      | . . .=. . . |
      |     =       |
      | . . . . . . |
      +-------------+
    `),
    solution: parseSolution("PRSSRP / RPPSSR / RPSPRS / PSPRSR / SSRRPP / SRRPPS"),
  },
  cells: parseGrid("...... / ...... / ...... / .....R / ...... / ......"),
  notes: written(6, {
    "0,2": "RS",
    "1,1": "PS",
    "1,2": "PS",
    "1,3": "RS",
    "2,2": "RS",
    "3,0": "PS",
    "3,1": "RS",
    "3,2": "PS",
    "4,1": "RS",
  }),
  step: parseStep(`
{"technique":"what-if-long","actions":[{"kind":"eliminate","cell":{"row":4,"col":0},"hand":1}],"reason":{"kind":"what-if","cell":{"row":4,"col":0},"assumed":1,"chain":[{"round":1,"action":{"kind":"place","cell":{"row":4,"col":2},"hand":0},"reason":{"kind":"last-hand","cell":{"row":4,"col":2},"hand":0,"excluded":[{"cell":{"row":4,"col":2},"hand":1,"why":{"kind":"pair-quota","edge":{"row":4,"col":2,"dir":"right"},"line":{"row":4},"cells":[{"row":4,"col":0}]}},{"cell":{"row":4,"col":2},"hand":2,"why":{"kind":"linked","edge":{"row":3,"col":2,"dir":"down"},"via":{"row":3,"col":2},"hand":0,"why":{"kind":"noted"}}}]}},{"round":2,"action":{"kind":"place","cell":{"row":4,"col":3},"hand":0},"reason":{"kind":"sign","edge":{"row":4,"col":2,"dir":"right"},"sign":"same","from":{"row":4,"col":2},"hand":0}},{"round":2,"action":{"kind":"place","cell":{"row":3,"col":2},"hand":1},"reason":{"kind":"sign","edge":{"row":3,"col":2,"dir":"down"},"sign":"first-wins","from":{"row":4,"col":2},"hand":0}},{"round":2,"action":{"kind":"place","cell":{"row":5,"col":2},"hand":0},"reason":{"kind":"sign","edge":{"row":4,"col":2,"dir":"down"},"sign":"same","from":{"row":4,"col":2},"hand":0}},{"round":3,"action":{"kind":"place","cell":{"row":3,"col":1},"hand":2},"reason":{"kind":"sign","edge":{"row":3,"col":1,"dir":"right"},"sign":"first-wins","from":{"row":3,"col":2},"hand":1}},{"round":3,"action":{"kind":"place","cell":{"row":4,"col":1},"hand":2},"reason":{"kind":"last-hand","cell":{"row":4,"col":1},"hand":2,"excluded":[{"cell":{"row":4,"col":1},"hand":0,"why":{"kind":"quota","line":{"row":4},"cells":[{"row":4,"col":2},{"row":4,"col":3}]}},{"cell":{"row":4,"col":1},"hand":1,"why":{"kind":"noted"}}]}},{"round":3,"action":{"kind":"place","cell":{"row":1,"col":2},"hand":1},"reason":{"kind":"last-place","line":{"col":2},"hand":1,"cells":[{"row":3,"col":2}],"blocked":[{"cell":{"row":0,"col":2},"hand":1,"why":{"kind":"noted"}},{"cell":{"row":2,"col":2},"hand":1,"why":{"kind":"noted"}}]}},{"round":4,"action":{"kind":"place","cell":{"row":3,"col":0},"hand":1},"reason":{"kind":"sign","edge":{"row":3,"col":0,"dir":"right"},"sign":"second-wins","from":{"row":3,"col":1},"hand":2}},{"round":4,"action":{"kind":"place","cell":{"row":1,"col":1},"hand":1},"reason":{"kind":"last-hand","cell":{"row":1,"col":1},"hand":1,"excluded":[{"cell":{"row":1,"col":1},"hand":0,"why":{"kind":"noted"}},{"cell":{"row":1,"col":1},"hand":2,"why":{"kind":"quota","line":{"col":1},"cells":[{"row":3,"col":1},{"row":4,"col":1}]}}]}},{"round":4,"action":{"kind":"place","cell":{"row":0,"col":1},"hand":0},"reason":{"kind":"last-place","line":{"col":1},"hand":0,"cells":[],"blocked":[{"cell":{"row":1,"col":1},"hand":0,"why":{"kind":"noted"}},{"cell":{"row":2,"col":1},"hand":0,"why":{"kind":"linked","edge":{"row":1,"col":1,"dir":"down"},"via":{"row":1,"col":1},"hand":0,"why":{"kind":"noted"}}}]}},{"round":5,"action":{"kind":"place","cell":{"row":0,"col":0},"hand":1},"reason":{"kind":"sign","edge":{"row":0,"col":0,"dir":"right"},"sign":"first-wins","from":{"row":0,"col":1},"hand":0}},{"round":5,"action":{"kind":"place","cell":{"row":0,"col":0},"hand":0},"reason":{"kind":"last-hand","cell":{"row":0,"col":0},"hand":0,"excluded":[{"cell":{"row":0,"col":0},"hand":1,"why":{"kind":"quota","line":{"col":0},"cells":[{"row":3,"col":0},{"row":4,"col":0}]}},{"cell":{"row":0,"col":0},"hand":2,"why":{"kind":"linked","edge":{"row":0,"col":0,"dir":"down"},"via":{"row":1,"col":0},"hand":1,"why":{"kind":"quota","line":{"row":1},"cells":[{"row":1,"col":1},{"row":1,"col":2}]}}}]}}],"contradiction":{"kind":"conflict","cell":{"row":0,"col":0}}}}
`),
};

/**
 * The sample steps of the three-hand game by name: at least one for every
 * technique, every kind of exclusion and every way in which a what-if ends.
 */
export const threeHandSampleSteps = {
  threeSignWins: inGame("3 hands: sign, the neighbour wins", fixtures.threeMixedEasy6, 0),
  threeSignLoses: inGame("3 hands: sign, the neighbour loses", fixtures.threeMixedEasy6, 4),
  threeSignSame: inGame("3 hands: sign, same", fixtures.threeMixedEasy6, 3),
  threeLastHand: inGame("3 hands: last-hand", fixtures.threeMixedEasy6, 5),
  threeLastHandTriple: inGame("3 hands: last-hand, three in a row", fixtures.threeClassicEasy9, 0),
  threeLastHandNoted: inGame("3 hands: last-hand, noted", fixtures.threeMixedExpert6, 6),
  threeLastHandDiffer,
  threeLastPlace: inGame("3 hands: last-place", fixtures.threeMixedEasy6, 9),
  threeLastPlaceTriple: inGame(
    "3 hands: last-place, three in a row",
    fixtures.threeClassicExpert9,
    13,
  ),
  threeLinkedLastHand: inGame("3 hands: linked-last-hand", fixtures.threeMixedMedium6, 14),
  threeLinkedLastHandPair: inGame("3 hands: linked-last-hand, = pairs", fixtures.threeHands6, 7),
  threeLinkedLastHandCapped,
  threeLinkedLastPlace: inGame("3 hands: linked-last-place", fixtures.threeMixedHard9, 18),
  threeLinkedLastPlaceTriple: inGame(
    "3 hands: linked-last-place, three in a row",
    fixtures.threeMixedExpert9,
    33,
  ),
  threeLinkedLastPlaceMany,
  threeChainedLastHand: inGame("3 hands: chained-last-hand", fixtures.threeSignsExpert6, 4),
  threeChainedLastHandFar: inGame(
    "3 hands: chained-last-hand, six signs",
    fixtures.threeSignsHard9,
    16,
  ),
  threeChainedLastHandNoted: inGame(
    "3 hands: chained-last-hand, noted",
    fixtures.threeSignsHard6,
    2,
  ),
  threeChainedLastPlace: inGame("3 hands: chained-last-place", fixtures.threeHands6, 13),
  threeLineCountOne,
  threeLineCountPlaces: inGame("3 hands: line-count that fills cells", fixtures.threeHands6, 17),
  threeLineCountBoth: inGame(
    "3 hands: line-count that fills and strikes out",
    fixtures.threeSignsExpert6,
    13,
  ),
  threeLineCountMany: inGame("3 hands: line-count, five groups", fixtures.threeSignsHard9, 25),
  threeHandFit: inGame("3 hands: hand-fit, one way", fixtures.threeClassicHard9, 14),
  threeHandFitUnits: inGame("3 hands: hand-fit with groups", fixtures.threeSignsHard9, 7),
  threeHandFitThree: inGame("3 hands: hand-fit, three ways", fixtures.threeMixedExpert9, 31),
  threeLineFit: inGame("3 hands: line-fit", fixtures.threeSignsHard6, 1),
  threeLineFitBoth: inGame(
    "3 hands: line-fit that fills and strikes out",
    fixtures.threeClassicExpert9,
    19,
  ),
  threeWhatIfNoHandAtOnce: inGame(
    "3 hands: what-if, no hand left at once",
    fixtures.threeMixedExpert6,
    4,
  ),
  threeWhatIfNoHand,
  threeWhatIfNoPlace: inGame("3 hands: what-if, no place left", fixtures.threeMixedExpert6, 5),
  threeWhatIfTriple,
  threeWhatIfConflict: inGame(
    "3 hands: what-if, two hands for a cell",
    fixtures.threeMixedExpert9,
    41,
  ),
  threeWhatIfSign: inGame("3 hands: what-if, a broken sign", fixtures.threeMixedExpert9, 42),
  threeWhatIfQuota: inGame("3 hands: what-if, one too many", fixtures.threeClassicExpert9, 20),
  threeWhatIfLong,
};
