/*
 * The messages between the page and the worker that runs the WebAssembly
 * engine. Both sides import this module, so it holds types and a few small
 * functions and nothing that belongs to one side only.
 *
 * The worker posts one `EngineReady` when it has loaded the module, or has
 * failed to. From then on every `EngineRequest` is answered by one
 * `EngineResponse` with the same `id`, in the order of the requests.
 *
 * A module that threw anything but an error of the engine contract is not
 * called again: the worker marks the answer to that request, and to every
 * later one, as `fatal`, and the page puts the worker aside.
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

/**
 * The answer to the request with the same `id`, from the worker to the page.
 *
 * A failed call with `fatal` says more than that this call failed: the
 * module threw something that is no error of the engine contract, such as
 * the trap of a panic, so nothing is known about the state that it is left
 * in. The worker does not call that module again, and the page starts
 * another worker for its next call.
 */
export type EngineResponse =
  | { id: number; ok: true; result: unknown }
  | { id: number; ok: false; error: EngineError; fatal?: true };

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
 * Whether what a call threw is a refusal of the engine: the plain
 * `{ code, message }` that the functions of the WebAssembly module throw
 * for a request that they cannot answer. The module is as good as before
 * after it. Anything else that a call throws was not meant to be thrown:
 * the trap of a module that panicked or ran out of memory, a
 * `RuntimeError`, an exception of the glue code.
 */
export function isRefusal(thrown: unknown): thrown is { code: string; message: string } {
  return (
    isRecord(thrown) &&
    !(thrown instanceof Error) &&
    typeof thrown.code === "string" &&
    typeof thrown.message === "string"
  );
}

/**
 * What a call threw, as the error of a response. A refusal of the engine is
 * passed on as it is: the page checks the code when it reads the response.
 * Anything else is an internal failure.
 */
export function errorOf(thrown: unknown): EngineError {
  if (isRefusal(thrown)) {
    const { code, message } = thrown;
    return { code, message } as EngineError;
  }
  const message = thrown instanceof Error ? thrown.message : String(thrown);
  return { code: "internal", message };
}
