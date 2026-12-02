#!/usr/bin/env bash
# Adapted from X_eTaL-games' scripts/publish-pages.sh.
# Publish the site: pages/, built here from HEAD first
# (scripts/build-pages.sh, so it never sends an older build), becomes
# the only commit of the gh-pages branch, which GitHub Pages serves. The branch is replaced on every publish (no history),
# so built files never accumulate in git; main never tracks pages/.
# Refuses when the work tree has uncommitted changes, so a published
# site always matches a commit of main.
#   scripts/publish-pages.sh
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
git diff --quiet HEAD -- || { echo "publish: commit your changes first (the site must match a commit)" >&2; exit 1; }
"$root/scripts/build-pages.sh"
[ -f pages/index.html ] || { echo "publish: the build made no pages/index.html" >&2; exit 1; }
head="$(git rev-parse --short HEAD)"
xetal="$(cut -c1-7 XETAL_COMMIT)"
index="$(mktemp)"; rm -f "$index"
trap 'rm -f "$index"' EXIT
export GIT_INDEX_FILE="$index"
git --work-tree=pages add -A -f .
tree="$(git write-tree)"
unset GIT_INDEX_FILE
commit="$(git commit-tree "$tree" -m "pages: built from main $head with X_eTaL $xetal")"
git push --quiet --force origin "$commit:refs/heads/gh-pages"
echo "published pages/ (main $head, X_eTaL $xetal) to gh-pages: https://softwarewrighter.github.io/X_eTaL-microservices/"
