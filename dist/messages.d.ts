import type { Cell, Difficulty, Line, Style, Technique } from "./engine/types.js";
import type { Assists } from "./state/types.js";
/** How a cell relates to one of its neighbours through a sign, seen from the cell. */
export interface SignRelation {
    /** `wins`: the cell beats the neighbour; `loses`: the neighbour beats the cell. */
    relation: "same" | "differ" | "wins" | "loses";
    neighbour: "left" | "right" | "above" | "below";
}
/** Everything the label of a cell can mention. */
export interface CellDescription {
    /** Zero-based. */
    row: number;
    /** Zero-based. */
    col: number;
    /** The name of the hand in the cell, or `null` when the cell is empty. */
    hand: string | null;
    given: boolean;
    /** The last check found the entry to be wrong. */
    flagged: boolean;
    /** The cell takes part in a rule violation that the board shows. */
    conflict: boolean;
    signs: readonly SignRelation[];
}
/** Two cells that a sign joins, in the order of their line. */
export type CellPair = readonly [Cell, Cell];
/** The cells of one line that take the same hand. */
export interface HintPlacement {
    /** The name of the hand. */
    hand: string;
    cells: readonly Cell[];
}
/**
 * What a line already holds of a hand: `count` cells, where a full line
 * holds it in `quota` cells.
 */
export interface HandCount {
    line: Line;
    /** The name of the hand. */
    hand: string;
    count: number;
    quota: number;
}
/**
 * What a tried filling of a line breaks: `cells` hold `hand` three times in
 * a row, or the hands of `pair` break the sign between them.
 */
export type HintFlaw = {
    kind: "triple";
    cells: readonly Cell[];
    hand: string;
} | {
    kind: "sign";
    sign: "same" | "differ";
    pair: CellPair;
};
/** Two empty cells next to `cap`, a cell of their line that is filled. */
export interface HintCappedPair {
    cells: CellPair;
    cap: Cell;
}
/** A sign of a line between the two cells that it joins. */
export interface HintSign {
    sign: "same" | "differ";
    pair: CellPair;
}
/**
 * Everything the hints say. The texts are built from structured parameters:
 * lines and cells with zero-based numbers, and the names of hands as the
 * symbol set gives them. Inside a sentence about one line, cells are named
 * by what tells them apart there: the column in a row, the row in a column.
 */
export interface HintMessages {
    /** The accessible name of the hint panel. */
    panel: string;
    back: string;
    next: string;
    apply: string;
    close: string;
    /** Where a frame stands among the frames of a hint; both numbers count from one. */
    progress(current: number, total: number): string;
    /** The name of every technique and what it is about, without naming cells. */
    technique: Record<Technique, {
        name: string;
        description: string;
    }>;
    /** Points at a row or a column. */
    lookAtLine(line: Line): string;
    /** Points at a cell. */
    lookAtCell(cell: Cell): string;
    /** What follows from a reason: the hands that cells of the line take. */
    conclusion(parts: {
        line: Line;
        placements: readonly HintPlacement[];
    }): string;
    /** Two neighbouring cells hold `hand`. */
    pair(parts: {
        line: Line;
        cells: CellPair;
        hand: string;
    }): string;
    /** The empty cell `middle` lies between two cells that hold `hand`. */
    sandwich(parts: {
        line: Line;
        middle: Cell;
        hand: string;
    }): string;
    /** A sign joins `cells`, of which `from` is filled and holds `hand`. */
    sign(parts: {
        line: Line;
        sign: "same" | "differ";
        cells: CellPair;
        from: Cell;
        hand: string;
    }): string;
    /** The line holds `hand` as often as it may. */
    quotaFull(parts: HandCount): string;
    /** An empty = pair lies next to `cap`, which holds `hand`. */
    equalPairCapped(parts: {
        line: Line;
        pair: CellPair;
        cap: Cell;
        hand: string;
    }): string;
    /** An empty = pair in a line that has room for only one more `hand`. */
    equalPairQuota(parts: HandCount & {
        pair: CellPair;
    }): string;
    /**
     * Follows a move of a what-if that fills one cell of an = pair: `cell`,
     * the other one, takes `hand` for the same reason, but the frames leave it
     * empty, because no move of the chain rests on it.
     */
    pairRest(parts: {
        line: Line;
        cell: Cell;
        hand: string;
    }): string;
    /** Each empty x pair holds `hand` exactly once. */
    crossPairs(parts: {
        line: Line;
        pairs: readonly CellPair[];
        hand: string;
    }): string;
    /**
     * Each empty = pair with an empty cell on either side holds `hand` exactly
     * twice among its four cells. `blocks` lists the four cells of each.
     */
    blocks(parts: {
        line: Line;
        blocks: readonly (readonly Cell[])[];
        hand: string;
    }): string;
    /** Says that the groups named before, and the cells counted here, use up the quota. */
    usedUp(parts: HandCount): string;
    /** The line needs exactly one more `hand`; its other empty cells take `other`. */
    lastOne(parts: {
        line: Line;
        hand: string;
        other: string;
    }): string;
    /** The last `hand` cannot go into `cell`: `cells` would hold `triple` three times in a row. */
    blockedByTriple(parts: {
        line: Line;
        cell: Cell;
        cells: readonly Cell[];
        triple: string;
    }): string;
    /** The last `hand` cannot go into `cell`: the sign between `pair` would break. */
    blockedBySign(parts: {
        line: Line;
        cell: Cell;
        sign: "same" | "differ";
        pair: CellPair;
    }): string;
    /**
     * No empty cell of the line can take its last `hand`, which a move of a
     * what-if can meet: the line cannot be completed. The frame has listed
     * every empty cell of the line with what stops the hand there. The
     * sentence comes after what the frame arrives at, which holds for each
     * cell by what stops the hand in that cell alone.
     */
    lastOneNowhere(parts: {
        line: Line;
        hand: string;
    }): string;
    /**
     * The line needs exactly two more `hand`, since it holds `count` of the
     * `quota` that it may, and an = sign joins the empty cells `pair`.
     */
    lastPair(parts: HandCount & {
        pair: CellPair;
    }): string;
    /**
     * Tries `hand` in both cells of that = pair. The line then holds all of
     * its `hand`, so its `rest` other empty cells, which can be none, take
     * `other`, and `flaw` is what breaks in the line that is filled this way.
     */
    lastPairTrial(parts: {
        line: Line;
        hand: string;
        other: string;
        rest: number;
        flaw: HintFlaw;
    }): string;
    /**
     * What the trial leaves: the two cells of the = pair hold the same hand,
     * which is not `hand`. The conclusion follows it.
     */
    lastPairRefuted(parts: {
        line: Line;
        pair: CellPair;
        hand: string;
    }): string;
    /**
     * Each of `pairs` is two empty cells next to a cell that holds `other`:
     * `other` in both would make three in a row, so the pair holds `hand` at
     * least once. Not more is known yet: the count comes later.
     */
    cappedPairs(parts: {
        line: Line;
        pairs: readonly HintCappedPair[];
        hand: string;
        other: string;
    }): string;
    /**
     * Each of `triples` is three empty cells in a row: they cannot all be
     * `other`, so they hold `hand` at least once.
     */
    emptyTriples(parts: {
        line: Line;
        triples: readonly (readonly Cell[])[];
        hand: string;
        other: string;
    }): string;
    /**
     * The count of a line with groups of empty cells that each hold `hand` at
     * least once, for the reasons given before: with the `count` cells that
     * hold `hand` they make the quota. So every group holds `hand` exactly
     * once and no cell outside the groups takes it. `groups` lists the two or
     * three cells of each group, the groups in the order of the line.
     */
    groupCount(parts: HandCount & {
        groups: readonly (readonly Cell[])[];
    }): string;
    /**
     * The line can be completed in `total` ways only, one or more, which the
     * frame lists after this text. What rules every other way out is said as
     * well, so that a reader can go through them: how many cells each hand
     * still `needs`, the `signs` of the line with an empty end, which can be
     * none and are marked on the board, and the rule against three equal hands
     * in a row. `agreeing` counts the empty cells that hold the same hand in
     * every way, which are marked as well; there is at least one.
     */
    lineEnumeration(parts: {
        line: Line;
        total: number;
        needs: readonly {
            hand: string;
            count: number;
        }[];
        signs: readonly HintSign[];
        agreeing: number;
    }): string;
    /** The accessible name of one completion: the names of its hands in line order. */
    completion(hands: readonly string[]): string;
    /** The captions of the frames of a what-if. */
    assumptionTitle: string;
    /** `current` counts the frames that tell the chain, from one. */
    implicationTitle(current: number, total: number): string;
    /**
     * Leads into a move of a what-if whose board is shown without hands that
     * the frames before it placed: `cells` of the line are empty again,
     * because this move follows from the same board as the moves that filled
     * them. There were `steps` of those moves, which is not the number of the
     * cells: one move can fill several cells.
     */
    sameBoard(parts: {
        line: Line;
        cells: readonly Cell[];
        steps: number;
    }): string;
    /**
     * Leads into a move of a what-if that fills `cells` although a frame
     * before it filled them: this move follows from the same board as the
     * `steps` moves that filled them, and on that board the cells are empty.
     * The board of the frame shows them with the hands of this move.
     */
    sameCell(parts: {
        line: Line;
        cells: readonly Cell[];
        steps: number;
    }): string;
    contradictionTitle: string;
    conclusionTitle: string;
    /** Assumes `hand` in a cell. */
    assume(parts: {
        cell: Cell;
        hand: string;
    }): string;
    /** A cell would have to hold two hands at once. */
    conflict(parts: {
        cell: Cell;
        hands: readonly [string, string];
    }): string;
    /** `cells` hold `hand` three times in a row. */
    brokenTriple(parts: {
        line: Line;
        cells: readonly Cell[];
        hand: string;
    }): string;
    /** The line holds `hand` in `count` cells, more than its quota. */
    brokenQuota(parts: HandCount): string;
    /** The hands of `pair` break the sign between them. */
    brokenSign(parts: {
        line: Line;
        sign: "same" | "differ";
        pair: CellPair;
    }): string;
    /** The assumption failed: the cell holds `hand` instead of `assumed`. */
    refuted(parts: {
        cell: Cell;
        assumed: string;
        hand: string;
    }): string;
    /** Shown while the engine works on a hint. */
    searching: string;
    /** There is no hint because entries are wrong; `count` of them were flagged. */
    mistakes(count: number): string;
    /** The title of the panel when no technique finds a step. */
    stuckTitle: string;
    /** Offers to reveal a cell instead of a hint. */
    stuck: string;
    /** The label of the button that reveals the cell. */
    reveal: string;
    /** Announces a revealed cell. */
    revealed(parts: {
        cell: Cell;
        hand: string;
    }): string;
    /** The engine failed to answer. */
    failed: string;
    /** The engine has no hints for this kind of puzzle. */
    unsupported: string;
}
/**
 * What the dialog with the rules of the game says. `hands` are the names of
 * the hands in play, in ascending order.
 */
export interface HelpMessages {
    /** The title of the dialog and the name of the button that opens it. */
    title: string;
    /** The button that closes the dialog. */
    close: string;
    /** What the player has to do. */
    goal(hands: readonly string[]): string;
    rulesTitle: string;
    /** A rule of the two-hand game: no three equal hands lie next to each other. */
    noThree: string;
    /** Describes the picture of that rule: the line `fine` keeps it, `broken` holds `hand` three times in a row. */
    noThreeExample(parts: {
        fine: Line;
        broken: Line;
        hand: string;
    }): string;
    /** A rule of the two-hand game: every line holds every hand equally often. */
    balance(hands: readonly string[]): string;
    /** Describes the picture of that rule: the line `fine` keeps it, the counted line holds `hand` too often. */
    balanceExample(parts: HandCount & {
        fine: Line;
    }): string;
    /** A rule of the two-hand game: what the two signs mean. */
    signs: string;
    /** Describes the picture of that rule, in which every sign is kept. */
    signsExample: string;
    playTitle: string;
    /** What a tap or click on a cell does. */
    tap(hands: readonly string[]): string;
    /** The hands a puzzle starts with never change. */
    givens: string;
    /** How to play with the keyboard. */
    keyboard(hands: readonly string[]): string;
    assistTitle: string;
    /** The board marks rule violations while it is filled. */
    liveFeedback: string;
    /** What the Check button does. */
    check: string;
    /** What the Hint button does. */
    hint: string;
}
/** What `PuzzleApp` says around the player: the form that asks for a puzzle and its notices. */
export interface AppMessages {
    /** The accessible name of the app while no puzzle is on show. */
    label: string;
    /**
     * The accessible name of the app while a puzzle is on show, which is
     * announced when the puzzle arrives. `difficulty` is the name of the
     * wanted difficulty, or `null` for any.
     */
    shownLabel(parts: {
        size: number;
        style: Style;
        difficulty: string | null;
        seed: string;
    }): string;
    /** The heading of the form. */
    formTitle: string;
    /** The label of the choice between games. */
    game: string;
    /** The name of a game, from the names of its hands. */
    gameName(hands: readonly string[]): string;
    size: string;
    /** The name of a board size, such as "6 × 6". */
    sizeName(size: number): string;
    /** The label of the choice between clue styles. */
    style: string;
    styleName: Record<Style, string>;
    difficulty: string;
    /** The choice that asks for no particular difficulty. */
    anyDifficulty: string;
    seed: string;
    /** Shown in the empty seed field. */
    seedPlaceholder: string;
    seedHelp: string;
    /** The text in the seed field is not a seed. */
    seedInvalid: string;
    generate: string;
    /** The label of the Generate button while a puzzle is being generated. */
    generating: string;
    /** Shown while the engine is asked what it offers. */
    loading: string;
    /** Shown while the puzzle that the app starts with is being generated. */
    preparing: string;
    /** The engine did not say what it offers. */
    infoFailed: string;
    /** The engine has not said for a long time what it offers; follows `loading` or `preparing`. */
    slow: string;
    retry: string;
    /** The engine offers no puzzles at all. */
    nothingOffered: string;
    /**
     * No puzzle of the wanted difficulty came up. `fixed` tells that the seed
     * was chosen by a person or a link and not drawn at random.
     */
    targetNotReached(parts: {
        difficulty: string;
        seed: string;
        fixed: boolean;
    }): string;
    /** The engine does not offer what was asked for. */
    unsupported: string;
    /** The engine found the request malformed. */
    invalidRequest: string;
    /** Any other failure to generate a puzzle. */
    failed: string;
    /** The accessible name of the line under the player that tells which puzzle this is. */
    summaryLabel: string;
    /**
     * The settings a puzzle was asked for, as the items of that line; the seed
     * follows them. `difficulty` is the name of the wanted difficulty, or
     * `null` for any.
     */
    summary(parts: {
        size: number;
        style: Style;
        difficulty: string | null;
    }): string[];
}
/**
 * Every string the player shows or announces. The module is the single place
 * to translate or reword the user interface: pass a replacement to the
 * `messages` prop of a component.
 */
export interface Messages {
    /** The accessible name of the board. */
    boardLabel(size: number): string;
    /** The accessible name of a cell. */
    cellLabel(cell: CellDescription): string;
    /** How to play with the keyboard; `hands` are the names of the hands in play. */
    keyboardHelp(hands: readonly string[]): string;
    /** The names of the difficulty tiers. */
    difficulty: Record<Difficulty, string>;
    /** The accessible name of the difficulty badge. */
    difficultyLabel(name: string): string;
    newPuzzle: string;
    /** The accessible name of the group of buttons under the board. */
    controls: string;
    undo: string;
    redo: string;
    reset: string;
    check: string;
    hint: string;
    resetTitle: string;
    resetMessage: string;
    resetConfirm: string;
    /** Asks before a game with entries is given up for a new puzzle. */
    leaveTitle: string;
    leaveMessage: string;
    leaveConfirm: string;
    cancel: string;
    /** What a check found: the number of entries that differ from the solution. */
    checkResult(mistakes: number): string;
    solvedTitle: string;
    /** The line under the title of the completion banner. */
    solvedDetail(assists: Assists): string;
    /** What assistive technology announces when the board is solved. */
    solvedAnnouncement: string;
    /** Everything the hints say. */
    hints: HintMessages;
    /** The dialog with the rules of the game. */
    help: HelpMessages;
    /** What `PuzzleApp` says around the player. */
    app: AppMessages;
}
/** The English user interface. */
export declare const defaultMessages: Messages;
