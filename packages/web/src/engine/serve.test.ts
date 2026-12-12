import { describe, expect, it, vi } from "vitest";
import type { EngineRequest } from "./protocol.js";
import { createServer, serve, type EngineModule } from "./serve.js";

function module(overrides: Partial<EngineModule> = {}): EngineModule {
  return {
    info: () => "info",
    generate: (request) => ({ generated: request }),
    hint: (request) => ({ hinted: request }),
    ...overrides,
  };
}

describe("serving a request", () => {
  it("calls the function of the method with the parameters and repeats the number", () => {
    const engine = module();
    const info = vi.spyOn(engine, "info");
    expect(serve(engine, { id: 4, method: "info", params: null })).toEqual({
      id: 4,
      ok: true,
      result: "info",
    });
    expect(info).toHaveBeenCalledWith();
    expect(serve(engine, { id: 5, method: "generate", params: { size: 6 } })).toEqual({
      id: 5,
      ok: true,
      result: { generated: { size: 6 } },
    });
    expect(serve(engine, { id: 6, method: "hint", params: { puzzle: 1, board: 2 } })).toEqual({
      id: 6,
      ok: true,
      result: { hinted: { puzzle: 1, board: 2 } },
    });
  });

  it("answers with the error that the engine threw", () => {
    const engine = module({
      generate: () => {
        // The functions of the WebAssembly module throw plain objects.
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        throw { code: "target-not-reached", message: "no such puzzle" };
      },
    });
    expect(serve(engine, { id: 7, method: "generate", params: {} })).toEqual({
      id: 7,
      ok: false,
      error: { code: "target-not-reached", message: "no such puzzle" },
    });
  });

  it("answers with a fatal internal failure when the engine breaks", () => {
    const engine = module({
      hint: () => {
        throw new WebAssembly.RuntimeError("unreachable");
      },
    });
    expect(serve(engine, { id: 8, method: "hint", params: {} })).toEqual({
      id: 8,
      ok: false,
      error: { code: "internal", message: "unreachable" },
      fatal: true,
    });
  });

  it.each([
    ["a text", "it broke", "it broke"],
    ["nothing", undefined, "undefined"],
    ["an Error with a code", Object.assign(new Error("trap"), { code: "unsupported" }), "trap"],
    ["an object that is no error of the engine", { code: 3, message: "three" }, "[object Object]"],
  ])("takes %s that the engine threw for fatal as well", (_, thrown, message) => {
    const engine = module({
      generate: () => {
        // A module that breaks throws whatever it likes.
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        throw thrown;
      },
    });
    expect(serve(engine, { id: 1, method: "generate", params: {} })).toEqual({
      id: 1,
      ok: false,
      error: { code: "internal", message },
      fatal: true,
    });
  });

  it("does not take an error of the engine for fatal, whatever its code", () => {
    for (const code of ["invalid-request", "unsupported", "not-unique", "internal"]) {
      const engine = module({
        hint: () => {
          // eslint-disable-next-line @typescript-eslint/only-throw-error
          throw { code, message: "refused" };
        },
      });
      const response = serve(engine, { id: 2, method: "hint", params: {} });
      expect(response).toEqual({ id: 2, ok: false, error: { code, message: "refused" } });
      expect(response).not.toHaveProperty("fatal");
    }
  });

  it("refuses a method that it does not know", () => {
    const request = { id: 9, method: "rate", params: null } as unknown as EngineRequest;
    expect(serve(module(), request)).toEqual({
      id: 9,
      ok: false,
      error: { code: "invalid-request", message: "the engine has no method rate" },
    });
  });
});

describe("the answers of one module", () => {
  it("are those of its functions, also after a call that the engine refused", () => {
    const engine = module({
      generate: (request) => {
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        if (request === "bad") throw { code: "invalid-request", message: "bad" };
        return "puzzle";
      },
    });
    const answer = createServer(engine);
    expect(answer({ id: 1, method: "generate", params: "bad" })).toEqual({
      id: 1,
      ok: false,
      error: { code: "invalid-request", message: "bad" },
    });
    expect(answer({ id: 2, method: "generate", params: "good" })).toEqual({
      id: 2,
      ok: true,
      result: "puzzle",
    });
    expect(answer({ id: 3, method: "info", params: null })).toEqual({
      id: 3,
      ok: true,
      result: "info",
    });
  });

  it("never come from a module again that broke once", () => {
    let calls = 0;
    const engine = module({
      info: () => {
        calls += 1;
        return "info";
      },
      generate: () => {
        calls += 1;
        return "puzzle";
      },
      hint: () => {
        calls += 1;
        throw new WebAssembly.RuntimeError("unreachable");
      },
    });
    const answer = createServer(engine);
    expect(answer({ id: 1, method: "info", params: null })).toMatchObject({ ok: true });
    const broken = { ok: false, error: { code: "internal", message: "unreachable" }, fatal: true };
    expect(answer({ id: 2, method: "hint", params: {} })).toEqual({ id: 2, ...broken });
    expect(calls).toBe(2);

    // Requests that were on their way are answered, each with its own number.
    expect(answer({ id: 3, method: "generate", params: {} })).toEqual({ id: 3, ...broken });
    expect(answer({ id: 4, method: "info", params: null })).toEqual({ id: 4, ...broken });
    expect(answer({ id: 5, method: "hint", params: {} })).toEqual({ id: 5, ...broken });
    expect(calls).toBe(2);
  });

  it("belong to that module only", () => {
    const first = createServer(
      module({
        info: () => {
          throw new Error("broken");
        },
      }),
    );
    expect(first({ id: 1, method: "info", params: null })).toMatchObject({ fatal: true });
    const second = createServer(module());
    expect(second({ id: 1, method: "info", params: null })).toEqual({
      id: 1,
      ok: true,
      result: "info",
    });
  });
});
