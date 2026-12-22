/*
 * A request for a puzzle as the query of a link, and back:
 * `?size=6&difficulty=hard&style=mixed&seed=123`. The functions are pure;
 * `App` applies them to the address bar.
 */
import { parseSeed, type Difficulty, type GenerateRequest, type Style } from "guchopa-player";

const DIFFICULTIES: readonly Difficulty[] = ["easy", "medium", "hard", "expert", "master"];
const STYLES: readonly Style[] = ["mixed", "sign-heavy", "classic"];
const HANDS = [2, 3] as const;

/** The parameters that describe a request. Every other parameter of a link is ignored. */
const NAMES = ["hands", "size", "difficulty", "style", "seed"] as const;

function oneOf<T extends string | number>(options: readonly T[], text: string): T | null {
  return options.find((option) => String(option) === text) ?? null;
}

/**
 * Reads the request from the query of a link. A request needs a size and a
 * seed; the difficulty and the style are optional, and so is `hands`, which
 * is 2 unless stated. Returns `null` when the query holds no request, and
 * also when one of its parameters is repeated or has a value that cannot be
 * right: a link that is understood only in part would lead to another
 * puzzle than the one it was made for.
 *
 * Whether the engine offers the size and the game is for the engine to say.
 */
export function parseRequest(search: string): GenerateRequest | null {
  const query = new URLSearchParams(search);
  const values = new Map<(typeof NAMES)[number], string>();
  for (const name of NAMES) {
    const given = query.getAll(name);
    if (given.length > 1) return null;
    const [value] = given;
    if (value !== undefined) values.set(name, value);
  }

  const sizeText = values.get("size");
  const seedText = values.get("seed");
  if (sizeText === undefined || seedText === undefined) return null;
  if (!/^[1-9][0-9]?$/.test(sizeText)) return null;
  const seed = parseSeed(seedText);
  if (seed === null) return null;

  const hands = oneOf(HANDS, values.get("hands") ?? "2");
  const difficultyText = values.get("difficulty");
  const difficulty = difficultyText === undefined ? null : oneOf(DIFFICULTIES, difficultyText);
  const styleText = values.get("style");
  const style = styleText === undefined ? null : oneOf(STYLES, styleText);
  if (hands === null) return null;
  if (difficultyText !== undefined && difficulty === null) return null;
  if (styleText !== undefined && style === null) return null;

  return {
    rules: { hands },
    size: Number(sizeText),
    seed,
    ...(difficulty === null ? {} : { difficulty }),
    ...(style === null ? {} : { style }),
  };
}

/**
 * Whether the query of a link names a parameter of a request. A query that
 * does so and still holds no request is a puzzle link that went wrong:
 * mistyped, cut off or changed by hand.
 */
export function namesRequest(search: string): boolean {
  const query = new URLSearchParams(search);
  return NAMES.some((name) => query.has(name));
}

/**
 * Writes a request as the query of a link, with the question mark. `hands`
 * appears only for the three-hand game; a difficulty and a style appear when
 * the request names them.
 */
export function formatRequest(request: GenerateRequest): string {
  const query = new URLSearchParams();
  if (request.rules.hands !== 2) query.set("hands", String(request.rules.hands));
  query.set("size", String(request.size));
  if (request.difficulty !== undefined) query.set("difficulty", request.difficulty);
  if (request.style !== undefined) query.set("style", request.style);
  query.set("seed", request.seed);
  return `?${query.toString()}`;
}

/**
 * Whether two requests ask for the same puzzle; `null` stands for no
 * request. A request without a style asks for the mixed one.
 */
export function sameRequest(a: GenerateRequest | null, b: GenerateRequest | null): boolean {
  if (a === null || b === null) return a === b;
  return (
    a.rules.hands === b.rules.hands &&
    a.size === b.size &&
    a.seed === b.seed &&
    a.difficulty === b.difficulty &&
    (a.style ?? "mixed") === (b.style ?? "mixed")
  );
}
