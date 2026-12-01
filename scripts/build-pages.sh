#!/usr/bin/env bash
# Build the live demo into pages/ (not tracked). just publish-pages makes
# it the gh-pages branch, which GitHub Pages serves at
# https://softwarewrighter.github.io/X_eTaL-microservices/. The site
# (site/, a Yew app in WebAssembly) embeds every library here, the
# simulator's program, and the X_eTaL-FBP and X_eTaL-libraries sources
# they may import, at build time. Needs trunk and the
# wasm32-unknown-unknown target.
# Adapted from X_eTaL-FBP's scripts/build-pages.sh.
#   scripts/build-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
base="/X_eTaL-microservices/"
dist="$root/target/pages-dist"
"$root/scripts/xetal.sh" >/dev/null 2>&1 || { "$root/scripts/xetal.sh"; exit 1; }
"$root/scripts/xetal-libraries.sh"
"$root/scripts/xetal-fbp.sh"
command -v trunk >/dev/null || { echo "build-pages: trunk not found (cargo install trunk)" >&2; exit 127; }
(cd "$root/site" && trunk build --release --public-url "$base" --dist "$dist") 2>&1 | grep -E "error|success" || true
[ -f "$dist/index.html" ] || { echo "build-pages: the site did not build" >&2; exit 1; }
mkdir -p "$root/pages"
rsync -a --delete --exclude .nojekyll "$dist/" "$root/pages/"
touch "$root/pages/.nojekyll"
# The simulator was first published at simulator/: keep that address.
mkdir -p "$root/pages/simulator"
printf '%s\n' '<!doctype html><meta charset="utf-8"><title>Progressive deployment simulator</title>' \
  '<meta http-equiv="refresh" content="0; url=../#simulator"><a href="../#simulator">The simulator moved into the live demo.</a>' \
  > "$root/pages/simulator/index.html"
echo "pages/ built; just serve-pages to preview, just publish-pages to publish it."
