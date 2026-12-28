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

CU = re.compile(r"\((\d+)\s+\"([^\"]*\.Cu)\"")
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
             "bom": False, "pdf": False, "step": False, "pos": False, "dru": False,
             "touch": False}
    names = []
    for p in root.rglob("*"):
        if ".git" in p.parts or p.is_dir():
            continue
        names.append(p.name.lower())
        n = p.name.lower()
        if p.suffix in (".kicad_sch", ".SchDoc", ".dsn") or n.endswith(".kicad_sch"):
            feats["schematic"] = True
        if p.suffix in SPICE_EXT or "spice" in n or re.search(r"(^|[^a-z])sim([^a-z]|$)", n):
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
    if re.search(r"touch|capacitive|mpr121|cap1188|qt10\d\d|mtch6102", joined):
        feats["touch"] = True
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
    ole = data_head.startswith(b"\xd0\xcf\x11\xe0")  # MS OLE compound = binary PcbDoc
    ascii_pcbdoc = (not ole) and (data_head.startswith(b"|") or b"RECORD=" in data_head[:4096])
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
        if fps and fps <= 12 and pads <= 80:
            return "S0"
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
            return "01_simple_dip_tht"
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


CATEGORY_DESC = {
    "01_simple_dip_tht": "Single/double-sided through-hole-only boards: DIP ICs, tube sockets, buttons, terminal blocks. No SMD, no inner layers.",
    "02_smd_2layer": "Two-copper-layer SMD boards: breakouts, sensor modules, simple regulators and 2-layer Eagle/KiCad designs.",
    "03_smd_4layer_mcu_rf": "Four-layer MCU/radio/analog boards: ESP32/nRF/RP2040-class designs, RF front ends, audio and mixed-signal 4-layer SMD.",
    "04_fpga_ddr": "FPGA boards with DDR3/DDR4/LPDDR4 memory interfaces and other programmable-logic boards (ECP5, Kintex, iCE40).",
    "05_fpga_ddr5": "FPGA boards interfacing DDR5 memory (RDIMM/SO-DIMM/single-chip test platforms).",
    "06_sbc_soc_multilayer": "SBCs, SoC carriers and computer motherboards: laptop mainboards, Pi/Jetson carriers, BeagleBone-class designs, 6-12+ layers.",
    "07_spice_simulation": "Schematic/SPICE simulation projects (ngspice models, simulator demos); some have no PCB by design.",
    "08_thermal_power": "Thermal and high-power design studies: board heat-sinking, FEM/thermal examples, power stages.",
    "09_altium_binary_corpus": "Pre-existing Altium PcbDoc corpus under realworld-test/altium (binary boards collected from many open projects).",
    "10_hdi_flex": "HDI (microvia/blind-buried), flex and rigid-flex constructions.",
    "11_multi_format": "Multi-format interchange: the same designs as Altium binary/ASCII, Allegro, ODB++, IPC-2581 and EDIF.",
    "12_touch_support": "Capacitive-touch boards: touch controllers (MPR121, CAP1188, AT42QT-series) and touch sensor breakouts/pads.",
    "13_multiboard_connected": "Multi-board projects joined by pin headers, mezzanine/stack connectors or cabled (FFC/FPC) board sets.",
}

STAGE_DESC = {
    "S0": "S0 micro: single-component/button/LED-class, 1-layer or a handful of parts.",
    "S1": "S1 simple: 2-layer through-hole or minimal SMD, tens of parts.",
    "S2": "S2 entry SMD: 2-layer SMD breakout/module.",
    "S3": "S3 MCU/radio: 4-layer microcontroller, wireless or small BGA designs.",
    "S4": "S4 dense 4-layer: dense analog/RF/power 4-layer boards.",
    "S5": "S5 FPGA/SoC 6-layer: 6-layer FPGA or SoC boards, DDR3-class interfaces.",
    "S6": "S6 high-density: 8-layer HDI or FPGA+DDR4-class designs.",
    "S7": "S7 computer-class: 8-layer+ SBC/SoC/DDR5/server-ish boards.",
    "S8": "S8 extreme construction: flex/rigid-flex, blind+buried via, 12+ layer or panelized boards.",
}


def project_key(r):
    parts = Path(r["path"]).parts
    if len(parts) > 4 and parts[2] == "downloads":
        return "/".join(parts[:5])  # examples/corpus/downloads/<cat>/<project>
    if parts and parts[0] == "examples":
        return "/".join(parts[:4])
    return "/".join(parts[:-1])  # realworld-test project directory


def upstream_blurb(project_dir: Path):
    for cand in ("README.md", "readme.md", "README"):
        f = project_dir / cand
        if f.exists():
            lines = [ln.strip() for ln in f.read_text(errors="replace").splitlines()
                     if ln.strip() and not ln.strip().startswith("#")]
            return " ".join(lines)[:400]
    return ""


def write_category_tree(records, root: Path, repo: Path):
    """Nested by-category/<category>/<stage>/<project>/ tree, README.md at every
    level, board files symlinked (never copied/duplicated)."""
    import os as _os
    tree = root / "by-category"
    by_cat = defaultdict(list)
    for r in records:
        by_cat[r["category"]].append(r)
    index = ["# Example corpus by category", "",
             "Nested view of every transcribed board: "
             "`<category>/<complexity-stage>/<project>/`, with a README.md describing "
             "each category, stage folder and project. Board files are symlinks to the "
             "downloaded projects under `downloads/` (or `realworld-test/` for the "
             "pre-existing corpora).", ""]
    for cat in sorted(by_cat):
        rs = by_cat[cat]
        stages = Counter(r.get("complexity_stage", "?") for r in rs)
        cdir = tree / cat
        cdir.mkdir(parents=True, exist_ok=True)
        lines = [f"# {cat}", "", CATEGORY_DESC.get(cat, ""), "",
                 f"Boards: {len(rs)} · stages: " + ", ".join(f"{s}×{n}" for s, n in sorted(stages.items())), "",
                 "## Projects", ""]
        projects = defaultdict(list)
        for r in rs:
            projects[project_key(r)].append(r)
        for pk in sorted(projects):
            prs = projects[pk]
            lines.append(f"- [{pk}]({pk.split('/')[-1]}/) — {len(prs)} board(s): " +
                         ", ".join(sorted({r['file'] for r in prs})[:6]))
        (cdir / "README.md").write_text("\n".join(lines) + "\n")
        index.append(f"- **{cat}** ({len(rs)} boards) — {CATEGORY_DESC.get(cat, '')}")
        for stage in sorted(stages):
            sdir = cdir / stage
            sdir.mkdir(parents=True, exist_ok=True)
            srs = [r for r in rs if r.get("complexity_stage") == stage]
            slines = [f"# {cat} / {stage}", "", STAGE_DESC.get(stage, ""), "",
                      f"Boards: {len(srs)}", "", "## Boards", ""]
            for r in srs:
                slines.append(f"- `{r['path']}` — {r.get('copper_layers') or '?'}L, "
                              f"{r.get('footprints', '?')} fp, [{', '.join(r['stages']) or 'pcb-only'}], "
                              f"construction: {', '.join(r.get('construction', [])) or '-'}")
            (sdir / "README.md").write_text("\n".join(slines) + "\n")
        # per-project READMEs (one per distinct project, under its dominant stage folder)
        for pk, prs in sorted(projects.items()):
            dom_stage = Counter(r.get("complexity_stage", "?") for r in prs).most_common(1)[0][0]
            pdir = cdir / dom_stage / pk.split("/")[-1]
            pdir.mkdir(parents=True, exist_ok=True)
            proj_path = repo / pk
            blurb = upstream_blurb(proj_path) if proj_path.is_dir() else ""
            lic = ""
            for cand in sorted(proj_path.glob("LICENSE*")) if proj_path.is_dir() else []:
                try:
                    lic = cand.read_text(errors="replace").splitlines()[0][:120]; break
                except Exception:
                    pass
            plines = [f"# {pk.split('/')[-1]}", "", f"- project: `{pk}`",
                      f"- category: `{cat}` · dominant stage: {dom_stage}",
                      f"- boards: {len(prs)} · formats: {', '.join(sorted({r.get('format', 'kicad') for r in prs}))}",
                      f"- testing stages covered: {', '.join(sorted({s for r in prs for s in r['stages']})) or '(board files only)'}"]
            if lic:
                plines.append(f"- licence (upstream file, first line): {lic}")
            if blurb:
                plines += ["", "## Upstream description", "", blurb]
            plines += ["", "## Boards", ""]
            for r in prs:
                tgt = repo / r["path"]
                link = pdir / r["file"]
                try:
                    if not link.exists() and not link.is_symlink():
                        link.symlink_to(_os.path.relpath(tgt, pdir))
                except OSError:
                    pass
                plines.append(f"- `{r['file']}` — [{r.get('complexity_stage')}] "
                              f"{r.get('copper_layers') or '?'}L, {r.get('footprints', '?')} fp, "
                              f"{r.get('pads', '?')} pads, [{', '.join(r['stages']) or 'pcb-only'}] "
                              f"→ symlink to `{r['path']}`")
            (pdir / "README.md").write_text("\n".join(plines) + "\n")
            # also drop a generated description into the downloaded project folder itself
            if proj_path.is_dir() and "downloads" in pk:
                (proj_path / "CORPUS_DESCRIPTION.md").write_text("\n".join(plines) + "\n")
    (tree / "README.md").write_text("\n".join(index) + "\n")
    # category READMEs inside the download tree itself
    dl = root / "downloads"
    if dl.is_dir():
        for cat_dir in sorted(p for p in dl.iterdir() if p.is_dir() and re.match(r"\d\d_", p.name)):
            rs = by_cat.get({"07_spice": "07_spice_simulation"}.get(cat_dir.name, cat_dir.name), [])
            (cat_dir / "README.md").write_text(
                f"# {cat_dir.name}\n\n{CATEGORY_DESC.get(cat_dir.name, '')}\n\n"
                f"Downloaded projects live in subdirectories here (one per upstream repo). "
                f"Transcribed boards in this category: {len(rs)}. "
                f"See ../../by-category/{cat_dir.name}/README.md and ../../CATALOG.md.\n")
    return tree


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
            if p.is_dir() or ".git" in p.parts or "_src" in p.parts:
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
            rec["category"] = {"07_spice": "07_spice_simulation"}.get(forced, categorize(p, rec, forced))
            rec["complexity_stage"] = complexity_stage(rec, p)
            kw = str(p).lower()
            if forced and forced in kw:  # category folder name must not self-tag (e.g. 10_hdi_flex -> "hdi")
                kw = kw.split(forced, 1)[1] if forced in kw else kw
            rec["construction"] = [t for t, keys in (
                ("flex-rigidflex", ("flex", "ffc", "fpc")), ("hdi", ("hdi", "microvia", "micro-via")),
                ("blind-buried", ("blind", "buried")), ("bga", ("bga", "fpga")),
                ("panelized", ("panel",)), ("high-current-power", ("buck", "psu", "bms", "pdb", "heater")),
                ("touch-capacitive", ("touch", "capacitive", "mpr121", "cap1188", "qt1010", "qt1070", "mtch6102")),
                ("pin-header-stack", ("stack", "mezzanine", "shield", "featherwing")),
                ("cabled-boards", ("cable", "ffc", "fpc")),
            ) if any(k in kw for k in keys)]
            if feats.get("touch") and "touch-capacitive" not in rec["construction"]:
                rec["construction"].append("touch-capacitive")
            # multi-board set: climb to the project root (dir with .kicad_pro/.PrjPcb);
            # for fetched clones the project root is downloads/<cat>/<project>
            sroot = proj
            if "downloads" in p.parts:
                di = p.parts.index("downloads")
                sroot = Path(*p.parts[:di + 3])
            _climb = range(3) if "downloads" not in p.parts else range(0)
            for _ in _climb:
                if any(sroot.glob("*.kicad_pro")) or any(sroot.glob("*.PrjPcb")) or any(sroot.glob("*.PrjPCB")) or any(sroot.glob("*.epro")):
                    break
                if sroot.parent == sroot:
                    break
                sroot = sroot.parent
            rec["_set"] = str(sroot.relative_to(repo)) if sroot.is_relative_to(repo) else str(sroot)
            # README/docs at the project root often state the interconnection
            # (FFC/FPC cable, pin-header stack, flex construction) better than paths do.
            hint_text = ""
            if "downloads" in p.parts:  # hints only for fetched projects, not flat corpora
                for md in list(sroot.glob("*.md")) + list(sroot.glob("*.txt"))[:2]:
                    try:
                        hint_text += md.read_text(errors="replace")[:60_000].lower() + "\n"
                    except OSError:
                        pass
            for tag, pat in (("flex-rigidflex", r"(flex(ible)? (pcb|circuit|board|substrate)|rigid[- ]flex|\bffc\b|\bfpc\b)"),
                             ("cabled-boards", r"\b(ffc|fpc|cable|cabled)\b"),
                             ("pin-header-stack", r"pin[- ]headers?|mezzanine|daughter ?boards?|stackable|stacks? (on|onto|above)")):
                # NOTE: no touch hint here - touch is per-board (path/feats), not project-wide
                if re.search(pat, hint_text) and tag not in rec["construction"]:
                    rec["construction"].append(tag)
            rec["features"] = feats
            rec["stages"] = stages(rec, feats)
            if feats["thermal"] and rec["category"] not in ("07_spice_simulation",):
                # thermal evidence upgrades the stage tag, not the folder category
                pass
            records.append(rec)

    # Interchange formats that are not board files: ODB++ job archives (zip),
    # IPC-2581 XML and EDIF netlists/schematics (agni-samples cadence/odb trees).
    import zipfile
    if downloads.exists():
        for p in sorted(downloads.rglob("*")):
            if p.is_dir() or ".git" in p.parts or "_src" in p.parts:
                continue
            low = str(p).lower()
            is_odb = p.suffix == ".zip" and "/odb" in low.replace("\\", "/")
            is_ipc = "ipc2581" in low or "ipc-2581" in low
            is_edif = p.suffix in (".edf", ".edn", ".edif")
            if not (is_odb or is_ipc or is_edif):
                continue
            rec = {"path": str(p.relative_to(repo)), "source_tree": "downloads",
                   "file": p.name, "bytes": p.stat().st_size, "sha256": sha1_of(p)[:16],
                   "project": p.parent.name, "copper_layers": 0, "cu_layers": [],
                   "format": "odb++" if is_odb else "ipc-2581" if is_ipc else "edif"}
            if is_odb:
                try:
                    names = zipfile.ZipFile(p).namelist()
                    layers = sorted({re.sub(r"\.(top|bot)$|_.*$", "", Path(n).name)
                                     for n in names if "/layers/" in n.replace("\\", "/")})
                    rec["copper_layers"] = len(layers); rec["cu_layers"] = layers[:24]
                    rec["odb_entries"] = len(names)
                except zipfile.BadZipFile:
                    pass
            forced = next((x for x in p.parts if re.match(r"\d\d_", x)), "11_multi_format")
            rec["category"] = forced
            rec["complexity_stage"] = complexity_stage(rec, p)
            rec["construction"] = []
            rec["features"] = project_features(p.parent)
            rec["stages"] = stages(rec, rec["features"])
            records.append(rec)

    for r in records:
        r.pop("_set", None)
    # multi-board sets: boards sharing a downloaded project folder (or a
    # realworld project directory) form one connected multi-board project
    grp = {}
    for r in records:
        parts = Path(r["path"]).parts
        if len(parts) > 4 and parts[2] == "downloads":
            key = "/".join(parts[:5])  # examples/corpus/downloads/<cat>/<project>
        elif parts[0] == "examples":
            key = "/".join(parts[:4])
        else:
            key = "/".join(parts[:-1])
        r["_grp"] = key
        grp.setdefault(key, []).append(str(Path(r["path"]).parent))
    for r in records:
        # a connected set = one project folder with boards in distinct subdirectories
        # AND an interconnection signal (header stack / cable / flex / category 13);
        # a flat corpus directory of unrelated boards does not count
        linked = (r["category"] == "13_multiboard_connected" or
                  bool(set(r["construction"]) & {"pin-header-stack", "cabled-boards", "flex-rigidflex"}))
        if linked and len(set(grp[r["_grp"]])) >= 2 and "multi-board-set" not in r["construction"]:
            r["construction"].append("multi-board-set")
        r.pop("_grp", None)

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
    tree = write_category_tree(records, root, repo)
    print(f"category tree: {tree}")
    print(f"transcribed {len(records)} boards")
    for c, n in sorted(total.items()):
        print(f"  {c}: {n}")
    print(f"catalog: {root/'CATALOG.json'}  transcripts: {transcripts}  docs: {docs}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
