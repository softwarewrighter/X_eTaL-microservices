#!/usr/bin/env bash
# Test the repository's own demos (every demos/<Name>/, or the named
# ones) with reg-rs: each demo's tests/ is its reg-rs data directory
# (REG_RS_DATA_DIR) and holds NAME.rgt for each demos/<Name>/NAME.xtl
# (scripts/xt run ../NAME.xtl), so its whole output is the baseline.
# tests/expect.txt, when present, lists lines (fixed strings, one per
# line) the output must contain: what the demo is meant to show, so a
# rebless cannot quietly lose it. XETAL_BLESS=1 creates missing
# baselines and rebases the rest (review the diff!).
#   scripts/test-demos.sh [Name...]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v reg-rs >/dev/null || { echo "test-demos: reg-rs not found on PATH" >&2; exit 127; }
"$root/scripts/xetal.sh" >/dev/null
bless="${XETAL_BLESS:-}"
if [ $# -gt 0 ]; then names=("$@"); else
  names=(); for d in "$root"/demos/*/; do [ -d "$d" ] && names+=("$(basename "$d")"); done
fi
fail=0; n=0
for name in ${names[@]+"${names[@]}"}; do
  d="$root/demos/$name"
  [ -d "$d" ] || { echo "test-demos: no demo demos/$name" >&2; exit 1; }
  [ -f "$d/README.md" ] || { echo "FAIL: $name: no README.md"; fail=1; }
  n=$((n + 1))
  export REG_RS_DATA_DIR="$d/tests"
  mkdir -p "$d/tests"; cd "$d/tests"
  for p in "$d"/*.xtl; do
    [ -e "$p" ] || continue
    t="$(basename "$p" .xtl)"; cmd="../../../scripts/xt run ../$t.xtl"
    if [ ! -f "$t.rgt" ]; then
      if [ "$bless" = 1 ]; then rm -f "$t".tdb*; reg-rs create -t "$t" -c "$cmd" >/dev/null; echo "created: $name/$t"
      else echo "FAIL: $name/$t: no baseline $t.rgt (XETAL_BLESS=1 to create)"; fail=1; fi
    elif ! grep -qF "command = \"$cmd\"" "$t.rgt"; then
      echo "FAIL: $name/$t: $t.rgt does not run '$cmd'"; fail=1
    fi
  done
  for r in *.rgt; do
    [ -e "$r" ] || continue
    [ -f "../${r%.rgt}.xtl" ] || { echo "FAIL: $name/${r%.rgt}: $r has no program (remove it)"; fail=1; }
  done
  if [ "$bless" = 1 ]; then
    reg-rs run -q -p .rgt >/dev/null 2>&1 || true
    reg-rs rebase -p .rgt >/dev/null 2>&1
    echo "blessed: $name"
  elif reg-rs run -q -p .rgt >/dev/null 2>&1; then
    echo "ok: $name ($(ls *.rgt | wc -l | tr -d ' ') baselines)"
  else
    echo "FAIL: $name"; reg-rs run -vv -p .rgt || true; fail=1
  fi
  if [ -f expect.txt ]; then
    while IFS= read -r line; do
      [ -n "$line" ] || continue
      cat ./*.out | grep -qF -- "$line" || { echo "FAIL: $name: the output lacks: $line"; fail=1; }
    done < expect.txt
  fi
  cd "$root"
done
echo "test-demos: $n demo$([ $n = 1 ] || echo s)$([ $fail = 0 ] && echo ', all passed' || echo ', FAILURES')"
exit $fail
