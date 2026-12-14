#!/usr/bin/env bash
# Outside Judge for oxide-eda (inspired by reference/altium_linux/tools/check_parity.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== 1. Single wgpu version =="
cargo tree -i wgpu --depth 0

echo "== 2. pcb-geom AD26 kernel parity =="
cargo test -p pcb-geom

echo "== 3. oxide-types domain models =="
cargo test -p oxide-types

echo "== 4. oxide-altium-importer & real_corpus_test =="
cargo test -p oxide-altium-importer

echo "== 5. Workspace check =="
cargo check --workspace --all-targets

echo "JUDGE: PASS"
