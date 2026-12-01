#!/usr/bin/env bash
# Test the live demo: the simulator's X_eTaL program, run by the pinned
# xetal with page 13's settings, against its golden output (reg-rs, in
# site/golden/), then the site's own tests natively (cargo test: every
# demo through the browser's engine as recorded, the pinned types, the
# simulator read back as the page reads it, the cross-reference).
# XETAL_BLESS=1 creates or rebases the golden (review the diff!). The
# wasm build itself is just pages.
#   scripts/test-site.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/scripts/xetal.sh" >/dev/null
"$root/scripts/xetal-libraries.sh"
"$root/scripts/xetal-fbp.sh"
g="$root/site/golden"
cmd="../../scripts/xt run ../simulator.xtl"
export REG_RS_DATA_DIR="$g"
mkdir -p "$g"
fail=0
if [ ! -f "$g/simulator.rgt" ]; then
  [ "${XETAL_BLESS:-}" = 1 ] || { echo "FAIL: site: no golden (XETAL_BLESS=1 to create)" >&2; exit 1; }
  (cd "$g" && rm -f simulator.tdb* && reg-rs create -t simulator -c "$cmd" >/dev/null) && echo "created: site golden"
elif ! grep -qF "command = \"$cmd\"" "$g/simulator.rgt"; then
  echo "FAIL: site: golden/simulator.rgt does not run '$cmd'" >&2; fail=1
fi
if [ "${XETAL_BLESS:-}" = 1 ]; then
  (cd "$g" && { reg-rs run -q -p .rgt >/dev/null 2>&1 || true; reg-rs rebase -p .rgt >/dev/null 2>&1; }) && echo "blessed: site golden"
elif (cd "$g" && reg-rs run -q -p .rgt >/dev/null 2>&1); then
  echo "ok: site golden (the simulator's program)"
else
  echo "FAIL: site: the simulator's output differs from golden/simulator.out" >&2; (cd "$g" && reg-rs run -vv -p .rgt) >&2 || true; fail=1
fi
if out="$(cd "$root/site" && cargo test --release --quiet 2>&1)"; then
  grep -E "^test result: ok. [1-9]" <<<"$out"
else
  grep -E "FAILED|panicked|^error" <<<"$out" >&2; echo "FAIL: site: cargo test" >&2; fail=1
fi
[ "$fail" = 0 ] && echo "test-site: ok" || { echo "test-site: FAILURES" >&2; exit 1; }
