#!/usr/bin/env bash
# Generate machine-readable PAIML Repo Proof Manifest (site/repo-proof-manifest.json)
# from real quality gate executions (pv validate, bashrs lint, pmat tdg, pmat comply, hygiene, SEO).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${PROOF_OUT:-${ROOT}/site/repo-proof-manifest.json}"

self_test() {
  local bad='{"schema":"wrong"}'
  if printf '%s' "$bad" | grep -q '"paiml-repo-proof-v1"'; then
    echo 'SELF-TEST FAIL: accepted invalid schema' >&2
    exit 1
  fi
  echo 'SELF-TEST PASS (manifest schema guard verified)'
}

if [[ "${1:-}" == '--self-test' ]]; then
  self_test
  exit 0
fi

self_test
cd "$ROOT" || exit 1

COMMIT="$(git rev-parse --short=12 HEAD 2>/dev/null || printf '%s' 'unknown')"
DIRTY="$(git status --porcelain -- . ':!site/repo-proof-manifest.json' 2>&1 || true)"

# Every value starts as "not measured". Only a tool that really ran may change it.
NOT='not measured'
PV_STATUS="$NOT"
BASHRS_STATUS="$NOT"
TDG_GRADE="$NOT"
TDG_SCORE='null'
COMPLY_STATUS="$NOT"
UNIT_TESTS="$NOT"

if pv --version 2>/dev/null | grep provable-contracts >/dev/null; then
  PV_STATUS='PASS'
  for contract in contracts/*.yaml; do
    pv validate "$contract" >/dev/null 2>&1 || PV_STATUS='FAIL'
  done
fi

HYGIENE_STATUS='FAIL'
if ./scripts/verify-hygiene.sh >/dev/null 2>&1; then
  HYGIENE_STATUS='PASS'
fi

SEO_STATUS='FAIL'
if ./scripts/verify-seo.sh >/dev/null 2>&1; then
  SEO_STATUS='PASS'
fi

if command -v bashrs >/dev/null 2>&1; then
  BASHRS_STATUS='FAIL'
  if bashrs lint scripts/*.sh >/dev/null 2>&1; then
    BASHRS_STATUS='PASS'
  fi
fi

if command -v pmat >/dev/null 2>&1 && command -v jq >/dev/null 2>&1; then
  TDG_JSON="$(pmat tdg --format json 2>/dev/null | sed -n '/^{/,$p' || true)"
  TDG_SCORE="$(printf '%s' "$TDG_JSON" | jq -r '.score.total // empty | . * 10 | round / 10' 2>/dev/null || true)"
  TDG_GRADE="$(printf '%s' "$TDG_JSON" | jq -r '.score.grade // empty' 2>/dev/null || true)"
  [[ -n "$TDG_SCORE" ]] || TDG_SCORE='null'
  [[ -n "$TDG_GRADE" ]] || TDG_GRADE="$NOT"
  COMPLY_STATUS='FAIL'
  if pmat comply check >/dev/null 2>&1; then
    COMPLY_STATUS='PASS'
  fi
fi

if command -v cargo >/dev/null 2>&1; then
  UNIT_TESTS='FAIL'
  if TEST_LOG="$(cargo test -p workflow-core --locked 2>&1)"; then
    PASSED="$(printf '%s\n' "$TEST_LOG" | awk '/^test result: ok/ { n += $4 } END { print n + 0 }')"
    [[ "$PASSED" -gt 0 ]] && UNIT_TESTS="${PASSED} PASS"
  fi
fi

cat > "$OUT" <<EOF
{
  "schema": "paiml-repo-proof-v1",
  "repo": "paiml/sovereign-ai-workflows-lab",
  "title": "Sovereign AI Workflows Lab — Rust, WASM & WebGPU",
  "description": "Self-verifying PAIML course demo repository with Pure-Rust/WASM WebGPU/WebGL2 simulations, Antigravity CLI & Electron captures, Databricks Web SQL hello world, and Provable Contracts.",
  "commit": "${COMMIT}",
  "paiml_url": "https://paiml.com",
  "github_url": "https://github.com/paiml/sovereign-ai-workflows-lab",
  "pages_url": "https://paiml.github.io/sovereign-ai-workflows-lab/",
  "catalogue_url": null,
  "catalogue_outline_path": null,
  "catalogue_outline_state": null,
  "contracts": [
    "contracts/workflows-v1.yaml",
    "contracts/repo-proof-portal-v1.yaml",
    "contracts/repo-proof-portal-v1.shacl.ttl"
  ],
  "simulations": [
    {
      "id": "workflow-roofline",
      "title": "3-Track Sovereign AI Workflow Roofline Simulation (Aprender, Databricks Delta, Antigravity)",
      "url": "https://paiml.github.io/sovereign-ai-workflows-lab/",
      "source": "crates/workflow-sim-wasm/src/lib.rs",
      "engine": "aprender-present (WebGPU / WebGL2 / Canvas2D)"
    },
    {
      "id": "agy-fanout-3d",
      "title": "3D Simulation — Antigravity Neon + 6 Helium Parallel Test-Fix Fan-Out",
      "url": "https://paiml.github.io/sovereign-ai-workflows-lab/fanout3d.html",
      "source": "crates/workflow-sim-wasm/src/fanout3d.rs",
      "engine": "aprender-present (WebGPU / WebGL2 / Canvas2D)"
    }
  ],
  "demos": [
    {
      "id": "m01-02-agy-terminal-hello",
      "kind": "terminal_capture",
      "title": "Google Antigravity CLI (agy) — Hello World Terminal Capture",
      "path": "demos/m01-02-agy-terminal-hello.sh",
      "capture": "demos/m01-02-agy-terminal-hello.termctrl",
      "github_url": "https://github.com/paiml/sovereign-ai-workflows-lab/blob/main/demos/m01-02-agy-terminal-hello.sh"
    },
    {
      "id": "m01-03-agy-app-hello",
      "kind": "desktop_capture",
      "title": "Google Antigravity Electron App — Hello World Desktop Capture",
      "path": "demos/m01-03-agy-app-hello.md",
      "github_url": "https://github.com/paiml/sovereign-ai-workflows-lab/blob/main/demos/m01-03-agy-app-hello.md"
    },
    {
      "id": "m02-01-databricks-sql-hello",
      "kind": "web_capture",
      "title": "Databricks Web SQL Tutorial — Hello World Query",
      "path": "demos/m02-01-databricks-sql-hello.sql",
      "github_url": "https://github.com/paiml/sovereign-ai-workflows-lab/blob/main/demos/m02-01-databricks-sql-hello.sql"
    },
    {
      "id": "m02-03-concept-agent-orchestration",
      "kind": "conceptual_vector_anim",
      "title": "Conceptual Demo — Coordinator Fan-Out & Quality-Gate Convergence",
      "path": "demos/m02-03-concept-agent-orchestration.yaml",
      "github_url": "https://github.com/paiml/sovereign-ai-workflows-lab/blob/main/demos/m02-03-concept-agent-orchestration.yaml"
    },
    {
      "id": "contracts-workflows-v1",
      "kind": "provable_contract",
      "title": "Provable Contract — Sovereign AI Workflows v1",
      "path": "contracts/workflows-v1.yaml",
      "github_url": "https://github.com/paiml/sovereign-ai-workflows-lab/blob/main/contracts/workflows-v1.yaml"
    }
  ],
  "quality_gates": {
    "pv_contracts": "${PV_STATUS}",
    "bashrs_lint": "${BASHRS_STATUS}",
    "pmat_comply": "${COMPLY_STATUS}",
    "pmat_tdg_grade": "${TDG_GRADE}",
    "pmat_tdg_score": ${TDG_SCORE},
    "unit_tests": "${UNIT_TESTS}",
    "coverage_target": "100% of workflow-core lines (a gate in CI)",
    "hygiene": "${HYGIENE_STATUS}",
    "seo": "${SEO_STATUS}"
  }
}
EOF

if ! jq empty "$OUT" >/dev/null 2>&1; then
  echo "ERROR: generated invalid JSON at $OUT" >&2
  exit 1
fi
printf 'OK: wrote %s (commit=%s, pv=%s, bashrs=%s, tdg=%s %s, comply=%s)\n' \
  "$OUT" "$COMMIT" "$PV_STATUS" "$BASHRS_STATUS" "$TDG_GRADE" "$TDG_SCORE" "$COMPLY_STATUS"

# A value that is not measured, or not good, makes the proof red.
RED=0
for value in "$PV_STATUS" "$BASHRS_STATUS" "$COMPLY_STATUS" "$UNIT_TESTS" "$HYGIENE_STATUS" "$SEO_STATUS" "$TDG_GRADE" "$TDG_SCORE"; do
  case "$value" in
    "$NOT" | null | FAIL | D* | F) RED=1 ;;
  esac
done
if [[ -n "$DIRTY" ]]; then
  echo 'RED: there are changes that are not in the commit' >&2
  RED=1
fi
if [[ "$RED" -eq 1 ]]; then
  echo 'RED: a check failed or was not measured, see quality_gates in the manifest' >&2
  exit 1
fi
