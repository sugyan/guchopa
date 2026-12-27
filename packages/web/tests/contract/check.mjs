// The contract file against the types of the installed player. An import of the
// JSON would not do: its texts get the type `string`, which fits no union of
// names. So every call is written out as a literal that has to satisfy the type of
// its call, into generated.ts, which is not kept in git, and the compiler goes
// through that module. It reports a field that is missing, misspelt or unknown to
// the player, a name that the player does not have and a value of another type,
// at any depth.

import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { TEACH_THE_PLAYER } from "../teach-the-player.mjs";

const CONTRACT = new URL(
  "../../../../crates/guchopa-wasm/tests/fixtures/contract.json",
  import.meta.url,
);
const file = (name) => fileURLToPath(new URL(name, import.meta.url));

/** The type of types.ts that a call has to satisfy. The compiler checks this choice as well. */
function typeOf({ method, error }) {
  let type = "Answered";
  if (error !== undefined) type = error.code === "invalid-request" ? "Unreadable" : "Refused";
  return `types.${type}<${JSON.stringify(method)}>`;
}

const calls = Object.entries(JSON.parse(readFileSync(CONTRACT, "utf8"))).map(
  ([name, call]) =>
    `${JSON.stringify(name)}: ${JSON.stringify(call, null, 2)} satisfies ${typeOf(call)},`,
);
writeFileSync(
  file("generated.ts"),
  [
    "// Written by check.mjs from the contract file of the engine. Do not edit.",
    'import type * as types from "./types.ts";',
    "",
    "export const calls = {",
    ...calls,
    "};",
    "",
  ].join("\n"),
);

const compiler = fileURLToPath(import.meta.resolve("typescript/bin/tsc"));
const { status } = spawnSync(process.execPath, [compiler, "--project", file(".")], {
  stdio: "inherit",
});
if (status !== 0) {
  console.error(
    "\nThe calls of the contract file, crates/guchopa-wasm/tests/fixtures/contract.json, do not " +
      `fit the types of the installed player. ${TEACH_THE_PLAYER}`,
  );
  process.exitCode = 1;
}
