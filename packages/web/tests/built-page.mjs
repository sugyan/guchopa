// The page in dist/ against the licenses of what it passes on.
//
//     npm run build && npm run test:build
//
// It proves that the page is published with the notices of the installed player,
// word for word, with a script that holds their address, and with the licenses of
// React and its scheduler. It reads the files of the build and opens no page, so it
// does not prove that a link leads to that address, only that the script knows it.

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

const notices = read("node_modules/puzzle-players/third-party-notices.txt");
const file = readdirSync(new URL("../dist/assets", import.meta.url)).find(
  (name) => name.endsWith(".txt") && read(`dist/assets/${name}`) === notices,
);
assert(file, "dist/assets lacks the third-party-notices.txt of the installed puzzle-players.");

// The script draws the page and with it the link to the notices. They lie beside the
// script, so their address starts as that of the script does in index.html, with the
// path that the page is served under.
const [, assets, script] = /<script [^>]*src="(.*\/)(.*?)"/.exec(read("dist/index.html"));
const address = assets + file;
assert(read(`dist/assets/${script}`).includes(address), `The script of the page lacks ${address}.`);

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
