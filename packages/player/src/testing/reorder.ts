import type { Step } from "../engine/types.js";

/**
 * A copy of a step with everything turned around that the engine contract
 * leaves open: the lists whose order says nothing are reversed, and so are
 * the keys of every object. The hands of a completion and the implications
 * of a chain keep their order, which means something.
 *
 * A helper for the tests of this package; it is not part of the build.
 */
export function reordered(step: Step): Step {
  const turn = (value: unknown, key = ""): unknown => {
    if (Array.isArray(value)) {
      const items = value.map((item) => turn(item));
      const ordered = key === "chain" || items.every((item) => typeof item === "number");
      return ordered ? items : items.reverse();
    }
    if (typeof value !== "object" || value === null) return value;
    return Object.fromEntries(
      Object.entries(value)
        .reverse()
        .map(([name, item]) => [name, turn(item, name)]),
    );
  };
  return turn(step) as Step;
}
