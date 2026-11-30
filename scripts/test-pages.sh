#!/usr/bin/env bash
# Test the live pages: each web app's X_eTaL program, run by the pinned
# xetal with page 13's settings, against its golden output (reg-rs, in
# web/<slug>/golden/), then the app's own tests natively (cargo test:
# the same program run by X_eTaL's browser engine, read back as the page
# reads it). XETAL_BLESS=1 creates or rebases the golden (review the
# diff!). The wasm build itself is just pages.
#   scripts/test-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/xetal.sh" >/dev/null
"$root/scripts/xetal-libraries.sh"
fail=0
for web in "$root"/web/*/; do
  slug="$(basename "$web")"
  [ -f "$web/$slug.xtl" ] || continue
  g="$web/golden"
  mkdir -p "$g"
  cmd="../../../scripts/xt run ../$slug.xtl"
  export REG_RS_DATA_DIR="$g"
  if [ ! -f "$g/$slug.rgt" ]; then
    [ "${XETAL_BLESS:-}" = 1 ] || { echo "FAIL: web/$slug: no golden (XETAL_BLESS=1 to create)" >&2; fail=1; continue; }
    (cd "$g" && rm -f "$slug".tdb* && reg-rs create -t "$slug" -c "$cmd" >/dev/null) && echo "created: web/$slug golden"
  fi
  if [ "${XETAL_BLESS:-}" = 1 ]; then
    (cd "$g" && { reg-rs run -q -p .rgt >/dev/null 2>&1 || true; reg-rs rebase -p .rgt >/dev/null 2>&1; }) && echo "blessed: web/$slug"
  elif (cd "$g" && reg-rs run -q -p .rgt >/dev/null 2>&1); then
    echo "ok: web/$slug golden"
  else
    echo "FAIL: web/$slug: its program's output differs from golden/$slug.out" >&2; (cd "$g" && reg-rs run -vv -p .rgt) >&2 || true; fail=1
  fi
  (cd "$web" && cargo test --release --quiet 2>&1 | grep -E "^test result|FAILED|panicked" ) || { echo "FAIL: web/$slug: cargo test" >&2; fail=1; }
done
[ "$fail" = 0 ] && echo "test-pages: ok" || { echo "test-pages: FAILURES" >&2; exit 1; }
