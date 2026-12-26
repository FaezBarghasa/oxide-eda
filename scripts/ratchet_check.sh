#!/usr/bin/env bash
# ratchet_check.sh — Phase 1 truth gate (docs/MULTI_YEAR_PLAN_2027_2029.md).
#
# Enforces, in order (first failure names the gate and exits non-zero):
#   1. single wgpu version (only 27.0.1 with parents in the build graph)
#   2. cargo fmt --check
#   3. ratchet counts — docs/RATCHET_BASELINE.json vs live tree; a count
#      that DROPPED fails (regression); a count that ROSE passes with a
#      note (raise the baseline in the same commit, never silently)
#   4. clippy -D warnings
#   5. the two GUI tests (widget_tree_real_user_test,
#      real_user_e2e_gui_workflow_test)
#
# Usage: scripts/ratchet_check.sh [--skip-tests | --counts-only]
#   --skip-tests   runs gates 1-4 only (fast, for pre-commit use)
#   --counts-only  runs gate 3 only (the ratchet JSON vs live tree; CI job)
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

SKIP_TESTS=0
COUNTS_ONLY=0
case "${1:-}" in
    --skip-tests) SKIP_TESTS=1 ;;
    --counts-only) COUNTS_ONLY=1 ;;
esac

fail() { echo "GATE FAIL: $1"; exit 1; }
note() { echo "  $1"; }

echo "== Gate 1/5: single wgpu version =="
if [ "$COUNTS_ONLY" = "1" ]; then
    note "skipped (--counts-only)"
else
    tree=$(cargo tree -i wgpu@27.0.1 --depth 0 2>&1) || fail "wgpu@27.0.1 has no parents?"
    echo "$tree" | head -3
    # Any OTHER wgpu with parents means a duplicate in the build graph.
    others=$(cargo tree --invert wgpu 2>/dev/null | grep -oE 'wgpu v[0-9]+\.[0-9]+\.[0-9]+' | sort -u | grep -v 'wgpu v27' || true)
    [ -z "$others" ] || fail "duplicate wgpu in build graph: $others"
    note "PASS — wgpu v27.0.1 only"
fi

echo "== Gate 2/5: cargo fmt =="
if [ "$COUNTS_ONLY" = "1" ]; then
    note "skipped (--counts-only)"
elif ! cargo fmt --check >/tmp/ratchet_fmt.txt 2>&1; then
    grep '^Diff in' /tmp/ratchet_fmt.txt | sed 's/^/  /'
    fail "fmt diffs (run cargo fmt)"
else
    note "PASS — fmt clean"
fi

echo "== Gate 3/5: ratchet counts (baseline: docs/RATCHET_BASELINE.json) =="
baseline_file="docs/RATCHET_BASELINE.json"
[ -f "$baseline_file" ] || fail "missing $baseline_file"

python3 - "$baseline_file" <<'PY' || exit 1
import json, re, sys, pathlib

root = pathlib.Path(".")
baseline = json.load(open(sys.argv[1]))
failures = []
raises = []

def count_pattern(pattern, glob):
    n = 0
    for p in root.glob(glob):
        n += len(re.findall(pattern, p.read_text(errors="replace")))
    return n

def check(key, live, hint):
    base = baseline.get(key)
    if base is None:
        print(f"  SKIP {key} — not in baseline yet")
        return
    if live < base:
        failures.append(f"{key}: {live} < baseline {base} ({hint})")
    elif live > base:
        raises.append(f"{key}: {live} > baseline {base} — RAISE the baseline in this commit ({hint})")
    else:
        print(f"  PASS {key} = {live}")

check("commands_golden",
      len(json.load(open("crates/oxide-app/tests/golden/commands.json"))),
      "golden command catalog shrank")

src = (root / "crates/oxide-app/src/panels/mod.rs").read_text()
m = re.search(r"ALL_PANELS: &\[PanelKind\] = &\[(.*?)\]", src, re.S)
check("panels_all_panels",
      len(re.findall(r"PanelKind::", m.group(1))) if m else 0,
      "ALL_PANELS registry shrank")

gui_tests = len(list((root / "crates/oxide-app/tests").glob("*_test.rs")))
check("gui_test_files", gui_tests, "GUI test files deleted")

members = re.search(r"\[workspace\].*?members = \[(.*?)\]",
                    (root / "Cargo.toml").read_text(), re.S)
check("workspace_crates",
      len(re.findall(r'"[^"]+"', members.group(1))) if members else 0,
      "workspace member removed")

for line in raises:
    print(f"  RAISE {line}")
if failures:
    for line in failures:
        print(f"  FAIL {line}")
    sys.exit(1)
print("  PASS — no ratchet regression")
PY
[ $? -eq 0 ] || fail "ratchet counts"

echo "== Gate 4/5: cargo clippy -D warnings =="
if [ "$COUNTS_ONLY" = "1" ]; then
    note "skipped (--counts-only)"
elif ! cargo clippy --workspace --all-targets -- -D warnings >/tmp/ratchet_clippy.txt 2>&1; then
    tail -20 /tmp/ratchet_clippy.txt | sed 's/^/  /'
    fail "clippy"
else
    note "PASS — clippy clean"
fi

if [ "$COUNTS_ONLY" = "1" ] || [ "$SKIP_TESTS" = "1" ]; then
    echo "== Gate 5/5: GUI tests (skipped) =="
    echo "RATCHET GREEN (partial)"
    exit 0
fi

echo "== Gate 5/5: GUI tests =="
if ! cargo test -p oxide-app --test widget_tree_real_user_test \
        --test real_user_e2e_gui_workflow_test >/tmp/ratchet_gui.txt 2>&1; then
    tail -30 /tmp/ratchet_gui.txt | sed 's/^/  /'
    fail "GUI tests"
fi
grep -E '^test result' /tmp/ratchet_gui.txt | sed 's/^/  /'
note "PASS — GUI pair green"

echo "RATCHET GREEN"
