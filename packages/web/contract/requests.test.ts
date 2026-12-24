// @vitest-environment node
/*
 * Requests that only JavaScript can make, on the built WebAssembly module.
 * The module reads its requests as JavaScript values, and its reader would
 * take a list or a `Map` in the place of an object for the pairs of one, and
 * would run into whatever a getter or a proxy throws. The module refuses them,
 * as JSON of that kind is refused, and stays in use: an exception that passed
 * through it would take a part of its stack each time.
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

/** A copy of an object whose first field throws when it is read. */
function withGetter(object: Fields): Fields {
  return Object.defineProperty({ ...object }, Object.keys(object)[0] ?? "", {
    enumerable: true,
    get: () => {
      throw new RangeError("not today");
    },
  });
}

/** A proxy of an object that throws whatever is asked of it. */
function revoked(object: Fields): unknown {
  const { proxy, revoke } = Proxy.revocable(object, {});
  revoke();
  return proxy;
}

/** What is no plain object in the place of one, made from the object that belongs there. */
const others: Record<string, (object: Fields) => unknown> = {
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
  "a function with an iterator": () =>
    Object.assign(() => undefined, { [Symbol.iterator]: () => [null][Symbol.iterator]() }),
  // What writes it out as JSON calls this method, and does not meet the getters.
  "an object that hides a getter behind toJSON": (object) =>
    Object.assign(withGetter(object), { toJSON: () => object }),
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
      it.each(Object.entries(others))(
        `is refused by ${method}: ${place === "" ? "the request" : place} is %s`,
        (_what, by) => {
          const words =
            place === ""
              ? "is a plain object, without a toJSON, with the field"
              : `${place} is no plain object`;
          expectRefusal(thrownBy(method, exchanged(params, path, by)), words);
        },
      );
    }
  }
});

describe("a request whose reading throws", () => {
  it("is refused with the message of the exception, wherever it comes from", () => {
    for (const { method, params } of sound) {
      for (const path of places[method]) {
        expectRefusal(thrownBy(method, exchanged(params, path, withGetter)), "not today");
        expectRefusal(thrownBy(method, exchanged(params, path, revoked)), "revoked");
      }
    }
  });
});

describe("the module", () => {
  it("answers sound requests after thousands of refusals", () => {
    for (const { method, params } of sound) {
      for (const path of places[method]) {
        for (const by of [
          others["a list with null"],
          others["a function with an iterator"],
          revoked,
        ]) {
          if (by === undefined) throw new Error("the test has lost a kind of request");
          const request = exchanged(params, path, by);
          for (let call = 0; call < 2500; call += 1) thrownBy(method, request);
        }
      }
    }
    for (const { method, params, result } of sound) {
      expect(module[method](params)).toStrictEqual(result);
    }
  });
});
