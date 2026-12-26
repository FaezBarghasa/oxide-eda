"""Machine-readable audit of the AD26 reference-pics screenshot corpus.

Walks every media file under ``reference/reference-pics/<category>/``, pairs
it with its OCR sidecar (``<name>.<ext>.md``), and emits
``docs/audit/pics_corpus.json`` with per-category counts, edition-tag and
panel/dialog-kind distributions, and an OCR spot-check (fixed seed, 50
sidecars, non-empty "## Transcription" section required).

The corpus itself is git-quarantined (``/reference/`` in .gitignore, see
docs/CLEAN_ROOM_POLICY.md), so the JSON in docs/audit/ is the durable record;
``--readme`` additionally writes reference/reference-pics/README.md.

Usage:
    py tools/pics_corpus.py            # writes docs/audit/pics_corpus.json
    py tools/pics_corpus.py --readme   # also writes the corpus README.md
"""
from __future__ import annotations

import argparse
import json
import random
import re
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import unquote

REPO_ROOT = Path(__file__).resolve().parent.parent
CORPUS = REPO_ROOT / "reference" / "reference-pics"
AUDIT_JSON = REPO_ROOT / "docs" / "audit" / "pics_corpus.json"
README = CORPUS / "README.md"

EDITION_RE = re.compile(r"(?<![A-Za-z0-9])AD(1[7-9]|2[0-6])\d*")  # AD17..AD26
EDITIONISH = re.compile(r"AD\d+")
TUTORIAL_MARK = "__Tutorial_"  # e.g. capturing-schematic__Tutorial_Dlg_...

# Filename-prefix heuristics: normalise common Altium UI families to a
# lowercase kind. Unknown Capitalised tokens are kept verbatim; everything
# else falls into "other".
KIND_MAP = {
    "pnl": "panel", "panels": "panel", "propertiespanel": "panel",
    "dlg": "dialog", "dialog": "dialog",
    "activebar": "active-bar",
    "harness": "harness", "harnessdesign": "harness",
    "draftsman": "draftsman", "draftsmandoc": "draftsman",
    "prefs": "preferences", "preferences": "preferences",
    "outjob": "outjob",
    "projectreleaser": "project-releaser",
    "activebom": "activebom",
    "sch": "schematic",
    "pcb": "pcb",
    "btn": "button",
    "icon": "icon",
    "ws": "workspace",
    "mb": "multiboard", "mbs": "multiboard",
    "cm": "constraint-manager",
    "lsm": "layer-stack-manager",
}

SAMPLE_SIZE = 50
SEED = 42
TOP_N = 15
TOP_STEMS_N = 40

# Trailing edition/version tokens stripped before stem grouping, so
# `ActiveBOM_AD23_8` and `ActiveBOM_AD24_2` count as one family.
TRAILING_TAG_RE = re.compile(
    r"(?:[_\-](?:AD\d+|\d+|v\d+|v\d+\.\d+))+$", re.IGNORECASE
)


def stem_family(stem: str) -> str:
    """The panel/dialog family name: stem minus edition/version suffix.

    `ActiveBOM_AD23_8` → `ActiveBOM`; `Pnl_Properties_2` → `Pnl_Properties`.
    """
    stem = unquote(stem)
    stem = TRAILING_TAG_RE.sub("", stem)
    return stem.strip("_- ") or stem


def edition_of(stem: str) -> str:
    """Edition tag (AD17..AD26) from a filename stem; 'unknown' if absent."""
    m = EDITION_RE.search(stem)
    return f"AD{m.group(1)}" if m else "unknown"


def kind_of(stem: str) -> str:
    """Panel/dialog kind heuristic from the filename prefix."""
    stem = unquote(stem)
    if TUTORIAL_MARK in stem:
        token = stem.split(TUTORIAL_MARK, 1)[1].split("_", 1)[0]
    elif stem.startswith("Tutorial_"):
        token = stem[len("Tutorial_"):].split("_", 1)[0]
    else:
        token = next(
            (t for t in re.split(r"[_\-]", stem) if t and not EDITIONISH.fullmatch(t)),
            "",
        )
    if not token:
        return "other"
    mapped = KIND_MAP.get(token.lower())
    if mapped:
        return mapped
    return token if len(token) >= 3 and token[0].isupper() else "other"


def has_transcription(md: Path) -> bool:
    """True if the sidecar has a non-empty '## Transcription ...' section."""
    lines = md.read_text(encoding="utf-8", errors="replace").splitlines()
    for i, line in enumerate(lines):
        if line.startswith("## Transcription"):
            for follow in lines[i + 1:]:
                if follow.startswith("## "):
                    return False
                if follow.strip():
                    return True
            return False
    return False


def write_readme(audit: dict) -> None:
    rows = "\n".join(f"| `{cat}` | {count} |" for cat, count in audit["per_category"].items())
    README.write_text(
        "# Reference pics corpus\n\n"
        f"{audit['total_images']} media files with OCR sidecars across "
        f"{len(audit['per_category'])} categories (git-quarantined, see "
        "docs/CLEAN_ROOM_POLICY.md). Machine-readable summary: "
        "`docs/audit/pics_corpus.json`.\n\n"
        "| Category | Images |\n|---|---|\n" + rows + "\n\n"
        "Regenerate: `py tools/pics_corpus.py --readme`\n",
        encoding="utf-8",
    )


def main() -> None:
    parser = argparse.ArgumentParser(description="Audit the reference-pics corpus.")
    parser.add_argument("--readme", action="store_true",
                        help="also write reference/reference-pics/README.md")
    args = parser.parse_args()

    entries: list[tuple[str, Path]] = []
    for cat_dir in sorted(p for p in CORPUS.iterdir() if p.is_dir()):
        for media in sorted(cat_dir.iterdir()):
            if media.is_file() and media.suffix.lower() != ".md":
                entries.append((cat_dir.name, media))
    orphans = [md for md in CORPUS.rglob("*.md")
               if not md.with_name(md.name[:-3]).exists()]

    per_category = Counter(cat for cat, _ in entries)
    editions = Counter(edition_of(media.stem) for _, media in entries)
    kinds = Counter(kind_of(media.stem) for _, media in entries)
    # Phase 4 task 3 — frequency table by NAME (the H2H-REVIEW F5
    # hand-count, made machine-readable): top-40 panel/dialog families.
    stems = Counter(stem_family(media.stem) for _, media in entries)

    random.seed(SEED)
    sample = random.sample(entries, min(SAMPLE_SIZE, len(entries)))
    sampled = sum(has_transcription(Path(str(media) + ".md")) for _, media in sample)
    ocr: dict = {"sampled": len(sample), "with_transcription": sampled,
                 "rate": round(sampled / len(sample), 4) if sample else None}
    if ocr["rate"] is not None and ocr["rate"] < 0.8:
        ocr["note"] = "ocr is an index, not a spec"

    audit = {
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "total_images": len(entries),
        "per_category": dict(per_category.most_common()),
        "ocr_agreement": ocr,
        "top_kinds": [[k, c] for k, c in kinds.most_common(TOP_N)],
        "top_stems": [[s, c] for s, c in stems.most_common(TOP_STEMS_N)],
        "per_edition": dict(editions.most_common()),
    }
    AUDIT_JSON.write_text(json.dumps(audit, indent=2) + "\n", encoding="utf-8")
    if args.readme:
        write_readme(audit)

    print(f"total_images={len(entries)} orphan_sidecars={len(orphans)}")
    print(f"ocr_agreement={ocr}")
    for cat, count in per_category.most_common(5):
        print(f"  {cat}: {count}")


if __name__ == "__main__":
    main()
