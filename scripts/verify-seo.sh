#!/usr/bin/env bash
set -euo pipefail

# Self-testing SEO & GitHub Pages verifier (anti-vacuity + --self-test).

require_pattern() {
  local file="$1"
  local pat="$2"
  local msg="$3"
  if ! grep -Eq -- "$pat" "$file"; then
    echo "FAIL: $msg" >&2
    return 1
  fi
}

check_site() {
  local dir="$1"
  local cargo_toml="${2:-Cargo.toml}"
  local fail=0

  if [ ! -d "$dir" ]; then
    echo "FAIL: site directory missing: $dir" >&2
    return 1
  fi
  local html="$dir/index.html"
  if [ ! -s "$html" ]; then
    echo "FAIL: anti-vacuity — missing or empty $html" >&2
    return 1
  fi

  require_pattern "$html" '<html lang="en">' 'missing html lang=en' || fail=1
  require_pattern "$html" '<title>' 'missing title' || fail=1
  require_pattern "$html" '<meta name="description"' 'missing meta description' || fail=1
  require_pattern "$html" '<link rel="canonical" href="https://' 'missing canonical link' || fail=1
  require_pattern "$html" 'property="og:url" content="https://' 'missing og:url' || fail=1
  require_pattern "$html" 'property="og:image" content="https://.*\.png"' 'og:image must be absolute https PNG' || fail=1
  require_pattern "$html" 'name="twitter:card" content="summary_large_image"' 'missing twitter:card' || fail=1
  require_pattern "$html" 'application/ld\+json' 'missing JSON-LD' || fail=1
  require_pattern "$html" '"SoftwareSourceCode"' 'JSON-LD missing SoftwareSourceCode' || fail=1
  require_pattern "$html" '"LearningResource"' 'JSON-LD missing LearningResource' || fail=1
  require_pattern "$html" 'aria-hidden="true"' 'inline SVG missing aria-hidden' || fail=1
  require_pattern "$html" '<noscript>' 'missing noscript crawler fallback' || fail=1

  if [ ! -s "$dir/og-image.png" ]; then
    echo "FAIL: missing or empty $dir/og-image.png" >&2
    fail=1
  fi
  if [ ! -s "$dir/robots.txt" ] || ! grep -q '^Sitemap: https://' "$dir/robots.txt"; then
    echo "FAIL: missing robots.txt or Sitemap directive" >&2
    fail=1
  fi
  if [ ! -s "$dir/sitemap.xml" ] || ! grep -q '<loc>https://' "$dir/sitemap.xml"; then
    echo "FAIL: missing sitemap.xml or loc" >&2
    fail=1
  fi
  if [ ! -e "$dir/.nojekyll" ]; then
    echo "FAIL: missing .nojekyll in $dir" >&2
    fail=1
  fi

  if [ -f "$cargo_toml" ]; then
    local ver
    ver="$(awk -F'"' '/^version[[:space:]]*=/ { print $2; exit }' "$cargo_toml")"
    if [ -n "$ver" ] && ! grep -Eq "\"version\":[[:space:]]*\"$ver\"" "$html"; then
      echo "FAIL: JSON-LD version does not match Cargo.toml ($ver)" >&2
      fail=1
    fi
  fi

  local wasm="$dir/pkg/workflow_sim_wasm_bg.wasm"
  if [ -f "$wasm" ]; then
    local gz_bytes
    gz_bytes="$(gzip -c "$wasm" | wc -c)"
    if [ "$gz_bytes" -gt 307200 ]; then
      echo "FAIL: gzipped WASM exceeds 300 KiB budget (${gz_bytes} B)" >&2
      fail=1
    fi
  fi

  if [ "$fail" -ne 0 ]; then
    return 1
  fi
  echo "PASS: SEO & Pages metadata verified in $dir"
}

TD=""
cleanup_td() {
  if [ -n "${TD:-}" ] && [ -d "$TD" ]; then
    rm -rf "${TD:?}"
  fi
}

self_test() {
  TD="$(mktemp -d)"
  trap cleanup_td EXIT

  mkdir -p "$TD/empty"
  if check_site "$TD/empty" "$TD/none" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: empty dir not rejected" >&2
    return 1
  fi

  mkdir -p "$TD/good"
  cat <<'EOF' > "$TD/good/index.html"
<html lang="en"><head>
<title>Test Site</title>
<meta name="description" content="Test description for SEO gate verification.">
<link rel="canonical" href="https://example.com/" />
<meta property="og:url" content="https://example.com/" />
<meta property="og:image" content="https://example.com/og-image.png" />
<meta name="twitter:card" content="summary_large_image" />
<script type="application/ld+json">{"@graph":[{"@type":"SoftwareSourceCode","version":"1.0.0"},{"@type":"LearningResource"}]}</script>
</head><body><svg aria-hidden="true"></svg><noscript>Fallback</noscript></body></html>
EOF
  printf 'PNGDATA' > "$TD/good/og-image.png"
  printf 'User-agent: *\nSitemap: https://example.com/sitemap.xml\n' > "$TD/good/robots.txt"
  printf '<urlset><url><loc>https://example.com/</loc></url></urlset>\n' > "$TD/good/sitemap.xml"
  : > "$TD/good/.nojekyll"
  printf 'version = "1.0.0"\n' > "$TD/Cargo.toml"

  if ! check_site "$TD/good" "$TD/Cargo.toml" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: clean fixture did not pass" >&2
    return 1
  fi

  cp -r "$TD/good" "$TD/bad_svg"
  sed -i 's/og-image.png/og-image.svg/g' "$TD/bad_svg/index.html"
  if check_site "$TD/bad_svg" "$TD/Cargo.toml" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: SVG og:image was not rejected" >&2
    return 1
  fi

  printf 'version = "9.9.9"\n' > "$TD/bad.Cargo.toml"
  if check_site "$TD/good" "$TD/bad.Cargo.toml" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: Cargo.toml version mismatch was not rejected" >&2
    return 1
  fi

  cleanup_td
  trap - EXIT
  echo "SELF-TEST PASS (4/4 SEO mutation guards verified)"
}

if [ "${1:-}" = "--self-test" ]; then
  self_test
  exit 0
fi

SITE_DIR="${1:-site}"
self_test
check_site "$SITE_DIR" "Cargo.toml"
