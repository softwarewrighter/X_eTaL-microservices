#!/usr/bin/env bash
# Build the live site into pages/ (not tracked; just publish-pages makes
# it the gh-pages branch, which GitHub Pages serves under
# /X_eTaL-microservices/): every web app under web/<slug>/ is built with
# trunk into pages/<slug>/, and pages/index.html lists them.
# Adapted from X_eTaL-games' scripts/build-pages.sh (no catalog, covers
# or screenshots yet).
#   scripts/build-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
base="/X_eTaL-microservices"
"$root/scripts/xetal.sh" >/dev/null
"$root/scripts/xetal-libraries.sh"
mkdir -p "$root/pages"
touch "$root/pages/.nojekyll"
for web in "$root"/web/*/; do
  slug="$(basename "$web")"
  [ -f "$web/Cargo.toml" ] || continue
  dist="$root/target/pages-dist/$slug"
  echo "==> trunk build $slug"
  (cd "$web" && trunk build --release --public-url "$base/$slug/" --dist "$dist") 2>&1 | grep -E "error|success" || true
  [ -f "$dist/index.html" ] || { echo "build-pages: $slug did not build" >&2; exit 1; }
  rsync -a --delete "$dist/" "$root/pages/$slug/"
done
cp "$root/images/xetal-logo-blue.png" "$root/images/favicon.ico" "$root/pages/"
host="$(hostname -s)"; sha="$(git -C "$root" rev-parse --short HEAD)"; when="$(date -u +%Y%m%dT%H%M%S)"
xetal="$(cut -c1-7 "$root/XETAL_COMMIT")"
cat > "$root/pages/index.html" <<HTML
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>X_eTaL-microservices</title>
  <link rel="icon" href="favicon.ico" />
  <style>
    body { margin: 0; background: #0f1419; color: #e6e1cf; font: 15px/1.5 system-ui, sans-serif; }
    main { max-width: 760px; margin: 0 auto; padding: 32px 24px; }
    a { color: #4f9dde; }
    .card { background: #1a2129; border-radius: 10px; padding: 16px 20px; margin: 16px 0; }
    .card h2 { margin: 0 0 6px; font-size: 18px; }
    p { color: #8a9199; }
    .brand { display: flex; align-items: center; gap: 14px; }
    .brand h1 { margin: 0; }
    .logo { height: 44px; border-radius: 6px; }
    footer { color: #8a9199; font-size: 13px; margin-top: 24px; padding-top: 16px; border-top: 1px solid #34404f; }
    footer .sep { margin: 0 8px; }
  </style>
</head>
<body>
<main>
  <div class="brand"><img class="logo" src="xetal-logo-blue.png" alt="X_eTaL" /><h1>X_eTaL-microservices</h1></div>
  <p>Microservices and distributed application architecture in X_eTaL: routing, progressive deployment, resilience and tracing as X_eTaL policies, run in your browser. Source: <a href="https://github.com/softwarewrighter/X_eTaL-microservices">github.com/softwarewrighter/X_eTaL-microservices</a>.</p>
  <div class="card">
    <h2><a href="simulator/">Progressive deployment simulator</a></h2>
    <p>Canary, A/B and shadow deployment of a candidate version: the traffic split, its errors, and a canary that advances or rolls back, computed by the Rollout library.</p>
  </div>
  <footer>
    <span>Copyright (c) 2026 Michael A Wright</span><span class="sep">&middot;</span>
    <span>MIT License</span><span class="sep">&middot;</span>
    <a href="https://github.com/softwarewrighter/X_eTaL-microservices" target="_blank">Repository</a><span class="sep">&middot;</span>
    <span>X_eTaL $xetal</span><span class="sep">&middot;</span>
    <span>build (host $host, sha $sha, $when)</span>
  </footer>
</main>
</body>
</html>
HTML
echo "pages/ built; just serve-pages shows it, just publish-pages puts it on the gh-pages branch."
