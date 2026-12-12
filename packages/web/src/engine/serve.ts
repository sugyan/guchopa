/*
 * The worker's side of the protocol without the worker: how a request is
 * answered by the functions of the engine. The worker itself only loads the
 * WebAssembly module and passes the messages through here.
 */
import { errorOf, type EngineRequest, type EngineResponse } from "./protocol.js";

/** The functions that the WebAssembly module exports. */
export interface EngineModule {
  info(): unknown;
  generate(request: unknown): unknown;
  hint(request: unknown): unknown;
}

/**
 * Answers one request with the functions of the engine. Whatever a function
 * throws becomes the error of the response: this never throws itself, so
 * every request gets its answer.
 */
export function serve(module: EngineModule, request: EngineRequest): EngineResponse {
  const { id, method, params } = request;
  try {
    switch (method) {
      case "info":
        return { id, ok: true, result: module.info() };
      case "generate":
        return { id, ok: true, result: module.generate(params) };
      case "hint":
        return { id, ok: true, result: module.hint(params) };
      default:
        // Only a message that this protocol does not know gets here.
        return {
          id,
          ok: false,
          error: {
            code: "invalid-request",
            message: `the engine has no method ${String(method)}`,
          },
        };
    }
  } catch (thrown) {
    return { id, ok: false, error: errorOf(thrown) };
  }
}
