#!/usr/bin/env bash
# Builds the engine's npm package, `@hbkse/mtg-engine` (what clients
# install): the wasm bindings (`wasm/`, wasm-pack `--target web --release`),
# `rev.json` (the engine commit) and the JSON
# schema (`schema/`). The publish workflow (.github/workflows/publish.yml)
# runs it and publishes the directory; locally it builds the same package
# to look at (`npm pack` in it makes the tarball).
#
# Usage: scripts/ci/npm-package.sh <version> <out-dir> [commit]
#   <version>: the package version (the workflow's `0.2.<run number>`)
#   <out-dir>: where the package goes (emptied first)
#   [commit]: the engine commit it is built from (default: HEAD; the
#   checkout must be at it)
#
# The package contract (clients build against it; keep it):
# - name `@hbkse/mtg-engine`, registry https://npm.pkg.github.com;
# - at the root: mtg_engine.js, mtg_engine_bg.wasm, mtg_engine.d.ts,
#   mtg_engine_bg.wasm.d.ts (wasm-pack's output, `--out-name mtg_engine`),
#   the engine without the cards, for a client that loads those a game needs
#   (`load_cards`): no_cards.wasm, which the same mtg_engine.js runs, and
#   every_card.txt (the card file with every card);
#   rev.json (`{ "rev": "<full commit sha>" }`), schema/engine.schema.json
#   and schema/engine.d.ts, and coverage.html (the card coverage page,
#   `cargo run --example coverage -- --html`);
# - `"type": "module"`, `main`/`module` mtg_engine.js, `types`
#   mtg_engine.d.ts, `exports` for `.`, each of those files,
#   `./rev.json`, `./schema/*` and `./coverage.html`;
# - version `0.2.<n>`, increasing; the description ends with `engine commit
#   <full sha>: <its subject>` (a client's update can name both).
set -euo pipefail

version=${1:?usage: npm-package.sh <version> <out-dir> [commit]}
out=${2:?usage: npm-package.sh <version> <out-dir> [commit]}
root=$(cd "$(dirname "$0")/../.." && pwd)
commit=${3:-$(git -C "$root" rev-parse HEAD)}
[[ $commit =~ ^[0-9a-f]{40}$ ]] || { echo "error: commit must be a full sha: $commit" >&2; exit 1; }
head=$(git -C "$root" rev-parse HEAD)
[[ $head == "$commit" ]] || { echo "error: the checkout is at $head, not $commit" >&2; exit 1; }

mkdir -p "$out"
out=$(cd "$out" && pwd)
find "$out" -mindepth 1 -delete

# The wasm is public, and its panics name source files: `--remap-path-prefix`
# keeps this machine's directories out of it (the last prefix that matches wins).
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=home --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$root=engine"
wasm-pack build "$root/wasm" --target web --release --out-dir "$out" --out-name mtg_engine
# Again without the cards.
bare=$(mktemp -d)
trap 'rm -rf "$bare"' EXIT
wasm-pack build "$root/wasm" --target web --release --out-dir "$bare" --out-name mtg_engine \
  -- --no-default-features
unset RUSTFLAGS
cmp "$out/mtg_engine.js" "$bare/mtg_engine.js" || { echo "error: the two builds need different JavaScript" >&2; exit 1; }
mv "$bare/mtg_engine_bg.wasm" "$out/no_cards.wasm"

# wasm-pack's package.json, README and .gitignore make way for ours.
rm -f "$out/package.json" "$out/README.md" "$out/.gitignore" "$out/LICENSE"*
for f in mtg_engine.js mtg_engine_bg.wasm mtg_engine.d.ts mtg_engine_bg.wasm.d.ts; do
  [[ -f "$out/$f" ]] || { echo "error: wasm-pack wrote no $f" >&2; exit 1; }
done
if grep -aqF -e "$HOME/" -e "$root/" "$out/mtg_engine_bg.wasm" "$out/no_cards.wasm"; then
  echo "error: the wasm names this machine's directories ($HOME or $root)" >&2; exit 1
fi

# The cards the second build lacks, from the first; it must take them.
echo '{ "type": "module" }' > "$out/package.json"
node "$root/scripts/ci/card-files.mjs" "$out"

printf '{ "rev": "%s" }\n' "$commit" > "$out/rev.json"
mkdir -p "$out/schema"
cp "$root/schema/engine.schema.json" "$root/schema/engine.d.ts" "$out/schema/"

# The card coverage page (the coverage example's --html, against the set
# index data/index.json), for clients to serve: they have no Rust to build
# it with.
(cd "$root" && cargo run --quiet --example coverage -- --html "$out/coverage.html")
[[ -s "$out/coverage.html" ]] || { echo "error: the coverage example wrote no page" >&2; exit 1; }

# The commit's subject goes in the description too: a client's update can
# be named after it.
subject=$(git -C "$root" log -1 --format=%s "$commit")
# A pull request's merge commit says only "Merge pull request #<n> from
# <branch>": its body's first line, the pull request's title, says more.
if [[ $subject =~ ^Merge\ pull\ request\ \#([0-9]+)\  ]]; then
  pr=${BASH_REMATCH[1]}
  title=$(git -C "$root" log -1 --format=%b "$commit" | sed -n '/[^[:space:]]/{p;q;}')
  [[ -z $title ]] || subject="$title (#$pr)"
fi
# Without markers such as "[skip ci]": a client's commit may repeat the
# subject, and there they would skip its checks.
subject=$(sed -E 's/ *\[(skip [a-z]+|[a-z]+ skip|no ci)\]//Ig' <<<"$subject")
VERSION=$version COMMIT=$commit SUBJECT=$subject OUT=$out node --input-type=module -e '
import { readdirSync, writeFileSync } from "node:fs";
const { VERSION, COMMIT, SUBJECT, OUT } = process.env;
const files = readdirSync(OUT).filter((f) => f !== "package.json");
const pkg = {
  name: "@hbkse/mtg-engine",
  version: VERSION,
  description: `mtg-engine as WebAssembly (every card embedded), engine commit ${COMMIT}: ${SUBJECT}`,
  license: "MIT",
  repository: {
    type: "git",
    url: "git+https://github.com/hbkse/mtg-engine.git",
    directory: "wasm",
  },
  type: "module",
  main: "mtg_engine.js",
  module: "mtg_engine.js",
  types: "mtg_engine.d.ts",
  exports: {
    ".": { types: "./mtg_engine.d.ts", default: "./mtg_engine.js" },
    "./mtg_engine_bg.wasm": "./mtg_engine_bg.wasm",
    "./no_cards.wasm": "./no_cards.wasm",
    "./every_card.txt": "./every_card.txt",
    "./rev.json": "./rev.json",
    "./schema/*": "./schema/*",
    "./coverage.html": "./coverage.html",
    "./package.json": "./package.json",
  },
  files,
  // As wasm-pack writes it: inline JS (`snippets/`) has side effects.
  sideEffects: ["./snippets/*"],
  publishConfig: { registry: "https://npm.pkg.github.com" },
};
writeFileSync(`${OUT}/package.json`, JSON.stringify(pkg, null, 2) + "\n");
'
echo "package @hbkse/mtg-engine@$version (engine $commit) in $out" >&2
ls -la "$out" >&2
