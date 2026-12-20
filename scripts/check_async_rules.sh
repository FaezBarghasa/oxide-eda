#!/usr/bin/env bash
# check_async_rules.sh — Phase 2 async-rule gate.
#
# Enforces docs/ASYNC_POLICY.md §4:
#   1. No std lock guard held across an .await.
#   2. Every plain `tokio::spawn(` site is classified in
#      docs/ASYNC_POLICY.md §1.1 (script lists them; humans classify).
#   3. No unbounded spawn-per-item pattern (heuristic: a `spawn` inside
#      a loop over a collection with no semaphore/channel in scope).
#
# Exit 0 = pass. Non-zero = finding(s) printed.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

fail=0

echo "== Rule 1: lock-across-await =="
# Find .lock()/.read().unwrap()/.write().unwrap() sites; flag if an
# .await appears within the next 60 lines (same function scope).
suspects=$(git grep -n -e '\.lock()' -e '\.read()\.unwrap' -e '\.write()\.unwrap' -- 'crates/**/*.rs' | awk -F: '{print $1":"$2}')
count=0
while IFS=: read -r path lineno; do
    [ -z "$path" ] && continue
    hits=$(awk -v start="$lineno" 'NR>=start && NR<start+60 && /\.await/' "$path" | head -1)
    if [ -n "$hits" ]; then
        echo "  SUSPECT $path:$lineno — .await within 60 lines"
        count=$((count+1))
    fi
done <<< "$suspects"
if [ "$count" -eq 0 ]; then
    echo "  PASS — 0 lock-across-await suspects"
else
    echo "  FAIL — $count suspect(s)"
    fail=1
fi

echo "== Rule 2: plain tokio::spawn sites (must be classified) =="
spawns=$(git grep -n 'tokio::spawn(' -- 'crates/**/*.rs' | grep -v spawn_blocking || true)
if [ -z "$spawns" ]; then
    echo "  PASS — no plain tokio::spawn sites"
else
    echo "$spawns" | sed 's/^/  SITE /'
    # Each site must appear in ASYNC_POLICY.md §1.1 table.
    while IFS=: read -r path lineno _; do
        [ -z "$path" ] && continue
        if ! grep -q "$(basename "$path")" docs/ASYNC_POLICY.md; then
            echo "  UNCLASSIFIED $path:$lineno"
            fail=1
        fi
    done <<< "$spawns"
fi

echo "== Rule 3: unbounded spawn-per-item =="
# Heuristic: a `tokio::spawn(` inside a `for` loop with no
# Semaphore/channel acquire within 20 lines above.
found=0
while IFS=: read -r path lineno _; do
    [ -z "$path" ] && continue
    ctx=$(awk -v start="$lineno" 'NR>=start-20 && NR<start' "$path")
    if echo "$ctx" | grep -q 'for .* in ' && ! echo "$ctx" | grep -q 'acquire'; then
        echo "  SUSPECT $path:$lineno — spawn inside loop without acquire"
        found=$((found+1))
    fi
done <<< "$(git grep -n 'tokio::spawn(' -- 'crates/**/*.rs' | grep -v spawn_blocking || true)"
if [ "$found" -eq 0 ]; then
    echo "  PASS — no unbounded spawn-per-item pattern"
else
    echo "  FAIL — $found suspect(s)"
    fail=1
fi

if [ "$fail" -eq 0 ]; then
    echo "ALL ASYNC RULES PASS"
else
    echo "ASYNC RULES: findings above"
fi
exit "$fail"
