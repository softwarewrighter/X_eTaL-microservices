#!/usr/bin/env bash
# Serve the built pages/ locally as GitHub Pages will, under
# /X_eTaL-microservices/: http://127.0.0.1:PORT/X_eTaL-microservices/
# (default 8491, this repository's port). Python through uv (scripts/py).
# Adapted from X_eTaL-games' scripts/serve-pages.sh.
#   scripts/serve-pages.sh [PORT]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
port="${1:-8491}"
site="$root/target/serve-pages"
[ -f "$root/pages/index.html" ] || { echo "serve-pages: no pages/ (just pages first)" >&2; exit 1; }
mkdir -p "$site"
ln -sfn "$root/pages" "$site/X_eTaL-microservices"
echo "serving http://127.0.0.1:$port/X_eTaL-microservices/ (Ctrl-C stops)"
exec "$root/scripts/py" -m http.server "$port" --bind 127.0.0.1 --directory "$site"
