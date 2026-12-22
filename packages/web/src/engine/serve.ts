/*
 * The worker's side of the protocol without the worker: how a request is
 * answered by the functions of the engine. The worker itself only loads the
 * WebAssembly module and passes the messages through here.
 */
import type { EngineError } from "guchopa-player";
import { errorOf, isRefusal, type EngineRequest, type EngineResponse } from "./protocol.js";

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
 *
 * A refusal of the engine, the plain `{ code, message }` of the engine
 * contract, is the answer to this request and nothing more. Anything else
 * that a function throws makes the response `fatal`: the module broke, and
 * what it would answer from now on is not to be relied on.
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
    const error = errorOf(thrown);
    return isRefusal(thrown) ? { id, ok: false, error } : { id, ok: false, error, fatal: true };
  }
}

/**
 * The answers of one module to the requests of a worker, one after the
 * other. Up to the first fatal response this is `serve`. From then on the
 * module is not called any more: every later request gets the same error,
 * marked as fatal as well, so that a request that was already on its way
 * is answered and never reaches a module in an unknown state.
 */
export function createServer(module: EngineModule): (request: EngineRequest) => EngineResponse {
  let broken: EngineError | null = null;
  return (request) => {
    if (broken !== null) return { id: request.id, ok: false, error: broken, fatal: true };
    const response = serve(module, request);
    if (!response.ok && response.fatal === true) broken = response.error;
    return response;
  };
}
