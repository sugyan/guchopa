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

# The package holds what its entry points reach and nothing else: every
# target of the exports map exists, every import leads to a file of the
# package or to a dependency that the package declares, and no file is left
# that nothing leads to. The sources are not shipped, so a source map is only
# of use with the sources inside it. The imports are read with the parser of
# TypeScript, which Node finds from the root of the repository.
(cd "$root" && node - "$out") <<'EOF'
const { existsSync, readdirSync, readFileSync } = require("node:fs");
const { dirname, join, relative, resolve } = require("node:path");
const ts = require("typescript");

const dir = process.argv[2];
const manifest = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
const provided = Object.keys({ ...manifest.dependencies, ...manifest.peerDependencies });
const errors = [];
const name = (file) => relative(dir, file);

// Follows the imports from one entry point and records the files they lead
// to. A declaration names the module it describes, so "./x.js" stands for
// "./x.d.ts" there.
const reached = new Set();
function follow(entry, declarations) {
  const queue = [entry];
  for (let file = queue.pop(); file !== undefined; file = queue.pop()) {
    if (reached.has(file)) continue;
    reached.add(file);
    for (const { fileName } of ts.preProcessFile(readFileSync(file, "utf8")).importedFiles) {
      if (!fileName.startsWith(".")) {
        const declared = provided.some(
          (dependency) => fileName === dependency || fileName.startsWith(`${dependency}/`),
        );
        if (!declared) errors.push(`${name(file)} imports ${fileName}, which is not a dependency`);
        continue;
      }
      const module = resolve(dirname(file), fileName);
      const target = declarations ? module.replace(/\.js$/, ".d.ts") : module;
      if (existsSync(target)) queue.push(target);
      else errors.push(`${name(file)} imports ${fileName}, which is not in the package`);
    }
  }
}
function enter(target, declarations) {
  const file = join(dir, target);
  if (!existsSync(file)) errors.push(`the entry point ${target} is missing`);
  else if (/\.js$|\.d\.ts$/.test(target)) follow(file, declarations);
  else reached.add(file);
}
function collect(value, condition) {
  if (typeof value === "string") enter(value, condition === "types");
  else for (const [key, nested] of Object.entries(value)) collect(nested, key);
}
collect(manifest.exports);
enter(manifest.main, false);
enter(manifest.types, true);

// A module comes with its source map and with its declaration, which may
// lead to further declarations.
for (const file of [...reached].filter((path) => path.endsWith(".js"))) {
  const declaration = file.replace(/\.js$/, ".d.ts");
  if (existsSync(declaration)) follow(declaration, true);
  if (existsSync(`${file}.map`)) reached.add(`${file}.map`);
}
for (const entry of readdirSync(join(dir, "dist"), { recursive: true, withFileTypes: true })) {
  if (!entry.isFile()) continue;
  const file = join(entry.parentPath, entry.name);
  if (!reached.has(file)) errors.push(`no entry point leads to ${name(file)}`);
  if (!file.endsWith(".map")) continue;
  const { sources = [], sourcesContent = [] } = JSON.parse(readFileSync(file, "utf8"));
  const complete = sourcesContent.every((text) => typeof text === "string");
  if (sources.length !== sourcesContent.length || !complete) {
    errors.push(`the source map ${name(file)} lacks its sources`);
  }
}

if (errors.length > 0) {
  for (const error of errors) console.error(`build-player-dist: ${error}`);
  process.exit(1);
}
EOF

echo "$out"
