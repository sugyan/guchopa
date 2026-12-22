// Stops a script that needs the WebAssembly engine when the engine has not
// been built, or was built before the Rust sources were last changed, with
// one line that says what to do. Without this check the first mistake shows
// as an import that cannot be resolved, and the second as tests that fail,
// or pass, on an engine that is not the one of the sources.
import { fileURLToPath } from "node:url";
import { wasmState } from "./wasm-state.js";

const pkg = fileURLToPath(new URL("../src/engine/pkg/", import.meta.url));
const root = fileURLToPath(new URL("../../../", import.meta.url));

const found = wasmState({ pkg, root });
if (found.state === "missing") {
  console.error(
    'guchopa-web: the WebAssembly engine has not been built. Run "npm run build:wasm" at the root of the repository first.',
  );
  process.exit(1);
}
if (found.state === "stale") {
  console.error(
    `guchopa-web: the WebAssembly engine is older than ${found.newer}. Run "npm run build:wasm" at the root of the repository again.`,
  );
  process.exit(1);
}
