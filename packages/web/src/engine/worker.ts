/*
 * The worker that runs the engine: it loads the WebAssembly module, says
 * once whether that worked, and answers the requests of the page in their
 * order. The engine has no cancellation; a request that is no longer wanted
 * is answered all the same, and the page drops the answer. When the module
 * throws something that is no error of the engine, it is not called again:
 * the page is told so with the answer and starts another worker.
 *
 * The module comes from `npm run build:wasm`. Its JavaScript finds the
 * `.wasm` file next to itself through `import.meta.url`, which the bundler
 * rewrites to the address of the built file.
 */
import init, { generate, hint, info } from "./pkg/guchopa_wasm.js";
import { errorOf, type EngineReady, type EngineRequest, type WorkerMessage } from "./protocol.js";
import { createServer } from "./serve.js";

/**
 * The part of the global scope of a worker that this module uses. The page
 * and the worker are checked with the same types, those of a page, which
 * have no name for it.
 */
interface WorkerScope {
  postMessage(message: WorkerMessage): void;
  addEventListener(type: "message", listener: (event: MessageEvent<EngineRequest>) => void): void;
}

const scope = self as unknown as WorkerScope;

function post(message: WorkerMessage): void {
  scope.postMessage(message);
}

const loaded: Promise<EngineReady> = init().then(
  () => ({ ready: true }),
  (thrown: unknown) => ({ ready: false, error: errorOf(thrown) }),
);

void loaded.then(post);

const answer = createServer({ info, generate, hint });

// The listener is in place before the module is loaded, so no request is
// lost; each one waits for the module and is then served in its turn.
scope.addEventListener("message", (event) => {
  const request = event.data;
  void loaded.then((state) => {
    post(state.ready ? answer(request) : { id: request.id, ok: false, error: state.error });
  });
});
