// The page in dist/ against the license of the hands that the player draws. It
// has to pass on the notices of the installed player, word for word, and to link
// to them.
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

console.log(`The page passes on the notices of the player as ${address}`);
