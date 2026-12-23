/*
 * The ladders of the engine, for the tests of this directory. `info` has
 * that of the two-hand game at its top and that of the three-hand game next
 * to what it offers for that game.
 */
import type { Difficulty, EngineInfo, Rules, Technique } from "guchopa-player";

/** The techniques of a game with their tiers, cheapest first. */
export function ladderOf(info: EngineInfo, { hands }: Rules): EngineInfo["techniques"] {
  const game = info.games.find(({ rules }) => rules.hands === hands);
  if (game === undefined) throw new Error(`the engine does not offer the game with ${hands} hands`);
  return game.techniques ?? info.techniques;
}

/** The names of the techniques of a game, cheapest first. */
export function techniquesOf(info: EngineInfo, rules: Rules): Technique[] {
  return ladderOf(info, rules).map(({ technique }) => technique);
}

/** The tier of the hardest technique among the steps of a game; none for a game without a step. */
export function hardest(
  info: EngineInfo,
  rules: Rules,
  used: readonly Technique[],
): Difficulty | undefined {
  const tiers = ladderOf(info, rules).filter(({ technique }) => used.includes(technique));
  // The tiers ascend along the ladder.
  return tiers.at(-1)?.difficulty;
}
