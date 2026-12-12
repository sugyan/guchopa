/*
 * The messages between the page and the worker that runs the WebAssembly
 * engine. Both sides import this module, so it holds types and a few small
 * functions and nothing that belongs to one side only.
 *
 * The worker posts one `EngineReady` when it has loaded the module, or has
 * failed to. From then on every `EngineRequest` is answered by one
 * `EngineResponse` with the same `id`, in the order of the requests.
 */
import type {
  BoardState,
  EngineError,
  EngineInfo,
  GenerateRequest,
  GenerateResult,
  Hint,
  Puzzle,
} from "guchopa-player";

/** The calls of the engine: what each takes and what it answers with. */
export interface EngineCalls {
  info: { params: null; result: EngineInfo };
  generate: { params: GenerateRequest; result: GenerateResult };
  hint: { params: { puzzle: Puzzle; board: BoardState }; result: Hint };
}

/** The name of a call. */
export type EngineMethod = keyof EngineCalls;

/** A call, from the page to the worker. */
export interface EngineRequest {
  /** Chosen by the page; the response repeats it. */
  id: number;
  method: EngineMethod;
  params: unknown;
}

/** The answer to the request with the same `id`, from the worker to the page. */
export type EngineResponse =
  { id: number; ok: true; result: unknown } | { id: number; ok: false; error: EngineError };

/** The first message of the worker: whether the engine can be used. */
export type EngineReady = { ready: true } | { ready: false; error: EngineError };

/** Everything the worker posts. */
export type WorkerMessage = EngineReady | EngineResponse;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/** Whether a message of the worker is its first one, which says whether the engine is ready. */
export function isEngineReady(message: unknown): message is EngineReady {
  return isRecord(message) && typeof message.ready === "boolean";
}

/** Whether a message of the worker is the answer to a request. */
export function isEngineResponse(message: unknown): message is EngineResponse {
  return isRecord(message) && typeof message.id === "number" && typeof message.ok === "boolean";
}

/**
 * What a call threw, as the error of a response. The functions of the
 * WebAssembly module throw a plain `{ code, message }`, which is passed on
 * as it is: the page checks the code when it reads the response. Anything
 * else, such as the trap of a module that panicked, is an internal failure.
 */
export function errorOf(thrown: unknown): EngineError {
  if (isRecord(thrown) && !(thrown instanceof Error)) {
    const { code, message } = thrown;
    if (typeof code === "string" && typeof message === "string") {
      return { code, message } as EngineError;
    }
  }
  const message = thrown instanceof Error ? thrown.message : String(thrown);
  return { code: "internal", message };
}
