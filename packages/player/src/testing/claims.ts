import type { HintFrame } from "../hint/frame.js";
import type { Cell, Hand, Line, Puzzle } from "../engine/types.js";
import { cellKey, handAt, lineCells, type Grid } from "../state/geometry.js";
import { quota, signAt } from "../state/rules.js";

const NAMES = ["rock", "paper", "scissors"];

const HANDS: readonly Hand[] = [0, 1, 2];

/** Where the neighbour lies that a sentence names by its side, in rows and columns. */
const SIDES: Record<string, readonly [number, number]> = {
  "on its left": [0, -1],
  "on its right": [0, 1],
  above: [-1, 0],
  below: [1, 0],
};

/** The hands that lose to rock, paper and scissors, and those that beat them. */
const LOSES_TO: readonly Hand[] = [2, 0, 1];
const BEATS: readonly Hand[] = [1, 2, 0];

/** Every sentence of a frame that says something about the board. */
export function sentencesOf(frame: HintFrame): string[] {
  return frame.pieces.flatMap((piece) => {
    switch (piece.kind) {
      case "text":
      case "conclusion":
        return [piece.text];
      case "list":
        return piece.items;
      default:
        return [];
    }
  });
}

/** The board as a frame shows it, without the hands that the frame itself fills in. */
export function shownBoard(cells: Grid, { highlight }: HintFrame): (Hand | null)[][] {
  const board = cells.map((row) => [...row]);
  const own = new Set(highlight.targets?.map(cellKey));
  for (const { kind, cell, hand } of highlight.ghosts ?? []) {
    const row = board[cell.row];
    if (kind === "place" && row !== undefined && !own.has(cellKey(cell))) row[cell.col] = hand;
  }
  return board;
}

/**
 * Reads the sentences of a frame of the three-hand game in the words of the
 * default messages and holds what they claim against the board that is shown
 * with them: how often a line holds a hand and how much of it it still needs,
 * which cells make three in a row, what a sign asks for and which hand beats
 * which. It also asks that every filled cell that a count or a triple rests
 * on is marked, and that a hand that is said to be out is crossed out.
 *
 * The result lists every claim that is not true, and `read` counts the claims
 * that were understood, so that a test can see that it has read something.
 *
 * A helper for the tests of this package; it is not part of the build.
 */
export function falseClaims(
  puzzle: Puzzle,
  cells: Grid,
  frame: HintFrame,
): { wrong: string[]; read: number } {
  const { size, rules } = puzzle;
  const { highlight, marks } = frame;
  const each = quota(rules, size);
  const board = shownBoard(cells, frame);
  const marked = new Set(
    [...(highlight.cells ?? []), ...(highlight.targets ?? []), ...(marks?.cells ?? [])].map(
      cellKey,
    ),
  );
  const struck = new Set(
    (highlight.candidates ?? []).flatMap(({ cell, struck: out = [] }) =>
      out.map((hand) => `${cellKey(cell)} ${hand}`),
    ),
  );
  const wrong: string[] = [];
  let read = 0;
  const claim = (holds: boolean, sentence: string) => {
    read += 1;
    if (!holds) wrong.push(sentence);
  };

  const lineOf = (noun: string, number: string): Line =>
    noun.toLowerCase() === "row" ? { row: Number(number) - 1 } : { col: Number(number) - 1 };
  const handOf = (name: string) => NAMES.indexOf(name) as Hand;
  const holders = (line: Line, hand: Hand) =>
    lineCells(line, size).filter((cell) => handAt(board, cell) === hand);
  const allMarked = (list: readonly Cell[]) => list.every((cell) => marked.has(cellKey(cell)));
  /** The numbers of "columns 1, 3 and 4" or of "rows 3 to 5". */
  const numbers = (list: string): number[] => {
    const [first = 0, last = 0, ...more] = (list.match(/\d+/g) ?? []).map(Number);
    if (!/\d to \d/.test(list)) return (list.match(/\d+/g) ?? []).map(Number);
    return more.length > 0 ? [] : Array.from({ length: last - first + 1 }, (_, i) => first + i);
  };
  /** The cells that a sentence names by their places in the line of the frame. */
  const along = (places: string): Cell[] => {
    const [line] = highlight.lines ?? [];
    const cells = line === undefined ? [] : lineCells(line, size);
    return numbers(places).flatMap((place) => cells[place - 1] ?? []);
  };
  const open = ({ row, col }: Cell) => board[row]?.[col] === null;
  /** The hand that a sign between two neighbours wants in the second one while the first holds `hand`. */
  const followed = (from: Cell, to: Cell, hand: Hand): Hand | undefined => {
    const forwards = to.row > from.row || to.col > from.col;
    const dir = from.row === to.row ? "right" : "down";
    const sign = signAt(puzzle, { ...(forwards ? from : to), dir });
    if (sign === "same") return hand;
    if (sign !== "first-wins" && sign !== "second-wins") return undefined;
    // The first cell of the sign wins with `first-wins`, and `from` is the first one going forwards.
    return ((sign === "first-wins") === forwards ? LOSES_TO : BEATS)[hand];
  };

  /**
   * A hand that is said to be out in a cell is crossed out there. Where the
   * sentence tries it in the cell, the sign to the neighbour asks for the
   * hand that the sentence gives it.
   */
  const readExclusion = (sentence: string) => {
    const [title, own, places, cells = "", other] =
      /^(?:Not (rock|paper|scissors)\b|Not in ([\w, ]+)|The cells? in ([\w, ]+) cannot be (\w+))/.exec(
        sentence,
      ) ?? [];
    if (title === undefined) return;
    const tried = /(?:if that cell|Suppose it) were (\w+)/.exec(sentence)?.[1];
    const name = own ?? other ?? tried;
    const list = own === undefined ? along(places ?? cells) : (highlight.targets ?? []).slice(0, 1);
    const out = list.every((cell) =>
      (name === undefined ? HANDS : [handOf(name)]).some((hand) =>
        struck.has(`${cellKey(cell)} ${hand}`),
      ),
    );
    claim(list.length > 0 && out, sentence);

    const [, side = "", same, how, answer] =
      /: if .*? were.*?, the cell (on its left|on its right|above|below) would (?:be (\w+) as well|have to (beat|lose to) it and be (\w+))/.exec(
        sentence,
      ) ?? [];
    const [cell] = list;
    const [row, col] = SIDES[side] ?? [];
    if (cell === undefined || row === undefined || col === undefined || name === undefined) return;
    const hand = handOf(name);
    const neighbour = { row: cell.row + row, col: cell.col + col };
    const said = same === undefined ? (how === "beat" ? BEATS : LOSES_TO)[hand] : hand;
    claim(
      followed(cell, neighbour, hand) === said && NAMES[said ?? -1] === (same ?? answer),
      sentence,
    );
    claim(open(neighbour) && allMarked([neighbour]), sentence);
  };

  /** The groups of the line as the board outlines them, with the ways that the panel lists. */
  const groups = (highlight.groups ?? []).map((group) => group.map(cellKey).join(" "));
  const listed = frame.pieces.find((piece) => piece.kind === "units")?.units ?? [];
  const indexOf = (places: string) => groups.indexOf(along(places).map(cellKey).join(" "));

  /** The groups that a sentence introduces are those that the board outlines, and all of them. */
  const readGroups = (sentence: string) => {
    const [, list] = /^Signs join the empty cells in (.+?): there/.exec(sentence) ?? [];
    if (list === undefined) return;
    const joined = list.split(/,(?: and)? in /).map(indexOf);
    const several = groups.flatMap((group, index) => (group.includes(" ") ? [index] : []));
    const singles = sentence.includes("An empty cell without such a sign is a group of its own.");
    claim(joined.join() === several.join(), sentence);
    claim(singles === several.length < groups.length, sentence);
  };

  /**
   * The count of a way that is ruled out: the way is on the list with that
   * count, and what the other empty cells bring at least or at most follows
   * from their ways on the list. A way counts there unless one of its hands
   * is out before the step.
   */
  const readCount = (sentence: string) => {
    const [, ways = "", places = "", count, name = "", bound, rest, sum] =
      /^(\S+(?:(?:,| or) \S+)*) in ((?:rows?|columns?) .+?) brings (no|\d+) (\w+)(?:.*? at (least|most) (\d+)\. That makes (\d+))?/.exec(
        sentence,
      ) ?? [];
    if (count === undefined) return;
    const [line] = highlight.lines ?? [];
    const own = indexOf(places);
    if (line === undefined || own === -1) {
      claim(false, sentence);
      return;
    }
    const hand = handOf(name);
    const brought = count === "no" ? 0 : Number(count);
    const wanted = ways.toLowerCase().split(/, | or /);
    const named = listed[own]?.ways.filter(({ hands }) =>
      wanted.includes(hands.map((item) => NAMES[item]).join("-")),
    );
    const counted = listed.every(({ ways: all }) =>
      all.every((way) => way.count === way.hands.filter((item) => item === hand).length),
    );
    claim(
      counted &&
        named?.length === wanted.length &&
        named.every((way) => way.status === "refuted" && way.count === brought),
      sentence,
    );

    const others = listed
      .filter((_, index) => index !== own)
      .map((unit) => unit.ways.filter(({ status }) => status !== "out").map((way) => way.count));
    const total = (pick: (...counts: number[]) => number) =>
      others.reduce((all, counts) => all + pick(...counts), 0);
    const need = each - holders(line, hand).length;
    const many = sentence.endsWith("too many.");
    const bring = total(many ? Math.min : Math.max);
    const alone = sentence.includes("no other cell is empty");
    claim(
      bring === Number(rest ?? 0) &&
        (bound === undefined || (bound === "least") === many) &&
        brought + bring === Number(sum ?? brought) &&
        (many ? brought + bring > need : brought + bring < need) &&
        (alone ? others.length === 0 : many || others.length > 0),
      sentence,
    );
    // The groups are all empty cells of the line, so the others are the other empty cells.
    const inGroups = (highlight.groups ?? []).flat().map(cellKey).sort().join(" ");
    claim(inGroups === lineCells(line, size).filter(open).map(cellKey).sort().join(" "), sentence);
  };

  /**
   * The ways to place a hand in a line are as many as the sentence says, and
   * every one of them is listed. They are counted anew under what the
   * sentence names: the hands that are crossed out where it says that the hand
   * is out or that ways are left, and the signs where it speaks of groups.
   */
  const readFits = (sentence: string) => {
    const [, noun = "", number = "", name = "", need, limits = "", total] =
      /^(Row|Column) (\d+) needs (\w+) in (\d+) more cells?\. (Without .+), there (?:is|are) only (one|\d+) ways?/.exec(
        sentence,
      ) ?? [];
    if (need === undefined) return;
    const line = lineOf(noun, number);
    const hand = handOf(name);
    const cellsOf = lineCells(line, size);
    const places = cellsOf.filter(open);
    const grouped = limits.includes("groups");
    const crossed = grouped || limits.includes("is out already");
    // Every way to fill the empty cells that the sentence leaves.
    let fillings: Hand[][] = [[]];
    places.forEach((cell, at) => {
      const before = places[at - 1];
      const near =
        before !== undefined && Math.abs(before.row - cell.row + before.col - cell.col) === 1;
      fillings = fillings.flatMap((hands) => {
        const last = hands.at(-1);
        const next =
          grouped && near && last !== undefined ? followed(before, cell, last) : undefined;
        return (next === undefined ? HANDS : [next])
          .filter((item) => !crossed || !struck.has(`${cellKey(cell)} ${item}`))
          .map((item) => [...hands, item]);
      });
    });
    const ways = new Set(
      fillings.flatMap((hands) => {
        const holds = cellsOf.map((cell) => {
          const at = places.indexOf(cell);
          return (at === -1 ? handAt(board, cell) : hands[at]) === hand;
        });
        const many = hands.filter((item) => item === hand).length;
        const three = holds.some((held, at) => held && holds[at + 1] && holds[at + 2]);
        return many === Number(need) && !three ? [holds.join()] : [];
      }),
    );
    const rows = frame.pieces.find((piece) => piece.kind === "fits")?.rows ?? [];
    const shown = new Set(rows.map(({ hands }) => hands.map((item) => item === hand).join()));
    const count = total === "one" ? 1 : Number(total);
    claim(ways.size === count && shown.size === count, sentence);
    claim(
      [...ways].every((way) => shown.has(way)),
      sentence,
    );
  };

  /** What the ways to place a hand or to complete a line have in common. */
  const readShared = (sentence: string) => {
    for (const piece of frame.pieces) {
      if (piece.kind === "fits") {
        const [, start = "", name = "", places] =
          /^(It has no|It has|None of them has|All of them have) (\w+) in ([\w, ]+)\.$/.exec(
            sentence,
          ) ?? [];
        if (places === undefined) continue;
        const held = numbers(places).flatMap((place) =>
          piece.rows.map(({ hands }) => hands[place - 1] === handOf(name)),
        );
        const always = !start.includes("no") && !start.includes("None");
        claim(
          held.every((holds) => holds === always),
          sentence,
        );
      }
      if (piece.kind === "completions") {
        const total = /it can be completed in (one|\d+) ways? only/.exec(sentence)?.[1];
        if (total === undefined) continue;
        claim(piece.rows.length === (total === "one" ? 1 : Number(total)), sentence);
        const places = /They agree on the cells? in ([\w, ]+)\./.exec(sentence)?.[1] ?? "";
        const agreeing = numbers(places).map((place) => place - 1);
        claim(total === "one" || agreeing.join() === piece.agreeing.join(), sentence);
        const alike = agreeing.every(
          (at) => new Set(piece.rows.map(({ hands }) => hands[at])).size === 1,
        );
        claim(alike, sentence);
      }
    }
  };

  for (const sentence of sentencesOf(frame)) {
    for (const [, noun = "", number = "", name = "", count] of sentence.matchAll(
      /(row|column) (\d+) already holds (\w+) in (\d+) cells?, as many as a (?:row|column) may hold/g,
    )) {
      const list = holders(lineOf(noun, number), handOf(name));
      const enough = list.length === Number(count) && list.length >= each;
      claim(enough && allMarked(list), sentence);
    }
    for (const [, noun = "", number = "", name = ""] of sentence.matchAll(
      /(row|column) (\d+) has room for only one more (\w+)/g,
    )) {
      const list = holders(lineOf(noun, number), handOf(name));
      claim(list.length === each - 1 && allMarked(list), sentence);
    }
    for (const [, noun = "", number = "", none, name = "", held = "0", need] of sentence.matchAll(
      /(Row|Column) (\d+) holds (no )?(\w+)(?: yet| in (\d+) cells?) and needs it in (\d+)/g,
    )) {
      const list = holders(lineOf(noun, number), handOf(name));
      const count = none === undefined ? Number(held) : 0;
      claim(list.length === count && count + Number(need) === each && allMarked(list), sentence);
    }
    for (const [, noun = "", number = "", name = "", need] of sentence.matchAll(
      /(Row|Column) (\d+) needs (\w+) in (?:exactly )?(\d+) more/g,
    )) {
      const list = holders(lineOf(noun, number), handOf(name));
      claim(list.length + Number(need) === each, sentence);
    }
    for (const [, places = "", noun = "", number = "", name = ""] of sentence.matchAll(
      /with the cells in (?:rows|columns) (\d+ and \d+) of (row|column) (\d+) that would be (\w+) three/g,
    )) {
      const cellsOf = lineCells(lineOf(noun, number), size);
      const list = numbers(places).flatMap((place) => cellsOf[place - 1] ?? []);
      const [first = 0, second = 0] = numbers(places);
      const near = second - first === 1 || second - first === 2;
      const held = list.every((cell) => handAt(board, cell) === handOf(name));
      claim(near && list.length === 2 && held && allMarked(list), sentence);
    }
    for (const [
      ,
      noun = "",
      number = "",
      place,
      name = "",
      winner = "",
      loser = "",
    ] of sentence.matchAll(
      /In (row|column) (\d+), the sign .*? The cell in (?:row|column) (\d+) holds (\w+), and (\w+) beats (\w+)/g,
    )) {
      const cell = lineCells(lineOf(noun, number), size)[Number(place) - 1];
      const held = cell !== undefined && handAt(board, cell) === handOf(name);
      const beats = BEATS[handOf(loser)] === handOf(winner) && [winner, loser].includes(name);
      claim(held && beats && allMarked([cell]), sentence);
    }
    // A neighbour behind a sign has to answer the hand of the cell before it.
    for (const [, name = "", before = "", how = ""] of [
      ...sentence.matchAll(/would be (\w+), to (?=beat (\w+)|lose to (\w+))/g),
    ].map(([all, hand, winner, loser]) => [
      all,
      hand,
      winner ?? loser,
      winner === undefined ? "lose" : "beat",
    ])) {
      const answers = (how === "beat" ? BEATS : LOSES_TO)[handOf(before)];
      claim(answers === handOf(name), sentence);
    }
    // What is left of a line is empty, and as much as the line needs.
    for (const [, places = "", name = ""] of sentence.matchAll(
      /^Only the cells? in ((?:rows?|columns?) [\d, and]+) (?:is|are) left for (\w+)/g,
    )) {
      const [line] = highlight.lines ?? [];
      const list = along(places);
      const missing = line === undefined ? 0 : each - holders(line, handOf(name)).length;
      claim(list.every(open) && list.length === missing, sentence);
    }
    // Two moves want different hands in one cell, which shows both of them.
    for (const [, row, col, one = "", other = ""] of sentence.matchAll(
      /the cell in row (\d+), column (\d+) would have to be (\w+) and (\w+) at once/g,
    )) {
      const cell = { row: Number(row) - 1, col: Number(col) - 1 };
      const drawn = highlight.candidates?.find((item) => cellKey(item.cell) === cellKey(cell));
      const names = drawn?.hands.map((hand) => NAMES[hand]).sort();
      claim(
        open(cell) && allMarked([cell]) && names?.join() === [one, other].sort().join(),
        sentence,
      );
    }
    readExclusion(sentence);
    readGroups(sentence);
    readCount(sentence);
    readFits(sentence);
    readShared(sentence);
  }

  // The marked signs are there, and a cell that shows candidates is empty.
  for (const edge of highlight.edges ?? []) {
    claim(signAt(puzzle, edge) !== null, `the sign at ${cellKey(edge)}`);
  }
  for (const { cell } of highlight.candidates ?? []) {
    claim(handAt(board, cell) === null, `the candidates in ${cellKey(cell)}`);
  }
  return { wrong, read };
}
