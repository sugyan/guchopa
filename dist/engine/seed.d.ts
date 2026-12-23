/** The largest seed: 2^64 - 1. */
export declare const MAX_SEED = "18446744073709551615";
/**
 * Whether `value` is a seed in the form the engine expects: an unsigned
 * 64-bit integer in decimal without sign, spaces or leading zeros.
 */
export declare function isSeed(value: string): boolean;
/**
 * Reads a seed typed by a person: surrounding spaces and leading zeros are
 * dropped. Returns the seed in the form the engine expects, or `null` when
 * the text is not an unsigned 64-bit integer.
 */
export declare function parseSeed(text: string): string | null;
/**
 * A fresh random seed from the platform's cryptographic random number
 * generator. Engines can use this as their `randomSeed`.
 */
export declare function randomSeed(): string;
