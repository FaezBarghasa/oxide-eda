#!/usr/bin/env bash
set -euo pipefail

# Oxide-EDA Phase 0 headless parity & hygiene oracle.
# Checks: single wgpu, file-size gate, async rules, literal-color lint,
# importer/renderer suites against realworld KiCad + Altium corpora.

echo "[1/5] Single wgpu version check..."
cargo tree -i wgpu@27.0.1 --depth 0

echo "[2/5] File-size & async-rules gates..."
./scripts/check_file_size.sh
./scripts/check_async_rules.sh

echo "[3/5] Renderer literal-color lint & unit tests..."
cargo test -p oxide-renderer --test no_literal_colors
cargo test -p oxide-renderer --lib

echo "[4/5] Importer corpus parity tests (KiCad + Altium)..."
cargo test -p oxide-sexpr-importer -- --nocapture
cargo test -p oxide-altium-importer -- --nocapture

echo "[5/5] Ratchet counts..."
./scripts/ratchet_check.sh --counts-only

echo "PARITY ORACLE: GREEN"
