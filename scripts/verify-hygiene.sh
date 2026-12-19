#!/usr/bin/env bash
set -euo pipefail

# Generic public-repo hygiene verifier (zero internal names; anti-vacuity + --self-test).
# Checks that no absolute local host paths or private keys leak into public artifacts.

PATH_RE='(/home/[a-zA-Z0-9._-]+/|/Users/[a-zA-Z0-9._-]+/|/mnt/[a-zA-Z0-9._-]+/)'
TEXT_RE='(/home/[a-zA-Z0-9._-]+/|/Users/[a-zA-Z0-9._-]+/|/mnt/[a-zA-Z0-9._-]+/|BEGIN (RSA |OPENSSH )?PRIVATE KEY)'

check_dir() {
  local target="$1"
  if [ ! -d "$target" ]; then
    echo "FAIL: target directory does not exist: $target" >&2
    return 1
  fi
  local count=0
  local fail=0
  while IFS= read -r -d '' f; do
    count=$((count + 1))
    case "$f" in
      *.wasm)
        if strings "$f" | grep -Eq -- "$PATH_RE"; then
          echo "FAIL: local host path found inside wasm binary: $f" >&2
          fail=1
        fi
        ;;
      *.png|*.jpg|*.webp|*.ico)
        ;;
      *)
        if grep -Eq -- "$TEXT_RE" "$f"; then
          echo "FAIL: forbidden local path or key pattern in $f" >&2
          fail=1
        fi
        ;;
    esac
  done < <(find "$target" -type f -print0)

  if [ "$count" -eq 0 ]; then
    echo "FAIL: anti-vacuity — zero files found in $target" >&2
    return 1
  fi
  if [ "$fail" -ne 0 ]; then
    return 1
  fi
  echo "PASS: hygiene verified ($count files in $target)"
}

self_test() {
  local td
  td="$(mktemp -d)"
  trap 'rm -rf "${td:?}"' EXIT

  mkdir -p "$td/empty"
  if check_dir "$td/empty" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: empty dir was not rejected" >&2
    return 1
  fi

  mkdir -p "$td/bad_path"
  printf 'path=/%s/%s/secret\n' "home" "alice" > "$td/bad_path/leak.txt"
  if check_dir "$td/bad_path" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: local host path leak was not rejected" >&2
    return 1
  fi

  mkdir -p "$td/clean"
  printf '<h1>Clean Public Artifact</h1>\n' > "$td/clean/index.html"
  if ! check_dir "$td/clean" >/dev/null 2>&1; then
    echo "SELF-TEST FAIL: clean fixture failed" >&2
    return 1
  fi
  rm -rf "${td:?}"
  trap - EXIT
  echo "SELF-TEST PASS (3/3 hygiene mutation guards verified)"
}

if [ "${1:-}" = "--self-test" ]; then
  self_test
  exit 0
fi

TARGET="${1:-site}"
self_test
check_dir "$TARGET"
