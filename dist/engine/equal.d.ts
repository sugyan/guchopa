/**
 * Whether two JSON values are the same: equal numbers, strings and so on,
 * lists with the same items in the same order, and objects with the same
 * keys and values. The order of the keys of an object does not matter, as
 * it is no part of the engine contract.
 */
export declare function sameValue(a: unknown, b: unknown): boolean;
