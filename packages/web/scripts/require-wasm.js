// Stops a script that needs the WebAssembly engine when the engine has not
// been built, with one line that says what to do. Without this check the
// same mistake shows as an import that cannot be resolved.
import { existsSync } from "node:fs";

const pkg = new URL("../src/engine/pkg/", import.meta.url);
const files = ["guchopa_wasm.js", "guchopa_wasm.d.ts", "guchopa_wasm_bg.wasm"];

if (!files.every((file) => existsSync(new URL(file, pkg)))) {
  console.error(
    'guchopa-web: the WebAssembly engine has not been built. Run "npm run build:wasm" at the root of the repository first.',
  );
  process.exit(1);
}
