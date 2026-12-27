#!/usr/bin/env python3
"""Pick a variety subset of punkfab/pcb-corpus boards for sparse checkout.

Selection spans: copper_layers (2/4/6+), size groups, and technology tags
(through-hole=DIP/THT, bga, fine-pitch, surface-mount, dense, via-heavy).
Deterministic: within a bucket, boards are ordered by id.
Writes selected board ids (one per line) to stdout-file given as argv[1],
and a TSV summary to stderr.
"""
import json, subprocess, sys
from collections import defaultdict

def gitshow(p):
    return json.loads(subprocess.check_output(["git", "show", f"HEAD:{p}"], text=True))

manifest = gitshow("manifest.json")
groups = gitshow("groups.json")
feats = gitshow("features.json")  # board-id -> [tags] (best effort)
by_id = {b["id"]: b for b in manifest}
# board id in groups uses '__' separators; manifest id uses '__' too but
# corpus dir name is the groups-style id. Map via dir listing instead.
import subprocess as sp
dirs = sp.check_output(["git", "ls-tree", "--name-only", "HEAD:boards"], text=True).split()
dirset = set(dirs)

def man_for_dir(d):
    # manifest id: repo '__' path-stem joined; dir is repo '__' path-stem too in most cases
    return by_id.get(d)

tags_of = {}
if isinstance(feats, dict):
    for k, v in feats.items():
        tags_of[k] = v if isinstance(v, list) else v.get("tags", []) if isinstance(v, dict) else []

selected, why = [], {}
def take(d, reason):
    if d in dirset and d not in selected:
        selected.append(d); why[d] = reason

# 1) technology buckets from groups
for tag in ["through-hole", "bga", "fine-pitch", "surface-mount", "dense",
            "via-heavy", "diff-pairs", "fpga", "memory", "wireless", "usb-c"]:
    for d in sorted(groups.get(tag, []))[:3]:
        take(d, f"tag:{tag}")
# 2) size buckets (incl. xlarge = most complex)
for size in ["small", "medium", "large", "xlarge"]:
    for d in sorted(groups.get(size, []))[:3]:
        take(d, f"size:{size}")
# 3) layer buckets from manifest (map dir by matching id suffix heuristically)
by_layers = defaultdict(list)
for d in sorted(dirset):
    m = man_for_dir(d)
    if m: by_layers[m["copper_layers"]].append(d)
for layers in sorted(by_layers):
    for d in by_layers[layers][:3]:
        take(d, f"layers:{layers}")
# 4) largest / most-connected boards overall (dir matched via manifest id == dir)
ranked = sorted([d for d in dirset if man_for_dir(d)],
                key=lambda d: -(man_for_dir(d)["segments"] + man_for_dir(d)["pads"]))
for d in ranked[:6]:
    take(d, "largest")

out = sys.argv[1] if len(sys.argv) > 1 else "selected.txt"
open(out, "w").write("\n".join(f"boards/{d}" for d in selected) + "\n")
for d in selected:
    m = man_for_dir(d)
    info = (f"fp={m['footprints']} pads={m['pads']} seg={m['segments']} via={m['vias']} "
            f"z={m['zones']} L={m['copper_layers']}") if m else "no-manifest-match"
    print(f"{why[d]:16s} {d}  {info}", file=sys.stderr)
print(f"selected {len(selected)} boards -> {out}", file=sys.stderr)
