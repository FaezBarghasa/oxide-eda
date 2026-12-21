# Oxide EDA File Formats — Complete Reference

**Status:** Active — grep-verified against the codecs that own each format.

Every file format Oxide EDA reads or writes, with the exact on-disk schema,
a real example, and the crate + functions that own it. Three format families
coexist:

| Family | Extensions | On-disk form | Status |
|--------|-----------|--------------|--------|
| **AEDA v2.0 (canonical)** | `.oxsch` `.oxpcb` `.oxprj` `.oxblk` `.oxsym` `.oxfp` `.oxlib` `.oxbom` `.oxrule` `.oxdraft` `.oxwv` `.aeda` | `#!aeda/2` canonical text (F1: source of truth) | **Canonical** |
| **Legacy `.snx*`** | `.snxsch` `.snxpcb` `.snxsym` `.snxfpt` `.snxlib` `.snxprj` | TOML envelope + TSV bulk blocks | Read-only legacy |
| **Legacy `.doc*`** | `.docsch` `.docpcb` `.docprj` `.docbom` `.docrule` | Gzipped token-oriented line grammar | Read/write interchange subset |

The AEDA v2.0 grammar itself is specified in [`FORMAT_SPEC.md`](FORMAT_SPEC.md);
this document covers **all three families**, including the legacy formats the
spec does not detail.

---

## 1. AEDA v2.0 — `#!aeda/2` (canonical)

**Owner:** `crates/oxide-aeda` — `emit_aeda` / `parse_aeda_bytes` /
`mmap_load_aeda` (parser.rs), `canonicalize` / `compute_merkle_digests`
(canonical.rs), `sheet_to_aeda` / `aeda_to_sheet` / `board_to_aeda` /
`aeda_to_board` (migration.rs), `write_aeda_atomic` (lib.rs).

### 1.1 Header

```
#!aeda/<version> u=<unit>um
```

- `version` — currently `2`.
- `u` — the BPE-aligned fixed-point grid unit in micrometres. `u=100um`
  keeps in-grid coordinates inside `0..999` (one BPE token per scalar);
  `50um` fine-pitch pads append `.5`. Compiles to exact `i64` nanometres
  via `GridScalar` (`model.rs`).

### 1.2 Sections

Every section is one line, pipe-delimited positional tables. Section order
in canonical output: `@B → @D → @F → @M → @P → @N → @C → @S → @L → @T → @Z → @H`.

| Section | Schema | Carries |
|---------|--------|---------|
| `@B` | `name\|revision\|layers\|size_u\|corner_radius\|thickness\|stackup` | Board/project header |
| `@D` | `k=v\|k=v\|…` | DRC defaults block |
| `@F[n]{id\|pins}:` | `<id>\|<pin>:<role> <pin>:<role> …` | Footprint ontology + 32-role pin semantics |
| `@M name(ports) { … }` | indented body lines (`P:`/`N:`/`L:` rows) | Reusable parameterized module (`@M:led_ch` part refs) |
| `@P[n]{id\|fp\|val\|mpn\|spec\|grp}:` | one row per part | Placed components |
| `@N[n]{net\|class\|pins}:` | `name\|class\|pin.pin …` | Net connectivity |
| `@C[n]{kind\|expr}:` | one row per constraint | Electrical/spatial constraints |
| `@S[n]{kind\|target\|expr}:` | one row per entry | Inline SPICE models / `.meas` testbenches |
| `@L[n]{id\|x\|y\|rot\|s\|lk}:` | `id\|x\|y\|rot\|side\|0\|1` | Placements (`lk` 0/1) |
| `@T[n]{net\|w\|path}:` | `net\|width\|"x,y x,y …"` | Routes / wires |
| `@Z[n]{net\|layer\|bounds\|prio}:` | one row per zone | Copper zones |
| `@H` | `root=<8hex> <grp>=<8hex> …` | Merkle digests (below) |

Row counts `[n]` and column schemas `{a\|b\|c}` are declared once in the
section header; the parser validates them (`AedaError::RowCount` /
`CellCount`).

### 1.3 Real example

Emitted by `emit_aeda` for the `sample_board_doc` fixture
(`tests/roundtrip_proptest.rs`, regenerable with
`cargo test -p oxide-aeda --test roundtrip_proptest print_sample_emit -- --ignored --nocapture`):

```text
#!aeda/2 u=100um
@B iot-gateway-v2|2.0|4|450x300|r15|th16|F:35/110:4.2/In1:GND:18/1200:4.4/In2:V3V3:18/110:4.2/B:35
@P[2]{id|fp|val|mpn|spec|grp}:
D_ESD|SOT23-6|USBLC6-2SC6|USBLC6-2SC6|5V/ESD|MCU
U1|SOT23-5|3.3V|AP2112K-3.3TRG1|600mA/6Vmax/250mVdo|PWR
@N[1]{net|class|pins}:
USB_DP|diff:90ohm:w15:s15|D_ESD.IO1 J1.DP
@S[1]{kind|target|expr}:
tb|tran_step|I_V3V3=step(10m,250m,10u) -> V(V3V3)in[3.15,3.45]
@L[1]{id|x|y|rot|s|lk}:
U1|165|220|0|F|0
@T[1]{net|w|path}:
USB_DP|1.5|F:J1.DP h50 D_ESD.IO1
@H root=05aaee16 MCU=03300e97 PWR=e371fd30 SIM=e46e9b88
```

### 1.4 Canonicalisation, Merkle digests, deterministic UUIDs

- `canonicalize` sorts every section (`@F`/`@P`/`@L` by id, `@N`/`@T` by
  net, pins within nets) and recomputes `@H`: 8-hex truncated SHA-256
  per functional group plus a `root` digest over the whole document.
- Entity UUIDs derive deterministically:
  `deterministic_uuid_v5(board_name, entity_type, canonical_id)` — zero
  diff churn across saves.
- Keyed-delta patches (`@H base=<root>` + `~P`/`~N` ops) replay
  atomically; a stale base fails with `AedaError::MerkleMismatch`.
- Provenance ledger: `.jsonl` event stream (`append_ledger_event` /
  `read_ledger_events` / `render_design_log_md`).

### 1.5 File-kind classification

`OxideFileKind::from_extension` maps every extension (new `.ox*`/`.aeda`,
legacy `.snx*`, legacy `.doc*`) to its canonical kind;
`is_legacy_extension` is true exactly for `.snx*`/`.doc*` (the
read-only-legacy set of F1).

---

## 2. Legacy `.snx*` — TOML envelope + TSV bulk blocks (read-only)

**Owner:** `crates/oxide-types/src/format/` — `SnxSchematic` / `SnxPcb`
(`parse` / `write_string`, format/mod.rs), TSV blocks via
`write_tsv_section` / `parse_tsv_block` (tsv.rs).

Pattern: the first lines are a TOML manifest (`format`, IDs, version);
each bulk entity type is one TOML table whose `content` key holds a
literal multi-line TSV string — first row = column header, remaining rows
= data, columns whitespace-separated. Hierarchical/rare data (stackup,
zone polygons) lives in regular TOML sub-tables. `CURRENT_FORMAT_VERSION = 1`
(format/mod.rs); older files migrate via `migrate_sheet` / `migrate_board`
(today: the version stamp itself).

### 2.1 `.snxsch` — schematic (`snxsch/1`)

Manifest: `format = "snxsch/1"`, `schematic_id` (UUID), `version`,
`generator`, `generator_version`, `paper_size`, `root_sheet_page`.

TSV blocks (real columns from `fixtures/high_stress_suite/titan_sbc_12layer_flagship.snxsch`):

```toml
[sheets.components]
content = """
uuid  ref  library  pos_x  pos_y  rotation  value  mpn
"""

[sheets.wires]
content = """
uuid  net  start_x  start_y  end_x  end_y  stroke_width
"""

[sheets.junctions]
content = """
uuid  pos_x  pos_y  diameter
"""

[sheets.labels]
content = """
uuid  text  pos_x  pos_y  rotation  kind  shape  font_size  justify  justify_v
"""
```

### 2.2 `.snxpcb` — PCB (`snxpcb/1`)

Manifest: `format = "snxpcb/1"`, `pcb_id` (UUID), `version`, `generator`,
`thickness`. TOML sub-tables: `[stackup] layers = [...]`,
`[[nets.entries]]` (`number` 1-based, `name`).

TSV blocks (real columns from `fixtures/verifiable/*.snxpcb`; coordinates
in nanometres):

```toml
[footprints]
content = """
uuid  ref  library  pos_x  pos_y  rotation  layer  value
"""

[pads]
content = """
uuid  footprint_ref  pin  pos_x  pos_y  size_x  size_y  pad_type  shape  layers  drill  net_number  net_name  roundrect_ratio
"""

[tracks]
content = """
uuid  net  layer  width  start_x  start_y  end_x  end_y
"""

[vias]
content = """
uuid  net  pos_x  pos_y  drill  diameter  layers  via_type
"""
```

`Segment.net` is a **1-based `NetDef.number`** — the convention the
AEDA migration preserves (routes reference nets by name because
`canonicalize` sorts `@N` rows; `board_to_aeda` resolves the name back).

### 2.3 `.snxsym` / `.snxfpt` — primitives

TOML envelope (`format = "snxsym/v1"` / `"snxfpt/1"`, `file_uuid`,
`display_name`, `created`/`updated`) + `[[symbols]]` / `[[footprints]]`
arrays. Bulk pin/pad rows ride as `pins_tsv` / `pads_tsv` literal TSV
strings inside each entry (e.g. `assets/stock-library/footprints/R0805.snxfpt`,
`reference/signex/crates/signex-library/tests/fixtures/snxsym/*.snxsym`).

### 2.4 `.snxlib` — library package

TOML manifest (`format = "snxlib/2"`, `library_id`, `[library]` name +
description, `[mode] kind = "local_git"`, `[workflow]`). Example:
`reference/signex/assets/stock-library/Stock.snxlib`.

### 2.5 `.snxprj` — project marker

Directory-driven: `parse_project` probes the project **directory** for
children (sheets, PCB, libraries) and prefers `.oxsch`/`.aeda` schematics
over `.snxsch` (`crates/oxide-types/src/project.rs`). The marker file
itself may be empty or JSON (`write_project` / `parse_project`).

---

## 3. Legacy `.doc*` — gzipped token grammar (interchange subset)

**Owner:** `crates/oxide-doc` — `gzip` / `gunzip_to_text` / `emit` /
`parse` / `read_doc` / `write_doc_atomic` (lib.rs). Sheet ↔ doc conversion
lives in `crates/oxide-engine/src/doc_io.rs` (`sheet_to_doc` / `doc_to_sheet`).

Every `.doc*` file is **gzip-compressed** before it touches disk
(`0x1f 0x8b` magic); the read path gunzips then parses. The token grammar
is line-oriented: sections declared once with row count + column schema,
every concept one line, defaults omitted at board level, compact IDs
(`u1.VIN`). **Section order is fixed: `@B → @D → @P → @N → @C → @L → @T`.**

```text
@B name=sensor-node rev=1.0 layers=4 size=50x30 r=2 thick=1.6
@D trace=0.15 space=0.15 drill=0.3 clr=0.2 unit=mm layer=F

@P[4]{id,type,val,pkg,mpn,note}:
u1,LDO,3.3V,SOT23-5,AP2112K-3.3,600mA
c1,C,10u/16V,0805,-,in_decoup

@N[3]{net,pins,class}:
VBUS,u1.VIN c1.1 r1.1,pwr(0.4)

@N+:
u1.EN,r1.2

@C[3]{rule}:
u1.VIN<=6V

@L[4]{id,x,y,rot}:
u1,10.0,5.0,0

@T[2]{net,w,path}:
VBUS,0.4,"7.2,4.1 8.5,4.1 9.1,4.1"
```

`@N+` is a **continuation** marker — rows append to the last matching
section (`SectionHeader.continuation`). `DocKind::from_extension` maps
`docsch`/`docpcb`/`docprj`/`docbom`/`docrule`; the sheet conversion
(`doc_io`) is the only board-level conversion implemented today — a
`.docpcb` → `PcbBoard` read conversion is the remaining gap (F1 scope note
in `open.rs`).

---

## 4. Format ownership matrix

| Format | Read | Write | Migration |
|--------|------|-------|-----------|
| `.oxsch` / `.oxpcb` / `.aeda` | `oxide_aeda::mmap_load_aeda` | `oxide_aeda::write_aeda_atomic` | n/a (canonical) |
| `.docsch` / `.docpcb` | `oxide_doc::read_doc` (+ `doc_io::doc_to_sheet`) | `oxide_doc::write_doc_atomic` | n/a |
| `.snxsch` / `.snxpcb` | `format::SnxSchematic/::parse` (mmap: `mmap_load_str`) | `write_string` + `atomic_io::atomic_write` | `migrate_sheet` / `migrate_board` via `oxide-cli migrate` |
| `.snxsym` / `.snxfpt` | `oxide_library::SymbolFile/FootprintFile::from_toml_str` | `to_toml_string` | — |
| `.snxlib` / `.snxprj` | `oxide_library` adapter / `oxide_types::project::parse_project` | `write_project` | — |

## 5. Crash safety (F4)

Every write path delegates to `oxide_types::atomic_io::atomic_write` /
`atomic_write_stream`: unique per-writer temp sibling, `fsync` before
rename, durable parent-directory fsync. A crash mid-write leaves the prior
file byte-for-byte intact (tests in `crates/oxide-types/src/atomic_io.rs`).

## 6. Migration policy (F1/F2)

- **AEDA v2.0 is the canonical source of truth**: new projects seed
  `.oxsch`, the app opens `.oxsch`/`.docsch`/`.aeda`/`.oxpcb` natively,
  and Save-As defaults to `.oxsch`.
- **`.snx*` is read-only legacy** — opened everywhere, written only in
  place by `oxide-cli migrate` (alias `upgrade`).
- `oxide-cli migrate <file> [--out <path>]` parses, reports
  `version N → current`, stamps `CURRENT_FORMAT_VERSION`, writes atomically,
  and proves the round-trip by re-parsing. Fixture coverage: all five
  `fixtures/` files (`tests/cli_tests.rs::test_cli_migrate_over_every_fixture_without_loss`).