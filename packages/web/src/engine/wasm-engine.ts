/*
 * The page's side of the engine: an `Engine` whose calls are answered by a
 * worker that runs the WebAssembly module. It talks to the worker through
 * the few members of `EngineWorker`, so the tests can put a worker of their
 * own in its place.
 */
import {
  createEngineError,
  randomSeed,
  toEngineError,
  type Engine,
  type EngineFailure,
} from "guchopa-player";
import {
  isEngineReady,
  isEngineResponse,
  type EngineCalls,
  type EngineMethod,
  type EngineRequest,
} from "./protocol.js";

/** What reaches the listeners of a worker: a message has `data`, an error may have a `message`. */
export interface EngineWorkerEvent {
  readonly data?: unknown;
  readonly message?: unknown;
}

/** The part of a `Worker` that the engine uses. */
export interface EngineWorker {
  postMessage(message: EngineRequest): void;
  addEventListener(
    type: "message" | "error" | "messageerror",
    listener: (event: EngineWorkerEvent) => void,
  ): void;
  terminate(): void;
}

/**
 * How far an engine is:
 *
 * - `loading`: the worker has not said yet whether it is ready; calls wait.
 * - `ready`: calls are passed on to the worker.
 * - `failed`: the engine never became ready. Every call is rejected.
 * - `stopped`: the engine was ready and is gone: its worker died, its
 *   module broke, or the engine was disposed of. Every call is rejected.
 */
export type EngineStatus = "loading" | "ready" | "failed" | "stopped";

/** An `Engine` behind a worker. */
export interface WorkerEngine extends Engine {
  status(): EngineStatus;
  /** Stops the worker. Calls that wait for an answer are rejected, and so is every later call. */
  dispose(): void;
}

interface Waiting {
  resolve: (result: unknown) => void;
  reject: (error: EngineFailure) => void;
}

/** The text of an `error` event of a worker, where it has one. */
function eventText(event: EngineWorkerEvent): string {
  return typeof event.message === "string" && event.message !== "" ? `: ${event.message}` : "";
}

/**
 * Creates an engine on a new worker, which `spawn` starts.
 *
 * The worker says once whether it has loaded the engine. Calls made before
 * that wait and are passed on in their order when it has; when it has not,
 * they are rejected with the error that the worker reported, and so is
 * every later call. An answer is matched to its call by the number that the
 * call was sent with. A call that fails rejects with an `Error` whose `code`
 * is the error code of the engine.
 *
 * A worker that dies, which it reports with an `error` or a `messageerror`
 * event, or that cannot be started at all, takes the engine with it: the
 * calls that wait are rejected with the code `internal`, and every later
 * call as well. Nothing is retried here; whoever wants another try creates
 * another engine.
 *
 * The same holds for a worker whose module broke: it threw something that
 * is no error of the engine contract, such as the trap of a panic, which
 * the worker tells with a response marked `fatal`. Nothing is known about
 * the state of such a module, so the engine stops the worker: the call that
 * met the failure is rejected with the code `internal`, and so are the
 * calls that still wait for an answer and every later one.
 *
 * `report` is told once why an engine ended that was not disposed of: it
 * could not be started, it could not load the module, its worker died or
 * its module broke.
 */
export function createWorkerEngine(
  spawn: () => EngineWorker,
  report?: (failure: EngineFailure) => void,
): WorkerEngine {
  let status: EngineStatus = "loading";
  /** Why the engine is `failed` or `stopped`. */
  let failure: EngineFailure | null = null;
  let worker: EngineWorker | null = null;
  let lastId = 0;
  /** The calls without an answer, by the number of their request. */
  const waiting = new Map<number, Waiting>();
  /** The requests that were made before the worker was ready, in their order. */
  const held: EngineRequest[] = [];

  const settle = (id: number): Waiting | undefined => {
    const call = waiting.get(id);
    waiting.delete(id);
    return call;
  };

  const end = (error: EngineFailure, disposed = false) => {
    if (failure !== null) return;
    status = status === "loading" ? "failed" : "stopped";
    failure = error;
    held.length = 0;
    const calls = [...waiting.values()];
    waiting.clear();
    for (const call of calls) call.reject(error);
    worker?.terminate();
    if (!disposed) report?.(error);
  };

  const send = (request: EngineRequest) => {
    try {
      worker?.postMessage(request);
    } catch (thrown) {
      // The parameters cannot be copied to the worker: this call fails, the engine lives on.
      const message = thrown instanceof Error ? thrown.message : String(thrown);
      settle(request.id)?.reject(createEngineError("invalid-request", message));
    }
  };

  const receive = (message: unknown) => {
    if (failure !== null) return;
    if (isEngineReady(message)) {
      if (status !== "loading") return;
      if (!message.ready) {
        end(toEngineError(message.error));
        return;
      }
      status = "ready";
      for (const request of held.splice(0)) send(request);
    } else if (isEngineResponse(message)) {
      const call = settle(message.id);
      if (message.ok) {
        call?.resolve(message.result);
      } else if (message.fatal === true) {
        // The module threw something that is no error of the engine. The
        // call that met it fails, and the worker goes with it, whoever
        // waits for this answer or for another one.
        const broken = createEngineError(
          "internal",
          `the engine broke down: ${toEngineError(message.error).message}`,
        );
        call?.reject(broken);
        end(broken);
      } else {
        call?.reject(toEngineError(message.error));
      }
    }
  };

  const call = <M extends EngineMethod>(
    method: M,
    params: EngineCalls[M]["params"],
  ): Promise<EngineCalls[M]["result"]> => {
    if (failure !== null) return Promise.reject(failure);
    return new Promise((resolve, reject) => {
      const request: EngineRequest = { id: (lastId += 1), method, params };
      waiting.set(request.id, {
        // The worker answers a method with its result: the contract of the engine.
        resolve: resolve as Waiting["resolve"],
        reject,
      });
      if (status === "ready") send(request);
      else held.push(request);
    });
  };

  try {
    worker = spawn();
    worker.addEventListener("message", (event) => {
      receive(event.data);
    });
    worker.addEventListener("error", (event) => {
      end(createEngineError("internal", `the worker of the engine failed${eventText(event)}`));
    });
    worker.addEventListener("messageerror", () => {
      end(createEngineError("internal", "a message of the engine could not be read"));
    });
  } catch (thrown) {
    const reason = thrown instanceof Error ? `: ${thrown.message}` : "";
    end(createEngineError("internal", `the worker of the engine could not be started${reason}`));
  }

  return {
    info: () => call("info", null),
    generate: (request) => call("generate", request),
    hint: (puzzle, board) => call("hint", { puzzle, board }),
    randomSeed,
    status: () => status,
    dispose: () => {
      // An engine that is disposed of before it was ready never worked either.
      end(createEngineError("internal", "the engine was disposed of"), true);
    },
  };
}

/** An `Engine` that can start over after a failure. */
export interface RestartableEngine extends Engine {
  /**
   * Replaces an engine that is not ready by a new one: one that failed to
   * start, one that stopped, and one that is still loading, whose calls are
   * rejected. It does nothing for an engine that is ready.
   */
  restart(): void;
}

/**
 * An engine that hands its calls to a `WorkerEngine` made by `create` and
 * replaces it when it is of no use any more:
 *
 * - Until an engine has worked, one that fails to start stays as it is, and
 *   its calls keep failing, until `restart` is called: the person decides
 *   whether to try again.
 * - An engine that stopped after it had worked is replaced by the next
 *   call, so that one dead worker or one broken module does not end the
 *   session. When the
 *   replacement fails to start, the call fails, and the call after it
 *   starts another one: here the next press of a button is the new try.
 */
export function createRestartableEngine(create: () => WorkerEngine): RestartableEngine {
  let current = create();
  /** Some engine has been ready: the module can be loaded here. */
  let worked = false;
  const replace = () => {
    current.dispose();
    current = create();
  };
  const running = (): WorkerEngine => {
    const status = current.status();
    // An engine only stops after it was ready.
    if (status === "ready" || status === "stopped") worked = true;
    if (status === "stopped" || (status === "failed" && worked)) replace();
    return current;
  };
  return {
    info: () => running().info(),
    generate: (request) => running().generate(request),
    hint: (puzzle, board) => running().hint(puzzle, board),
    randomSeed,
    restart: () => {
      if (current.status() !== "ready") replace();
    },
  };
}
