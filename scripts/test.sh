#!/usr/bin/env bash
# Run the full test suite and reclaim the disk it consumed.
#
# The workspace carries ~2,600 tests across every crate; a debug build
# of all of it has filled the disk twice (100%, 212M free). The default
# here is therefore test-then-clean: `cargo test --workspace`, then
# `cargo clean`, reporting the MiB reclaimed. Pass `--keep` to leave
# target/ intact when the next run will rebuild anyway, or forward any
# other arguments to `cargo test` (e.g. `scripts/test.sh -p oxide-gfx`).
#
# The test profile inherits `[profile.dev] debug = 1` from Cargo.toml
# (line tables only) — artifacts stay small even between cleans.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

keep=0
args=()
for arg in "$@"; do
    case "$arg" in
        --keep) keep=1 ;;
        *) args+=("$arg") ;;
    esac
done

status=0
cargo test --workspace "${args[@]}" || status=$?

if [[ $keep -eq 0 ]]; then
    root=$(git rev-parse --show-toplevel)
    before_kb=$(df --output=avail -k "$root" | tail -1)
    cargo clean
    after_kb=$(df --output=avail -k "$root" | tail -1)
    echo "cargo clean: reclaimed $(( (after_kb - before_kb) / 1024 )) MiB"
fi

exit $status