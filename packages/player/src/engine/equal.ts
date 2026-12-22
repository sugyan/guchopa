/**
 * Whether two JSON values are the same: equal numbers, strings and so on,
 * lists with the same items in the same order, and objects with the same
 * keys and values. The order of the keys of an object does not matter, as
 * it is no part of the engine contract.
 */
export function sameValue(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
  if (Array.isArray(a) || Array.isArray(b)) {
    return (
      Array.isArray(a) &&
      Array.isArray(b) &&
      a.length === b.length &&
      a.every((item, index) => sameValue(item, b[index]))
    );
  }
  const first = Object.entries(a);
  const second = new Map(Object.entries(b));
  return (
    first.length === second.size &&
    first.every(([key, value]) => second.has(key) && sameValue(value, second.get(key)))
  );
}
