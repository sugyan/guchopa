import {
  defaultMessages,
  parseSeed,
  type Difficulty,
  type GenerateRequest,
  type Style,
} from "puzzle-players/guchopa";

const PARAMETERS = ["hands", "size", "difficulty", "style", "seed"];

// The names that exist are those that the player has a text for.
const isDifficulty = (name: string): name is Difficulty =>
  Object.hasOwn(defaultMessages.difficulty, name);
const isStyle = (name: string): name is Style => Object.hasOwn(defaultMessages.app.styleName, name);

/**
 * The puzzle that the query of an address asks for, if any. It can be one that
 * the engine does not offer: the player then takes the nearest one that it does.
 *
 * A query with a parameter that is repeated, or that has a value that cannot be
 * right, asks for none. What is left of it would lead to another puzzle than
 * the one that the link was made for.
 */
export function parseRequest(search: string): GenerateRequest | null {
  const query = new URLSearchParams(search);
  if (PARAMETERS.some((name) => query.getAll(name).length > 1)) return null;

  const hands = query.get("hands") ?? "2";
  const size = query.get("size") ?? "";
  const difficulty = query.get("difficulty");
  const style = query.get("style");
  const seed = parseSeed(query.get("seed") ?? "");
  if (hands !== "2" && hands !== "3") return null;
  if (!/^[1-9][0-9]?$/.test(size)) return null;
  if (difficulty !== null && !isDifficulty(difficulty)) return null;
  if (style !== null && !isStyle(style)) return null;
  if (seed === null) return null;

  return {
    rules: { hands: hands === "3" ? 3 : 2 },
    size: Number(size),
    seed,
    ...(difficulty !== null && { difficulty }),
    ...(style !== null && { style }),
  };
}
