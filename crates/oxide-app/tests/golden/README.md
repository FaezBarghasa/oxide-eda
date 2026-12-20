# Golden snapshots

`commands.json` locks the stable command-id surface (`id` + `group` +
`category`) covered by `keymap::catalog::tests::command_id_surface_matches_golden_snapshot`
in `crates/oxide-app/src/keymap/catalog/mod.rs` — see oxide#276.

Regenerate ONLY for an intentional additive/aliased change to the catalog:

```
UPDATE_GOLDEN=1 cargo test -p oxide-app command_id_surface_matches_golden_snapshot
```

Never regenerate to make a rename/removal diff disappear — that's the
breakage this test exists to catch. Add an alias + a deprecation note
instead.

## `snapshots/` — pixel goldens

`snapshots/*-wgpu.png` + `.sha256` are the deterministic visual-snapshot
goldens for `tests/visual_snapshot_test.rs` (iced-ai-tools pillar 3:
pixel-truth gate for the UI). They are created automatically on first
run and compared byte-for-byte after that.

Re-baseline ONLY for a deliberate visual change (redesign, new panel,
theme work) — and commit the new bytes in the same change:

```
rm crates/oxide-app/tests/golden/snapshots/<name>-wgpu.*
cargo test -p oxide-app --test visual_snapshot_test
```

A mismatch that nobody re-baselined is a regression, not noise. Note the
goldens are renderer-suffixed (`-wgpu`): the headless wgpu rasterizer
produces the reference bytes; a future non-wgpu snapshot path gets its
own suffix and never overwrites these.
