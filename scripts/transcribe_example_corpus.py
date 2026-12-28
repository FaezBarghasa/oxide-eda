#!/usr/bin/env python3
"""Transcribe every board in the example corpus to structured form.

Scans: examples/corpus/downloads/** (fetched by scripts/fetch_example_corpus.sh)
and the pre-existing realworld-test/{kicad,altium} trees. For each KiCad board it
extracts copper layers, footprint/pad/track/via/zone/net counts, SMD-vs-THT pad
split, and which testing-stage artefacts the project ships (schematic, SPICE,
thermal, Gerbers/BOM, PDF, STEP). Binary Altium/Allegro boards get size, hash,
layer-name strings and the documented source/description from the corpus README.

Outputs: CATALOG.{json,tsv,md}, one transcript per board under transcripts/,
and a tracked summary at docs/EXAMPLE_CORPUS.md.
"""
import argparse, hashlib, json, os, re, sys
from collections import Counter, defaultdict
from pathlib import Path

CU = re.compile(r"\((\d+)\s+\"([^\"]*_Cu)\"")
STR = re.compile(rb"[\x20-\x7e]{4,}")
COUNT = {
    "footprints": re.compile(r"\(footprint\b"),
    "pads": re.compile(r"\(pad\b"),
    "segments": re.compile(r"\(segment\b"),
    "arcs": re.compile(r"\(arc\b"),
    "vias": re.compile(r"\(via\b"),
    "zones": re.compile(r"\(zone\b"),
    "nets": re.compile(r"\(net\s+\d+"),
    "smd_pads": re.compile(r"\(pad [^)]*?\bsmd\b"),
    "tht_pads": re.compile(r"\(pad [^)]*?\bthru_hole\b"),
    "npth": re.compile(r"\(pad [^)]*?\bnp_thru_hole\b"),
}
SPICE_EXT = {".cir", ".lib", ".mod", ".spice", ".spi"}
THERMAL_HINT = re.compile(r"thermal|heatsink|heat sink|junction|theta|θ|temp(erature)?\b", re.I)


def sha1_of(p: Path, block=1 << 20):
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(block), b""):
            h.update(chunk)
    return h.hexdigest()


def altium_readme_map(readme: Path):
    m = {}
    if readme.exists():
        for line in readme.read_text(errors="replace").splitlines():
            if "|" in line and ".PcbDoc" in line:
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                if cells:
                    m[Path(cells[0]).name] = " | ".join(cells[1:])[:300]
    return m


def project_features(root: Path):
    """Artefacts shipped next to a board (testing-stage evidence)."""
    feats = {"schematic": False, "spice": False, "thermal": False, "gerber": False,
             "bom": False, "pdf": False, "step": False, "pos": False, "dru": False}
    names = []
    for p in root.rglob("*"):
        if ".git" in p.parts or p.is_dir():
            continue
        names.append(p.name.lower())
        n = p.name.lower()
        if p.suffix in (".kicad_sch", ".SchDoc", ".dsn") or n.endswith(".kicad_sch"):
            feats["schematic"] = True
        if p.suffix in SPICE_EXT or "spice" in n or "sim" in n:
            feats["spice"] = True
        if p.suffix == ".kicad_dru":
            feats["dru"] = True
        if p.suffix == ".gbr" or p.suffix == ".gbl" or p.suffix == ".gtl" or n.endswith(".gbrjob"):
            feats["gerber"] = True
        if "bom" in n and p.suffix in (".csv", ".tsv", ".xlsx", ".xls"):
            feats["bom"] = True
        if p.suffix == ".pdf":
            feats["pdf"] = True
        if p.suffix in (".step", ".stp"):
            feats["step"] = True
        if n.endswith(".pos") or "pick" in n and p.suffix == ".csv":
            feats["pos"] = True
    joined = " ".join(names)
    if THERMAL_HINT.search(joined):
        feats["thermal"] = True
    return feats


def parse_kicad_pcb(p: Path):
    text = p.read_text(errors="replace")
    layers = [name for _, name in CU.findall(text[:200_000])]
    rec = {"copper_layers": len(set(layers)), "cu_layers": sorted(set(layers))}
    for k, rx in COUNT.items():
        rec[k] = len(rx.findall(text))
    rec["fp_names"] = sorted(set(re.findall(r'\(footprint\s+"([^"]+)"', text)))[:12]
    rec["has_spice_model"] = "Sim.Device" in text or "spice" in text.lower()[:0]  # sch-side check below
    # board outline size estimate from Edge.Cuts lines (mm)
    xs, ys = [], []
    for m in re.finditer(r"\(gr_line.*?\(start\s+([\-\d.]+)\s+([\-\d.]+)\).*?\(end\s+([\-\d.]+)\s+([\-\d.]+)\)", text, re.S):
        xs += [float(m.group(1)), float(m.group(3))]; ys += [float(m.group(2)), float(m.group(4))]
    if xs:
        rec["outline_mm"] = [round(max(xs) - min(xs), 1), round(max(ys) - min(ys), 1)]
    return rec


def parse_binary_board(p: Path):
    data_head = p.read_bytes()[:2_000_000]
    strs = STR.findall(data_head)
    text = b" ".join(strs).decode(errors="replace")
    layers = sorted(set(re.findall(r"[\w ]{0,20}Layer\b", text)))[:20]
    ascii_pcbdoc = data_head.startswith(b"|") or b"RECORD=" in data_head[:4096]
    rec = {"binary_ascii": bool(ascii_pcbdoc), "layer_hints": layers}
    if b"<eagle" in data_head[:4096].lower():  # Eagle XML .brd/.sch
        t = data_head.decode(errors="replace")
        rec["format"] = "eagle-xml"
        rec["copper_layers"] = len(re.findall(r'<layer name="[^"]*"', t))
        rec["elements"] = len(re.findall(r"<element\b", t))
    elif p.suffix.lower() == ".brd":
        rec["format"] = "allegro-brd"
    elif p.name.lower().endswith(".pcbdoc"):
        rec["format"] = "altium-ascii" if ascii_pcbdoc else "altium-binary"
    return rec


def complexity_stage(rec: dict, path: Path):
    """S0 single-component button/LED -> S8 flex/HDI/server. Heuristic, documented."""
    kw = str(path).lower()
    layers = rec.get("copper_layers") or 0
    fps = rec.get("footprints") or rec.get("elements") or 0
    pads = rec.get("pads") or 0
    if any(k in kw for k in ("flex", "rigid-flex", "rigidflex")) or "flex" in kw.split("/"):
        return "S8"
    if layers >= 12 or "blind-buried" in kw or "blind_buried" in kw or "24" in kw and layers >= 16:
        return "S8"
    if "ddr5" in kw or layers >= 10 or (layers >= 8 and fps > 300):
        return "S7"
    if layers >= 8 or (layers >= 6 and (pads > 1200 or "fpga" in kw or "ddr" in kw)):
        return "S6"
    if layers >= 6 or "fpga" in kw or fps > 250:
        return "S5"
    if layers >= 4:
        return "S4" if (fps > 150 or pads > 600) else "S3"
    if layers == 2:
        return "S2" if fps > 60 else "S1"
    if layers == 1 or (fps and fps <= 12 and pads <= 80):
        return "S0"
    # binary boards with no parsed counts: size + name keywords
    if any(k in kw for k in ("motherboard", "rfsoc", "jetson", "mainboard", "sbc")):
        return "S7"
    if any(k in kw for k in ("fpga", "ddr")):
        return "S6"
    size = rec.get("bytes", 0)
    return "S5" if size > 15_000_000 else "S3" if size > 3_000_000 else "S1"


def categorize(path: Path, rec: dict, forced_cat: str | None):
    name = path.name.lower()
    if forced_cat:
        return forced_cat
    kw = str(path).lower()
    if "spice" in kw or "simulat" in kw:
        return "07_spice_simulation"
    if any(k in kw for k in ("thermal", "heatsink", "qfn")):
        return "08_thermal_power"
    if rec.get("copper_layers"):
        n_fps, n_smd, n_tht = rec.get("footprints", 0), rec.get("smd_pads", 0), rec.get("tht_pads", 0)
        big = n_fps > 150 or rec.get("pads", 0) > 800
        if any(k in kw for k in ("fpga", "ddr5")):
            return "05_fpga_ddr5" if "ddr5" in kw else "04_fpga_ddr"
        if "ddr" in kw or "fpga" in kw:
            return "04_fpga_ddr"
        if rec["copper_layers"] <= 2 and n_tht >= n_smd:
            return "01_simple_dip_tht_1-2layer"
        if rec["copper_layers"] <= 2:
            return "02_smd_2layer"
        if rec["copper_layers"] >= 6 or big:
            return "06_sbc_soc_multilayer"
        return "03_smd_4layer_mcu_rf"
    if ".pcbdoc" in name:
        return "09_altium_binary_corpus"
    return "06_sbc_soc_multilayer"


def stages(rec, feats):
    s = []
    if feats["schematic"]: s.append("schematic")
    if rec.get("segments", 0): s.append("routed-pcb")
    if feats["spice"] or rec.get("sch_spice"): s.append("spice-sim")
    if feats["thermal"]: s.append("thermal-review")
    if feats["dru"]: s.append("drc-rules")
    if feats["gerber"] or feats["bom"] or feats["pos"]: s.append("manufacturing")
    if feats["step"] or rec.get("models"): s.append("3d-step")
    return s


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="examples/corpus")
    ap.add_argument("--docs-out", default="docs/EXAMPLE_CORPUS.md")
    args = ap.parse_args()
    repo = Path.cwd()
    root = repo / args.root
    downloads = root / "downloads"
    transcripts = root / "transcripts"
    transcripts.mkdir(parents=True, exist_ok=True)

    altium_docs = {}
    for rm in (repo / "realworld-test/altium").rglob("README.md"):
        altium_docs.update(altium_readme_map(rm))

    sources = []
    if downloads.exists():
        sources.append((downloads, "downloads"))
    sources.append((repo / "realworld-test/kicad", "realworld-test/kicad"))
    sources.append((repo / "realworld-test/altium", "realworld-test/altium"))

    records = []
    seen = set()
    for base, label in sources:
        if not base.exists():
            continue
        for p in sorted(base.rglob("*")):
            if p.is_dir() or ".git" in p.parts:
                continue
            ext = p.suffix.lower()
            is_board = ext == ".kicad_pcb" or p.name.lower().endswith(".pcbdoc") or ext == ".brd"
            in_spice_dir = "07_spice" in p.parts or "simulation" in p.parts
            is_spice_sch = in_spice_dir and ext == ".kicad_sch"
            if not (is_board or is_spice_sch):
                continue
            key = str(p)
            if key in seen:
                continue
            seen.add(key)
            forced = None
            parts = p.parts
            for part in parts:
                if re.match(r"\d\d_", part):
                    forced = part; break
            proj = p.parent
            # project root: climb to dir holding a .kicad_pro/.PrjPcb (best effort)
            feats = project_features(proj)
            rec = {"path": str(p.relative_to(repo)), "source_tree": label,
                   "file": p.name, "bytes": p.stat().st_size,
                   "sha256": sha1_of(p)[:16], "project": proj.name}
            if ext == ".kicad_pcb":
                rec.update(parse_kicad_pcb(p))
            elif ext == ".kicad_sch":
                t = p.read_text(errors="replace")[:500_000].lower()
                rec.update({"sch_spice": "spice" in t or "sim.device" in t,
                            "symbols": len(re.findall(r"\(symbol\b", t))})
            else:
                rec.update(parse_binary_board(p))
                rec["copper_layers"] = 0
                rec["documented_as"] = altium_docs.get(p.name, "")
            rec["category"] = categorize(p, rec, forced)
            rec["complexity_stage"] = complexity_stage(rec, p)
            kw = str(p).lower()
            rec["construction"] = [t for t, keys in (
                ("flex-rigidflex", ("flex",)), ("hdi", ("hdi", "microvia", "micro-via")),
                ("blind-buried", ("blind", "buried")), ("bga", ("bga", "fpga")),
                ("panelized", ("panel",)), ("high-current-power", ("buck", "psu", "bms", "pdb", "heater")),
            ) if any(k in kw for k in keys)]
            rec["features"] = feats
            rec["stages"] = stages(rec, feats)
            if feats["thermal"] and rec["category"] not in ("07_spice_simulation",):
                # thermal evidence upgrades the stage tag, not the folder category
                pass
            records.append(rec)

    records.sort(key=lambda r: (r["category"], r["path"]))
    root.mkdir(parents=True, exist_ok=True)
    (root / "CATALOG.json").write_text(json.dumps(records, indent=1, ensure_ascii=False))
    tsv = ["category\tstage\tformat\tboard\tfile\tbytes\tcu_layers\tfootprints\tpads\tsegments\tvias\tzones\tsmd_pads\ttht_pads\tconstruction\tstages\tsha256"]
    for r in records:
        tsv.append("\t".join(str(r.get(k, "")) for k in
                    ("category", "complexity_stage", "format", "path", "file", "bytes", "copper_layers", "footprints",
                     "pads", "segments", "vias", "zones", "smd_pads", "tht_pads")) +
                   f"\t{','.join(r.get('construction', []))}\t{','.join(r['stages'])}\t{r['sha256']}")
    (root / "CATALOG.tsv").write_text("\n".join(tsv) + "\n")

    by_cat = defaultdict(list)
    for r in records:
        by_cat[r["category"]].append(r)
        lines = [f"# {r['file']}", "", f"- path: `{r['path']}`", f"- category: `{r['category']}`",
                 f"- complexity stage: {r.get('complexity_stage')}  construction: {', '.join(r.get('construction', [])) or '-'}",
                 f"- format: {r.get('format', 'kicad')}",
                 f"- size: {r['bytes']} B, sha256[:16]: `{r['sha256']}`"]
        if r.get("copper_layers"):
            lines += [f"- copper layers: {r['copper_layers']} ({', '.join(r.get('cu_layers', []))})",
                      f"- footprints: {r.get('footprints')}  pads: {r.get('pads')} "
                      f"(SMD {r.get('smd_pads')}, THT {r.get('tht_pads')}, NPTH {r.get('npth')})",
                      f"- segments: {r.get('segments')}  arcs: {r.get('arcs')}  vias: {r.get('vias')}  zones: {r.get('zones')}  nets: {r.get('nets')}"]
            if r.get("outline_mm"): lines.append(f"- outline (Edge.Cuts lines, mm): {r['outline_mm']}")
            if r.get("fp_names"): lines.append(f"- footprint libraries: {', '.join(r['fp_names'])}")
        if r.get("documented_as"): lines.append(f"- documented: {r['documented_as']}")
        if r.get("layer_hints"): lines.append(f"- layer-name hints: {', '.join(r['layer_hints'][:10])}")
        lines.append(f"- features: {json.dumps(r['features'])}")
        lines.append(f"- testing stages covered: {', '.join(r['stages']) or '(board file only)'}")
        safe = re.sub(r"[^A-Za-z0-9._-]+", "_", f"{r['category']}__{r['path']}")
        (transcripts / (safe + ".md")).write_text("\n".join(lines) + "\n")

    total = Counter(r["category"] for r in records)
    md = ["# Example EDA corpus — categorized transcription", "",
          f"Boards transcribed: **{len(records)}**. Generated by `scripts/transcribe_example_corpus.py` "
          f"from `examples/corpus/downloads/` (see `scripts/fetch_example_corpus.sh`) and `realworld-test/`.", ""]
    for cat in sorted(by_cat):
        rs = by_cat[cat]
        md += [f"## {cat} ({len(rs)} boards)", ""]
        for r in rs:
            lay = f"{r['copper_layers']}L" if r.get("copper_layers") else "layers n/a (binary)"
            st = ",".join(r["stages"]) or "pcb-only"
            md.append(f"- [{r.get('complexity_stage','?')}] `{r['path']}` — {lay}, {r.get('footprints','?')} fp, "
                      f"{r.get('pads','?')} pads, {r.get('segments','?')} seg, {r.get('vias','?')} via [{st}]")
        md.append("")
    docs = repo / args.docs_out
    docs.parent.mkdir(parents=True, exist_ok=True)
    docs.write_text("\n".join(md))
    (root / "CATALOG.md").write_text("\n".join(md))
    print(f"transcribed {len(records)} boards")
    for c, n in sorted(total.items()):
        print(f"  {c}: {n}")
    print(f"catalog: {root/'CATALOG.json'}  transcripts: {transcripts}  docs: {docs}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
