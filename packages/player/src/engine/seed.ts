/** The largest seed: 2^64 - 1. */
export const MAX_SEED = "18446744073709551615";

/**
 * Whether `value` is a seed in the form the engine expects: an unsigned
 * 64-bit integer in decimal without sign, spaces or leading zeros.
 */
export function isSeed(value: string): boolean {
  if (!/^(0|[1-9][0-9]{0,19})$/.test(value)) return false;
  // Strings of equal length compare like the numbers they spell.
  return value.length < MAX_SEED.length || value <= MAX_SEED;
}

/**
 * Reads a seed typed by a person: surrounding spaces and leading zeros are
 * dropped. Returns the seed in the form the engine expects, or `null` when
 * the text is not an unsigned 64-bit integer.
 */
export function parseSeed(text: string): string | null {
  const digits = text.trim();
  if (!/^[0-9]+$/.test(digits)) return null;
  const seed = digits.replace(/^0+(?=[0-9])/, "");
  return isSeed(seed) ? seed : null;
}

/**
 * A fresh random seed from the platform's cryptographic random number
 * generator. Engines can use this as their `randomSeed`.
 */
export function randomSeed(): string {
  const [value = 0n] = crypto.getRandomValues(new BigUint64Array(1));
  return value.toString();
}
