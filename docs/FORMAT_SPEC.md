# Oxide EDA Native File Format Specification v2.0 (AEDA v2.0)

**Document Version:** 2.0.0  
**Specification Status:** Active (`crates/oxide-aeda`)  
**Classification:** Core Standard  
**File Formats Covered:** `.aeda`, `.oxprj`, `.oxsch`, `.oxpcb`, `.oxblk`, `.oxsym`, `.oxfp`, `.oxlib`, `.oxbom`, `.oxrule`, `.oxdraft`, `.oxwv` (with automatic `v1` `.snx*` / `.doc*` migration)

> **All formats, all families:** this spec details the AEDA v2.0 canonical
> format. The legacy `.snx*` (TOML+TSV) and `.doc*` (gzipped token grammar)
> families are documented with exact schemas and examples in
> [`FILE_FORMATS.md`](FILE_FORMATS.md).

---

## 1. Architectural Philosophy: Neuro-Symbolic Canonical Text (`#!aeda/2`)

Oxide EDA v2.0 unifies legacy `.snx*` (TOML+TSV) and `.doc*` (gzipped comma-CSV) into a single **token-compact, deterministic, line-oriented canonical IR** designed for both human Git diffs and LLM agent workflows:

1. **BPE-Aligned Fixed-Point Grid (`u=100um`)**: Coordinates on the `100 µm` grid stay inside `0..999` (1 BPE token per scalar), appending `.5` only for `50 µm` fine-pitch pads while compiling to exact `i64` nanometers (`GridScalar`).
2. **Pipe-Delimited Positional Tables (`|`)**: Minimizes tokenizer boundary merges and avoids CSV comma-escaping fragility.
3. **Zero-Copy SIMD Parsing (`memmap2` + `memchr`)**: Files are memory-mapped read-only and sliced in place without per-token heap allocations.
4. **Deterministic Canonicalization & Merkle Provenance (`@H` + UUIDv5)**: Sections are sorted canonically (`@F` by ID, `@P`/`@L` by refdes, `@N`/`@T` by net), entity UUIDs derive deterministically via UUIDv5, and `@H` records 8-hex SHA-256 digests per functional group and overall `root`.

---

## 2. Unified File Extensions Overview

| Extension (v2.0) | Legacy v1 Aliases | Purpose | Format |
|------------------|-------------------|---------|--------|
| `.aeda` | — | Unified single-file board + schematic + SPICE bundle | `#!aeda/2` canonical text |
| `.oxprj` | `.snxprj`, `.docprj` | Project manifest & workspace settings | JSON / directory probe |
| `.oxsch` | `.snxsch`, `.docsch` | Schematic sheet document | `#!aeda/2` canonical text |
| `.oxpcb` | `.snxpcb`, `.docpcb` | Printed circuit board layout | `#!aeda/2` canonical text |
| `.oxblk` | `.snxblk` | Reusable parameterized `@M` block | `#!aeda/2` canonical text |
| `.oxsym` | `.snxsym` | Schematic symbol definition | `#!aeda/2` / TOML+TSV |
| `.oxfp` | `.snxfp`, `.snxfpt` | PCB footprint & `@F` 32-role pin ontology | `#!aeda/2` / TOML+TSV |
| `.oxlib` | `.snxlib` | Component library manifest & database | TOML + TSV / `#!aeda/2` |
| `.oxbom` | `.docbom`, `.snxbom` | Bill of materials | `#!aeda/2` / CSV |
| `.oxrule` | `.docrule` | Design rules & `@C` constraints | `#!aeda/2` |
| `.oxdraft` | `.snxdraft` | Associative manufacturing & Draftsman drawing | TOML manifest |
| `.oxwv` | `.snxwv` | Binary columnar waveform stream | LZ4/ZSTD chunked pages |

---

## 3. Canonical `#!aeda/2` Grammar

```text
#!aeda/2 u=100um
@B iot-gateway-v2|2.0|4|450x300|r15|th16|F:35/110:4.2/In1:GND:18/1200:4.4/In2:V3V3:18/110:4.2/B:35
@D trace=1.5|space=1.5|drill=3|clr=1.5
@F[1]{id|pins}:
SOT23-5|VIN:vin VOUT:vout GND:gnd EN:en NC:nc
@M led_ch(IN,GND) {
  P: R|R0603|1k|RC0603FR-071KL|1% ; D|LED0603|GRN|LTST-C191KGKT|2Vf/20mA
  N: A|sig|R.2 D.A
  L: R|0,0,0,F ; D|40,0,0,F
}
@P[2]{id|fp|val|mpn|spec|grp}:
U1|SOT23-5|3.3V|AP2112K-3.3TRG1|600mA/6Vmax/250mVdo|PWR
L[0..3]|@M:led_ch|-|4ch_grid|dy=35|LED
@N[1]{net|class|pins}:
V3V3|pwr:w40:3.3V:300mA|U1.VOUT
@S[2]{kind|target|expr}:
mod|U1|LDO(v=3.3,vdo=0.25,imax=0.6,iq=55u)
tb|tran_step|I_V3V3=step(10m,250m,10u) -> V(V3V3)in[3.15,3.45]
@L[2]{id|x|y|rot|s|lk}:
U1|165|220|0|F|0
L[0..3]|350|70+35i|0|F|0
@T[1]{net|w|path}:
USB_DP|1.5|F:J1.DP h50 D_ESD.IO1
@H root=<8hex> F=<8hex> LED=<8hex> PWR=<8hex> SIM=<8hex>
```

---

## 4. Atomic Keyed Deltas & Provenance Ledger

Agents emit keyed deltas targeting the active Merkle root rather than rewriting entire files:

```text
@H base=<8hex>
~P U1 mpn=TPS7A2033PDBVR val=3.3V
~N USB_DP pins-=U2.DM pins+=U2.DP
```

- Supported ops: `+P`, `-P`, `~P`, `~N`, `~L`, `~T`, and whole-`@M`-module replacement.
- Every applied delta appends a `ProvenanceEvent` record to `<board>.jsonl` (machine-readable) and renders `DESIGN_LOG.md` (human-readable).

---

## 5. CLI Verification, Sharding & Native AI-Training Harness

```bash
oxide-cli aeda verify <file.aeda>
oxide-cli aeda patch <file.aeda> --delta <delta.txt> [--actor agent] [--rationale "..."]

# Sharded modular multiphysics workspace & git2 tracking (no MCP required)
oxide-cli aeda index <project_dir>
oxide-cli aeda query <project_dir> [--text <q>] [--aspect <kind>]
oxide-cli aeda read <project_dir> <shard_rel_path> [--sid <SID>]
oxide-cli aeda patch-param <project_dir> <shard_rel_path> --sid <SID> --key <k> --value <v> [--actor agent]
oxide-cli aeda verify-project <project_dir> [--scope <shard_rel_path>]
oxide-cli aeda shard <file> --out-dir <dir> [--threshold 80]
oxide-cli aeda pack <module_dir> --out <file.oxmod>
oxide-cli aeda git-status <project_dir>
oxide-cli aeda git-diff <project_dir> <from_oid> <to_oid>
oxide-cli aeda git-branch <project_dir> <name>
```

### Declarative `aspect` Blocks & Modular Extensions (`oxide-aeda`)
- Supports `aspect <kind> for <SID> { ... }` blocks alongside `#!aeda/2` pipe tables (`units.rs` SI dimensional analysis, `contracts.rs` Tier-A checks + `StackupContext` + Merkle-keyed `VerifyCache`, `expand.rs` `expand_parametric_primitives` + `ocs_geom`-backed `offset_polyline_band_edges` / `polygon_signed_area_mm2`, `index.rs` `.oxide/eda/index.json` Tier-0 index with populated `modules`, and `delta.rs` brace/comment-preserving `patch_param_literal_in_text`).
- Legacy TOML assets (`assets/stock-library/footprints/*.oxfpt`, `assets/default.oxrul`) are detected cleanly via `AedaError::LegacyTomlFormat`.
- Cross-thread structural Merkle determinism (`shard_document` → `Tier0Index::build_cold` → `pack_module_inline`) is verified across 4 threads in `tests/roundtrip_proptest.rs`.

### Native In-Process RLVR Harness (`crates/oxide-ai`)
- **`aeda_session::ShardSession`:** Path-confined shard access, `.oxmat` `StackupContext` binding, optimistic `expected_base_hash` concurrency, atomic `git2` commits via `LocalGitProjectAdapter`, and append-only `TrainingTrajectory` logging to `.oxide/eda/trajectories.jsonl`.
- **`harness::OxideEnv`:** Zero-`fsync` in-memory rollout overlay (`shards_mem`), cached dynamic `ActionMask` (shard-scoped `scoped_keys: shard -> sid -> keys`, `matching_sid_prefixes` in O(log N + K), coupled `oneOf` JSON Schema, double-escaped standalone `root ::=` GBNF grammar), connectivity/contract/physical-bounds-gated `RewardVector` with free `token_budget`, Gymnasium `terminated`/`truncated` semantics with `seen_hashes` oscillation detection, and deterministic full-SHA-256 `merkle_hash`.
- **Verified P2 Harness Benchmarks (`tests/harness_fuzz_test.rs`, debug build):**
  - 100 random-action rollouts (all `OxideAction` variants & `scoped_keys`): mutate `6,177.5 steps/s` (754 steps), verify `61,299.7 steps/s` (277 steps), zero panics, 0% invalid masked actions, bit-identical cross-thread `merkle_hash` replay.
  - 200-component board (10 shards + `.oxmat`, per-shard `VerifyCache`): `24.63 ms` cold open+verify, `4.76 ms` single-shard patch, `143.7 µs/step` warm hit (`contracts_evaluated == 200`).
- **`trajectory.rs`:** `compact_trajectories_with_stats`, shard-scoped interleaved cycle cancellation, GUI `move_entity` drag-burst coalescing, monotonic `filter_verified_improvements`, and crash-safe streaming `compact_jsonl_file` (`BufReader` + `BufWriter` + `sync_all` + unique temp rename).
