// Tells whether the WebAssembly engine has been built and whether it is
// older than the Rust sources it is built from. A module that is older
// would be used as it is: the tests would fail without saying why, or pass
// on an engine that the sources no longer describe.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

/** The files of the built module that the app and its tests use. */
const BUILT = ["guchopa_wasm.js", "guchopa_wasm.d.ts", "guchopa_wasm_bg.wasm"];

/** The crate that becomes the module. */
const MODULE_CRATE = "guchopa-wasm";

/** The files at the root of the repository that every build depends on. */
const SHARED = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"];

/**
 * The crates of the workspace that a crate is built from, itself included.
 * A crate of the workspace lies in `crates/<name>`, and a manifest names its
 * dependencies as the keys of its dependency tables. The dependencies of
 * the tests are not part of the module.
 *
 * @param {string} crates the directory `crates` of the repository
 * @param {string} name
 * @param {Set<string>} [seen]
 * @returns {Set<string>}
 */
function cratesOf(crates, name, seen = new Set()) {
  const manifest = join(crates, name, "Cargo.toml");
  if (seen.has(name) || !existsSync(manifest)) return seen;
  seen.add(name);
  let table = "";
  for (const line of readFileSync(manifest, "utf8").split("\n")) {
    const header = /^\s*\[(.+)\]\s*$/.exec(line);
    if (header !== null) {
      table = header[1] ?? "";
      continue;
    }
    if (table !== "dependencies" && !/^target\..*\.dependencies$/.test(table)) continue;
    const key = /^\s*([A-Za-z0-9_-]+)\s*[.=]/.exec(line);
    if (key?.[1] !== undefined) cratesOf(crates, key[1], seen);
  }
  return seen;
}

/**
 * Every file in a directory and below it.
 *
 * @param {string} directory
 * @returns {string[]}
 */
function filesIn(directory) {
  if (!existsSync(directory)) return [];
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    return entry.isDirectory() ? filesIn(path) : [path];
  });
}

/**
 * The state of the built module:
 *
 * - `missing`: it has not been built;
 * - `stale`: a source of the engine was changed after the module was built;
 *   `newer` is that file, relative to the root of the repository;
 * - `fresh`: it is at least as new as every source.
 *
 * The sources are the manifests and the `src` directories of the crate of
 * the module and of the crates it depends on, and the files that every
 * build of the workspace depends on. The comparison is by the time of the
 * last change, which a build always renews, also one that changes nothing.
 *
 * @param {{ pkg: string, root: string }} paths the directory of the built
 *   module and the root of the repository
 * @returns {{ state: "missing" } | { state: "stale", newer: string } | { state: "fresh" }}
 */
export function wasmState({ pkg, root }) {
  if (!BUILT.every((file) => existsSync(join(pkg, file)))) return { state: "missing" };
  const built = Math.min(...BUILT.map((file) => statSync(join(pkg, file)).mtimeMs));

  const crates = join(root, "crates");
  const sources = [
    ...SHARED.map((file) => join(root, file)).filter((file) => existsSync(file)),
    ...[...cratesOf(crates, MODULE_CRATE)].flatMap((name) => [
      join(crates, name, "Cargo.toml"),
      ...filesIn(join(crates, name, "src")),
    ]),
  ];
  // The newest source is named, so that the line says what was changed last.
  let newest = null;
  for (const file of sources) {
    const changed = statSync(file).mtimeMs;
    if (changed > built && (newest === null || changed > newest.changed)) {
      newest = { file, changed };
    }
  }
  return newest === null
    ? { state: "fresh" }
    : { state: "stale", newer: relative(root, newest.file).replaceAll("\\", "/") };
}
