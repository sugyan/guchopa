import type { HintFrame } from "../hint/frame.js";
import type { Cell, Hand, Line, Puzzle } from "../engine/types.js";
import { cellKey, handAt, lineCells, type Grid } from "../state/geometry.js";
import { quota, signAt } from "../state/rules.js";

const NAMES = ["rock", "paper", "scissors"];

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
  const numbers = (list: string) => (list.match(/\d+/g) ?? []).map(Number);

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
      const along = lineCells(lineOf(noun, number), size);
      const list = numbers(places).flatMap((place) => along[place - 1] ?? []);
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
    for (const [, title = "", how, name = ""] of sentence.matchAll(
      /^(?:Not|No) (\w+).*?: then the cell .*? would have to (beat|lose to) it and be (\w+)/g,
    )) {
      if (title === "in") continue;
      claim((how === "beat" ? BEATS : LOSES_TO)[handOf(title)] === handOf(name), sentence);
    }
    // What is left of a line is empty, and as much as the line needs.
    for (const [, places = "", name = ""] of sentence.matchAll(
      /^Only the cells? in ((?:rows?|columns?) [\d, and]+) (?:is|are) left for (\w+)/g,
    )) {
      const line = highlight.lines?.[0];
      const along = line === undefined ? [] : lineCells(line, size);
      const list = numbers(places).flatMap((place) => along[place - 1] ?? []);
      const free = list.every((cell) => handAt(board, cell) === null);
      const missing = line === undefined ? 0 : each - holders(line, handOf(name)).length;
      claim(free && list.length === missing, sentence);
    }
    // A hand that is said to be out in a cell is crossed out there.
    for (const [, hand, places = "", what] of sentence.matchAll(
      /^(?:Not|No (\w+)) in ((?:rows?|columns?) [\d, and]+)(?:\. Suppose it were (\w+))?/g,
    )) {
      const line = highlight.lines?.[0];
      const along = line === undefined ? [] : lineCells(line, size);
      const list = numbers(places).flatMap((place) => along[place - 1] ?? []);
      const name = hand ?? what;
      const outs = list.map((cell) =>
        name === undefined
          ? [0, 1, 2].some((item) => struck.has(`${cellKey(cell)} ${item}`))
          : struck.has(`${cellKey(cell)} ${handOf(name)}`),
      );
      claim(list.length > 0 && outs.every(Boolean), sentence);
    }
    for (const [, name = ""] of sentence.matchAll(/^Not (rock|paper|scissors)\b/g)) {
      const target = [...(highlight.targets ?? [])][0];
      claim(target !== undefined && struck.has(`${cellKey(target)} ${handOf(name)}`), sentence);
    }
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
