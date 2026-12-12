#!/bin/sh
# Builds the player package and assembles what the branch player-dist holds:
# the built ES modules, their type declarations and the style sheet in dist/,
# the README of the player in the form that suits the package, the licence of
# the repository and a package.json without the scripts and the development
# dependencies of the workspace.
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

cp "$root/LICENSE" "$out/LICENSE"

# The files of dist without the source maps and without the comment at the
# end of a module that names its map, the package.json without the parts
# that only the workspace uses, and the README.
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

// The README is written for its place in the repository. A link that leaves
// the directory of the player leads nowhere from the package, so outside the
// code blocks such a link becomes its own text, and a note under the title
// says which parts of the text describe the repository.
const readme = readFileSync(join(player, "README.md"), "utf8");
const title = /^# .*\n\n/.exec(readme);
if (title === null) {
  console.error("build-player-dist: the README does not start with a title");
  process.exit(1);
}
const note = [
  "> This is the built package, as the branch `player-dist` of the guchopa repository holds it. It is",
  "> assembled from `packages/player` of that repository. Where this text speaks of the workspace, of",
  '> scripts or of the sources, as at the start of "Installing" and under "Development", it describes',
  "> the repository and not this package.",
].join("\n");
const body = readme
  .slice(title[0].length)
  .split(/^(```[\s\S]*?^```)$/m)
  .map((part, index) =>
    index % 2 === 1 ? part : part.replace(/!?\[([^\]]*)\]\(\.\.\/[^)\s]*\)/g, "$1"),
  )
  .join("");
writeFileSync(join(out, "README.md"), `${title[0]}${note}\n\n${body}`);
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
# repository. The README of the package, too, leads to nothing that the
# package does not hold.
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

// A link of the README is an address with a scheme, a heading of the README
// itself or a file of the package. The code blocks hold no links.
const readme = readFileSync(join(dir, "README.md"), "utf8").replace(/^```[\s\S]*?^```$/gm, "");
const links = [
  ...readme.matchAll(/\]\(\s*<?([^)\s>]+)/g),
  ...readme.matchAll(/^ {0,3}\[[^\]]+\]:\s*<?([^\s>]+)/gm),
  ...readme.matchAll(/\b(?:href|src)\s*=\s*["']([^"']+)/g),
];
for (const [, link] of links) {
  if (/^([a-z][a-z0-9+.-]*:|#)/i.test(link)) continue;
  const file = resolve(dir, link.replace(/[?#].*$/, ""));
  if (relative(dir, file).startsWith("..") || !existsSync(file)) {
    errors.push(`the README links to ${link}, which is not in the package`);
  }
}

if (errors.length > 0) {
  for (const error of errors) console.error(`build-player-dist: ${error}`);
  process.exit(1);
}
EOF

echo "$out"
