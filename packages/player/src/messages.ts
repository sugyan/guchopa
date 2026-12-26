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
export type HintFlaw =
  | { kind: "triple"; cells: readonly Cell[]; hand: string }
  | { kind: "sign"; sign: "same" | "differ"; pair: CellPair };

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
  | { kind: "noted"; hand: string }
  /** The line of the cell holds the hand in `count` cells, which is all it may. */
  | ({ kind: "quota" } & HandCount)
  /** `cells` of the line hold the hand and are three in a row with the cell. */
  | { kind: "triple"; line: Line; cells: CellPair; hand: string }
  /** The neighbour holds the hand, and the sign between the two wants different hands. */
  | { kind: "differ"; neighbour: HintNeighbour; hand: string }
  /** An = sign gives the empty neighbour the same hand, and the line has room for one more only. */
  | ({ kind: "pair-quota"; neighbour: HintNeighbour } & HandCount)
  /** The same two cells would be three in a row with `cap`, a filled cell of the line. */
  | { kind: "pair-capped"; neighbour: HintNeighbour; line: Line; cap: Cell; hand: string };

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
  about: { kind: "cell" } | { kind: "place"; line: Line } | { kind: "both"; line: Line };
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
  lookForPlaces(parts: { line: Line; hand: string; need: number }): string;
  /** Points at a line and at the hand that is counted in it. */
  lookAndCount(parts: { line: Line; hand: string }): string;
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
  excludedToo(parts: { line: Line; items: readonly { cell: Cell; hand: string }[] }): string;

  /** Leads into the hands of a cell. */
  handsOf(cell: Cell): string;
  /** `out` are the two hands that the frames before have ruled out. */
  handLeft(parts: { out: readonly [string, string] }): string;
  /** What follows for a cell on its own. */
  mustBe(parts: { cell: Cell; hand: string }): string;
  cannotBe(parts: { cell: Cell; hand: string }): string;

  /** How many of a hand a line holds and needs. */
  needs(parts: HandCount & { need: number }): string;
  /** `cells` are the empty cells of the line that are left for a hand: as many as it needs. */
  placesLeft(parts: { line: Line; cells: readonly Cell[]; hand: string }): string;
  /**
   * Follows a move of a what-if that fills some of those cells: the others
   * take the hand as well, but no move of the chain rests on them.
   */
  placesRest(parts: { line: Line; cells: readonly Cell[]; hand: string }): string;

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
  countLead(parts: { line: Line; hand: string; need: number }): string;
  /**
   * Each of `ways` to fill a group brings `count` of the hand, and the other
   * empty cells of the line at least `rest` where that is an `excess`, and
   * else at most `rest`. Together that is more or less than the line needs.
   * The cells that hold the hand already have no part in these numbers.
   * `alone` tells that the group has all empty cells of the line.
   */
  miscounted(
    parts: HintWays & {
      hand: string;
      count: number;
      rest: number;
      need: number;
      excess: boolean;
      alone: boolean;
    },
  ): string;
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
  fit(parts: { line: Line; cells: readonly Cell[]; hand: string }): string;
  /** None of the `total` ways gives `hand` to any of the empty `cells`. */
  neverThere(parts: HintPlacement & { line: Line; total: number }): string;
  /** Every one of the `total` ways gives `hand` to each of the empty `cells`. */
  alwaysThere(parts: HintPlacement & { line: Line; total: number }): string;
  /** None of the `total` ways goes with any of `ways` to fill a group. */
  unfitting(parts: HintWays & { total: number }): string;
  /** The only way that is left for a group. */
  wayLeft(way: HintWay): string;
  /** The name of a group in the list of its ways. */
  groupName(parts: { line: Line; cells: readonly Cell[] }): string;
  /**
   * The accessible name of a way in that list. `status`: it is still
   * possible, was out before, or is ruled out by this step.
   */
  way(
    parts: HintWay & { hand: string; count: number; status: "possible" | "out" | "refuted" },
  ): string;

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
    needs: readonly { hand: string; count: number }[];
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
  shownEmpty(parts: { cells: readonly Cell[]; steps: number }): string;
  stillEmpty(parts: { cells: readonly Cell[]; steps: number }): string;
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
  noPlace(parts: { line: Line; hand: string; need: number; free: number }): string;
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
  technique: Record<Technique, { name: string; description: string }>;
  /** Points at a row or a column. */
  lookAtLine(line: Line): string;
  /** Points at a cell. */
  lookAtCell(cell: Cell): string;
  /** What follows from a reason: the hands that cells of the line take. */
  conclusion(parts: { line: Line; placements: readonly HintPlacement[] }): string;

  /** Two neighbouring cells hold `hand`. */
  pair(parts: { line: Line; cells: CellPair; hand: string }): string;
  /** The empty cell `middle` lies between two cells that hold `hand`. */
  sandwich(parts: { line: Line; middle: Cell; hand: string }): string;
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
  equalPairCapped(parts: { line: Line; pair: CellPair; cap: Cell; hand: string }): string;
  /** An empty = pair in a line that has room for only one more `hand`. */
  equalPairQuota(parts: HandCount & { pair: CellPair }): string;
  /**
   * Follows a move of a what-if that fills one cell of an = pair: `cell`,
   * the other one, takes `hand` for the same reason, but the frames leave it
   * empty, because no move of the chain rests on it.
   */
  pairRest(parts: { line: Line; cell: Cell; hand: string }): string;
  /** Each empty x pair holds `hand` exactly once. */
  crossPairs(parts: { line: Line; pairs: readonly CellPair[]; hand: string }): string;
  /**
   * Each empty = pair with an empty cell on either side holds `hand` exactly
   * twice among its four cells. `blocks` lists the four cells of each.
   */
  blocks(parts: { line: Line; blocks: readonly (readonly Cell[])[]; hand: string }): string;
  /** Says that the groups named before, and the cells counted here, use up the quota. */
  usedUp(parts: HandCount): string;
  /** The line needs exactly one more `hand`; its other empty cells take `other`. */
  lastOne(parts: { line: Line; hand: string; other: string }): string;
  /** The last `hand` cannot go into `cell`: `cells` would hold `triple` three times in a row. */
  blockedByTriple(parts: {
    line: Line;
    cell: Cell;
    cells: readonly Cell[];
    triple: string;
  }): string;
  /** The last `hand` cannot go into `cell`: the sign between `pair` would break. */
  blockedBySign(parts: { line: Line; cell: Cell; sign: "same" | "differ"; pair: CellPair }): string;
  /**
   * No empty cell of the line can take its last `hand`, which a move of a
   * what-if can meet: the line cannot be completed. The frame has listed
   * every empty cell of the line with what stops the hand there. The
   * sentence comes after what the frame arrives at, which holds for each
   * cell by what stops the hand in that cell alone.
   */
  lastOneNowhere(parts: { line: Line; hand: string }): string;
  /**
   * The line needs exactly two more `hand`, since it holds `count` of the
   * `quota` that it may, and an = sign joins the empty cells `pair`.
   */
  lastPair(parts: HandCount & { pair: CellPair }): string;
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
  lastPairRefuted(parts: { line: Line; pair: CellPair; hand: string }): string;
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
  groupCount(parts: HandCount & { groups: readonly (readonly Cell[])[] }): string;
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
    needs: readonly { hand: string; count: number }[];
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
  sameBoard(parts: { line: Line; cells: readonly Cell[]; steps: number }): string;
  /**
   * Leads into a move of a what-if that fills `cells` although a frame
   * before it filled them: this move follows from the same board as the
   * `steps` moves that filled them, and on that board the cells are empty.
   * The board of the frame shows them with the hands of this move.
   */
  sameCell(parts: { line: Line; cells: readonly Cell[]; steps: number }): string;
  contradictionTitle: string;
  conclusionTitle: string;
  /** Assumes `hand` in a cell. */
  assume(parts: { cell: Cell; hand: string }): string;
  /** A cell would have to hold two hands at once. */
  conflict(parts: { cell: Cell; hands: readonly [string, string] }): string;
  /** `cells` hold `hand` three times in a row. */
  brokenTriple(parts: { line: Line; cells: readonly Cell[]; hand: string }): string;
  /** The line holds `hand` in `count` cells, more than its quota. */
  brokenQuota(parts: HandCount): string;
  /** The hands of `pair` break the sign between them. */
  brokenSign(parts: { line: Line; sign: "same" | "differ"; pair: CellPair }): string;
  /** The assumption failed: the cell holds `hand` instead of `assumed`. */
  refuted(parts: { cell: Cell; assumed: string; hand: string }): string;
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
  revealed(parts: { cell: Cell; hand: string }): string;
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
  noThreeExample(parts: { fine: Line; broken: Line; hand: string }): string;
  /** A rule of both games: every line holds every hand equally often. */
  balance(hands: readonly string[]): string;
  /** Describes the picture of that rule: the line `fine` keeps it, the counted line holds `hand` too often. */
  balanceExample(parts: HandCount & { fine: Line }): string;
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
  winSignsExample(signs: readonly { line: Line; winner: string }[]): string;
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
  refused(parts: { reason: EntryRefusal; hand: string | null }): string;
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
  targetNotReached(parts: { difficulty: string; seed: string; fixed: boolean }): string;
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

const NEIGHBOURS: Record<SignRelation["neighbour"], string> = {
  left: "the cell on its left",
  right: "the cell on its right",
  above: "the cell above",
  below: "the cell below",
};

const RELATIONS: Record<SignRelation["relation"], string> = {
  same: "same as",
  differ: "different from",
  wins: "beats",
  loses: "loses to",
};

function counted(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

/** "a", "a and b" or "a, b and c". */
function listed(items: readonly (string | number)[]): string {
  if (items.length <= 1) return items.join("");
  return `${items.slice(0, -1).join(", ")} and ${String(items.at(-1))}`;
}

/**
 * The same with a comma before the last item, for items that have an "and"
 * in them already: "in rows 1 and 2, and in rows 4 and 5".
 */
function listedApart(items: readonly string[]): string {
  if (items.length <= 1) return items.join("");
  return `${items.slice(0, -1).join(", ")}, and ${String(items.at(-1))}`;
}

/** "a", "a or b" or "a, b or c". */
function alternatives(items: readonly string[]): string {
  if (items.length <= 1) return items.join("");
  return `${items.slice(0, -1).join(", ")} or ${String(items.at(-1))}`;
}

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function lineNoun(line: Line): string {
  return "row" in line ? "row" : "column";
}

function lineName(line: Line): string {
  return "row" in line ? `row ${line.row + 1}` : `column ${line.col + 1}`;
}

function cellName(cell: Cell): string {
  return `the cell in row ${cell.row + 1}, column ${cell.col + 1}`;
}

/** The numbers that tell the cells of a line apart, counted from one. */
function numbersIn(line: Line, cells: readonly Cell[]): number[] {
  return cells.map((cell) => ("row" in line ? cell.col : cell.row) + 1);
}

/** Cells of a line by what tells them apart: "column 4", "columns 4 and 5" or "rows 1, 2 and 6". */
function placesIn(line: Line, cells: readonly Cell[]): string {
  const noun = "row" in line ? "column" : "row";
  return `${noun}${cells.length === 1 ? "" : "s"} ${listed(numbersIn(line, cells))}`;
}

/** Neighbouring cells of a line from the first to the last: "columns 3 to 5". */
function spanIn(line: Line, cells: readonly Cell[]): string {
  const numbers = numbersIn(line, cells);
  return `${"row" in line ? "columns" : "rows"} ${numbers[0] ?? 0} to ${numbers.at(-1) ?? 0}`;
}

/** "the cell in column 4" or "the cells in columns 4 and 5". */
function cellsIn(line: Line, cells: readonly Cell[]): string {
  return `the cell${cells.length === 1 ? "" : "s"} in ${placesIn(line, cells)}`;
}

/** The board before the `steps` moves of a what-if that filled `cells`, as a move after them calls it. */
function boardBefore(cells: readonly Cell[], steps: number): string {
  return (
    `the same board as the ${steps === 1 ? "step" : "steps"} that filled ` +
    (cells.length === 1 ? "it" : "them")
  );
}

/** A sign and the word after it stay on one line, hence the no-break spaces around here. */
const SIGNS = { same: "=", differ: "×" } as const;

/** A sign with the article that its name takes: "an equals sign", "a cross". */
const A_SIGN = {
  same: `an ${SIGNS.same}\u00a0sign`,
  differ: `a ${SIGNS.differ}\u00a0sign`,
} as const;

const SIGN_MEANINGS = {
  same: "they hold the same hand",
  differ: "they hold different hands",
} as const;

/** "2 more cells". */
function moreCells(count: number): string {
  return `${count} more ${count === 1 ? "cell" : "cells"}`;
}

/** Cells anywhere on the board: "row 1, column 2 and row 3, column 4". */
function cellsAnywhere(cells: readonly Cell[]): string {
  const places = listedApart(cells.map(place));
  return `the ${cells.length === 1 ? "cell" : "cells"} in ${places}`;
}

/** A cell by its row and column alone, for a sentence that names several. */
function place({ row, col }: Cell): string {
  return `row ${row + 1}, column ${col + 1}`;
}

/** What a neighbour across a sign would have to be, without the end of the sentence. */
function across({ side, relation, hand }: HintLink): string {
  const neighbour = NEIGHBOURS[side];
  switch (relation) {
    case "same":
      return `${neighbour} would be ${hand} as well (=\u00a0sign)`;
    case "beats":
      return `${neighbour} would have to beat it and be ${hand}`;
    case "loses":
      return `${neighbour} would have to lose to it and be ${hand}`;
  }
}

/** The same as a clause in a list of them, which names the cell by its row and column. */
function followed({ cell, relation, before, hand }: HintLink): string {
  switch (relation) {
    case "same":
      return `${place(cell)} would be ${hand} as well (=\u00a0sign),`;
    case "beats":
      return `${place(cell)} would be ${hand}, to beat ${before},`;
    case "loses":
      return `${place(cell)} would be ${hand}, to lose to ${before},`;
  }
}

/**
 * Why a cell cannot hold a hand, as a clause that begins in lower case. The
 * cell is the one that the sentence is about, or, `along` the signs, the one
 * that they have led to: then the names have to do without it. `it` tells
 * whether the word can only mean the hand, and not a cell.
 */
function barred(bar: HintBar, along: boolean, it = !along): string {
  const beside = ({ cell, side }: HintNeighbour) => (along ? place(cell) : NEIGHBOURS[side]);
  switch (bar.kind) {
    case "noted":
      return `${it ? "it" : bar.hand} has been struck out there before`;
    case "quota":
      return (
        `${lineName(bar.line)} already holds ${bar.hand} in ${counted(bar.count, "cell", "cells")}, ` +
        `as many as a ${lineNoun(bar.line)} may hold`
      );
    case "triple":
      return (
        `with ${cellsIn(bar.line, bar.cells)} of ${lineName(bar.line)} ` +
        `that would be ${bar.hand} three times in a row`
      );
    case "differ":
      return (
        `${beside(bar.neighbour)} holds ${bar.hand}, and the ${SIGNS.differ}\u00a0sign ` +
        `between them wants different hands`
      );
    case "pair-quota":
      return (
        `${beside(bar.neighbour)} would be ${bar.hand} as well (=\u00a0sign), ` +
        `and ${lineName(bar.line)} has room for only one more ${bar.hand}`
      );
    case "pair-capped":
      return (
        `${beside(bar.neighbour)} would be ${bar.hand} as well (=\u00a0sign), ` +
        `and with ${cellsIn(bar.line, [bar.cap])} of ${lineName(bar.line)} ` +
        `that would be three in a row`
      );
  }
}

/**
 * What a frame rules out: "Not rock", "Not in column 3" or "The cell in
 * column 3 cannot be rock". The last one names the cell and not the column,
 * which can hold the hand all the same, and often does: that is why it is out.
 */
function ruledOutTitle({ about, cells, hand }: HintExclusion): string {
  switch (about.kind) {
    case "cell":
      return `Not ${hand}`;
    case "place":
      return `Not in ${placesIn(about.line, cells)}`;
    case "both":
      return `${capitalised(cellsIn(about.line, cells))} cannot be ${hand}`;
  }
}

/** Leads from what is ruled out to what would follow without that: the hand is tried in the cell. */
function supposed({ about, hand }: HintExclusion): string {
  return about.kind === "place" ? `if that cell were ${hand}` : "if it were";
}

/** Neighbouring cells of a line: "row 2", "rows 2 and 3" or "rows 2 to 5". */
function groupPlaces(line: Line, cells: readonly Cell[]): string {
  return cells.length < 3 ? placesIn(line, cells) : spanIn(line, cells);
}

/**
 * The hands of each way in the order of its cells: "rock-paper-scissors in
 * rows 3 to 5" or "paper or scissors in row 2".
 */
function wayNames({ line, cells, ways }: HintWays): string {
  return `${alternatives(ways.map((hands) => hands.join("-")))} in ${groupPlaces(line, cells)}`;
}

function wayName({ hands, ...group }: HintWay): string {
  return wayNames({ ...group, ways: [hands] });
}

const threeHands: ThreeHandHintMessages = {
  lookForHands: (cell) => `Look at ${cellName(cell)}. Which hands can it still take?`,
  lookForPlaces: ({ line, hand, need }) =>
    `${capitalised(lineName(line))} needs ${hand} in ${moreCells(need)}. ` +
    `Where can ${need === 1 ? "it" : "they"} go?`,
  lookAndCount: ({ line, hand }) => `Look at ${lineName(line)} and count its ${hand}.`,
  winSign: ({ line, cells, from, hand, other, wins }) => {
    const [first, second] = cells;
    const to = first.row === from.row && first.col === from.col ? second : first;
    const winner = placesIn(line, [wins ? from : to]);
    const beats = wins ? `${hand} beats ${other}` : `${other} beats ${hand}`;
    return (
      `In ${lineName(line)}, the sign between ${placesIn(line, cells)} is open towards ${winner}: ` +
      `that cell wins. ${capitalised(cellsIn(line, [from]))} holds ${hand}, and ${beats}.`
    );
  },

  excluded: (parts) => {
    const { about, bar } = parts;
    const [link] = parts.links;
    const title = ruledOutTitle(parts);
    if (link !== undefined) {
      return `${title}: ${supposed(parts)}, ${across(link)}. But ${barred(bar, true)}.`;
    }
    const looksBehind = bar.kind === "pair-quota" || bar.kind === "pair-capped";
    return (
      `${title}: ${looksBehind ? `${supposed(parts)}, ` : ""}` +
      `${barred(bar, false, about.kind !== "both")}.`
    );
  },
  excludedAlong: (parts) => {
    const supposition =
      parts.about.kind === "both" ? "Suppose it were" : `Suppose it were ${parts.hand} there`;
    return [
      `${ruledOutTitle(parts)}. ${supposition}, and follow the signs:`,
      parts.links.map(followed),
      `but ${barred(parts.bar, true)}.`,
    ];
  },
  excludedToo: ({ line, items }) => {
    const parts = items.map(({ cell, hand }) => `${hand} for ${cellsIn(line, [cell])}`);
    return `That also rules out ${listedApart(parts)}.`;
  },

  handsOf: (cell) => `What is left for ${cellName(cell)}?`,
  handLeft: ({ out }) => `${capitalised(listed(out))} are out, and one hand is left.`,
  mustBe: ({ cell, hand }) => `So ${cellName(cell)} must be ${hand}.`,
  cannotBe: ({ cell, hand }) => `So ${cellName(cell)} cannot be ${hand}.`,

  needs: ({ line, hand, count, need }) =>
    count === 0
      ? `${capitalised(lineName(line))} holds no ${hand} yet and needs it in ` +
        `${counted(need, "cell", "cells")}.`
      : `${capitalised(lineName(line))} holds ${hand} in ${counted(count, "cell", "cells")} ` +
        `and needs it in ${need} more.`,
  placesLeft: ({ line, cells, hand }) =>
    cells.length === 1
      ? `Only ${cellsIn(line, cells)} is left for ${hand}.`
      : `Only ${cellsIn(line, cells)} are left for ${hand}, ` +
        `as many as the ${lineNoun(line)} needs.`,
  placesRest: ({ line, cells, hand }) =>
    `${capitalised(cellsIn(line, cells))} ${cells.length === 1 ? "takes" : "take"} ${hand} ` +
    `as well, but the chain does not need ${cells.length === 1 ? "it" : "them"}.`,

  groups: ({ line, hand, groups, singles }) => {
    const places = groups.map((cells) => `in ${groupPlaces(line, cells)}`);
    return [
      `Signs join the empty cells ${listedApart(places)}: there, one hand decides the ` +
        `others${groups.length === 1 ? "" : " of its group"}.`,
      ...(singles ? ["An empty cell without such a sign is a group of its own."] : []),
      "Every group can be filled in three ways, one for each hand of its first cell.",
      `The number behind a way counts its ${hand}.`,
    ].join(" ");
  },
  waysOut: "Some of these ways are out from the start:",
  wayOut: (way) => `So it is not ${wayName(way)}.`,
  handsOut: (line) => `Some hands are out in ${lineName(line)} already:`,
  countLead: ({ line, hand, need }) =>
    `${capitalised(lineName(line))} needs ${hand} in exactly ${moreCells(need)}. ` +
    `The framed ways do not add up to that:`,
  miscounted: ({ count, rest, excess, alone, hand, ...group }) => {
    const brings = `${capitalised(wayNames(group))} brings ${count === 0 ? "no" : count} ${hand}`;
    if (excess && rest === 0) return `${brings}. That alone is too many.`;
    if (alone) return `${brings}, and no other cell is empty. That is too few.`;
    if (rest === 0) {
      return `${brings}, and the other empty cells cannot bring any. That is too few.`;
    }
    return (
      `${brings}, and the other empty cells ${excess ? "at least" : "at most"} ${rest}. ` +
      `That makes ${count + rest}, ${excess ? "too many" : "too few"}.`
    );
  },
  fits: ({ line, hand, need, total, grouped, out }) => {
    const alone = out
      ? `Without the cells where ${hand} is out already and without three in a row`
      : "Without three in a row";
    // The ways that are left to the groups are those without a hand that is out.
    const limits = grouped
      ? "Without three in a row, and with the ways that are left to its groups"
      : alone;
    return (
      `${capitalised(lineName(line))} needs ${hand} in ${moreCells(need)}. ${limits}, ` +
      (total === 1 ? "there is only one way to place them:" : `there are only ${total} ways:`)
    );
  },
  fit: ({ line, cells, hand }) => `${hand} in ${placesIn(line, cells)}`,
  neverThere: ({ line, cells, hand, total }) => {
    const places = alternatives(cells.map((cell) => placesIn(line, [cell])));
    return total === 1
      ? `It has no ${hand} in ${places}.`
      : `None of them has ${hand} in ${places}.`;
  },
  alwaysThere: ({ line, cells, hand, total }) =>
    `${total === 1 ? "It has" : "All of them have"} ${hand} in ${placesIn(line, cells)}.`,
  unfitting: ({ total, ...group }) =>
    `${total === 1 ? "It does not go" : "None of them goes"} with ${wayNames(group)}.`,
  wayLeft: (way) =>
    way.cells.length === 1
      ? `Only ${way.hands.join("")} is left for ${cellsIn(way.line, way.cells)}.`
      : `Only one way is left in ${groupPlaces(way.line, way.cells)}: ${way.hands.join("-")}.`,
  groupName: ({ line, cells }) => {
    const [first = 0, last = first] = [numbersIn(line, cells)[0], numbersIn(line, cells).at(-1)];
    const noun = capitalised("row" in line ? "column" : "row");
    return first === last ? `${noun} ${first}` : `${noun}s ${first}–${last}`;
  },
  way: ({ hands, hand, count, status }) => {
    const state = { possible: "possible", out: "out from the start", refuted: "ruled out" }[status];
    return `${hands.join(", ")}: ${count} ${hand}, ${state}`;
  },

  lineFit: ({ line, total, needs, signs, out, agreeing, losing }) => {
    const missing = listed(needs.map(({ hand, count }) => `${count} more ${hand}`));
    const limits = [
      ...(signs ? ["with the marked signs"] : []),
      ...(out ? ["without the hands that are crossed out"] : []),
      "without three equal hands in a row",
    ];
    const remarks = [
      ...(agreeing.length > 0 ? [`They agree on ${cellsIn(line, agreeing)}.`] : []),
      ...(losing > 0 ? ["A hand that none of them has in a cell is out there."] : []),
    ];
    return [
      `${capitalised(lineName(line))} needs ${missing}.`,
      `${capitalised(listed(limits))}, it can be completed in ` +
        `${total === 1 ? "one way" : `${total} ways`} only.`,
      ...(total === 1 ? [] : remarks),
    ].join(" ");
  },
  conclusion: ({ line, placements, eliminations }) => {
    const parts = [
      ...placements.map(({ hand, cells }) => `${cellsIn(line, cells)} must be ${hand}`),
      ...eliminations.map(({ hand, cells }) => `${cellsIn(line, cells)} cannot be ${hand}`),
    ];
    return `So ${listedApart(parts)}.`;
  },

  shownEmpty: ({ cells, steps }) =>
    `${capitalised(cellsAnywhere(cells))} ${cells.length === 1 ? "is" : "are"} shown empty ` +
    `again: this step follows from ${boardBefore(cells, steps)}.`,
  stillEmpty: ({ cells, steps }) =>
    `${capitalised(cellsAnywhere(cells))} ${cells.length === 1 ? "is" : "are"} still empty for ` +
    `this step, which follows from ${boardBefore(cells, steps)}.`,
  brokenWinSign: ({ line, pair, winner, hands: [first, second] }) =>
    `Now the sign between ${placesIn(line, pair)} of ${lineName(line)} is broken: it is open ` +
    `towards ${placesIn(line, [winner])}, but ${first} does not beat ${second}.`,
  noHandLead: (cell) => `Now look at ${cellName(cell)}: no hand is left for it.`,
  noHand: () => "That rules out all three hands, so the cell cannot be filled at all.",
  noPlace: ({ line, hand, need, free }) =>
    free === 0
      ? `That leaves no cell for ${hand}, so the ${lineNoun(line)} cannot be completed at all.`
      : `That leaves only ${counted(free, "cell", "cells")} for ${hand}, but the ` +
        `${lineNoun(line)} needs it in ${need}. It cannot be completed at all.`,
};

const hints: HintMessages = {
  panel: "Hint",
  back: "Back",
  next: "Next",
  apply: "Apply",
  close: "Close",
  progress: (current, total) => `Step ${current} of ${total}`,
  technique: {
    pair: {
      name: "Pair",
      description: "Two equal hands side by side cannot get a third one next to them.",
    },
    sandwich: {
      name: "Sandwich",
      description: "An empty cell between two equal hands cannot hold a third one.",
    },
    sign: {
      name: "Sign",
      description: "A sign next to a filled cell decides its neighbour.",
    },
    "quota-full": {
      name: "Full count",
      description: "A line that holds all it may of one hand takes the other hand everywhere else.",
    },
    "equal-pair-capped": {
      name: "Blocked =\u00a0pair",
      description: "An empty =\u00a0pair next to a hand cannot hold that hand twice.",
    },
    "equal-pair-quota": {
      name: "No room for an =\u00a0pair",
      description: "An empty =\u00a0pair needs room for the same hand twice.",
    },
    "cross-pair-count": {
      name: "Counting ×\u00a0pairs",
      description: "An empty ×\u00a0pair holds each hand exactly once.",
    },
    "last-one": {
      name: "Last one",
      description: "When a line needs one more of a hand, try every empty cell for it.",
    },
    "last-pair": {
      name: "Last two",
      description: "When a line needs two more of a hand, try both in an empty =\u00a0pair.",
    },
    "group-count": {
      name: "Counting groups",
      description:
        "Some groups of empty cells need a hand at least once each. When they use up all that " +
        "the line may still take, its other cells get none.",
    },
    "balanced-block": {
      name: "Balanced block",
      description:
        "An empty =\u00a0pair with an empty cell on each side holds each hand exactly twice.",
    },
    "line-enumeration": {
      name: "All completions",
      description: "When a line can be completed in a few ways only, look for what they share.",
    },
    "last-hand": {
      name: "Last hand",
      description: "When two hands are ruled out in a cell, it takes the third one.",
    },
    "last-place": {
      name: "Last places",
      description:
        "When a line has only as many cells left for a hand as it needs, they all take it.",
    },
    "linked-last-hand": {
      name: "Last hand through a sign",
      description:
        "A hand can be ruled out in a cell because its neighbour behind a sign could not answer it.",
    },
    "linked-last-place": {
      name: "Last places through a sign",
      description:
        "A cell is no place for a hand when its neighbour behind a sign could not answer it.",
    },
    "chained-last-hand": {
      name: "Last hand along a chain of signs",
      description: "A hand can be ruled out in a cell by what it forces along several signs.",
    },
    "chained-last-place": {
      name: "Last places along a chain of signs",
      description: "A cell is no place for a hand when that goes wrong further along the signs.",
    },
    "line-count": {
      name: "Counting ways",
      description:
        "Signs join empty cells into groups. Count what every group brings of one hand, and see " +
        "which ways to fill it do not add up.",
    },
    "hand-fit": {
      name: "Fitting one hand",
      description: "When one hand fits into a line in a few ways only, look for what they share.",
    },
    "line-fit": {
      name: "Fitting a whole line",
      description: "When a line can be completed in a few ways only, look for what they share.",
    },
    "what-if-short": {
      name: "What if?",
      description: "Assume a hand in a cell and follow what it forces.",
    },
    "what-if-long": {
      name: "What if? Long chain",
      description: "Assume a hand in a cell and follow what it forces, step by step.",
    },
  },
  lookAtLine: (line) => `Look at ${lineName(line)}.`,
  lookAtCell: (cell) => `Look at ${cellName(cell)}.`,
  conclusion: ({ line, placements }) => {
    const parts = placements.map(({ hand, cells }) => `${cellsIn(line, cells)} must be ${hand}`);
    return `So ${parts.join(", and ")}.`;
  },

  pair: ({ line, cells, hand }) =>
    `In ${lineName(line)}, ${cellsIn(line, cells)} both hold ${hand}. ` +
    `A third ${hand} next to them would make three in a row.`,
  sandwich: ({ line, middle, hand }) =>
    `In ${lineName(line)}, the empty cell in ${placesIn(line, [middle])} lies between two cells ` +
    `that hold ${hand}. A third ${hand} there would make three in a row.`,
  sign: ({ line, sign, cells, from, hand }) =>
    `In ${lineName(line)}, ${A_SIGN[sign]} joins ${cellsIn(line, cells)}: ` +
    `${SIGN_MEANINGS[sign]}. ${capitalised(cellsIn(line, [from]))} holds ${hand}.`,
  quotaFull: ({ line, hand, count }) =>
    `${capitalised(lineName(line))} already holds ${hand} in ${count} cells, ` +
    `as many as a ${lineNoun(line)} may hold.`,
  equalPairCapped: ({ line, pair, cap, hand }) =>
    `In ${lineName(line)}, an =\u00a0sign joins the empty cells in ${placesIn(line, pair)}: ` +
    `${SIGN_MEANINGS.same}. Next to them, ${cellsIn(line, [cap])} holds ${hand}, ` +
    `so ${hand} in both would make three in a row.`,
  equalPairQuota: ({ line, pair, hand, count, quota }) =>
    `In ${lineName(line)}, an =\u00a0sign joins the empty cells in ${placesIn(line, pair)}: ` +
    `${SIGN_MEANINGS.same}. The ${lineNoun(line)} may hold ${hand} in ${quota} cells and ` +
    `already does in ${count}, so there is no room for two more.`,
  pairRest: ({ line, cell, hand }) =>
    `${capitalised(cellsIn(line, [cell]))} takes ${hand} as well, but the chain does not need it.`,
  crossPairs: ({ line, pairs, hand }) =>
    pairs.length === 1
      ? `In ${lineName(line)}, a ×\u00a0sign joins the empty cells in ` +
        `${placesIn(line, pairs[0] ?? [])}: exactly one of them is ${hand}.`
      : `In ${lineName(line)}, ×\u00a0signs join the empty cells ` +
        `${listedApart(pairs.map((pair) => `in ${placesIn(line, pair)}`))}: ` +
        `each pair holds ${hand} exactly once.`,
  blocks: ({ line, blocks: groups, hand }) => {
    const spans = listed(groups.map((cells) => spanIn(line, cells)));
    return groups.length === 1
      ? `In ${lineName(line)}, ${spans} are empty and an =\u00a0sign joins the middle two. ` +
          `Whatever those two hold, the cells beside them hold the other hand, ` +
          `so the four cells hold ${hand} exactly twice.`
      : `In ${lineName(line)}, ${spans} are empty and an =\u00a0sign joins the middle two of ` +
          `each group. Whatever those two hold, the cells beside them hold the other hand, ` +
          `so each group holds ${hand} exactly twice.`;
  },
  usedUp: ({ line, hand, count, quota }) => {
    const placed =
      count === 0
        ? ""
        : count === 1
          ? `With the cell that already holds ${hand}, `
          : `With the ${count} cells that already hold ${hand}, `;
    return capitalised(`${placed}that makes ${quota}, as many as the ${lineNoun(line)} may hold.`);
  },
  lastOne: ({ line, hand, other }) =>
    `${capitalised(lineName(line))} needs exactly one more ${hand}; ` +
    `its other empty cells will be ${other}.`,
  blockedByTriple: ({ line, cell, cells, triple }) =>
    `Not in ${placesIn(line, [cell])}: ${spanIn(line, cells)} would then be ${triple} ` +
    `three times in a row.`,
  blockedBySign: ({ line, cell, sign, pair }) =>
    `Not in ${placesIn(line, [cell])}: that would break the ${SIGNS[sign]}\u00a0sign between ` +
    `${placesIn(line, pair)}.`,
  lastOneNowhere: ({ line, hand }) =>
    `That leaves no cell for the last ${hand}, so the ${lineNoun(line)} cannot be completed at all.`,
  lastPair: ({ line, pair, hand, count, quota }) =>
    `${capitalised(lineName(line))} may hold ${hand} in ${quota} cells and ` +
    `${count === 0 ? "holds none yet" : `holds it in ${count}`}, so it needs exactly two more. ` +
    `An =\u00a0sign joins the empty cells in ${placesIn(line, pair)}: ${SIGN_MEANINGS.same}.`,
  lastPairTrial: ({ line, hand, other, rest, flaw }) => {
    const broken =
      flaw.kind === "triple"
        ? `${spanIn(line, flaw.cells)} would hold ${flaw.hand} three times in a row`
        : `the ${SIGNS[flaw.sign]}\u00a0sign between ${placesIn(line, flaw.pair)} would join two ` +
          `${flaw.sign === "same" ? "different" : "equal"} hands`;
    if (rest === 0) return `If both were ${hand}, ${broken}.`;
    const others = rest === 1 ? "the other empty cell" : "every other empty cell";
    return (
      `If both were ${hand}, the ${lineNoun(line)} would have all its ${hand}: ` +
      `${others} would be ${other}, and ${broken}.`
    );
  },
  lastPairRefuted: ({ hand }) => `The two cells hold the same hand, and it cannot be ${hand}.`,
  cappedPairs: ({ line, pairs, hand, other }) => {
    const [only] = pairs;
    if (pairs.length === 1 && only !== undefined) {
      return (
        `In ${lineName(line)}, the empty cells in ${placesIn(line, only.cells)} lie next to ` +
        `${cellsIn(line, [only.cap])}, which holds ${other}. ${capitalised(other)} in both ` +
        `would make three in a row, so at least one of them is ${hand}.`
      );
    }
    const places = pairs.map(
      ({ cells, cap }) => `${placesIn(line, cells)} (next to ${placesIn(line, [cap])})`,
    );
    return (
      `In ${lineName(line)}, each of these pairs of empty cells lies next to a cell that holds ` +
      `${other}: ${places.join(", ")}. ${capitalised(other)} in both cells of a pair would ` +
      `make three in a row, so each pair holds ${hand} at least once.`
    );
  },
  emptyTriples: ({ line, triples, hand, other }) =>
    triples.length === 1
      ? `In ${lineName(line)}, the cells in ${spanIn(line, triples[0] ?? [])} are empty. ` +
        `${capitalised(other)} in all three would make three in a row, ` +
        `so at least one of them is ${hand}.`
      : `In ${lineName(line)}, ${listed(triples.map((cells) => spanIn(line, cells)))} are ` +
        `three empty cells in a row each. ${capitalised(other)} in all three cells of a group ` +
        `would make three in a row, so each group holds ${hand} at least once.`,
  groupCount: ({ line, hand, count, quota, groups }) => {
    const placed =
      count === 0
        ? `holds no ${hand} yet`
        : `already holds ${hand} in ${counted(count, "cell", "cells")}`;
    const more = count === 0 ? "at least one" : "at least one more";
    const places = groups.map((cells) =>
      cells.length === 2 ? placesIn(line, cells) : spanIn(line, cells),
    );
    const [needed, exact] =
      groups.length === 1
        ? [`the empty cells in ${places.join("")} hold ${more}`, "Those cells therefore hold"]
        : [
            `each of these groups holds ${more}: ${places.join(", ")}`,
            "Each group therefore holds",
          ];
    return (
      `${capitalised(lineName(line))} ${placed}, and ${needed}. That is ${quota} already, ` +
      `as many as a ${lineNoun(line)} may hold. ${exact} ${hand} exactly once, ` +
      `and no other cell of the ${lineNoun(line)} can be ${hand}.`
    );
  },
  lineEnumeration: ({ line, total, needs, signs, agreeing }) => {
    const missing = listed(needs.map(({ hand, count }) => `${count} more ${hand}`));
    const joined = signs.map(
      ({ sign, pair }) => `the ${SIGNS[sign]}\u00a0sign between ${placesIn(line, pair)}`,
    );
    const limits =
      joined.length === 0
        ? "Without three equal hands in a row"
        : `With ${listedApart([...joined, "without three equal hands in a row"])}`;
    const ways =
      total === 1
        ? "it can be completed in one way only."
        : `it can be completed in ${total} ways only. ` +
          `They agree in the marked ${agreeing === 1 ? "cell" : "cells"}.`;
    return `${capitalised(lineName(line))} needs ${missing}. ${limits}, ${ways}`;
  },
  completion: (hands) => hands.join(", "),

  assumptionTitle: "Suppose…",
  implicationTitle: (current, total) => `Then… (${current} of ${total})`,
  sameBoard: ({ line, cells, steps }) =>
    `${capitalised(cellsIn(line, cells))} ${cells.length === 1 ? "is" : "are"} shown empty ` +
    `again: this step follows from ${boardBefore(cells, steps)}.`,
  sameCell: ({ line, cells, steps }) =>
    `${capitalised(cellsIn(line, cells))} ${cells.length === 1 ? "is" : "are"} still empty ` +
    `for this step, which follows from ${boardBefore(cells, steps)}.`,
  contradictionTitle: "Contradiction",
  conclusionTitle: "Conclusion",
  assume: ({ cell, hand }) =>
    `Suppose ${cellName(cell)} holds ${hand}, and follow what that forces.`,
  conflict: ({ cell, hands: [first, second] }) =>
    `Now ${cellName(cell)} would have to be ${first} and ${second} at once.`,
  brokenTriple: ({ line, cells, hand }) =>
    `Now ${lineName(line)} holds ${hand} three times in a row, in ${spanIn(line, cells)}.`,
  brokenQuota: ({ line, hand, count, quota }) =>
    `Now ${lineName(line)} holds ${hand} in ${count} cells, but it may hold it in ${quota} only.`,
  brokenSign: ({ line, sign, pair }) =>
    `Now the ${SIGNS[sign]}\u00a0sign in ${lineName(line)} joins two ` +
    `${sign === "same" ? "different" : "equal"} hands, in ${placesIn(line, pair)}.`,
  refuted: ({ cell, assumed, hand }) =>
    `${capitalised(cellName(cell))} cannot hold ${assumed}, so it must be ${hand}.`,
  threeHands,

  searching: "Looking for a hint…",
  mistakes: (count) =>
    count === 1
      ? "1 entry is incorrect. Correct it to get a hint."
      : `${count} entries are incorrect. Correct them to get a hint.`,
  stuckTitle: "No hint available",
  stuck: "No technique finds the next step on this board. You can reveal the marked cell instead.",
  reveal: "Reveal the cell",
  revealed: ({ cell, hand }) => `Revealed: ${cellName(cell)} is ${hand}.`,
  failed: "The hint could not be worked out. You can keep playing and try again.",
  unsupported: "Hints are not available for this puzzle.",
};

/** The letters that place the hands, in the order of the hands. */
const HAND_KEYS = ["R", "P", "S"] as const;

const help: HelpMessages = {
  title: "How to play",
  mark: "?",
  close: "Got it",
  goal: (hands) =>
    `Fill every cell with ${alternatives(hands)}. Every puzzle has exactly one solution, ` +
    `and it can be found by logic alone.`,
  rulesTitle: "Rules",
  noThree: "No more than two equal hands lie next to each other in a row or in a column.",
  noThreeExample: ({ fine, broken, hand }) =>
    `${capitalised(lineName(fine))} is fine. ` +
    `${capitalised(lineName(broken))} holds ${hand} three times in a row.`,
  balance: (hands) => `Every row and every column holds ${listed(hands)} equally often.`,
  balanceExample: ({ fine, line, hand, count, quota }) =>
    `${capitalised(lineName(fine))} is fine. ${capitalised(lineName(line))} holds ${hand} ` +
    `in ${count} cells, but it may hold it in ${quota} only.`,
  signs: "An =\u00a0sign joins two equal hands, a ×\u00a0sign joins two different hands.",
  winSigns: (wins) =>
    `An =\u00a0sign joins two equal hands. Every other sign is open towards the hand that wins: ` +
    `${listed(wins.map(({ winner, loser }) => `${winner} beats ${loser}`))}.`,
  winSignsExample: (signs) =>
    `The open side is at the winner: ` +
    `${listed(signs.map(({ line, winner }) => `${winner} in ${lineName(line)}`))}.`,
  signsExample: "Equal hands around every =\u00a0sign, different hands around every ×\u00a0sign.",
  playTitle: "Playing",
  tap: (hands) => `Tap or click a cell to change it: empty, ${hands.join(", ")}, and empty again.`,
  select:
    "Tap or click a cell to select it, then press a hand under the board to put it there. " +
    "Press the same hand again to take it back.",
  notes: (hands) => {
    const places = ["on the left", "in the middle", "on the right"];
    const placed = hands.map((hand, index) => `${hand} ${places[index] ?? ""}`);
    return (
      `Turn Notes on to write down which hands an empty cell can still take. ` +
      `They are drawn small, each in its own place: ${listed(placed)}.`
    );
  },
  autoCandidates:
    "Turn Auto candidates on to see in every empty cell the hands that it can still take. A hand " +
    "is left out when the row or the column cannot hold any more of it, or when it would be the " +
    "third one in a row. What follows from a sign is for you to find: with Notes on, you can " +
    "strike out more.",
  givens: "The hands that a puzzle starts with are fixed.",
  keyboard: (hands) => {
    const keys = hands.map(
      (hand, index) => `${index + 1} or ${HAND_KEYS[index] ?? ""} for ${hand}`,
    );
    return (
      `With a keyboard, move between the cells with the arrow keys and press ` +
      `${keys.join(", ")}, and 0 or Backspace to empty the cell. Ctrl+Z takes a move back.`
    );
  },
  notesKeyboard: "N turns Notes on and off, and while they are on the same keys write notes.",
  assistTitle: "When you are stuck",
  liveFeedback: "Hands that break a rule are marked while you play.",
  check: "Check marks every entry that differs from the solution.",
  hint:
    "Hint explains the next step: first where to look, then why. " +
    "You can apply the step, or close the hint and make the move yourself.",
  hintNotes:
    "A step can also rule a hand out of a cell. Applying it writes the hands that are left as a " +
    "note into the cell.",
};

const STYLES: Record<Style, string> = {
  mixed: "Mixed",
  "sign-heavy": "Mostly signs",
  classic: "Hands only",
};

function sizeName(size: number): string {
  return `${size}\u00a0×\u00a0${size}`;
}

/** What a puzzle was asked for. Only the three-hand game is named, as in a link to a puzzle. */
const settingNames: AppMessages["summary"] = ({ hands, size, style, difficulty }) => [
  ...(hands === 3 ? ["Three hands"] : []),
  sizeName(size),
  STYLES[style],
  difficulty ?? "Any difficulty",
];

const app: AppMessages = {
  label: "Puzzles",
  shownLabel: ({ seed, ...settings }) =>
    `Puzzle: ${[...settingNames(settings), `seed ${seed}`].join(", ")}`,
  formTitle: "New puzzle",
  game: "Game",
  gameName: (hands) => capitalised(listed(hands)),
  size: "Size",
  sizeName,
  style: "Clues",
  styleName: STYLES,
  difficulty: "Difficulty",
  anyDifficulty: "Any",
  seed: "Seed",
  seedPlaceholder: "random",
  seedHelp: "Optional. The same seed and settings always give the same puzzle.",
  seedInvalid: "A seed is a whole number from 0 to 18446744073709551615.",
  generate: "Generate",
  generating: "Generating…",
  loading: "Loading…",
  preparing: "Preparing the puzzle…",
  infoFailed: "The puzzle generator could not be started.",
  slow: "This is taking longer than usual.",
  retry: "Try again",
  nothingOffered: "The puzzle generator offers no puzzles.",
  targetNotReached: ({ difficulty, seed, fixed }) =>
    fixed
      ? `No ${difficulty.toLowerCase()} puzzle came up for seed ${seed}. ` +
        `Try another seed or another difficulty.`
      : `No ${difficulty.toLowerCase()} puzzle came up for this seed. ` +
        `Generate again for another seed, or choose another difficulty.`,
  unsupported: "The generator does not offer puzzles with these settings. Choose other settings.",
  invalidRequest: "The generator did not accept these settings.",
  failed: "The puzzle could not be generated. Try again.",
  summaryLabel: "This puzzle",
  summary: settingNames,
  summarySeed: (seed) => `Seed ${seed}`,
  summarySeparator: "·",
};

const palette: PaletteMessages = {
  label: "Fill the selected cell",
  hand: (hand) => capitalised(hand),
  noteHand: (hand) => `Note ${hand}`,
  erase: "Erase",
  notes: "Notes",
  autoCandidates: "Auto candidates",
  notesSwitched: (on) =>
    on ? "Notes are on: hands are written small." : "Notes are off: a hand fills the cell.",
  refused: ({ reason, hand }) => {
    switch (reason) {
      case "solved":
        return "The puzzle is solved.";
      case "nothing-selected":
        return "Select a cell first.";
      case "given":
        return "This hand is given and cannot be changed.";
      case "filled":
        return "Only an empty cell can have a note.";
      case "nothing-to-erase":
        return "There is nothing to erase in this cell.";
      case "ruled-out":
        return `The filled cells rule out ${hand ?? "this hand"} here.`;
      case "last-candidate":
        return `${capitalised(hand ?? "this hand")} is the only candidate left here.`;
    }
  },
  keyboardHelp: "Press N to turn notes on or off. While they are on, the same keys write notes.",
};

/** The English user interface. */
export const defaultMessages: Messages = {
  boardLabel: (size) => `Puzzle board, ${size} by ${size} cells`,
  cellLabel: (cell) => {
    const parts = [`Row ${cell.row + 1}`, `column ${cell.col + 1}`, cell.hand ?? "empty"];
    if (cell.candidates.length > 0) {
      const noun = cell.candidates.length === 1 ? "candidate" : "candidates";
      parts.push(`${noun} ${listed(cell.candidates)}`);
    }
    if (cell.given) parts.push("given");
    if (cell.flagged) parts.push("incorrect");
    if (cell.conflict) parts.push("breaks a rule");
    const signs = cell.signs.map(
      (sign) => `${RELATIONS[sign.relation]} ${NEIGHBOURS[sign.neighbour]}`,
    );
    return signs.length === 0 ? parts.join(", ") : `${parts.join(", ")}; ${signs.join(", ")}`;
  },
  keyboardHelp: (hands) => {
    const keys = hands.map((hand, index) => `${index + 1} for ${hand}`).join(", ");
    return `Use the arrow keys to move between cells. Press ${keys}, or 0 to empty the cell.`;
  },
  sentenceGap: " ",
  difficulty: {
    easy: "Easy",
    medium: "Medium",
    hard: "Hard",
    expert: "Expert",
    master: "Master",
  },
  difficultyLabel: (name) => `Difficulty: ${name}`,
  newPuzzle: "New puzzle",
  controls: "Game controls",
  undo: "Undo",
  redo: "Redo",
  reset: "Reset",
  check: "Check",
  hint: "Hint",
  resetTitle: "Reset the puzzle?",
  resetMessage: "All your entries will be removed. This cannot be undone.",
  resetMessageWithNotes: "All your entries and notes will be removed. This cannot be undone.",
  resetConfirm: "Reset",
  leaveTitle: "Leave this puzzle?",
  leaveMessage: "Your entries will be lost.",
  leaveMessageWithNotes: "Your entries and notes will be lost.",
  leaveConfirm: "New puzzle",
  cancel: "Cancel",
  checkResult: (mistakes) =>
    mistakes === 0
      ? "No mistakes so far."
      : `${counted(mistakes, "entry is", "entries are")} incorrect.`,
  solvedTitle: "Solved!",
  solvedDetail: ({ checks, hints }) => {
    const used = [
      ...(checks > 0 ? [counted(checks, "check", "checks")] : []),
      ...(hints > 0 ? [counted(hints, "hint", "hints")] : []),
    ];
    return used.length === 0 ? "Without any checks or hints." : `With ${used.join(" and ")}.`;
  },
  solvedAnnouncement: "Puzzle solved.",
  palette,
  hints,
  help,
  app,
};
