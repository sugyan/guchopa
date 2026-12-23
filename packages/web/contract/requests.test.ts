// @vitest-environment node
/*
 * Requests that only JavaScript can make, on the built WebAssembly module.
 * The module reads its requests as JavaScript values, and its reader would
 * take a list or a `Map` in the place of an object for the pairs of one. The
 * module refuses them, as JSON of that kind is refused, and stays in use: an
 * exception that passed through it would take a part of its stack each time.
 */
import { describe, expect, it } from "vitest";
import { answered } from "./fixture.js";
import { loadModule } from "./module.js";

const module = loadModule();

type Fields = Record<string, unknown>;
type Method = "generate" | "hint" | "solve";

/** A sound request of every kind with its answer. */
const sound = (["generate", "hint", "solve"] as const).map((method) => {
  const [first] = answered(method);
  if (first === undefined) throw new Error(`the contract file has no answer of ${method}`);
  const [, { params, result }] = first;
  return { method, params: params as unknown as Fields, result };
});

/** The places of a request where an object belongs, as the fields that lead there. */
const places: Record<Method, string[][]> = {
  generate: [[], ["rules"]],
  hint: [[], ["puzzle"], ["puzzle", "rules"], ["puzzle", "signs"], ["board"]],
  solve: [[], ["puzzle"], ["puzzle", "rules"], ["puzzle", "signs"]],
};

/** What can be iterated in the place of an object, made from the object that belongs there. */
const iterables: Record<string, (object: Fields) => unknown> = {
  "a list with null": () => [null],
  "a list with undefined": () => [undefined],
  "an empty list": () => [],
  "a list of its fields and values": (object) => Object.entries(object),
  "a Map of its fields": (object) => new Map(Object.entries(object)),
  "a Set with null": () => new Set([null]),
  "an object with an iterator": (object) => ({
    ...object,
    [Symbol.iterator]: () => [null][Symbol.iterator](),
  }),
};

/** A copy of a value with the object at a place exchanged. */
function exchanged(
  value: Fields,
  [field, ...rest]: readonly string[],
  by: (object: Fields) => unknown,
): unknown {
  if (field === undefined) return by(value);
  return { ...value, [field]: exchanged(value[field] as Fields, rest, by) };
}

/** What a call throws. */
function thrownBy(method: Method, request: unknown): unknown {
  try {
    module[method](request);
  } catch (thrown) {
    return thrown;
  }
  throw new Error(`the module answered a request to ${method} that makes no sense`);
}

/** Expects the refusal of a request that cannot be read: a plain object with a code and a message. */
function expectRefusal(thrown: unknown, words: string) {
  expect(thrown).not.toBeInstanceOf(Error);
  expect(thrown).toEqual({
    code: "invalid-request",
    message: expect.stringContaining(words) as string,
  });
}

describe("a request with something else in the place of an object", () => {
  for (const { method, params } of sound) {
    for (const path of places[method]) {
      const place = path.join(".");
      it.each(Object.entries(iterables))(
        `is refused by ${method}: ${place === "" ? "the request" : place} is %s`,
        (_what, by) => {
          const words = place === "" ? "an object with the field" : `${place} is a list`;
          expectRefusal(thrownBy(method, exchanged(params, path, by)), words);
        },
      );
    }
  }
});

describe("a request whose reading throws", () => {
  it("is refused with the message of the exception, wherever it comes from", () => {
    const fail = (): never => {
      throw new RangeError("not today");
    };
    for (const { method, params } of sound) {
      for (const path of places[method]) {
        const getter = exchanged(params, path, (object) =>
          Object.defineProperty({ ...object }, Object.keys(object)[0] ?? "", {
            enumerable: true,
            get: fail,
          }),
        );
        expectRefusal(thrownBy(method, getter), "not today");
      }
    }
  });
});

describe("the module", () => {
  it("answers sound requests after thousands of refusals", () => {
    for (const { method, params } of sound) {
      for (const path of places[method]) {
        const request = exchanged(params, path, () => [null]);
        for (let call = 0; call < 2500; call += 1) thrownBy(method, request);
      }
    }
    for (const { method, params, result } of sound) {
      expect(module[method](params)).toStrictEqual(result);
    }
  });
});
