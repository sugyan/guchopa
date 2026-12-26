import type { Cell, Difficulty, Line, Rules, Style, Technique } from "./engine/types.js";
import type { EntryRefusal } from "./state/reducer.js";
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
    /**
     * The names of the hands that an empty cell shows as those it can still
     * take, by its note or by automatic candidates. None for a filled cell and
     * for one that shows none, which is every cell of the two-hand game.
     */
    candidates: readonly string[];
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
/** A cell next to another one, and on which side of it. */
export interface HintNeighbour {
    cell: Cell;
    side: SignRelation["neighbour"];
}
/**
 * One look through a sign: with the hand of the cell before it, this
 * neighbour of that cell would hold `hand`. With `same` it holds the same
 * hand, with `beats` it has to beat the hand `before`, and with `loses` to
 * lose to it.
 */
export interface HintLink extends HintNeighbour {
    relation: "same" | "beats" | "loses";
    before: string;
    hand: string;
}
/** Why a cell cannot hold `hand`, in what the filled cells and the notes show. */
export type HintBar = 
/** An earlier hint or the player has struck the hand out. */
{
    kind: "noted";
    hand: string;
}
/** The line of the cell holds the hand in `count` cells, which is all it may. */
 | ({
    kind: "quota";
} & HandCount)
/** `cells` of the line hold the hand and are three in a row with the cell. */
 | {
    kind: "triple";
    line: Line;
    cells: CellPair;
    hand: string;
}
/** The neighbour holds the hand, and the sign between the two wants different hands. */
 | {
    kind: "differ";
    neighbour: HintNeighbour;
    hand: string;
}
/** An = sign gives the empty neighbour the same hand, and the line has room for one more only. */
 | ({
    kind: "pair-quota";
    neighbour: HintNeighbour;
} & HandCount)
/** The same two cells would be three in a row with `cap`, a filled cell of the line. */
 | {
    kind: "pair-capped";
    neighbour: HintNeighbour;
    line: Line;
    cap: Cell;
    hand: string;
};
/**
 * One hand that an empty cell cannot hold. `links` lead from the cell outward
 * along the signs, none for a cell that `bar` stops by itself; `bar` is about
 * the cell at their end. There are several `cells`, all in the line that the
 * frame is about, where the same bar stops the hand in each of them.
 *
 * `about` tells what the frame is talking about, and with it how the cells
 * are named: one `cell` and its hands, one hand and its places in a `line`,
 * or both, the hands of the cells of a line. A text about both has to name
 * the cell: the line that crosses there may well hold the hand.
 */
export interface HintExclusion {
    cells: readonly Cell[];
    hand: string;
    about: {
        kind: "cell";
    } | {
        kind: "place";
        line: Line;
    } | {
        kind: "both";
        line: Line;
    };
    links: readonly HintLink[];
    bar: HintBar;
}
/** A way to fill the empty `cells` of a line that signs join, with a hand for each. */
export interface HintWay {
    line: Line;
    cells: readonly Cell[];
    hands: readonly string[];
}
/** Several ways to fill the same cells. */
export interface HintWays {
    line: Line;
    cells: readonly Cell[];
    ways: readonly (readonly string[])[];
}
/** What the hints of the three-hand game say besides the texts that both games share. */
export interface ThreeHandHintMessages {
    /** Points at a cell and asks which hands are left for it. */
    lookForHands(cell: Cell): string;
    /** Points at a line that needs `need` more of a hand and asks where they can go. */
    lookForPlaces(parts: {
        line: Line;
        hand: string;
        need: number;
    }): string;
    /** Points at a line and at the hand that is counted in it. */
    lookAndCount(parts: {
        line: Line;
        hand: string;
    }): string;
    /** A win sign joins `cells`: `from` holds `hand`, and the other one wins or loses against it. */
    winSign(parts: {
        line: Line;
        cells: CellPair;
        from: Cell;
        hand: string;
        /** The hand of the other cell. */
        other: string;
        /** Whether the filled cell is the one that wins. */
        wins: boolean;
    }): string;
    /** Why one hand is out in one cell, in one text; for no link or one. */
    excluded(parts: HintExclusion): string;
    /**
     * The same for two and more links, which are easier to follow one below the
     * other: what the frame shows, from the top to the bottom. A text is a
     * paragraph, and a list of texts has an item for each. All of them together
     * can be one sentence, in the order that its language asks for.
     */
    excludedAlong(parts: HintExclusion): readonly (string | readonly string[])[];
    /** Follows an exclusion that rules out further hands of the line on its way. */
    excludedToo(parts: {
        line: Line;
        items: readonly {
            cell: Cell;
            hand: string;
        }[];
    }): string;
    /** Leads into the hands of a cell. */
    handsOf(cell: Cell): string;
    /** `out` are the two hands that the frames before have ruled out. */
    handLeft(parts: {
        out: readonly [string, string];
    }): string;
    /** What follows for a cell on its own. */
    mustBe(parts: {
        cell: Cell;
        hand: string;
    }): string;
    cannotBe(parts: {
        cell: Cell;
        hand: string;
    }): string;
    /** How many of a hand a line holds and needs. */
    needs(parts: HandCount & {
        need: number;
    }): string;
    /** `cells` are the empty cells of the line that are left for a hand: as many as it needs. */
    placesLeft(parts: {
        line: Line;
        cells: readonly Cell[];
        hand: string;
    }): string;
    /**
     * Follows a move of a what-if that fills some of those cells: the others
     * take the hand as well, but no move of the chain rests on them.
     */
    placesRest(parts: {
        line: Line;
        cells: readonly Cell[];
        hand: string;
    }): string;
    /**
     * The groups of a line: empty cells that signs join, so that one hand
     * decides the others. `groups` lists those of several cells; every other
     * empty cell is a group of its own, and `singles` tells whether there is
     * one. The frame lists the three ways of every group after this text, each
     * with a number that counts the hand. A line without a group of several
     * cells has no such frame.
     */
    groups(parts: {
        line: Line;
        hand: string;
        groups: readonly (readonly Cell[])[];
        singles: boolean;
    }): string;
    /** Leads into the ways that are out before anything is counted. */
    waysOut: string;
    /** A hand that is out in one cell of a group takes this whole way with it. */
    wayOut(way: HintWay): string;
    /** Leads into the hands that are out in the cells of a line before it is completed. */
    handsOut(line: Line): string;
    /**
     * How many of a hand the line needs exactly. The groups follow with their
     * ways, those that do not go with that number in a frame, and then why.
     */
    countLead(parts: {
        line: Line;
        hand: string;
        need: number;
    }): string;
    /**
     * Each of `ways` to fill a group brings `count` of the hand, and the other
     * empty cells of the line at least `rest` where that is an `excess`, and
     * else at most `rest`. Together that is more or less than the line needs.
     * The cells that hold the hand already have no part in these numbers.
     * `alone` tells that the group has all empty cells of the line.
     */
    miscounted(parts: HintWays & {
        hand: string;
        count: number;
        rest: number;
        need: number;
        excess: boolean;
        alone: boolean;
    }): string;
    /**
     * All `total` ways to give the line the `need` cells of a hand that it
     * needs. `grouped` tells whether signs join some of its empty cells, and
     * `out` whether the frames before have ruled the hand out in one of them,
     * without which there can be more ways. The frame lists the ways after
     * this text.
     */
    fits(parts: {
        line: Line;
        hand: string;
        need: number;
        total: number;
        grouped: boolean;
        out: boolean;
    }): string;
    /** The accessible name of one of those ways. */
    fit(parts: {
        line: Line;
        cells: readonly Cell[];
        hand: string;
    }): string;
    /** None of the `total` ways gives `hand` to any of the empty `cells`. */
    neverThere(parts: HintPlacement & {
        line: Line;
        total: number;
    }): string;
    /** Every one of the `total` ways gives `hand` to each of the empty `cells`. */
    alwaysThere(parts: HintPlacement & {
        line: Line;
        total: number;
    }): string;
    /** None of the `total` ways goes with any of `ways` to fill a group. */
    unfitting(parts: HintWays & {
        total: number;
    }): string;
    /** The only way that is left for a group. */
    wayLeft(way: HintWay): string;
    /** The name of a group in the list of its ways. */
    groupName(parts: {
        line: Line;
        cells: readonly Cell[];
    }): string;
    /**
     * The accessible name of a way in that list. `status`: it is still
     * possible, was out before, or is ruled out by this step.
     */
    way(parts: HintWay & {
        hand: string;
        count: number;
        status: "possible" | "out" | "refuted";
    }): string;
    /**
     * The line can be completed in `total` ways only, which the frame lists
     * after this text. What rules every other way out: how many cells each hand
     * still `needs`, the signs of the line, which are marked if there are
     * `signs`, the rule against three in a row, and the hands that are crossed
     * out on the board if there are any `out`. `agreeing` are the empty cells
     * with one hand in all ways; `losing` counts those that have a hand in none
     * of them that was possible before.
     */
    lineFit(parts: {
        line: Line;
        total: number;
        needs: readonly {
            hand: string;
            count: number;
        }[];
        signs: boolean;
        out: boolean;
        agreeing: readonly Cell[];
        losing: number;
    }): string;
    /** What follows for the cells of a line: the hands that they take and those that they cannot take. */
    conclusion(parts: {
        line: Line;
        placements: readonly HintPlacement[];
        eliminations: readonly HintPlacement[];
    }): string;
    /**
     * Leads into a move of a what-if, as `sameBoard` and `sameCell` do, where
     * the cells are not all in one line.
     */
    shownEmpty(parts: {
        cells: readonly Cell[];
        steps: number;
    }): string;
    stillEmpty(parts: {
        cells: readonly Cell[];
        steps: number;
    }): string;
    /** The hands of `pair` break the win sign between them, which is open towards `winner`. */
    brokenWinSign(parts: {
        line: Line;
        pair: CellPair;
        winner: Cell;
        /** The hands of the cell that should win and of the other one. */
        hands: readonly [string, string];
    }): string;
    /** Leads into a contradiction: a cell has no hand left. */
    noHandLead(cell: Cell): string;
    /** Ends it, after its frames have ruled out every hand of the cell. */
    noHand(cell: Cell): string;
    /** Ends a contradiction: the line has `free` cells left for the `need` cells of a hand. */
    noPlace(parts: {
        line: Line;
        hand: string;
        need: number;
        free: number;
    }): string;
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
    /** The name of every technique of both games and what it is about, without naming cells. */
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
    /** What only the hints of the three-hand game say. */
    threeHands: ThreeHandHintMessages;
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
/** Two hands, by their names, of which the first one beats the second one. */
export interface HandWin {
    winner: string;
    loser: string;
}
/**
 * What the dialog with the rules of the game says. `hands` are the names of
 * the hands in play, in ascending order.
 */
export interface HelpMessages {
    /** The title of the dialog and the name of the button that opens it. */
    title: string;
    /**
     * What the button of the player that opens the dialog shows: one character
     * in a ring. Assistive technology reads `title` in its place.
     */
    mark: string;
    /** The button that closes the dialog. */
    close: string;
    /** What the player has to do. */
    goal(hands: readonly string[]): string;
    rulesTitle: string;
    /** A rule of both games: no three equal hands lie next to each other. */
    noThree: string;
    /** Describes the picture of that rule: the line `fine` keeps it, `broken` holds `hand` three times in a row. */
    noThreeExample(parts: {
        fine: Line;
        broken: Line;
        hand: string;
    }): string;
    /** A rule of both games: every line holds every hand equally often. */
    balance(hands: readonly string[]): string;
    /** Describes the picture of that rule: the line `fine` keeps it, the counted line holds `hand` too often. */
    balanceExample(parts: HandCount & {
        fine: Line;
    }): string;
    /** A rule of the two-hand game: what the two signs mean. */
    signs: string;
    /** Describes the picture of that rule, in which every sign is kept. */
    signsExample: string;
    /** A rule of the three-hand game: what its signs mean, and which hand beats which. */
    winSigns(wins: readonly HandWin[]): string;
    /**
     * Describes the picture of that rule, in which every sign is kept: in each
     * of the lines a sign is open towards `winner`.
     */
    winSignsExample(signs: readonly {
        line: Line;
        winner: string;
    }[]): string;
    playTitle: string;
    /** What a tap or click on a cell does in the two-hand game. */
    tap(hands: readonly string[]): string;
    /** How a hand is entered in the three-hand game: a cell is selected, then a hand is pressed. */
    select: string;
    /** Three-hand game: what the notes are for and where each hand stands in them. */
    notes(hands: readonly string[]): string;
    /** Three-hand game: what automatic candidates show, and what they leave to the player. */
    autoCandidates: string;
    /** The hands a puzzle starts with never change. */
    givens: string;
    /** How to play with the keyboard. */
    keyboard(hands: readonly string[]): string;
    /** Follows `keyboard` in the three-hand game: the keys for notes. */
    notesKeyboard: string;
    assistTitle: string;
    /** The board marks rule violations while it is filled. */
    liveFeedback: string;
    /** What the Check button does. */
    check: string;
    /** What the Hint button does. */
    hint: string;
    /** Follows `hint` in the three-hand game: what a step does that rules a hand out. */
    hintNotes: string;
}
/** What the palette says, the buttons that fill the selected cell in the three-hand game. */
export interface PaletteMessages {
    /** The accessible name of the group of buttons. */
    label: string;
    /** The button that puts a hand into the cell, by the name of the hand. */
    hand(hand: string): string;
    /** The button that adds a hand to the note of the cell or takes it out. */
    noteHand(hand: string): string;
    erase: string;
    /** The switch that makes the buttons and the keys of the hands write notes. */
    notes: string;
    /** The switch that shows in every empty cell the hands that the filled cells leave to it. */
    autoCandidates: string;
    /** Announced when a key has turned the notes on or off. */
    notesSwitched(on: boolean): string;
    /** Why a hand does nothing to the selected cell; `hand` is `null` for the button that erases. */
    refused(parts: {
        reason: EntryRefusal;
        hand: string | null;
    }): string;
    /** Follows `keyboardHelp`: the keys for notes. */
    keyboardHelp: string;
}
/** What `PuzzleApp` says around the player: the form that asks for a puzzle and its notices. */
export interface AppMessages {
    /** The accessible name of the app while no puzzle is on show. */
    label: string;
    /**
     * The accessible name of the app while a puzzle is on show, which is
     * announced when the puzzle arrives. `hands` is the number of hands of
     * its game, and `difficulty` the name of the wanted difficulty, or `null`
     * for any.
     */
    shownLabel(parts: {
        hands: Rules["hands"];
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
     * follows them. `hands` is the number of hands of its game, and
     * `difficulty` the name of the wanted difficulty, or `null` for any.
     */
    summary(parts: {
        hands: Rules["hands"];
        size: number;
        style: Style;
        difficulty: string | null;
    }): string[];
    /**
     * The last item of that line: the seed, with what says that it is one. The
     * digits can be selected as a whole wherever they stand in the text, as long
     * as they are there as they were given.
     */
    summarySeed(seed: string): string;
    /** Stands between two items of that line, unless the line breaks there. */
    summarySeparator: string;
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
    /** Stands between two texts of whole sentences that follow each other in one paragraph. */
    sentenceGap: string;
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
    /** Takes the place of `resetMessage` when a cell has a note. */
    resetMessageWithNotes: string;
    resetConfirm: string;
    /** Asks before a game with entries is given up for a new puzzle. */
    leaveTitle: string;
    leaveMessage: string;
    /** Takes the place of `leaveMessage` when a cell has a note. */
    leaveMessageWithNotes: string;
    leaveConfirm: string;
    cancel: string;
    /** What a check found: the number of entries that differ from the solution. */
    checkResult(mistakes: number): string;
    solvedTitle: string;
    /** The line under the title of the completion banner. */
    solvedDetail(assists: Assists): string;
    /** What assistive technology announces when the board is solved. */
    solvedAnnouncement: string;
    /** The buttons that fill the selected cell in the three-hand game. */
    palette: PaletteMessages;
    /** Everything the hints say. */
    hints: HintMessages;
    /** The dialog with the rules of the game. */
    help: HelpMessages;
    /** What `PuzzleApp` says around the player. */
    app: AppMessages;
}
/** The English user interface. */
export declare const defaultMessages: Messages;
