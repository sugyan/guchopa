// The page in dist/ against the licenses of what it passes on. Those are the
// license of the hands that the player draws, whose notices the page has to pass
// on word for word and to link to, and that of React, whose text has to be in the
// file that the build writes about the packages in the script.
//
//     npm run build && npm run test:build

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

const notices = read("node_modules/puzzle-players/third-party-notices.txt");
const file = readdirSync(new URL("../dist/assets", import.meta.url)).find(
  (name) => name.endsWith(".txt") && read(`dist/assets/${name}`) === notices,
);
assert(file, "dist/assets lacks the third-party-notices.txt of the installed puzzle-players.");

// The script of the page draws the link. The file lies beside it, so its address
// starts as that of the script does in index.html, with the path that the page is
// served under.
const [, assets, script] = /<script [^>]*src="(.*\/)(.*?)"/.exec(read("dist/index.html"));
const address = assets + file;
assert(read(`dist/assets/${script}`).includes(address), `The page does not link to ${address}.`);

const licenses = read("dist/licenses.txt").split(/^## /m);
for (const name of ["react", "react-dom", "scheduler"]) {
  const text = read(`node_modules/${name}/LICENSE`).trim();
  assert(
    licenses.some((part) => part.startsWith(`${name} - `) && part.includes(text)),
    `dist/licenses.txt lacks the license of ${name}.`,
  );
}

console.log(`The page passes on the notices of the player as ${address}`);
console.log("and the licenses of React and the other packages in its script as licenses.txt");
