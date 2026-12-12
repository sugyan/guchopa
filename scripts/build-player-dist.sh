#!/bin/sh
# Builds the player package and assembles what the branch player-dist holds:
# the built ES modules, their type declarations and the style sheet in dist/,
# the README of the player, the licence of the repository and a package.json
# without the scripts and the development dependencies of the workspace.
#
# Usage: scripts/build-player-dist.sh [OUTPUT_DIR]
#
# Without OUTPUT_DIR the package is assembled in a new temporary directory. A
# given directory is created if needed and must be empty. The directory is the
# only line printed on standard output; everything else goes to standard
# error. The same sources give the same files: the build writes no time stamp
# and no absolute path, and the source maps carry the sources they point to.

set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
player="$root/packages/player"

if [ "$#" -gt 1 ]; then
    echo "usage: scripts/build-player-dist.sh [OUTPUT_DIR]" >&2
    exit 2
fi

if [ "$#" -eq 1 ]; then
    mkdir -p -- "$1"
    if [ -n "$(ls -A -- "$1")" ]; then
        echo "build-player-dist: $1 is not empty" >&2
        exit 1
    fi
    out=$(CDPATH='' cd -- "$1" && pwd)
else
    out=$(mktemp -d)
fi

# A dist directory left over from an earlier build could hold files that the
# sources no longer produce, so the build starts from nothing.
rm -rf "$player/dist"
(cd "$root" && npm run build -w guchopa-player) >&2

cp -R "$player/dist" "$out/dist"
cp "$player/README.md" "$out/README.md"
cp "$root/LICENSE" "$out/LICENSE"

node - "$player/package.json" "$out/package.json" <<'EOF'
const { readFileSync, writeFileSync } = require("node:fs");
const [source, target] = process.argv.slice(2);
const manifest = JSON.parse(readFileSync(source, "utf8"));
delete manifest.scripts;
delete manifest.devDependencies;
writeFileSync(target, `${JSON.stringify(manifest, null, 2)}\n`);
EOF

# What a consumer must never receive: tests and the setup of the tests, and
# any trace of the machine that built the package.
stray=$(cd "$out" && find . -type f \( -name '*.test.*' -o -name 'test-setup.*' \) -print)
if [ -n "$stray" ]; then
    printf 'build-player-dist: test files in the package:\n%s\n' "$stray" >&2
    exit 1
fi
if grep -rlF -e "$root" -- "$out" >&2; then
    echo "build-player-dist: the files above hold the path of the repository" >&2
    exit 1
elif [ "$?" -gt 1 ]; then
    echo "build-player-dist: the search for the path of the repository failed" >&2
    exit 1
fi

# Every target of the exports map and the entry points must exist. The
# sources are not shipped, so a source map is only of use with the sources
# inside it.
node - "$out" <<'EOF'
const { existsSync, readdirSync, readFileSync } = require("node:fs");
const { join } = require("node:path");
const dir = process.argv[2];
const maps = readdirSync(join(dir, "dist"), { recursive: true })
  .filter((name) => name.endsWith(".map"))
  .filter((name) => {
    const map = JSON.parse(readFileSync(join(dir, "dist", name), "utf8"));
    const content = map.sourcesContent ?? [];
    return map.sources.length !== content.length || content.some((text) => text == null);
  });
if (maps.length > 0) {
  console.error(`build-player-dist: source maps without their sources: ${maps.join(", ")}`);
  process.exit(1);
}
const manifest = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
const targets = [manifest.main, manifest.types];
const collect = (value) => {
  if (typeof value === "string") targets.push(value);
  else for (const nested of Object.values(value)) collect(nested);
};
collect(manifest.exports);
const missing = targets.filter((target) => !existsSync(join(dir, target)));
if (missing.length > 0) {
  console.error(`build-player-dist: missing entry points: ${missing.join(", ")}`);
  process.exit(1);
}
EOF

echo "$out"
