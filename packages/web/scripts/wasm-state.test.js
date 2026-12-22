// The check of the built engine against its sources, on directories that
// the tests make: no engine is built or loaded here.
import { mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { wasmState } from "./wasm-state.js";

const BUILT = ["guchopa_wasm.js", "guchopa_wasm.d.ts", "guchopa_wasm_bg.wasm"];

/** The moment the module of a test was built, in seconds. */
const THEN = 1_700_000_000;

/** @type {string} */
let root;
/** @type {string} */
let pkg;

/**
 * Writes a file of the repository and sets when it was last changed,
 * relative to the build of the module.
 *
 * @param {string} path relative to the root
 * @param {number} seconds after the build; negative for before it
 * @param {string} [text]
 */
function write(path, seconds, text = "") {
  const file = join(root, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
  utimesSync(file, THEN + seconds, THEN + seconds);
}

const manifest = (/** @type {string[]} */ ...lines) => ["[package]", ...lines].join("\n");

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "guchopa-wasm-state-"));
  pkg = join(root, "packages/web/src/engine/pkg");
  for (const file of BUILT) write(join("packages/web/src/engine/pkg", file), 0);
  write("Cargo.toml", -60);
  write("Cargo.lock", -60);
  write(
    "crates/guchopa-wasm/Cargo.toml",
    -60,
    manifest(
      "[dependencies]",
      'guchopa-generator = { workspace = true, features = ["serde"] }',
      "serde = { workspace = true }",
      "[target.'cfg(target_arch = \"wasm32\")'.dependencies]",
      "guchopa-glue.workspace = true",
      "[dev-dependencies]",
      "guchopa-cli = { workspace = true }",
    ),
  );
  write("crates/guchopa-wasm/src/lib.rs", -60);
  write(
    "crates/guchopa-generator/Cargo.toml",
    -60,
    manifest("[dependencies]", "guchopa-core = { workspace = true }"),
  );
  write("crates/guchopa-generator/src/lib.rs", -60);
  write("crates/guchopa-core/Cargo.toml", -60, manifest());
  write("crates/guchopa-core/src/deep/down/grid.rs", -60);
  write("crates/guchopa-glue/Cargo.toml", -60, manifest());
  write("crates/guchopa-glue/src/lib.rs", -60);
  write("crates/guchopa-cli/Cargo.toml", -60, manifest());
  write("crates/guchopa-cli/src/main.rs", -60);
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

describe("the state of the built engine", () => {
  it("is fresh when no source was changed after the build", () => {
    expect(wasmState({ pkg, root })).toEqual({ state: "fresh" });
  });

  it.each(BUILT)("is missing without %s", (file) => {
    rmSync(join(pkg, file));
    expect(wasmState({ pkg, root })).toEqual({ state: "missing" });
  });

  it.each([
    "Cargo.toml",
    "Cargo.lock",
    "crates/guchopa-wasm/Cargo.toml",
    "crates/guchopa-wasm/src/lib.rs",
    // A crate that the module depends on, one that this crate depends on in
    // turn, and one that is a dependency for WebAssembly only.
    "crates/guchopa-generator/src/lib.rs",
    "crates/guchopa-core/src/deep/down/grid.rs",
    "crates/guchopa-glue/src/lib.rs",
  ])("is stale after a change to %s", (path) => {
    write(path, 60);
    expect(wasmState({ pkg, root })).toEqual({ state: "stale", newer: path });
  });

  it("names the source that was changed last", () => {
    write("crates/guchopa-core/src/deep/down/grid.rs", 60);
    write("crates/guchopa-wasm/src/lib.rs", 120);
    write("Cargo.lock", 90);
    expect(wasmState({ pkg, root })).toEqual({
      state: "stale",
      newer: "crates/guchopa-wasm/src/lib.rs",
    });
  });

  it("is fresh after changes to what the module is not built from", () => {
    // A crate that only the tests of the module use, the tests themselves and other files.
    write("crates/guchopa-cli/src/main.rs", 60);
    write("crates/guchopa-wasm/tests/contract.rs", 60);
    write("crates/guchopa-wasm/README.md", 60);
    write("packages/web/src/main.tsx", 60);
    expect(wasmState({ pkg, root })).toEqual({ state: "fresh" });
  });

  it("is stale when one file of the module is older than a source", () => {
    write("crates/guchopa-wasm/src/lib.rs", 60);
    for (const file of BUILT.slice(1)) write(join("packages/web/src/engine/pkg", file), 120);
    expect(wasmState({ pkg, root })).toEqual({
      state: "stale",
      newer: "crates/guchopa-wasm/src/lib.rs",
    });
  });
});
