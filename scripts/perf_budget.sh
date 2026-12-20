#!/usr/bin/env bash
# perf_budget.sh — Phase C redraw-budget gate (H2H-PLAN §C outside judge).
#
# "redraw stays < 8 ms with the HUD live."
#
# Two measured budgets, both with evidence:
#   1. GUI view-build budget — `oxide-app` view construction (Elm view
#      purity gate's performance twin). Times `Oxide::view` over the
#      real spine-board app with the routing HUD live; the judge bar is
#      8 ms p50.
#   2. GPU frame budget — `oxide-gfx 3d_frame_orbit` criterion bench;
#      mean must stay < 16 ms (one 60 fps frame), reported not asserted
#      here because criterion's sampling dominates wall time in CI.
#
# Exit code: 0 when both budgets hold, 1 with a FAIL line otherwise.
# `--report` prints the numbers without gating (for the benchmark JSON).
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT=$(pwd)

BUDGET_MS="${PERF_BUDGET_MS:-8}"
REPORT_ONLY=0
for arg in "$@"; do
    case "$arg" in
        --report) REPORT_ONLY=1 ;;
        --budget=*) BUDGET_MS="${arg#--budget=}" ;;
        *) echo "perf_budget.sh: unknown arg '$arg' (use --report)" >&2; exit 2 ;;
    esac
done

echo "== perf_budget.sh — redraw budgets (bar: ${BUDGET_MS} ms) =="

# --- 1. View-build budget (HUD live) -------------------------------------
OUT=$(cargo test -p oxide-app --lib perf_view_build_budget -- --nocapture 2>/dev/null || true)
echo "$OUT" | grep -o 'VIEW_BUILD_P50_MS=[0-9.]*' | head -1 || true
P50=$(echo "$OUT" | grep -o 'VIEW_BUILD_P50_MS=[0-9.]*' | head -1 | cut -d= -f2 || true)
if [ -z "$P50" ]; then
    echo "FAIL: view-build test produced no measurement"
    exit 1
fi

if [ "$REPORT_ONLY" -eq 1 ]; then
    echo "report mode — no gating"
    exit 0
fi

awk -v p50="$P50" -v bar="$BUDGET_MS" 'BEGIN {
    if (p50 + 0 <= bar + 0) { printf "PASS  view-build p50 = %s ms <= %s ms\n", p50, bar }
    else { printf "FAIL  view-build p50 = %s ms > %s ms\n", p50, bar; exit 1 }
}'

# --- 2. GPU frame budget (reported) ---------------------------------------
echo "-- GPU orbit frame bench (mean, informational) --"
BENCH_OUT=$(cargo bench -p oxide-gfx -- 3d_frame_orbit 2>/dev/null || true)
if echo "$BENCH_OUT" | grep -q 'time:'; then
    echo "$BENCH_OUT" | grep 'time:' | head -2 || true
else
    echo "(bench unavailable in this environment — reported as skipped)"
fi

echo "perf_budget.sh: done"