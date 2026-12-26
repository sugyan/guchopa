/**
 * The engine contract: every JSON shape exchanged with the puzzle engine, and
 * the transport-neutral interface the player talks to.
 *
 * Field names are camelCase and enum-like unions are objects tagged with
 * `kind`. Optional fields are omitted when absent (never `null`), except
 * inside grids, where an empty cell or a missing sign is `null`. All row and
 * column numbers are zero-based.
 *
 * An engine gives the lists of a hint step in a fixed order, so that two
 * engines agree on a step in every detail:
 *
 * - positions in a line ascend from the left in a row and from the top in a
 *   column; every list of cells of a reason (the cells of a witness, of a
 *   capped pair and of a triple among them) and its `blocked` list ascend
 *   by position in the line, every list of edges by the position of the
 *   first end, and `capped` and `triples` by their first cell;
 * - the actions of a step about one line ascend along that line, and a
 *   what-if step has exactly one action;
 * - `completions` come in the order of their hands, rock before paper;
 * - a `chain` is sorted by `round`, and inside a round by the order in which
 *   the solver finds the deductions that the chain takes: by technique in
 *   the order of the ladder, then rows before columns, then in the order in
 *   which the technique goes through a line, and the actions of one
 *   deduction in ascending position. For an `equal-pair-capped` with a cap
 *   of another hand on either side, the instance of the cap before the pair
 *   comes first, whatever it holds.
 *
 * The three-hand game keeps these rules and adds to them:
 *
 * - `excluded` of a `last-hand` lists the lower of the two other hands
 *   first, that of a `no-hand` rock, paper and scissors, and that of a
 *   `line-fit` ascends by position and, for one cell, by hand;
 * - `units` ascend by position and cover every empty cell of their line
 *   once, and entry `s` of `states` is the one with the hand `s` in the
 *   first cell;
 * - `fits` come in the order of their lists of positions, and `completions`
 *   in the order of their hands, rock before paper before scissors;
 * - the actions of a `line-count` and of a `hand-fit` go unit by unit, one
 *   for each cell; those of a `line-fit` go by position and, for one cell,
 *   by hand; every other step has one action, except a `last-place`, whose
 *   actions ascend by position;
 * - in a `chain`, a `sign` comes by line and position, a `last-hand` by cell
 *   in row-major order and a `last-place` by line and then by hand.
 *
 * A deduction is one instance of a technique in one round of a chain. It
 * can give several cells; the chain then lists an implication for each of
 * them, one after the other, with the same `round` and the same `reason`.
 *
 * The player itself reads a step without relying on any of these orders
 * except the rounds of a chain, and it tells the implications of one
 * deduction together where they follow each other.
 */
/** 0 = rock, 1 = paper, 2 = scissors (scissors only in the three-hand game). */
export type Hand = 0 | 1 | 2;
/**
 * The relation a signed edge demands of its two cells. With
 * `d = (second - first) mod hands`: `same` is d = 0, `differ` is d != 0,
 * `second-wins` is d = 1 and `first-wins` is d = 2 (paper beats rock,
 * scissors beat paper, rock beats scissors). The two-hand game uses only
 * `same` and `differ`.
 */
export type Sign = "same" | "differ" | "first-wins" | "second-wins";
/** The difficulty tiers, easiest first. */
export type Difficulty = "easy" | "medium" | "hard" | "expert" | "master";
/** What kinds of clues a generated puzzle shows. */
export type Style = "mixed" | "sign-heavy" | "classic";
/** The rule set of a puzzle: the number of hands in play. */
export interface Rules {
    hands: 2 | 3;
}
/** A cell of the board. */
export interface Cell {
    row: number;
    col: number;
}
/** A row or a column. Exactly one key. */
export type Line = {
    row: number;
} | {
    col: number;
};
/** The edge joining cell (row, col), its "first" end, and the right / lower neighbour, its "second" end. */
export interface Edge {
    row: number;
    col: number;
    dir: "right" | "down";
}
/** A puzzle as it is posed: the given hands and the signs between cells. */
export interface Puzzle {
    rules: Rules;
    size: number;
    /** `size` rows of `size` cells. */
    givens: (Hand | null)[][];
    signs: {
        /** `size` rows of `size - 1` entries; `right[r][c]` joins (r, c) and (r, c + 1). */
        right: (Sign | null)[][];
        /** `size - 1` rows of `size` entries; `down[r][c]` joins (r, c) and (r + 1, c). */
        down: (Sign | null)[][];
    };
}
/** The player's view: givens and entries together. */
export interface Board {
    cells: (Hand | null)[][];
    /**
     * Three-hand game only: for every cell the hands that the player still
     * holds possible there, in any order. An empty list means that the cell has
     * no note, and the notes of filled cells are ignored.
     *
     * A note *shows* that a hand is out when it is not empty and does not hold
     * the hand. That is all an engine takes from the notes: which of the
     * eliminations that it finds itself the player already has. A note is never
     * a premise of a hint and never a mistake.
     */
    notes?: Hand[][][];
}
/** What `Engine.generate` is asked for. */
export interface GenerateRequest {
    rules: Rules;
    size: number;
    /** Decimal u64: "0" .. "18446744073709551615". */
    seed: string;
    /** Omitted = any difficulty. */
    difficulty?: Difficulty;
    /** Omitted = "mixed". */
    style?: Style;
}
/** Counts that describe a generated puzzle and the work it took. */
export interface GenerateStats {
    givens: number;
    signs: number;
    attempts: number;
}
/** A generated puzzle with its unique solution. */
export interface GenerateResult {
    puzzle: Puzzle;
    solution: Hand[][];
    /**
     * The rating of the generated puzzle (always present). A request without a
     * difficulty gets whatever rating comes up: with two hands any of the
     * five, also one that `StyleInfo.difficulties` does not list for the size
     * and style, and with three hands none above the last one of that list.
     */
    difficulty: Difficulty;
    /** Echo of the request. */
    seed: string;
    /** The style used. */
    style: Style;
    stats: GenerateStats;
    generatorVersion: number;
}
/** The answer to a hint request for the current board. */
export type Hint = 
/** Entries that differ from the solution, row-major. Notes are no entries. */
{
    kind: "mistakes";
    cells: Cell[];
} | {
    kind: "step";
    step: Step;
} | {
    kind: "solved";
}
/**
 * No technique applies and no what-if of any length refutes a hand. That
 * has not been seen on a generated puzzle, but it is not ruled out.
 */
 | {
    kind: "stuck";
};
/** The fourteen techniques of the two-hand game, cheapest first. */
export type TwoHandTechnique = "pair" | "sandwich" | "sign" | "quota-full" | "equal-pair-capped" | "equal-pair-quota" | "cross-pair-count" | "last-one" | "last-pair" | "group-count" | "balanced-block" | "line-enumeration" | "what-if-short" | "what-if-long";
/**
 * The techniques that only the three-hand game has, cheapest first. Its
 * ladder starts with `sign`, goes on with these nine and ends with
 * `what-if-short` and `what-if-long`.
 */
export type ThreeHandTechnique = "last-hand" | "last-place" | "linked-last-hand" | "linked-last-place" | "chained-last-hand" | "chained-last-place" | "line-count" | "hand-fit" | "line-fit";
/** The solving techniques of the logic solver, those of both games. */
export type Technique = TwoHandTechnique | ThreeHandTechnique;
/**
 * One consequence of a step.
 *
 * What a page does with the actions of a hint that the player accepts:
 * `place` enters the hand, and `eliminate` takes the hand out of the note of
 * the cell. If that note was empty, or would become empty, it becomes the two
 * other hands. The next hint relies on this.
 */
export type Action = 
/** The cell holds the hand. */
{
    kind: "place";
    cell: Cell;
    hand: Hand;
}
/** Three-hand game only: the empty cell does not hold the hand. */
 | {
    kind: "eliminate";
    cell: Cell;
    hand: Hand;
};
/** One deduction: the technique, what it changes and why. */
export interface Step {
    technique: Technique;
    actions: Action[];
    reason: Reason;
}
/**
 * Why a step holds. In the descriptions A is `hand` and B is the other hand;
 * "placed" means known on the board the hint was computed from (or, inside a
 * what-if chain, assumed or derived earlier in the chain).
 *
 * `sign` and `what-if` belong to both games, the other kinds of this list to
 * the two-hand game, and `ThreeHandReason` has those of the three-hand game.
 */
export type Reason = ThreeHandReason
/** Two adjacent placed cells hold A. Actions: B in each empty line neighbour of the pair. */
 | {
    kind: "pair";
    line: Line;
    cells: [Cell, Cell];
    hand: Hand;
}
/** Two placed cells hold A with exactly one empty cell between them. Action: B in the middle. */
 | {
    kind: "sandwich";
    line: Line;
    cells: [Cell, Cell];
    hand: Hand;
}
/**
 * `from` is the placed end of the signed edge and holds `hand`. Action: the
 * other end. With two hands the sign is `same` or `differ`, with three
 * hands `same` or one of the win signs.
 */
 | {
    kind: "sign";
    edge: Edge;
    sign: Sign;
    from: Cell;
    hand: Hand;
}
/** The line already holds its quota of A in `cells`. Actions: B in every empty cell of the line. */
 | {
    kind: "quota-full";
    line: Line;
    hand: Hand;
    cells: Cell[];
}
/**
 * `edge` is an "=" edge with both ends empty; `cap` is the placed line
 * neighbour of the pair and holds A. Actions: B in both ends (two more A
 * would make three in a row).
 */
 | {
    kind: "equal-pair-capped";
    line: Line;
    edge: Edge;
    cap: Cell;
    hand: Hand;
}
/**
 * The line has room for only one more A (`cells` hold A already); the "="
 * pair `edge` (both ends empty) would need two. Actions: B in both ends.
 */
 | {
    kind: "equal-pair-quota";
    line: Line;
    edge: Edge;
    hand: Hand;
    cells: Cell[];
}
/**
 * Each "x" edge in `pairs` (both ends empty, pairwise disjoint, at least
 * one) holds exactly one A; together with the placed `cells` that uses up
 * the quota of A. Actions: B in every other empty cell of the line.
 */
 | {
    kind: "cross-pair-count";
    line: Line;
    pairs: Edge[];
    hand: Hand;
    cells: Cell[];
}
/**
 * The line needs exactly one more A (`cells` hold A already). `blocked`
 * lists the empty cells where that A cannot go, each with what would break
 * if A went there and B into every other empty cell of the line. `free`
 * lists the remaining empty cells. Actions: B in every blocked cell; A in
 * the free cell if it is the only one.
 */
 | {
    kind: "last-one";
    line: Line;
    hand: Hand;
    cells: Cell[];
    blocked: Blocked[];
    free: Cell[];
}
/**
 * The line needs exactly two more A (`cells` hold A already). `edge` is an
 * "=" edge with both ends empty: its ends hold the same hand. If both held
 * A, every other empty cell of the line would hold B, and `witness` is
 * what would break then. Actions: B in both ends.
 */
 | {
    kind: "last-pair";
    line: Line;
    edge: Edge;
    hand: Hand;
    cells: Cell[];
    witness: Witness;
}
/**
 * Groups of empty cells that each hold A at least once: the "x" edges in
 * `pairs` (both ends empty, exactly one A); the entries of `capped` (two
 * adjacent empty cells whose placed line neighbour `cap` holds B, so they
 * are not both B); the `triples` (three consecutive empty cells, not all
 * B). The groups are pairwise disjoint, at least one of them is a capped
 * pair or a triple, and with the placed `cells` they use up the quota of
 * A. Actions: B in every empty cell of the line outside the groups.
 */
 | {
    kind: "group-count";
    line: Line;
    hand: Hand;
    cells: Cell[];
    pairs: Edge[];
    capped: CappedPair[];
    triples: [Cell, Cell, Cell][];
}
/**
 * Each "=" edge in `blocks` (both ends empty, both line neighbours empty)
 * spans four empty cells that hold two A and two B; `pairs` are "x" edges
 * as in cross-pair-count; with the placed `cells` the quota of A is used
 * up. Actions: B in every empty cell outside the blocks and pairs.
 */
 | {
    kind: "balanced-block";
    line: Line;
    blocks: Edge[];
    pairs: Edge[];
    hand: Hand;
    cells: Cell[];
}
/**
 * `completions` are all `total` ways to fill the line (each lists the
 * `size` hands in line order) that respect the placed cells, the quota,
 * the no-three rule and the signs inside the line. There are at most 3:
 * an engine leaves a line with more completions to a what-if, also where
 * all of them agree on a cell. Actions: every empty cell that holds the
 * same hand in all of them.
 */
 | {
    kind: "line-enumeration";
    line: Line;
    total: number;
    completions: Hand[][];
}
/**
 * Assuming `assumed` in `cell` forces the `chain` and ends in
 * `contradiction`. Action: with two hands the other hand in `cell`, with
 * three hands an `eliminate` of `assumed` there.
 *
 * The length of a chain counts its deductions, the runs of consecutive
 * implications with the same `round` and the same `reason`;
 * `chain.length` counts implications, which are filled cells. With three
 * hands, a contradiction `no-hand` or `no-place` counts as one more, and
 * the chain can be empty: the contradiction then stands on the board with
 * the assumption alone.
 *
 * A chain has no greatest length. A puzzle is rated with chains of 12
 * deductions at most, 4 of them for a `what-if-short`, but the chain of a
 * `what-if-long` step in a hint can be longer: on a board where every
 * what-if is longer, which right entries can bring about, the hint is the
 * shortest of them all the same.
 */
 | {
    kind: "what-if";
    cell: Cell;
    assumed: Hand;
    chain: Implication[];
    contradiction: Contradiction;
};
/** The reasons that only the three-hand game has. A line needs each hand `size / 3` times. */
export type ThreeHandReason = 
/**
 * `cell` is empty and cannot hold either of the two other hands, which
 * `excluded` lists. Action: place `hand` in `cell`.
 *
 * The techniques `last-hand`, `linked-last-hand` and `chained-last-hand`
 * share this kind. They differ in how far their exclusions reach: 0, 1, or
 * 2 and more.
 */
{
    kind: "last-hand";
    cell: Cell;
    hand: Hand;
    excluded: [Excluded, Excluded];
}
/**
 * `line` holds `hand` in the placed `cells` and needs more of it. `blocked`
 * lists the empty cells of the line that cannot hold the hand; the other
 * empty cells are exactly as many as the line needs. Actions: place `hand`
 * in each of them. `last-place`, `linked-last-place` and
 * `chained-last-place` share this kind as the three above share theirs.
 */
 | {
    kind: "last-place";
    line: Line;
    hand: Hand;
    cells: Cell[];
    blocked: Excluded[];
}
/**
 * `line` holds `hand` in the placed `cells` and needs `need` more. `units`
 * are all units of the line. A state is `refuted` when its `count` plus the
 * smallest counts of the other units, over their states that are not dead,
 * exceeds `need`, or when its `count` plus their largest counts falls short
 * of it. Actions, unit by unit: a unit with one state left takes the hands
 * of that state, and a unit with two left loses, cell by cell, the hand of
 * its refuted state.
 */
 | {
    kind: "line-count";
    line: Line;
    hand: Hand;
    need: number;
    cells: Cell[];
    units: Unit[];
}
/**
 * As a `line-count`, but exact for one hand: `fits` are all ways, at most
 * 3, to choose `need` empty cells for `hand` such that every unit holds the
 * hand exactly as in one of its states that are not dead, and no three
 * consecutive cells of the line hold it. A state is `refuted` when no fit
 * agrees with it. Actions as for a `line-count`.
 */
 | {
    kind: "hand-fit";
    line: Line;
    hand: Hand;
    need: number;
    cells: Cell[];
    units: Unit[];
    fits: Cell[][];
}
/**
 * `completions` are all `total` ways, at most 3, to fill the line (each
 * lists the `size` hands in line order) that keep the placed cells, avoid
 * every hand of `excluded` and respect the quota, the no-three rule and the
 * signs inside the line. `excluded` lists every excluded hand of every
 * empty cell of the line. Actions: an empty cell with the same hand in all
 * completions takes it; every other empty cell loses each hand that is not
 * in `excluded` and that no completion gives it.
 */
 | {
    kind: "line-fit";
    line: Line;
    total: number;
    completions: Hand[][];
    excluded: Excluded[];
};
/**
 * Why an empty cell cannot hold a hand, as something that can be checked on
 * the board alone.
 *
 * The *reach* of an exclusion counts the signs that it looks through: 0 for
 * `noted`, `quota`, `triple` and `differ`, 1 for `pair-quota` and
 * `pair-capped`, and one more than that of its `why` for `linked`.
 */
export type Exclusion = 
/**
 * An earlier step of the same solve took the hand away. In a hint the note
 * of the cell shows it: the note is not empty and does not hold the hand.
 */
{
    kind: "noted";
}
/** `line`, the row or the column of the cell, already holds all it may of the hand, in `cells`. */
 | {
    kind: "quota";
    line: Line;
    cells: Cell[];
}
/** The two placed `cells` hold the hand and are three in a row with the cell. */
 | {
    kind: "triple";
    cells: [Cell, Cell];
}
/** `edge` carries `differ` and joins the cell to a placed neighbour that holds the hand. */
 | {
    kind: "differ";
    edge: Edge;
}
/**
 * `edge` carries `same` and joins the cell to an empty neighbour. Both
 * would hold the hand, but `line`, the line of the edge, has room for one
 * more only; `cells` are its placed cells with the hand.
 */
 | {
    kind: "pair-quota";
    edge: Edge;
    line: Line;
    cells: Cell[];
}
/**
 * `edge` carries `same` and joins the cell to an empty neighbour. Both
 * would hold the hand and make three in a row with `cap`, the placed cell
 * right before or after the two in the line of the edge.
 */
 | {
    kind: "pair-capped";
    edge: Edge;
    cap: Cell;
}
/**
 * `edge` carries `same` or a win sign and joins the cell to the empty
 * neighbour `via`. With the hand in the cell, `via` would hold `hand`,
 * which `why` rules out there.
 */
 | {
    kind: "linked";
    edge: Edge;
    via: Cell;
    hand: Hand;
    why: Exclusion;
};
/** One hand that one empty cell cannot hold, and why. */
export interface Excluded {
    cell: Cell;
    hand: Hand;
    why: Exclusion;
}
/**
 * A run of consecutive empty cells of a line that `same` and win signs join,
 * as long as it goes; a single cell without such a sign is one as well.
 */
export interface Unit {
    cells: Cell[];
    states: [UnitState, UnitState, UnitState];
}
/**
 * One of the three ways to fill a unit. The state `s`, its index in
 * `states`, gives the hand `s` to the first cell and to every further cell
 * the hand that the sign before it forces; `hands` lists them in the order
 * of the cells. `count` is the number of cells that hold the hand of the
 * reason.
 */
export type UnitState = 
/** Possible as far as the step knows. */
{
    hands: Hand[];
    count: number;
    status: "kept";
}
/** The step shows it impossible. */
 | {
    hands: Hand[];
    count: number;
    status: "refuted";
}
/** Ruled out before the step: `dead` is the first cell of the unit whose hand is excluded. */
 | {
    hands: Hand[];
    count: number;
    status: "dead";
    dead: Excluded;
};
/** An empty cell that cannot take the last missing hand of its line, and why. */
export interface Blocked {
    cell: Cell;
    witness: Witness;
}
/**
 * What would break if the hand went into a blocked cell of a `last-one`, or
 * into both ends of the pair of a `last-pair`, and the other hand into every
 * other empty cell of the line.
 */
export type Witness = 
/** Three equal hands in a row. */
{
    kind: "triple";
    cells: [Cell, Cell, Cell];
    hand: Hand;
}
/** The sign that would be broken. */
 | {
    kind: "sign";
    edge: Edge;
};
/** Two adjacent empty cells and the placed line neighbour that keeps them from both holding its hand. */
export interface CappedPair {
    cells: [Cell, Cell];
    cap: Cell;
}
/**
 * One forced move of a what-if chain. `round` starts at 1. `reason` is one
 * of the first nine kinds of the two-hand game, down to `last-pair`: a chain
 * uses no `group-count`, no `balanced-block`, no `line-enumeration` and no
 * what-if. With three hands it is a `sign`, or a `last-hand` or a
 * `last-place` whose exclusions reach at most 1. `action` is a `place`.
 * It is the reason of the deduction that the chain takes for the move,
 * which need not be the cheapest technique that gives the cell: a chain
 * reuses a deduction for every cell that it gives.
 */
export interface Implication {
    round: number;
    action: Action;
    reason: Reason;
}
/** How a what-if chain ends. */
export type Contradiction = 
/** Two implications of the last round disagree on `cell`. */
{
    kind: "conflict";
    cell: Cell;
} | {
    kind: "rule";
    violation: Violation;
}
/**
 * Three-hand game only: the empty `cell` has no hand left. `excluded` tells
 * for rock, paper and scissors why, with exclusions that reach at most 1.
 */
 | {
    kind: "no-hand";
    cell: Cell;
    excluded: [Excluded, Excluded, Excluded];
}
/**
 * Three-hand game only: `line` holds `hand` in the placed `cells`, too few
 * of them, and cannot take the rest. `blocked` lists the empty cells that
 * cannot hold the hand, with exclusions that reach at most 1; `cells` and
 * the other empty cells of the line together are fewer than it needs.
 */
 | {
    kind: "no-place";
    line: Line;
    hand: Hand;
    cells: Cell[];
    blocked: Excluded[];
};
/** A broken rule among the filled cells of a board. */
export type Violation = 
/** Cells `start`, `start + 1`, `start + 2` of the line hold `hand`. */
{
    kind: "triple";
    line: Line;
    start: number;
    hand: Hand;
}
/** `hand` occurs `count` times in the line: too many. */
 | {
    kind: "quota";
    line: Line;
    hand: Hand;
    count: number;
}
/** Both ends of the signed edge are filled and break its sign. */
 | {
    kind: "sign";
    edge: Edge;
};
/** What the engine is and what it can generate. */
export interface EngineInfo {
    /** Crate version, e.g. "0.1.0". */
    engineVersion: string;
    generatorVersion: number;
    /** The ladder of the two-hand game with its fourteen techniques, cheapest first. */
    techniques: {
        technique: Technique;
        difficulty: Difficulty;
    }[];
    /** What `generate` supports. */
    games: GameInfo[];
}
/** The board sizes offered for one rule set. */
export interface GameInfo {
    rules: Rules;
    sizes: SizeInfo[];
    /**
     * The ladder of this game, cheapest first. Present for the three-hand game,
     * with its twelve techniques; omitted for the two-hand game, whose ladder
     * is `EngineInfo.techniques`. Its last tier can be one that no style
     * offers: ratings and hints use it all the same.
     */
    techniques?: {
        technique: Technique;
        difficulty: Difficulty;
    }[];
}
/** The styles offered for one board size. */
export interface SizeInfo {
    size: number;
    styles: StyleInfo[];
}
/** What `generate` offers for one size and one style. */
export interface StyleInfo {
    style: Style;
    /**
     * The difficulties that can be asked for with this size and style,
     * easiest first. They are no list of the ratings that a puzzle can have:
     * a two-hand puzzle that is made without a difficulty can have any of the
     * five. A three-hand puzzle of that kind is never harder than the last
     * difficulty here.
     */
    difficulties: Difficulty[];
}
/** Why an engine call failed. */
export type EngineErrorCode = 
/** Malformed input (bad seed, bad dimensions, hands that the rules forbid ...). */
"invalid-request"
/** Well-formed but not offered (size, style or rule set outside `info`). */
 | "unsupported"
/** No puzzle of the requested difficulty within the attempt budget. */
 | "target-not-reached"
/** `hint` on a puzzle that has no solution. */
 | "no-solution"
/** `hint` on a puzzle that has more than one solution. */
 | "not-unique" | "internal";
/**
 * The failure of an engine call. The WebAssembly functions throw a plain
 * object of this shape; `Engine` methods reject with an `Error` that carries
 * the code in its `code` property (read it with `engineErrorCode`).
 */
export interface EngineError {
    code: EngineErrorCode;
    message: string;
}
/**
 * A puzzle engine, whatever carries the calls: a Web Worker running
 * WebAssembly, a native bridge, a server or canned data.
 */
export interface Engine {
    info(): Promise<EngineInfo>;
    generate(request: GenerateRequest): Promise<GenerateResult>;
    hint(puzzle: Puzzle, board: Board): Promise<Hint>;
    /** A fresh random seed as a decimal u64 string. */
    randomSeed(): string;
}
