import { describe, expect, it, vi } from "vitest";
import type { EngineRequest } from "./protocol.js";
import { serve, type EngineModule } from "./serve.js";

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

  it("answers with an internal failure when the engine breaks", () => {
    const engine = module({
      hint: () => {
        throw new WebAssembly.RuntimeError("unreachable");
      },
    });
    expect(serve(engine, { id: 8, method: "hint", params: {} })).toEqual({
      id: 8,
      ok: false,
      error: { code: "internal", message: "unreachable" },
    });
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
