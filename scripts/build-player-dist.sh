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
# and no absolute path.
#
# The source maps of the build stay behind. They point to the sources, which
# the package does not hold: a tool that follows them, such as Node with
# --enable-source-maps, names files that the consumer does not have, and the
# bundler that the README names does not read them. The modules are not
# minified, so they can be read and debugged as they are.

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

cp "$player/README.md" "$out/README.md"
cp "$root/LICENSE" "$out/LICENSE"

# The files of dist without the source maps and without the comment at the
# end of a module that names its map, and the package.json without the parts
# that only the workspace uses.
node - "$player" "$out" <<'EOF'
const { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } = require("node:fs");
const { dirname, join, relative } = require("node:path");
const [player, out] = process.argv.slice(2);

for (const entry of readdirSync(join(player, "dist"), { recursive: true, withFileTypes: true })) {
  if (!entry.isFile() || entry.name.endsWith(".map")) continue;
  const source = join(entry.parentPath, entry.name);
  const target = join(out, relative(player, source));
  mkdirSync(dirname(target), { recursive: true });
  if (entry.name.endsWith(".js")) {
    const code = readFileSync(source, "utf8");
    writeFileSync(target, code.replace(/\n*\/\/# sourceMappingURL=\S+\s*$/, "\n"));
  } else {
    copyFileSync(source, target);
  }
}

const manifest = JSON.parse(readFileSync(join(player, "package.json"), "utf8"));
delete manifest.scripts;
delete manifest.devDependencies;
writeFileSync(join(out, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);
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
# that nothing leads to, which also holds for a source map. The imports are
# read with the parser of TypeScript, which Node finds from the root of the
# repository.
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
      const imported = resolve(dirname(file), fileName);
      const target = declarations ? imported.replace(/\.js$/, ".d.ts") : imported;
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

// A module comes with its declaration, which may lead to further
// declarations.
for (const file of [...reached].filter((path) => path.endsWith(".js"))) {
  const declaration = file.replace(/\.js$/, ".d.ts");
  if (existsSync(declaration)) follow(declaration, true);
}
for (const entry of readdirSync(join(dir, "dist"), { recursive: true, withFileTypes: true })) {
  if (!entry.isFile()) continue;
  const file = join(entry.parentPath, entry.name);
  if (!reached.has(file)) errors.push(`no entry point leads to ${name(file)}`);
  if (readFileSync(file, "utf8").includes("sourceMappingURL=")) {
    errors.push(`${name(file)} names a source map, which the package does not hold`);
  }
}

if (errors.length > 0) {
  for (const error of errors) console.error(`build-player-dist: ${error}`);
  process.exit(1);
}
EOF

echo "$out"
