import {
  engineErrorCode,
  isSeed,
  type EngineErrorCode,
  type GenerateRequest,
  type GenerateResult,
} from "guchopa-player";
import { fixtures } from "guchopa-player/testing";
import { describe, expect, it, vi } from "vitest";
import type { EngineRequest, WorkerMessage } from "./protocol.js";
import {
  createRestartableEngine,
  createWorkerEngine,
  type EngineWorker,
  type EngineWorkerEvent,
  type WorkerEngine,
} from "./wasm-engine.js";

/** A worker that records what it is sent and says what the test tells it to. */
class FakeWorker implements EngineWorker {
  readonly posted: EngineRequest[] = [];
  terminated = false;
  private readonly listeners = new Map<string, ((event: EngineWorkerEvent) => void)[]>();

  postMessage(message: EngineRequest): void {
    this.posted.push(message);
  }

  addEventListener(type: string, listener: (event: EngineWorkerEvent) => void): void {
    this.listeners.set(type, [...(this.listeners.get(type) ?? []), listener]);
  }

  terminate(): void {
    this.terminated = true;
  }

  /** Delivers an event to the listeners, as the browser does. */
  emit(type: "message" | "error" | "messageerror", event: EngineWorkerEvent = {}): void {
    for (const listener of this.listeners.get(type) ?? []) listener(event);
  }

  /** Posts a message of the worker to the page. */
  say(message: WorkerMessage | Record<string, unknown> | string | null): void {
    this.emit("message", { data: message });
  }

  /** The request with the given position among those that were sent. */
  request(index: number): EngineRequest {
    const request = this.posted[index];
    if (request === undefined) throw new Error(`no request ${index} was sent`);
    return request;
  }
}

function setup() {
  const worker = new FakeWorker();
  const engine = createWorkerEngine(() => worker);
  return { worker, engine };
}

/** What a promise settled with, without waiting for it longer than the pending jobs take. */
async function outcome(promise: Promise<unknown>): Promise<unknown> {
  const pending = Symbol("pending");
  const settled = promise.then(
    (value: unknown) => ({ value }),
    (error: unknown) => ({ error }),
  );
  await Promise.resolve();
  return Promise.race([settled, new Promise((resolve) => setTimeout(resolve, 0, pending))]);
}

const request: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "7" };

function result(seed: string): GenerateResult {
  const { puzzle, solution } = fixtures.easy6;
  return {
    puzzle,
    solution,
    difficulty: "easy",
    seed,
    style: "mixed",
    stats: { givens: 0, signs: 0, attempts: 1 },
    generatorVersion: 0,
  };
}

const CODES: readonly EngineErrorCode[] = [
  "invalid-request",
  "unsupported",
  "target-not-reached",
  "no-solution",
  "not-unique",
  "internal",
];

describe("the handshake", () => {
  it("starts one worker and waits for it", () => {
    const worker = new FakeWorker();
    const spawn = vi.fn(() => worker);
    const engine = createWorkerEngine(spawn);
    expect(spawn).toHaveBeenCalledTimes(1);
    expect(engine.status()).toBe("loading");
    expect(worker.posted).toEqual([]);
  });

  it("holds the calls that are made before the worker is ready, and sends them in order", async () => {
    const { worker, engine } = setup();
    const info = engine.info();
    const generated = engine.generate(request);
    const hint = engine.hint(fixtures.easy6.puzzle, { cells: fixtures.easy6.puzzle.givens });
    expect(worker.posted).toEqual([]);

    worker.say({ ready: true });
    expect(engine.status()).toBe("ready");
    expect(worker.posted).toEqual([
      { id: 1, method: "info", params: null },
      { id: 2, method: "generate", params: request },
      {
        id: 3,
        method: "hint",
        params: { puzzle: fixtures.easy6.puzzle, board: { cells: fixtures.easy6.puzzle.givens } },
      },
    ]);

    worker.say({ id: 1, ok: true, result: { engineVersion: "1.2.3" } });
    worker.say({ id: 2, ok: true, result: result("7") });
    worker.say({ id: 3, ok: true, result: { kind: "solved" } });
    await expect(info).resolves.toEqual({ engineVersion: "1.2.3" });
    await expect(generated).resolves.toEqual(result("7"));
    await expect(hint).resolves.toEqual({ kind: "solved" });
  });

  it("sends a call at once when the worker is ready", () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    void engine.info();
    expect(worker.posted).toEqual([{ id: 1, method: "info", params: null }]);
  });

  it("rejects every waiting and every later call when the worker could not load the engine", async () => {
    const { worker, engine } = setup();
    const info = engine.info();
    const generated = engine.generate(request);
    worker.say({ ready: false, error: { code: "internal", message: "no module" } });

    expect(engine.status()).toBe("failed");
    for (const call of [info, generated, engine.info(), engine.generate(request)]) {
      await expect(call).rejects.toThrow("no module");
      await expect(call).rejects.toMatchObject({ code: "internal" });
    }
    expect(worker.posted).toEqual([]);
    expect(worker.terminated).toBe(true);
  });

  it("stays failed when the worker claims to be ready afterwards", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: false, error: { code: "internal", message: "no module" } });
    worker.say({ ready: true });
    expect(engine.status()).toBe("failed");
    await expect(engine.info()).rejects.toThrow("no module");
  });

  it("reads the readiness once", () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    worker.say({ ready: false, error: { code: "internal", message: "too late" } });
    expect(engine.status()).toBe("ready");
    expect(worker.terminated).toBe(false);
  });

  it("fails when the worker cannot be started", async () => {
    const engine = createWorkerEngine(() => {
      throw new Error("workers are switched off");
    });
    expect(engine.status()).toBe("failed");
    const error: unknown = await engine.info().catch((thrown: unknown) => thrown);
    expect(error).toBeInstanceOf(Error);
    expect(engineErrorCode(error)).toBe("internal");
    expect((error as Error).message).toContain("workers are switched off");
  });
});

describe("answers", () => {
  it("are matched to their calls by the number, in whatever order they arrive", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const first = engine.generate({ ...request, seed: "1" });
    const second = engine.generate({ ...request, seed: "2" });
    const third = engine.generate({ ...request, seed: "3" });
    expect(worker.posted.map(({ id }) => id)).toEqual([1, 2, 3]);

    worker.say({ id: 3, ok: true, result: result("3") });
    expect(await outcome(third)).toEqual({ value: result("3") });
    expect(typeof (await outcome(first))).toBe("symbol");

    worker.say({ id: 1, ok: true, result: result("1") });
    worker.say({ id: 2, ok: false, error: { code: "unsupported", message: "not offered" } });
    await expect(first).resolves.toEqual(result("1"));
    await expect(second).rejects.toMatchObject({ code: "unsupported", message: "not offered" });
  });

  it.each(CODES)("reject with an Error that carries the code %s", async (code) => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.generate(request);
    worker.say({ id: 1, ok: false, error: { code, message: `the engine says ${code}` } });

    const error: unknown = await call.catch((thrown: unknown) => thrown);
    expect(error).toBeInstanceOf(Error);
    expect(error).toMatchObject({ code, message: `the engine says ${code}` });
    expect(engineErrorCode(error)).toBe(code);
    // One failed call is no failure of the engine.
    expect(engine.status()).toBe("ready");
  });

  it.each([
    ["an unknown code", { code: "out-of-cheese", message: "what?" }, "what?"],
    ["no code", { message: "what?" }, "what?"],
    ["no object", "what?", "what?"],
    ["nothing", null, "unknown engine failure"],
  ])("count as an internal failure with %s", async (_, error, message) => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    worker.say({ id: 1, ok: false, error });
    await expect(call).rejects.toMatchObject({ code: "internal", message });
  });

  it("are ignored when nobody waits for them or when they are no answers", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    worker.say({ id: 5, ok: true, result: "for nobody" });
    worker.say({ ok: true, result: "without a number" });
    worker.say("hello");
    worker.say(null);
    expect(typeof (await outcome(call))).toBe("symbol");

    worker.say({ id: 1, ok: true, result: "first" });
    worker.say({ id: 1, ok: true, result: "again" });
    await expect(call).resolves.toBe("first");
    expect(engine.status()).toBe("ready");
  });

  it("fail for one call whose parameters cannot be sent", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    vi.spyOn(worker, "postMessage").mockImplementationOnce(() => {
      throw new Error("could not be cloned");
    });
    await expect(engine.generate(request)).rejects.toMatchObject({
      code: "invalid-request",
      message: "could not be cloned",
    });
    expect(engine.status()).toBe("ready");

    const next = engine.info();
    worker.say({ id: 2, ok: true, result: "fine" });
    await expect(next).resolves.toBe("fine");
  });
});

describe("a worker that dies", () => {
  it("rejects what waits and what comes later, after it was ready", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const first = engine.generate(request);
    const second = engine.info();
    worker.emit("error", { message: "out of memory" });

    expect(engine.status()).toBe("stopped");
    expect(worker.terminated).toBe(true);
    for (const call of [first, second, engine.info()]) {
      await expect(call).rejects.toMatchObject({
        code: "internal",
        message: "the worker of the engine failed: out of memory",
      });
    }
    expect(worker.posted).toHaveLength(2);
  });

  it("rejects the calls that were held when it dies before it is ready", async () => {
    const { worker, engine } = setup();
    const held = engine.info();
    worker.emit("error");

    expect(engine.status()).toBe("failed");
    await expect(held).rejects.toMatchObject({
      code: "internal",
      message: "the worker of the engine failed",
    });
    await expect(engine.generate(request)).rejects.toMatchObject({ code: "internal" });
    expect(worker.posted).toEqual([]);
  });

  it("rejects what waits when a message cannot be read", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    worker.emit("messageerror");
    expect(engine.status()).toBe("stopped");
    await expect(call).rejects.toMatchObject({ code: "internal" });
  });

  it("is not heard any more", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    worker.emit("error", { message: "first" });
    worker.emit("error", { message: "second" });
    worker.say({ id: 1, ok: true, result: "late" });
    await expect(call).rejects.toThrow("first");
    await expect(engine.info()).rejects.toThrow("first");
  });
});

describe("a module that broke", () => {
  const breakdown = { code: "internal", message: "unreachable" } as const;

  it("fails the call that met it, with the code internal", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.generate(request);
    worker.say({ id: 1, ok: false, error: breakdown, fatal: true });
    await expect(call).rejects.toMatchObject({
      code: "internal",
      message: "the engine broke down: unreachable",
    });
  });

  it("takes the worker out of use", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    void engine.generate(request).catch(() => undefined);
    worker.say({ id: 1, ok: false, error: breakdown, fatal: true });
    expect(engine.status()).toBe("stopped");
    expect(worker.terminated).toBe(true);
    // Nothing is sent to it any more.
    await expect(engine.info()).rejects.toMatchObject({ code: "internal" });
    expect(worker.posted).toHaveLength(1);
  });

  it("rejects the calls that are on their way, without waiting for their answers", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const first = engine.hint(fixtures.easy6.puzzle, { cells: fixtures.easy6.puzzle.givens });
    const second = engine.generate(request);
    const third = engine.info();
    expect(worker.posted).toHaveLength(3);
    worker.say({ id: 1, ok: false, error: breakdown, fatal: true });
    for (const call of [first, second, third]) {
      expect(await outcome(call)).toMatchObject({
        error: { code: "internal", message: "the engine broke down: unreachable" },
      });
    }
    // What the worker still says about them changes nothing.
    worker.say({ id: 2, ok: true, result: result("7") });
    worker.say({ id: 3, ok: false, error: breakdown, fatal: true });
    await expect(second).rejects.toMatchObject({ code: "internal" });
  });

  it("ends the engine also when nobody waits for the answer that tells it", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    worker.say({ id: 9, ok: false, error: breakdown, fatal: true });
    expect(engine.status()).toBe("stopped");
    await expect(call).rejects.toMatchObject({ code: "internal" });
  });

  it("has the code internal whatever code the answer carries", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    worker.say({ id: 1, ok: false, error: { code: "unsupported", message: "odd" }, fatal: true });
    await expect(call).rejects.toMatchObject({ code: "internal" });
    expect(engine.status()).toBe("stopped");
  });

  it("is told apart from a call that the engine refused, which leaves the worker in use", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const refused = engine.generate(request);
    const waiting = engine.info();
    worker.say({ id: 1, ok: false, error: { code: "internal", message: "refused" } });
    await expect(refused).rejects.toMatchObject({ code: "internal", message: "refused" });
    expect(engine.status()).toBe("ready");
    expect(worker.terminated).toBe(false);
    worker.say({ id: 2, ok: true, result: "info" });
    await expect(waiting).resolves.toBe("info");
  });
});

describe("disposing", () => {
  it("stops the worker and rejects every call", async () => {
    const { worker, engine } = setup();
    worker.say({ ready: true });
    const call = engine.info();
    engine.dispose();
    expect(worker.terminated).toBe(true);
    expect(engine.status()).toBe("stopped");
    await expect(call).rejects.toMatchObject({ code: "internal" });
    await expect(engine.info()).rejects.toThrow("disposed");
  });
});

describe("seeds", () => {
  it("are drawn on the page, without the worker", () => {
    const { worker, engine } = setup();
    expect(isSeed(engine.randomSeed())).toBe(true);
    expect(worker.posted).toEqual([]);
  });
});

describe("an engine that can start over", () => {
  function restartable() {
    const workers: FakeWorker[] = [];
    const engines: WorkerEngine[] = [];
    const engine = createRestartableEngine(() => {
      const worker = new FakeWorker();
      workers.push(worker);
      const made = createWorkerEngine(() => worker);
      engines.push(made);
      return made;
    });
    const worker = (index: number): FakeWorker => {
      const found = workers[index];
      if (found === undefined) throw new Error(`no worker ${index} was started`);
      return found;
    };
    return { engine, workers, engines, worker };
  }

  it("passes its calls to one worker", async () => {
    const { engine, workers, worker } = restartable();
    worker(0).say({ ready: true });
    const info = engine.info();
    const generated = engine.generate(request);
    const hint = engine.hint(fixtures.easy6.puzzle, { cells: fixtures.easy6.puzzle.givens });
    expect(worker(0).posted.map(({ method }) => method)).toEqual(["info", "generate", "hint"]);
    worker(0).say({ id: 1, ok: true, result: "info" });
    worker(0).say({ id: 2, ok: true, result: "puzzle" });
    worker(0).say({ id: 3, ok: true, result: "hint" });
    await expect(Promise.all([info, generated, hint])).resolves.toEqual(["info", "puzzle", "hint"]);
    expect(isSeed(engine.randomSeed())).toBe(true);

    // An engine that works is not replaced.
    engine.restart();
    expect(workers).toHaveLength(1);
    expect(worker(0).terminated).toBe(false);
  });

  it("keeps failing after a start that failed, until it is told to start over", async () => {
    const { engine, workers, worker } = restartable();
    const first = engine.info();
    worker(0).say({ ready: false, error: { code: "internal", message: "no module" } });
    await expect(first).rejects.toThrow("no module");
    await expect(engine.info()).rejects.toThrow("no module");
    await expect(engine.generate(request)).rejects.toThrow("no module");
    expect(workers).toHaveLength(1);

    engine.restart();
    expect(workers).toHaveLength(2);
    const again = engine.info();
    worker(1).say({ ready: true });
    worker(1).say({ id: 1, ok: true, result: "info" });
    await expect(again).resolves.toBe("info");
  });

  it("starts over while it is still loading, when it is told to", async () => {
    const { engine, workers, worker } = restartable();
    // The module never arrives: the worker says nothing.
    const stalled = engine.info();
    engine.restart();
    expect(workers).toHaveLength(2);
    expect(worker(0).terminated).toBe(true);
    await expect(stalled).rejects.toMatchObject({ code: "internal" });

    const again = engine.info();
    worker(1).say({ ready: true });
    worker(1).say({ id: 1, ok: true, result: "info" });
    await expect(again).resolves.toBe("info");
  });

  it("replaces a worker that died after it had worked, with the next call", async () => {
    const { engine, workers, worker } = restartable();
    worker(0).say({ ready: true });
    const lost = engine.generate(request);
    worker(0).emit("error", { message: "gone" });
    await expect(lost).rejects.toMatchObject({ code: "internal" });
    expect(workers).toHaveLength(1);

    const next = engine.generate(request);
    expect(workers).toHaveLength(2);
    worker(1).say({ ready: true });
    worker(1).say({ id: 1, ok: true, result: result("7") });
    await expect(next).resolves.toEqual(result("7"));
  });

  it("replaces a worker whose module broke, with the next call", async () => {
    const { engine, workers, worker } = restartable();
    worker(0).say({ ready: true });
    const broken = engine.hint(fixtures.easy6.puzzle, { cells: fixtures.easy6.puzzle.givens });
    const waiting = engine.generate(request);
    worker(0).say({
      id: 1,
      ok: false,
      error: { code: "internal", message: "unreachable" },
      fatal: true,
    });
    await expect(broken).rejects.toMatchObject({ code: "internal" });
    await expect(waiting).rejects.toMatchObject({ code: "internal" });
    expect(worker(0).terminated).toBe(true);
    expect(workers).toHaveLength(1);

    // The next call goes to a fresh worker and to no other.
    const next = engine.generate(request);
    expect(workers).toHaveLength(2);
    expect(worker(0).posted).toHaveLength(2);
    worker(1).say({ ready: true });
    expect(worker(1).posted).toEqual([{ id: 1, method: "generate", params: request }]);
    worker(1).say({ id: 1, ok: true, result: result("7") });
    await expect(next).resolves.toEqual(result("7"));

    // The new worker is kept.
    void engine.info();
    expect(workers).toHaveLength(2);
  });

  it("tries again with every call after the replacement of a dead worker failed to start", async () => {
    const { engine, workers, worker } = restartable();
    worker(0).say({ ready: true });
    worker(0).emit("error", { message: "gone" });

    // The replacement cannot load the module: this call fails.
    const first = engine.generate(request);
    expect(workers).toHaveLength(2);
    worker(1).say({ ready: false, error: { code: "internal", message: "no module" } });
    await expect(first).rejects.toThrow("no module");

    // The engine has worked before, so the next call is a new try, and so is the one after it.
    const second = engine.info();
    expect(workers).toHaveLength(3);
    worker(2).say({ ready: false, error: { code: "internal", message: "still no module" } });
    await expect(second).rejects.toThrow("still no module");

    const third = engine.generate(request);
    expect(workers).toHaveLength(4);
    worker(3).say({ ready: true });
    worker(3).say({ id: 1, ok: true, result: result("7") });
    await expect(third).resolves.toEqual(result("7"));

    // An engine that works is kept.
    void engine.info();
    expect(workers).toHaveLength(4);
  });

  it("tries again by itself after a dead worker that no call had seen at work", async () => {
    const { engine, workers, worker } = restartable();
    worker(0).say({ ready: true });
    worker(0).emit("error", { message: "gone" });
    const first = engine.info();
    worker(1).say({ ready: false, error: { code: "internal", message: "no module" } });
    await expect(first).rejects.toThrow("no module");
    void engine.info();
    expect(workers).toHaveLength(3);
  });
});

describe("the report of an engine that ended", () => {
  function reported() {
    const worker = new FakeWorker();
    const report = vi.fn();
    const engine = createWorkerEngine(() => worker, report);
    return { worker, engine, report };
  }

  it("tells why the module could not be loaded", () => {
    const { worker, report } = reported();
    worker.say({ ready: false, error: { code: "internal", message: "no module" } });
    expect(report).toHaveBeenCalledTimes(1);
    expect(report).toHaveBeenCalledWith(
      expect.objectContaining({ code: "internal", message: "no module" }),
    );
  });

  it("tells that the worker died, once", () => {
    const { worker, report } = reported();
    worker.say({ ready: true });
    worker.emit("error", { message: "gone" });
    worker.emit("error", { message: "gone again" });
    expect(report).toHaveBeenCalledTimes(1);
    expect(report).toHaveBeenCalledWith(expect.objectContaining({ code: "internal" }));
  });

  it("tells that the module broke, once", () => {
    const { worker, engine, report } = reported();
    worker.say({ ready: true });
    void engine.info().catch(() => undefined);
    void engine.info().catch(() => undefined);
    const error = { code: "internal", message: "unreachable" } as const;
    worker.say({ id: 1, ok: false, error, fatal: true });
    worker.say({ id: 2, ok: false, error, fatal: true });
    expect(report).toHaveBeenCalledTimes(1);
    expect(report).toHaveBeenCalledWith(
      expect.objectContaining({ code: "internal", message: "the engine broke down: unreachable" }),
    );
  });

  it("tells that the worker could not be started", () => {
    const report = vi.fn();
    createWorkerEngine(() => {
      throw new Error("no workers here");
    }, report);
    expect(report).toHaveBeenCalledTimes(1);
  });

  it("says nothing about an engine that was disposed of or that works", async () => {
    const { worker, engine, report } = reported();
    worker.say({ ready: true });
    const info = engine.info();
    worker.say({ id: 1, ok: false, error: { code: "unsupported", message: "not offered" } });
    await expect(info).rejects.toMatchObject({ code: "unsupported" });
    engine.dispose();
    expect(report).not.toHaveBeenCalled();
  });
});
